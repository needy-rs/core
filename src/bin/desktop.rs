use macroquad::prelude::*;
use needy::scene::{self, Kind, Rect as SRect, CANVAS_H, CANVAS_W};
use needy::commands::choose_command;
use needy::{live, neta};
use needy::game::{ActionResult, Game};
use needy::runner::Runner;
use needy::status::StatusType;
use needy::windows::State;
use needy::boot::Action;
use needy::cursor;
use std::collections::{HashMap, HashSet};

fn conf() -> Conf {
    Conf { window_title: "NEEDY GIRL OVERDOSE (Rust) — рабочий стол".into(), window_width: 1280, window_height: 720, ..Default::default() }
}

thread_local! {
    static FONT: std::cell::RefCell<Option<Font>> = const { std::cell::RefCell::new(None) };
    static FONTS: std::cell::RefCell<HashMap<&'static str, Font>> = std::cell::RefCell::new(HashMap::new());
    /// Спрайты, нарисованные в текущем кадре. Это «used set» для вытеснения текстур:
    /// всё, что реально рисуется (стол, окна, уведомления, галерея), не выгружается.
    static USED_TEX: std::cell::RefCell<HashSet<String>> = std::cell::RefCell::new(HashSet::new());
    /// Время последней печати `NEEDY_MEM_LOG`.
    static MEM_LAST: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) };
}

/// Состояние ленты `PoketterView2D`/`Result`: что уже показано (`SetDataStatic`), время рождения
/// анимированных ячеек (`shootTweetOne`) и очередь `SpawnTweetAll`.
#[derive(Default)]
struct PokeFeed {
    initialized: bool,
    static_ids: HashSet<(String, bool)>,
    births: HashMap<(String, bool), f64>,
    queue: needy::scene::PokeQueue<(String, bool)>,
}

/// Шрифт для языка: Cn/Tw — zpix, Ko — Noto Sans KR, Vn — Liberation, остальные — пиксельный японский.
fn font_key(l: needy::stream::Lang) -> &'static str {
    use needy::stream::Lang::*;
    // zpix: пиксельный шрифт с кириллицей, читается лучше PixelMplus (в котором кириллицы нет)
    match l { Cn | Tw | Ru => "zh", Ko => "ko", Vn => "latin", _ => "jp" }
}

/// Шрифт конкретной подписи: переключатели языка в настройках рисуются шрифтом своего языка (`LanguageFontChanger`).
fn label_font_key(path: &str) -> Option<&'static str> {
    let name = path.split("/langRoot/").nth(1)?.split('/').next()?;
    Some(match name {
        "Korean" => "ko",
        "Chinese" | "Taiwan" => "zh",
        "Viet" => "latin",
        _ => "jp",
    })
}

// Постэффекты `PostEffectManager` строятся из выгруженных профилей Volume
// (`src/postfx.rs`, `data/postfx_profiles.json`): тела `PostEffect_*.shader` в выгрузке вырезаны.
const FX_VERT: &str = "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying lowp vec2 uv; uniform mat4 Model; uniform mat4 Projection; void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; }";

/// Полноэкранный эффект `PostEffectManager` поверх готового кадра.
struct PostFx { mat: Material }

impl PostFx {
    /// `effect` — канонический тип (`OD`, `OD2`, `Noisy`, ...).
    fn new(effect: &str) -> Option<Self> {
        let frag = needy::postfx::fragment_source(effect)?;
        let mat = load_material(ShaderSource::Glsl { vertex: FX_VERT, fragment: &frag }, MaterialParams {
            uniforms: vec![UniformDesc::new("weight", UniformType::Float1), UniformDesc::new("time", UniformType::Float1)],
            ..Default::default()
        }).ok()?;
        Some(Self { mat })
    }

    fn apply(&self, weight: f32) {
        let img = get_screen_data();
        let tex = Texture2D::from_image(&img);
        self.mat.set_uniform("weight", weight);
        self.mat.set_uniform("time", get_time() as f32);
        gl_use_material(&self.mat);
        draw_texture_ex(&tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), flip_y: true, ..Default::default() });
        gl_use_default_material();
    }
}

/// Состояние экрана стихотворения (`Poem`): текст, время старта и затухание `CleanPoem`.
struct PoemShow {
    text: String,
    t0: f64,
    /// `CleanPoem()` уже вызван (`YamiNoise.weight → 0`, alpha → 0 за 1.4 с).
    clean_t0: Option<f64>,
    /// Сколько UTF-16 единиц уже напечатано — для `SE_per` в `OnUpdate`.
    last_chars: usize,
    /// Ждём `PoemClean` из скрипта концовки (иначе очередь играет следующую поэму сама).
    blocking: bool,
}

impl PoemShow {
    fn new(text: String, now: f64, blocking: bool) -> Self {
        PoemShow { text, t0: now, clean_t0: None, last_chars: 0, blocking }
    }
}

/// `Poem.SkipPoem()`: `sequence.Kill(complete: true)` — текст сразу полный, `endAnimation`.
/// Возвращает `true`, если поэма ещё шла (тогда скрипт концовки можно отпустить).
fn poem_finish(p: &mut PoemShow, now: f64) -> bool {
    if p.clean_t0.is_some() {
        return false;
    }
    p.t0 = now - needy::poem::duration(&p.text) as f64;
    true
}

/// «マイピクチャ»: список папок или открытая папка (`NEEDY_PICS=N` открывает первые N сценарных картинок для стенда).
fn pic_view(settings: &needy::settings::Settings, open: Option<usize>, scroll: f32) -> scene::PicView {
    let folders = scene::picture_folders(&settings.unlocked_zip);
    let open_n = std::env::var("NEEDY_PICS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let list = scene::picture_list();
    let seen = |id: &str, file: &str| list.iter().position(|(i, _)| i == id).is_some_and(|p| p < open_n) || settings.image_history.iter().any(|i| i == file);
    let open = open.filter(|n| *n < folders.len()).map(|n| (folders[n].0.clone(), scene::picture_folder_cells(n, &seen)));
    scene::PicView { folders, open, scroll }
}

/// Клик в окне «マイピクチャ»: открыть папку, вернуться или открыть картинку; возвращает файл для просмотра.
/// `PoketterCell.FetchTweetImage`: файл `pics/<id>.png` для полноэкранного `ImageViewer`.
/// `MV_thumbnail` не картинка, а кнопка ролика (`poke:mv`).
fn image_viewer_file(action: &str) -> Option<&str> {
    let f = action.strip_prefix("poke:img:")?;
    (!f.is_empty() && f != "MV_thumbnail").then_some(f)
}

fn pic_action(act: &str, open: &mut Option<usize>, scroll: &mut f32) -> Option<String> {
    let rest = act.strip_prefix("pic:")?;
    if rest == "back" { *open = None; *scroll = 0.0; return None; }
    if let Some(n) = rest.strip_prefix("folder:").and_then(|n| n.parse().ok()) { *open = Some(n); *scroll = 0.0; return None; }
    scene::picture_list().into_iter().find(|(i, _)| i == rest).map(|(_, f)| f)
}

/// Просмотр картинки на весь экран (`ImageViewer`).
fn draw_viewer(tex: &HashMap<String, Option<Texture2D>>, file: &str) {
    USED_TEX.with(|u| { u.borrow_mut().insert(format!("pics/{file}.png")); });
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.85));
    if let Some(Some(t)) = tex.get(&format!("pics/{file}.png")) {
        let sc = ((screen_width() - 40.0) / t.width()).min((screen_height() - 40.0) / t.height());
        let (w, h) = (t.width() * sc, t.height() * sc);
        draw_texture_ex(t, (screen_width() - w) / 2.0, (screen_height() - h) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
}

/// Мастер анимаций ручного стрима (`AnimationCategoryVODataStore`/`AnimationKeyVODataStore`).
#[derive(serde::Deserialize)]
struct ManualAnims {
    categories: Vec<AnimCategory>,
    keys: Vec<AnimKey>,
}

#[derive(serde::Deserialize, Clone)]
struct AnimCategory {
    id: String,
    icon: Option<String>,
}

#[derive(serde::Deserialize, Clone)]
struct AnimKey {
    id: String,
    cat: String,
}

fn manual_anims() -> &'static ManualAnims {
    static T: std::sync::OnceLock<ManualAnims> = std::sync::OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../../data/manual_anims.json")).expect("data/manual_anims.json invalid"))
}

/// Строка ввода `TextInputItem`: текст и ключ анимации.
#[derive(Default, Clone)]
struct MhField {
    text: String,
    anim: String,
}

/// Состояние «はいしん(手動)» (`Live_gen`): строки ввода, текущая строка, субтитр, выбор анимации.
struct Manual {
    fields: Vec<MhField>,
    selected: usize,
    now: i32,
    full: String,
    t0: u64,
    speed: i32,
    gb: bool,
    ended: bool,
    /// `LiveGenStatus`: CHOTEN_VIEW / CATEGORY_SELECT / ANIMATION_KEY_SELECT.
    pane: scene::ManualPane,
    /// Ключи открытой категории/истории (`IEnumerable<AnimationKeyVO>`).
    keys: Vec<String>,
    /// `Settings.animationKeyHistory` (не длиннее 15).
    history: Vec<String>,
    /// Текущая анимация Аме (`ChotenAnimation`), пусто — `stream_cho_akaruku`.
    playing_anim: String,
    anim_t0: f32,
}

impl Default for Manual {
    fn default() -> Self {
        Self {
            fields: vec![MhField::default()],
            selected: 0,
            now: -1,
            full: String::new(),
            t0: 0,
            speed: 0,
            gb: false,
            ended: false,
            pane: scene::ManualPane::Choten,
            keys: vec![],
            history: vec![],
            playing_anim: String::new(),
            anim_t0: 0.0,
        }
    }
}

impl Manual {
    fn clamp_selected(&mut self) {
        if self.fields.is_empty() { self.fields.push(MhField::default()); }
        self.selected = self.selected.min(self.fields.len() - 1);
    }

    fn field(&self) -> &MhField { &self.fields[self.selected.min(self.fields.len().saturating_sub(1))] }

    fn text_mut(&mut self) -> &mut String {
        self.clamp_selected();
        &mut self.fields[self.selected].text
    }

    fn anim_mut(&mut self) -> &mut String {
        self.clamp_selected();
        &mut self.fields[self.selected].anim
    }

    fn select(&mut self, i: usize) {
        self.clamp_selected();
        if i < self.fields.len() { self.selected = i; }
    }

    /// `CreateChildItem`: новая строка после текущей.
    fn create_child(&mut self) {
        self.clamp_selected();
        let at = self.selected + 1;
        self.fields.insert(at, MhField::default());
        self.selected = at;
    }

    /// Enter в `Live_gen.Start`: новая строка, только если у текущей есть текст или ключ.
    fn enter(&mut self) {
        self.clamp_selected();
        let f = &self.fields[self.selected];
        if !f.text.is_empty() || !f.anim.is_empty() { self.create_child(); }
    }

    /// `DeleatItem`: удалить строку с пустым текстом (в оригинале ещё выбирает верхнюю).
    fn delete_item(&mut self) {
        self.clamp_selected();
        if self.fields.len() <= 1 || self.selected == 0 || !self.field().text.is_empty() { return; }
        self.fields.remove(self.selected);
        self.selected -= 1;
    }

    /// `Live_gen.ReadableTexts`: строки, где есть текст или ключ анимации.
    fn readable(&self) -> Vec<usize> {
        (0..self.fields.len()).filter(|i| !self.fields[*i].text.is_empty() || !self.fields[*i].anim.is_empty()).collect()
    }

    /// `readline`: следующая читаемая строка; когда строки кончились — `ShowEndView`.
    fn readline(&mut self, frame: u64) {
        let readable = self.readable();
        self.now += 1;
        match readable.get(self.now as usize) {
            Some(&i) => {
                let f = &self.fields[i];
                self.full = f.text.replace('_', "\n").replace("<br>", "\n");
                self.t0 = frame;
                self.ended = false;
                if !f.anim.is_empty() {
                    self.playing_anim = f.anim.clone();
                    self.anim_t0 = frame as f32 / 60.0;
                }
            }
            None => {
                self.now = readable.len() as i32;
                self.ended = true;
            }
        }
    }

    /// `rewind`: в начало, субтитр пуст, Аме снова в `stream_cho_akaruku`, `ReWindEndView`.
    fn rewind(&mut self, frame: u64) {
        self.now = -1;
        self.full.clear();
        self.ended = false;
        self.playing_anim.clear();
        self.anim_t0 = frame as f32 / 60.0;
    }

    /// `clear`: приложение переоткрывается — строки сбрасываются, скорость и история живут в `Settings`.
    fn reset(&mut self) {
        let speed = self.speed;
        let history = std::mem::take(&mut self.history);
        *self = Manual { speed, history, ..Default::default() };
    }

    /// `Settings.AddAnimationKeyHistory` (с багом оригинала: `Where(...).ToList()` не присвоен,
    /// поэтому повторно выбранный ключ не переставляется в конец).
    fn add_history(&mut self, id: &str) {
        let mut seen = std::collections::HashSet::new();
        self.history.retain(|k| seen.insert(k.clone())); // `NotDuplicateAnimationKeyHistory` = Distinct()
        if self.history.len() >= 15 { self.history.remove(0); }
        self.history.push(id.to_string());
        self.history.truncate(15);
    }

    fn show_categories(&mut self) {
        self.pane = scene::ManualPane::Categories;
        self.keys.clear();
    }

    /// Клик по категории: ключи `animationKeyVODataStore.Items.Where(akv.AnimationCategory == cat)`.
    fn show_category(&mut self, i: usize) {
        if let Some(cat) = manual_anims().categories.get(i) {
            self.keys = manual_anims().keys.iter().filter(|k| k.cat == cat.id).map(|k| k.id.clone()).collect();
            self.pane = scene::ManualPane::Keys;
        }
    }

    /// «りれき»: `animationKeyHistory` в обратном порядке, ключи по `Id` из мастера.
    fn show_history(&mut self) {
        self.keys = self.history.iter().rev().filter_map(|h| manual_anims().keys.iter().find(|k| &k.id == h).map(|k| k.id.clone())).collect();
        self.pane = scene::ManualPane::Keys;
    }

    /// Клик по ключу: история + ключ выбранной строки + `Input.Select()` + закрыть вид.
    fn choose_key(&mut self, i: usize) {
        if let Some(id) = self.keys.get(i).cloned() {
            self.add_history(&id);
            *self.anim_mut() = id;
            self.pane = scene::ManualPane::Choten;
            self.keys.clear();
        }
    }

    /// «解除» (`animationReturnItem`): ключ выбранной строки пуст, назад к обычному виду.
    fn return_to_choten(&mut self) {
        self.anim_mut().clear();
        self.pane = scene::ManualPane::Choten;
        self.keys.clear();
    }

    /// `mh:next|replay|reset|speed|gb|enter|del|up|down|sel:N|cat:N|catid:N|hist|ret|key:N|close`
    /// и стендовый ввод `mh:t=текст`.
    fn act(&mut self, a: &str, frame: u64) {
        let a = a.strip_prefix("mh:").unwrap_or(a);
        if let Some(x) = a.strip_prefix("t=") { self.text_mut().push_str(x); return; }
        if let Some(n) = a.strip_prefix("sel:").and_then(|s| s.parse().ok()) { self.select(n); return; }
        if let Some(n) = a.strip_prefix("cat:").and_then(|s| s.parse().ok()) { self.select(n); self.show_categories(); return; }
        if let Some(n) = a.strip_prefix("catid:").and_then(|s| s.parse().ok()) { self.show_category(n); return; }
        if let Some(n) = a.strip_prefix("key:").and_then(|s| s.parse().ok()) { self.choose_key(n); return; }
        match a {
            "next" => self.readline(frame),
            "replay" => self.rewind(frame),
            "reset" => self.reset(),
            "speed" => self.speed = (self.speed + 1) % 3,
            "gb" => self.gb = !self.gb,
            "enter" => self.enter(),
            "del" => self.delete_item(),
            "up" => self.selected = self.selected.saturating_sub(1),
            "down" => { self.clamp_selected(); self.selected = (self.selected + 1).min(self.fields.len() - 1); }
            "cat" => self.show_categories(),
            "hist" => self.show_history(),
            "ret" => self.return_to_choten(),
            "close" => { self.pane = scene::ManualPane::Choten; self.keys.clear(); }
            _ => {}
        }
    }

    /// Субтитр с «печатной машинкой»: 0.05 с на знак, быстрее — 0.02 с, «一瞬» — сразу (`showJimaku`).
    fn subtitle(&self, frame: u64) -> String {
        let per = match self.speed { 0 => 3.0, 1 => 1.2, _ => 0.0 };
        if per == 0.0 { return self.full.clone(); }
        // `DOText` успевает показать начатый символ (1.66 знака → 2), поэтому округляем вверх
        let n = ((frame.saturating_sub(self.t0)) as f32 / per).ceil() as usize;
        self.full.chars().take(n).collect()
    }

    fn view(&self, frame: u64, clips: &HashMap<String, needy::anim::Clip>) -> scene::ManualView {
        let clip = if self.playing_anim.is_empty() { "stream_cho_akaruku" } else { self.playing_anim.as_str() };
        let anim_frame = clips.get(clip).map(|c| c.frame_at(frame as f32 / 60.0 - self.anim_t0).to_string());
        scene::ManualView {
            fields: self.fields.iter().map(|f| (f.text.clone(), f.anim.clone())).collect(),
            selected: self.selected,
            subtitle: self.subtitle(frame),
            speed: self.speed,
            gb: self.gb,
            ended: self.ended,
            pane: self.pane,
            categories: manual_anims().categories.iter().map(|c| {
                let label = scene::sys_text(&c.id).unwrap_or_else(|| c.id.clone());
                (label, c.icon.as_ref().map(|i| format!("../tex/{i}")).unwrap_or_default())
            }).collect(),
            keys: self.keys.clone(),
            anim_frame,
        }
    }
}

/// `ImageId` строки `line` (имя файла картинки) — её `JineCell` заносит в `Settings.imageHistory`.
fn line_image(t: &needy::master::Table, id: &str) -> Option<String> {
    t.find(id).map(|r| r.str("ImageId")).filter(|i| !i.is_empty() && *i != "N/A").map(str::to_string)
}

/// Картинки, которые оригинал заносит в историю при начале концовки (`addImage` в `Ending_*`).
fn ending_images(id: &str) -> &'static [&'static str] {
    match id {
        "Ending_Ideon" => &["wikipedia", "seinarukana", "news", "futaba2", "futaba", "insta"],
        "Ending_kyouso" => &["kyouso_ending"],
        "Ending_NetShut" => &["tweet_selfie_cho_net_disconnection"],
        _ => &[],
    }
}

/// Экран итогов концовки (`EndingManager`): синий фон, плитки достижений и название.
struct EndingScreenState {
    id: String,
    /// `Ending_Jisatu`: клик не грузит `BiosToLoad`, а возвращает `Event_Rentan_Comeback`.
    jisatu: bool,
    t0: f64,
    clicked: Option<f64>,
}

/// Галерея после концовки (`EndingOmake` / сцена `ChooseZip`): 30 ZIP-папок и картинки.
struct OmakeState {
    open: Option<usize>,
    revealed: usize,
    next_reveal: f64,
    show_continue: bool,
    finished_open: bool,
}

impl OmakeState {
    fn new(open: Option<usize>) -> Self {
        let revealed = open.map(|n| scene::omake_pics(n).len()).unwrap_or(0);
        Self { open, revealed, next_reveal: get_time(), show_continue: open.is_some(), finished_open: open.is_some() }
    }
}

/// Концовки, которые в оригинале вызывают `CallEnding()` напрямую (без окна `EndingDialog`).
fn ending_is_direct(name: &str) -> bool {
    matches!(name, "Meta" | "Needy" | "DarkAngel" | "Jisatu")
}

/// Полный id класса концовки (`Normal` → `Ending_Normal`).
fn ending_full_id(name: &str) -> String {
    if name.starts_with("Ending_") { name.to_string() } else { format!("Ending_{name}") }
}

fn apply_font(l: needy::stream::Lang) {
    let f = FONTS.with(|m| m.borrow().get(font_key(l)).cloned().or_else(|| m.borrow().get("jp").cloned()));
    FONT.with(|c| *c.borrow_mut() = f);
}

fn text(t: &str, x: f32, y: f32, size: f32, c: Color) {
    FONT.with(|f| { let f = f.borrow(); draw_text_ex(t, x, y, TextParams { font: f.as_ref(), font_size: size.max(6.0) as u16, color: c, ..Default::default() }); });
}

/// Перенос строки по реальной ширине глифов (`measure`): в отличие от `ui::wrap_px` (оценка «иероглиф = квадрат»)
/// кириллица/латиница меряется настоящим шрифтом, поэтому подписи не переносятся лишний раз.
fn wrap_measured(text: &str, max_w: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.lines() {
        if para.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line = String::new();
        let mut line_w = 0.0f32;
        for c in para.chars() {
            let mut buf = [0u8; 4];
            let cw = measure(c.encode_utf8(&mut buf));
            if !line.is_empty() && line_w + cw > max_w {
                if let Some(i) = line.rfind(' ') {
                    let rest = line.split_off(i + 1);
                    out.push(line.trim_end().to_string());
                    line = rest;
                    line_w = measure(&line);
                    if line.is_empty() && c == ' ' {
                        continue;
                    }
                } else {
                    out.push(std::mem::take(&mut line));
                    line_w = 0.0;
                }
            }
            if line.is_empty() && c == ' ' {
                continue;
            }
            line.push(c);
            line_w += cw;
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}

/// `App_BankView.Awake`: язык выбирает клип (`BankAnimation`, `_Eng`, `_Chn`, `_Kor`), `_B` — при
/// `alpha == Angel && alphaLevel == 6` или `nowEnding == Ending_DarkAngel` («чёрная» версия рекламы).
fn bank_clip(lang: needy::stream::Lang, black: bool) -> String {
    let base = match lang {
        needy::stream::Lang::Ko => "BankAnimation_Kor",
        needy::stream::Lang::Cn | needy::stream::Lang::Tw => "BankAnimation_Chn",
        needy::stream::Lang::Jp => "BankAnimation",
        _ => "BankAnimation_Eng",
    };
    if black { format!("{base}_B") } else { base.to_string() }
}

/// Сколько висит реклама банка в `Action_HaishinStart`: 15 с обычного ожидания (`cts`), 9 с —
/// только редкая ветка `seed == 0 && nowEnding == None && alpha == Darkness` (1 из 300).
fn bank_ad_duration(short_branch: bool) -> f64 {
    if short_branch { 9.0 } else { 15.0 }
}

/// Высота строки выпадающего списка `TMP_Dropdown`: `Template/Viewport/Content/Item` префаба `BiosToLoad` — 48 px.
const DD_ROW_H: f32 = 48.0;

/// Сколько строк списка видно: `Template` 400 px ÷ 48 px = 8 (столько же, сколько в оригинале до появления
/// полосы прокрутки).
fn dd_visible_rows(n: usize) -> usize {
    n.min(8)
}

/// Предел прокрутки `ScrollRect`: полная высота `Content` минус видимая область (в строках).
fn dd_max_scroll(n: usize) -> f32 {
    n.saturating_sub(dd_visible_rows(n)) as f32 * DD_ROW_H
}

/// Первая видимая строка при прокрутке `scroll` (прокрутка идёт по строкам, `ScrollRect` в префабе —
/// без свободной прокрутки).
fn dd_start(scroll: f32, n: usize) -> usize {
    ((scroll.max(0.0) / DD_ROW_H).round() as usize).min(n.saturating_sub(dd_visible_rows(n)))
}

/// Прямоугольник `row`-й видимой строки (0 — первая под кнопкой) в координатах холста (Y вверх).
fn dd_row_rect(r: SRect, row: usize) -> SRect {
    SRect { x: r.x, y: r.y - (row as f32 + 1.0) * DD_ROW_H, w: r.w, h: DD_ROW_H }
}

/// Область всего выпадающего списка (`Template/Viewport`, под кнопкой) — для колеса и кликов.
fn dd_list_rect(r: SRect, n: usize) -> SRect {
    let rows = dd_visible_rows(n) as f32;
    SRect { x: r.x, y: r.y - rows * DD_ROW_H, w: r.w, h: rows * DD_ROW_H }
}

/// День под точкой `(cx, cy)` в открытом списке (`None` — клик мимо строк).
fn dd_day_at(days: &[u32], scroll: f32, r: SRect, (cx, cy): (f32, f32)) -> Option<u32> {
    let start = dd_start(scroll, days.len());
    let rows = dd_visible_rows(days.len());
    days.iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .find(|(i, _)| {
            let it = dd_row_rect(r, i - start);
            cx >= it.x && cx <= it.x + it.w && cy >= it.y && cy <= it.y + it.h
        })
        .map(|(_, d)| *d)
}

/// Прокрутка, при которой выбранный день виден: `TMP_Dropdown.Show` подводит список к текущему значению.
fn dd_scroll_to_show(idx: usize, n: usize) -> f32 {
    let rows = dd_visible_rows(n);
    let s = (idx + 1).saturating_sub(rows) as f32 * DD_ROW_H;
    s.clamp(0.0, dd_max_scroll(n))
}

/// Автосохранение при смене дня (`EventManager.Start` → `Save(day)`): только при новом дне и до 31-го.
/// После загрузки `last_saved_day` уже равен дню файла, поэтому слот не перезаписывается
/// (`Settings.isBackToLoad`), а следующий день пишется своим файлом `Data{slot}_Day{day}.json`.
fn autosave_needed(day_now: i32, last_saved_day: i32) -> bool {
    day_now != last_saved_day && day_now < 31
}

/// `EventManager.Load` → `WindowManager.CleanOnLoad` и `WebCamManager.Start`: закрыть окна прошлой игры,
/// открыть базовые (`TaskManager` кроме хоррора + `Webcam`) и вернуть базовую анимацию Аме
/// (`RandomizeAmeAnimation`). Используется и при загрузке из boot (`Resume`), и из окна `LoadData`.
fn load_scene_windows(g: &mut Game, roll: &mut dyn FnMut(u32) -> u32) -> String {
    g.windows.clean_on_load(g.flags.is_horror);
    needy::webcam::randomize(&g.status, g.flags.is_horror, roll)
}

/// `WristcutView.MoveBar`: `DOAnchorPosY(+200, 3s)` затем обратно, цикл. `phase` — секунды внутри 6-секундного
/// цикла; возвращает смещение от стартового `-100` (0..200).
fn wrist_bar_offset(phase: f32) -> f32 {
    let p = phase.rem_euclid(6.0);
    if p <= 3.0 { p / 3.0 * 200.0 } else { (6.0 - p) / 3.0 * 200.0 }
}

/// При закрытии окна `Bank` играющая `BANK_bank` должна смолкнуть (`startCast`/`StopByType`),
/// даже если банк открыло событие (`Action_HaishinStart` из концовки), а не ручной стрим.
fn bank_close_stops(current: Option<&str>) -> bool {
    current == Some("BANK_bank")
}

/// `Ending_Sucide_haishin.StartScenario`: перед `BGM_wind` стоит `StopAll()` —
/// музыка и эффекты стрима/концовки обрываются.
fn scenario_starts_with_stop_all(name: &str) -> bool {
    name == "Ending_Sucide_haishin"
}

/// `SheetView._tekiryou` окна препарата (YAML префабов: прон 1, дипас 2, хайполон 3).
/// `PillPuron_Horror` (скрипт `PronHorror`) сюда не входит: он не скрывает кнопки и не вешает клик на лист.
fn pill_tekiryou(app: &str) -> Option<i32> {
    match app {
        "PillPuron" => Some(1),
        "PillDypass" => Some(2),
        "PillHipron" => Some(3),
        _ => None,
    }
}

/// `SheetView.Shake`: DOTween `-10 → +20 → -10` по 50 мс, `ShakeCount = 2` (сдвиг округляется, `snapping`).
fn pill_shake_offset(t: f32) -> f32 {
    if !(0.0..0.3).contains(&t) {
        return 0.0;
    }
    let step = (t % 0.15) / 0.05;
    if step < 1.0 {
        (-10.0 * step).round()
    } else if step < 2.0 {
        (-10.0 + 20.0 * (step - 1.0)).round()
    } else {
        (10.0 - 10.0 * (step - 2.0)).round()
    }
}

fn draw_items(list: &[scene::Item], tex: &HashMap<String, Option<Texture2D>>, k: f32) {
    // used set: всё нарисованное в кадре не будет выгружено (см. `TexCache::finish_frame`)
    USED_TEX.with(|u| {
        let mut u = u.borrow_mut();
        for it in list {
            if let Some(sp) = it.sprite() { u.insert(sp.png.clone()); }
        }
    });
    // `ScrollRect`: всё под `<Scroll View>/Viewport/` обрезается по прямоугольнику `Scroll View` (маска `WindowStencilMask`)
    // `WindowBase`/`RectMask2D` на `Nakami`, стецил-маски 2D-приложений: содержимое окна обрезается по его области.
    let views = scene::clip_views(list);
    let mut clip: Option<(i32, i32, i32, i32)> = None;
    for it in list {
        if !views.is_empty() {
            let want = scene::clip_for(&views, &it.path).map(|c| scene::clip_px(c, k, screen_dpi_scale()));
            if want != clip {
                clip = want;
                unsafe { get_internal_gl().quad_gl.scissor(clip); }
            }
        }
        let r = it.rect;
        let (x, y, w, h) = (r.x * k, (CANVAS_H - (r.y + r.h)) * k, r.w * k, r.h * k);
        match &it.kind {
            Kind::Image { sprite, color, sliced } => {
                let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                if let Some(s) = sprite.as_ref().filter(|s| s.png == "__solid") {
                    // `SpriteRenderer` без спрайта — однотонная заливка цветом компонента
                    let _ = s;
                    draw_rectangle(x, y, w, h, c);
                } else if let Some(s) = sprite {
                    if let Some(Some(t)) = tex.get(&s.png) {
                        let (mut sx, mut sy, mut sw, mut sh) = match s.rect { Some(r) => (r[0], t.height() - (r[1] + r[3]), r[2], r[3]), None => (0.0, 0.0, t.width(), t.height()) };
                        // `Mask`/`RectMask2D` в Unity режет и текстуры: обрезаем источник по текущему clip.
                        // Для 9-slice оставляем GL-scissor (у него свои края), обычные картинки кропим точно.
                        let (x, y, w, h) = (x, y, w, h);
                        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
                        if let Some((cx, cy, cw, ch)) = clip {
                            let (cx0, cy0) = (cx as f32, cy as f32);
                            let (cx1, cy1) = ((cx + cw) as f32, (cy + ch) as f32);
                            let (ix, iy) = (x.max(cx0), y.max(cy0));
                            let (ix2, iy2) = ((x + w).min(cx1), (y + h).min(cy1));
                            if ix2 <= ix || iy2 <= iy {
                                continue;
                            }
                            if !*sliced && w > 0.0 && h > 0.0 {
                                let (fx, fy) = ((ix - x) / w, (iy - y) / h);
                                let (fw, fh) = ((ix2 - ix) / w, (iy2 - iy) / h);
                                sx += sw * fx;
                                sy += sh * fy;
                                sw *= fw;
                                sh *= fh;
                                x = ix;
                                y = iy;
                                w = ix2 - ix;
                                h = iy2 - iy;
                            }
                        }
                        let b = s.border; // left, bottom, right, top (px текстуры)
                        if *sliced && (b[0] + b[2] > 0.0 || b[1] + b[3] > 0.0) {
                            // 9-slice: углы без растяжения (в масштабе экрана), края и центр растягиваются
                            let (l, bt, r, tp) = (b[0] * k, b[1] * k, b[2] * k, b[3] * k);
                            let xs = [(sx, b[0], x, l), (sx + b[0], sw - b[0] - b[2], x + l, (w - l - r).max(0.0)), (sx + sw - b[2], b[2], x + w - r, r)];
                            let ys = [(sy, b[3], y, tp), (sy + b[3], sh - b[3] - b[1], y + tp, (h - tp - bt).max(0.0)), (sy + sh - b[1], b[1], y + h - bt, bt)];
                            for (sy0, sh0, dy, dh) in ys { for (sx0, sw0, dx, dw) in xs {
                                if sw0 > 0.0 && sh0 > 0.0 && dw > 0.0 && dh > 0.0 {
                                    draw_texture_ex(t, dx, dy, c, DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(Rect::new(sx0, sy0, sw0, sh0)), ..Default::default() });
                                }
                            } }
                        } else {
                            draw_texture_ex(t, x, y, c, DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(Rect::new(sx, sy, sw, sh)), ..Default::default() });
                        }
                    }
                }
            }
            Kind::ImageFit { sprite, color } => {
                let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                if let Some(s) = sprite {
                    if let Some(Some(t)) = tex.get(&s.png) {
                        let (sx, sy, sw, sh) = match s.rect { Some(r) => (r[0], t.height() - (r[1] + r[3]), r[2], r[3]), None => (0.0, 0.0, t.width(), t.height()) };
                        if sw > 0.0 && sh > 0.0 {
                            let sc = (w / sw).min(h / sh);
                            let (dw, dh) = (sw * sc, sh * sc);
                            draw_texture_ex(t, x + (w - dw) / 2.0, y + (h - dh) / 2.0, c, DrawTextureParams { dest_size: Some(vec2(dw, dh)), source: Some(Rect::new(sx, sy, sw, sh)), ..Default::default() });
                        }
                    }
                }
            }
            Kind::Text { text: t, size, color, align } => {
                // свой шрифт у подписи — подменяем на время рисования
                let saved = label_font_key(&it.path).and_then(|k| FONTS.with(|m| m.borrow().get(k).cloned())).map(|f| FONT.with(|c| c.replace(Some(f))));
                // TMP/Text: перенос по ширине (бит 16), выравнивание `TextAnchor` (строка × 3 + столбец).
                // Субтитр стрима переносится только по `<br>`/`\n` (`Live.ShowJimaku`) — ширина плашки уже по контенту.
                let jimaku = it.path.contains("/jimaku/");
                let wrap = align & 16 != 0 && label_font_key(&it.path).is_none() && !jimaku;
                let (row, col) = ((align & 15) / 3, (align & 15) % 3);
                let mut sz = (*size * k).max(6.0);
                let measure = |t: &str, sz: f32| FONT.with(|f| measure_text(t, f.borrow().as_ref(), sz as u16, 1.0));
                let t = t.replace("\\n", "\n");
                let make = |sz: f32| -> Vec<String> { if wrap && w > 1.0 { wrap_measured(&t, w, &|s| measure(s, sz).width) } else { t.lines().map(str::to_string).collect() } };
                let mut lines = make(sz);
                // автоподбор размера (аналог TMP auto-size): текст не должен выходить за область.
                // Legacy `UnityEngine.UI.Text` с `Overflow` (`TEXT_OVERFLOW`) рисует за пределами рамки — кегль не трогаем.
                if align & scene::TEXT_OVERFLOW == 0 && align & scene::TEXT_NO_SHRINK == 0 && !jimaku {
                    loop {
                        let widest = lines.iter().map(|l| measure(l, sz).width).fold(0.0, f32::max);
                        let tall = lines.len() as f32 * sz * 1.25;
                        let too_wide = !wrap && w > 1.0 && widest > w;
                        let too_tall = h > 1.0 && tall > h * 1.05;
                        if sz <= 6.0 || !(too_wide || too_tall) { break; }
                        sz -= 1.0;
                        lines = make(sz);
                    }
                }
                if lines.is_empty() { lines.push(String::new()); }
                // legacy `UnityEngine.UI.Text` (overflow): межстрочный интервал ≈ кеглю, а не TMP-овские 1.25 —
                // иначе подписи/значения `GraphManager` съезжают на пару пикселей от центра рамки префаба
                let lh = sz * if align & scene::TEXT_OVERFLOW != 0 { 1.0 } else { 1.25 };
                let total = lines.len() as f32 * lh;
                let top = if h <= 1.0 { y } else { match row { 0 => y, 1 => y + (h - total) / 2.0, _ => y + h - total } };
                let c = Color::new(color[0], color[1], color[2], color[3] * it.alpha);
                for (i, l) in lines.iter().enumerate() {
                    let lw = measure(l, sz).width;
                    let lx = if w <= 1.0 { x } else { match col { 0 => x, 1 => x + (w - lw) / 2.0, _ => x + w - lw } };
                    // заголовки окон центрируем по высоте независимо от выравнивания в префабе
                    let base = if it.path.ends_with("/Title") { y + (h + sz * 0.7) / 2.0 } else { top + sz + i as f32 * lh - sz * 0.2 };
                    text(l, lx, base, sz, c);
                }
                if let Some(prev) = saved { FONT.with(|c| *c.borrow_mut() = prev); }
            }
        }
    }
    if clip.is_some() { unsafe { get_internal_gl().quad_gl.scissor(None); } }
}

/// Концовки со скриптом идут через `Playback`, остальные события — через `Runner`.
/// `Shortcut.AddHint`: значок `Hint`/`Badge` у ярлыка на рабочем столе виден, только если подсказка есть
/// у одного из его действий (`CommandManager.isHinted`).
fn sidebar_badge_visible(path: &str, hints: &[String], yami: i32) -> bool {
    // только ярлыки рабочего стола (`MainPanel/...`), не значки внутри окон
    if !path.contains("/MainPanel/") {
        return true;
    }
    let Some((parent, tail)) = path.rsplit_once('/') else { return true };
    if tail != "Badge" && tail != "badge" {
        return true;
    }
    let name = parent.rsplit('/').next().unwrap_or("");
    needy::neta::shortcut_hinted(name, hints, yami)
}

fn apply_sidebar_hints(list: &mut Vec<scene::Item>, hints: &[String], yami: i32) {
    list.retain(|it| sidebar_badge_visible(&it.path, hints, yami));
}

/// `TooltipManager.ShowAction` + `StatusTooltip2D`: подсказка кнопки действия — панель по префабу
/// (`ActionNakami`, `Description`, строки `DiffParent`, смена времени суток). Расчёт бонусов и
/// дельт остаётся прежним (`src/status.rs`).
fn action_tooltip(g: &Game, action: &str) -> Option<scene::StatusTooltipView> {
    let cmd_id = choose_command(action, &g.status, g.status.is_today_gangimari)?;
    status_tooltip(g, action, &cmd_id)
}

/// Подсказка `StatusTooltip2D` для конкретной команды (`NetaChipAlpha.OnPointerEnter` передаёт действие
/// `Haishin` и плашку `{alpha}_{level}`).
fn status_tooltip(g: &Game, action_type: &str, cmd_id: &str) -> Option<scene::StatusTooltipView> {
    let action = scene::act_title(action_type)?;
    let c = needy::cmd::find(needy::cmd::all(), cmd_id)?;
    let lang = needy::settings::current_lang();
    let mut v = scene::StatusTooltipView {
        action,
        command: c.label(lang).to_string(),
        description: c.desc(lang).to_string(),
        ..Default::default()
    };
    // `SetFollowerDiff`: имя подписчиков и стрелки `↑`; бонусы — только у `ParentAct == "Haishin"`
    if c.follower_delta != 0 {
        let mut bonuses = vec![];
        if c.parent_act == "Haishin" {
            for (ty, ratio) in needy::status::bonus_rows(&g.status, c) {
                bonuses.push((scene::bonus_label(ty), format!("\u{00d7}{}", needy::status::ratio_text(ratio))));
            }
        }
        v.follower = Some(scene::FollowerDiffView {
            name: scene::status_label(StatusType::Follower).unwrap_or_default(),
            arrows: needy::status::follower_arrows(c.follower_delta),
            bonuses,
        });
    }
    let diffs = needy::status::StatusManager::diffs(Some(c), g.has_angel5);
    // `SetMainStatusDiff`: только Stress/Love/Yami, `delta != 0`
    for d in &diffs {
        if !matches!(d.ty, StatusType::Stress | StatusType::Love | StatusType::Yami) || d.delta == 0 { continue; }
        let cur = g.status.get(d.ty);
        let new = (cur + d.delta).clamp(g.status.get_min(d.ty), g.status.get_max(d.ty));
        let icon = match d.ty {
            StatusType::Stress => scene::status_icon(3),
            StatusType::Love => scene::status_icon(4),
            StatusType::Yami => scene::status_icon(5),
            _ => None,
        };
        v.main_diffs.push(scene::DiffRowView {
            icon: icon.map(str::to_string),
            name: scene::status_label(d.ty).unwrap_or_default(),
            current: cur.to_string(),
            arrows: needy::status::diff_arrows(d.delta),
            new: new.to_string(),
            delta: d.delta,
            positive: d.delta > 0,
        });
    }
    // `SetBonusLine` + `SetStatusDiff`: строки счётчиков только у действий с бонусами
    if needy::status::bonus_line_visible(c) {
        v.bonus_line = scene::sys_text("System_HaishinBonus");
        for d in &diffs {
            if matches!(d.ty, StatusType::Follower | StatusType::Stress | StatusType::Yami | StatusType::Love) || d.delta == 0 { continue; }
            let cur = g.status.get(d.ty);
            let new = (cur + d.delta).clamp(g.status.get_min(d.ty), g.status.get_max(d.ty));
            v.diffs.push(scene::DiffRowView {
                icon: None,
                name: scene::status_label(d.ty).unwrap_or_default(),
                current: cur.to_string(),
                arrows: needy::status::diff_arrows(d.delta),
                new: new.to_string(),
                delta: d.delta,
                positive: d.delta > 0,
            });
        }
    }
    // `SetPassingTime` вызывается всегда: `Before`/`After` по части дня, `TimePass` — прогноз
    let part = g.status.get(StatusType::DayPart);
    let go = part + c.passing_time;
    let daypart = |p: i32| scene::sys_text(&format!("System_Daypart{}", match p { 0 | 1 | 2 => p, _ => 4 })).unwrap_or_default();
    v.time = Some(scene::TimeDiffView {
        arrows: match c.passing_time { 0 => "", 1 => "▶", 2 => "▶▶", _ => "▶▶▶" }.to_string(),
        before: daypart(part),
        after: daypart(go),
        pass: match go {
            1 => scene::sys_text("System_AttentionDaypart1"),
            2 => scene::sys_text("System_AttentionDaypart2"),
            _ => scene::sys_text("System_AttentionNextDay"),
        }.unwrap_or_default(),
    });
    Some(v)
}

/// `StatusTooltip2D` для открытой плашки ネタ (`NetaChipAlpha.OnPointerEnter` → `CommandManager.OnActionHovered`):
/// действие `Haishin`, команда `{alpha}_{level}`.
fn chip_tooltip(g: &Game, alpha: &str, level: i32) -> Option<scene::StatusTooltipView> {
    status_tooltip(g, "Haishin", &format!("{alpha}_{level}"))
}

fn enq(r: &mut Runner, q: &mut Vec<String>, n: &str) {
    if n == "Ending_Needy" || (n.starts_with("Ending_") && needy::ending_script::Playback::start(n).is_some()) {
        q.push(n.to_string());
    } else {
        r.enqueue(n);
    }
}

/// Добавить сообщение в историю JINE как `JineManager.AddJineHistory`: перед первой репликой в новой
/// части дня вставляется разделитель времени (`timeSeparator`, `System_Daypart0..3`).
fn push_jine_msg(msgs: &mut Vec<(bool, String)>, part_tag: &mut Option<i32>, part: i32, from_ame: bool, text: String) {
    if *part_tag != Some(part) {
        msgs.push((true, format!("\u{1}part:{part}")));
        *part_tag = Some(part);
    }
    msgs.push((from_ame, text));
}

/// Токен реплики `line`: текст переводится при отрисовке, поэтому лента JINE обновляется при смене языка
/// (`JineCell2D` подписан на `Settings.CurrentLanguage`). Если строки нет в таблице, берём готовый текст.
fn jine_token(t: &needy::master::Table, id: &str, fallback: &str) -> String {
    if t.find(id).is_some() { format!("\u{1}line:{id}") } else { fallback.to_string() }
}

/// `JineManager.AddJineHistory`: после реплики Аме (`ResponseType.IdMessage`) ждём `Body*.Length * N` мс —
/// `180` для JP, `200` для Cn/Ko/Tw, иначе `120` (как `JineDataConverter.convertJineDataToDrawable`).
/// `string.Length` в C# — UTF-16 code units, поэтому считаем `encode_utf16`.
fn jine_hold_ms(text: &str, lang: needy::stream::Lang) -> u32 {
    use needy::stream::Lang::*;
    let per = match lang { Jp => 180, Cn | Ko | Tw => 200, _ => 120 };
    text.encode_utf16().count() as u32 * per
}

/// Текст реплики для расчёта задержки: `AddJineHistory` берёт `BodyJp` для JP, `BodyCn/Ko/Tw` для этих
/// языков, а для всех остальных — **`BodyEn`** (`switch (_lang)` в `JineManager`).
fn jine_hold_text(raw: &str) -> String {
    use needy::stream::Lang::*;
    if let Some(id) = raw.strip_prefix("\u{1}line:") {
        let lang = match needy::settings::current_lang() { Jp => Jp, Cn => Cn, Ko => Ko, Tw => Tw, _ => En };
        needy::scene::jine_line_text_lang(id, lang)
    } else {
        raw.to_string()
    }
}

/// `NgoEvent.DelaySkippable` в `AddJineHistory` прерывается кликом, но клик, которым игрок нажал кнопку
/// интерфейса (например «войти» после пароля), не должен скипать первую реплику Аме.
fn jine_click_skips(click: bool, ui_click: bool) -> bool {
    click && !ui_click
}

/// Состояние окна настроек до подтверждения («OK» сохраняет, «キャンセル» возвращает прежнее).
#[derive(Clone)]
struct Cp {
    bgm: i32,
    se: i32,
    lang: usize,
    res: usize,
}

impl Cp {
    fn from(settings: &needy::settings::Settings) -> Self {
        let lang = [needy::stream::Lang::Jp, needy::stream::Lang::En, needy::stream::Lang::Cn, needy::stream::Lang::Ko, needy::stream::Lang::Tw, needy::stream::Lang::Vn, needy::stream::Lang::Fr, needy::stream::Lang::It, needy::stream::Lang::Ge, needy::stream::Lang::Sp, needy::stream::Lang::Ru]
            .iter().position(|l| *l == settings.lang()).unwrap_or(1);
        let res = match settings.resolution.as_str() { "FullScreen" => 0, "Window" => 2, _ => 1 };
        Cp { bgm: settings.bgm_volume, se: settings.se_volume, lang, res }
    }
}

const CP_LANGS: [needy::stream::Lang; 11] = [needy::stream::Lang::Jp, needy::stream::Lang::En, needy::stream::Lang::Cn, needy::stream::Lang::Ko, needy::stream::Lang::Tw, needy::stream::Lang::Vn, needy::stream::Lang::Fr, needy::stream::Lang::It, needy::stream::Lang::Ge, needy::stream::Lang::Sp, needy::stream::Lang::Ru];

/// Действие в окне настроек: `Some(true)` — подтверждено, `Some(false)` — отменено (окно закрыть), `None` — идём дальше.

/// `Settings.SetResolution`: FullScreen = 1920×1080 во весь экран, Toubai = 960×540, Window = 1920×1080 окном.
fn apply_resolution(r: &str) {
    match r {
        "FullScreen" => { set_fullscreen(true); request_new_screen_size(1920.0, 1080.0); }
        "Window" => { set_fullscreen(false); request_new_screen_size(1920.0, 1080.0); }
        _ => { set_fullscreen(false); request_new_screen_size(960.0, 540.0); }
    }
}

fn res_name(i: usize) -> &'static str { ["FullScreen", "Toubai", "Window"][i.min(2)] }

/// Локализация простых диалогов (`RebootDialog`/`ShutDownDialog`) и окон выхода в титул
/// (`LastEnd` = `adieuDialog`, `sayonalastDialog`): текст из `systemtext`, у `sayonalastDialog`
/// `_notionText` зашит в скрипте («あと戻りできません»).
fn localize_dialog(app: &str, items: &mut [scene::Item]) {
    let body = match app {
        "RebootDialog" => Some(scene::sys_text("System_Reboot")),
        "ShutDownDialog" => Some(scene::sys_text("Start_Alert_ShutDown")),
        "LastEnd" => Some(scene::sys_text("adieuDialog")),
        "sayonalastDialog" => Some(Some("あと戻りできません".to_string())),
        _ => None,
    };
    let Some(body) = body else { return };
    let ok = scene::sys_text("Dialog_OK");
    let cancel = scene::sys_text("Dialog_Cancell");
    for it in items.iter_mut() {
        let p = it.path.as_str();
        if let Kind::Text { text, .. } = &mut it.kind {
            // заголовок окна (`WindowBase/Header/Title`) не трогаем — у диалогов он свой
            if p.ends_with("/Title") {
                continue;
            }
            if p.contains("/ConfirmButton") {
                if let Some(o) = &ok { *text = o.clone(); }
            } else if p.contains("/CloseButton") {
                if let Some(c) = &cancel { *text = c.clone(); }
            } else if let Some(b) = &body {
                *text = b.clone();
            }
        }
    }
}

/// Кнопки окон `LastEnd`/`sayonalastDialog`: `ConfirmButton` (`Dialog_OK`) есть в префабе,
/// `CloseButton` (`Dialog_Cancell`) у `sayonalastDialog` потерян при выгрузке — рисуем его
/// слева от OK, как `_dismissButton` в `adieuDialog`/`sayonalastDialog`.
fn lastend_buttons(app: &str, items: &mut Vec<scene::Item>, hits: &mut Vec<scene::ActionHit>) {
    if app != "LastEnd" && app != "sayonalastDialog" {
        return;
    }
    let Some(ok_rect) = items.iter().find(|i| i.path.ends_with("/ConfirmButton")).map(|i| i.rect) else { return };
    hits.push(scene::ActionHit { action: "lastend:ok".into(), rect: ok_rect });
    if let Some(cr) = items.iter().find(|i| i.path.ends_with("/CloseButton")).map(|i| i.rect) {
        hits.push(scene::ActionHit { action: "lastend:cancel".into(), rect: cr });
    } else {
        let cancel = SRect { x: ok_rect.x - 230.0, y: ok_rect.y, w: 200.0, h: 40.0 };
        items.push(scene::Item { path: "lastend/cancel".into(), rect: cancel, alpha: 1.0, kind: Kind::Image { sprite: Some(scene::SpriteRef { png: "BaseButton.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }), color: [1.0; 4], sliced: false } });
        let label = scene::sys_text("Dialog_Cancell").unwrap_or_default();
        items.push(scene::Item { path: "lastend/cancel/text".into(), rect: cancel, alpha: 1.0, kind: Kind::Text { text: label, size: 20.0, color: [0.3019608, 0.13725491, 0.8117647, 1.0], align: 0 } });
        hits.push(scene::ActionHit { action: "lastend:cancel".into(), rect: cancel });
    }
}

/// Текст TMP по полному пути в сцене (сцена содержит одинаковые `ButtonText` у `Button1`/`Button2`).
fn set_text_at_path(nodes: &mut [scene::Node], target: &str, text: &str) -> bool {
    fn walk(nodes: &mut [scene::Node], path: &str, target: &str, text: &str) -> bool {
        for n in nodes {
            let p = if path.is_empty() { n.name.clone() } else { format!("{path}/{}", n.name) };
            let mut hit = false;
            if p == target {
                if let Some(t) = n.tmp.as_mut() {
                    t.text = text.to_string();
                    hit = true;
                } else if let Some(t) = n.text.as_mut() {
                    t.text = text.to_string();
                    hit = true;
                }
            }
            if walk(&mut n.children, &p, target, text) {
                hit = true;
            }
            if hit {
                return true;
            }
        }
        false
    }
    walk(nodes, "", target, text)
}

/// Подгонка RectTransform TMP по пути: субтитр `Ending_Meta` в префабе имеет нулевой размер
/// (в оригинале его растит `ContentSizeFitter`/`VerticalLayoutGroup`), порт центрирует строку.
fn set_rect_at_path(nodes: &mut [scene::Node], target: &str, pos: [f32; 2], size: [f32; 2]) -> bool {
    fn walk(nodes: &mut [scene::Node], path: &str, target: &str, pos: [f32; 2], size: [f32; 2]) -> bool {
        for n in nodes {
            let p = if path.is_empty() { n.name.clone() } else { format!("{path}/{}", n.name) };
            if p == target {
                n.xf.pos = Some(pos);
                n.xf.size = Some(size);
                n.xf.amin = Some([0.5, 0.5]);
                n.xf.amax = Some([0.5, 0.5]);
                n.xf.pivot = Some([0.5, 0.5]);
                return true;
            }
            if walk(&mut n.children, &p, target, pos, size) {
                return true;
            }
        }
        false
    }
    walk(nodes, "", target, pos, size)
}

/// `Ending_Meta.startEvent`: чёрный `MainPanel`, скрытые панель задач/ярлыки и `Obi`.
fn meta_prepare_scene(roots: &mut [scene::Node]) {
    fn paint(nodes: &mut [scene::Node], name: &str) {
        for n in nodes {
            if n.name == name {
                if let Some(img) = n.image.as_mut() {
                    img.color = [0.0, 0.0, 0.0, 1.0];
                }
            }
            paint(&mut n.children, name);
        }
    }
    paint(roots, "MainPanel");
    for name in ["Taskbar", "ShortCutParent", "HakkyoShortCutParent", "LoginShortCut", "Obi"] {
        scene::set_active(roots, name, false);
    }
}

/// Состояние сцены `Ending_Meta.startCast`: окно Тен-чан, субтитр, тело/рука и кнопки `MetaCanvas`.
fn meta_sync_scene(roots: &mut [scene::Node], m: &needy::ending_script::MetaScene, scale: f32) {    scene::set_active(roots, "jimaku", true);
    scene::set_active(roots, "chotenchanbody", m.body);
    scene::set_active(roots, "meta", m.hand);
    scene::set_scale(roots, "chotenchanbody", scale, scale);
    set_rect_at_path(roots, "Main Camera/MainCanvas/MainPanel/EndingCover/jimaku/jimakuText", [0.0, -40.0], [900.0, 120.0]);
    set_text_at_path(roots, "Main Camera/MainCanvas/MainPanel/EndingCover/jimaku/jimakuText", &m.visible_text());
    let (b1, b2) = m.buttons();
    scene::set_active(roots, "Button1", b1.is_some());
    scene::set_active(roots, "Button2", b2.is_some());
    if let Some(l) = b1 {
        set_text_at_path(roots, "stack/MetaCanvas/Meta/Metacover/Button1/ButtonText", l);
    }
    if let Some(l) = b2 {
        set_text_at_path(roots, "stack/MetaCanvas/Meta/Metacover/Button2/ButtonText", l);
    }
}

/// Прямоугольники кнопок `MetaCanvas` для кликов (`ShortcutInputManager` берёт их
/// из `MetaCanvas.SelectableObjects`, если `IsShowing`).
fn meta_button_rects(roots: &[scene::Node]) -> (Option<SRect>, Option<SRect>) {
    let mc = scene::draw_list(roots, Some("MetaCanvas"));
    let find = |name: &str| mc.iter().find(|i| i.path.ends_with(&format!("/{name}"))).map(|i| i.rect);
    (find("Button1"), find("Button2"))
}


fn cp_action(act: &str, rect: SRect, cx: f32, cp: &mut Cp) -> Option<bool> {
    let slider = |cx: f32| (((cx - rect.x) / rect.w.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as i32;
    match act {
        "cp:bgm" => cp.bgm = slider(cx),
        "cp:se" => cp.se = slider(cx),
        "cp:ok" => return Some(true),
        "cp:cancel" => return Some(false),
        a => {
            if let Some(i) = a.strip_prefix("cp:res:").and_then(|i| i.parse::<usize>().ok()) { if i < 3 { cp.res = i; } }
            if let Some(i) = a.strip_prefix("cp:lang:").and_then(|i| i.parse().ok()) { cp.lang = i; }
        }
    }
    None
}

/// Звук: каталог `SoundMaster`, ленивая загрузка, одна фоновая дорожка.
struct Audio {
    catalog: Vec<needy::audio::Sound>,
    loaded: HashMap<String, macroquad::audio::Sound>,
    /// Модель каналов `AudioManager` (`_playingBgm` + `_playingSeList`).
    channels: needy::audio::Channels,
    /// Громкость из настроек, 0..1.
    bgm_vol: f32,
    se_vol: f32,
    /// Время последнего проигрывания SE: после [`SE_TTL`] секунд звук выгружается из микшера.
    se_last: HashMap<String, f64>,
    /// `PlaySeByType(type, isLoop: true)` — зацикленные эффекты (`SE_zarazaranoise_lv2` в
    /// `haishin_horror_day5`). Их нельзя выгружать по TTL: оригинал держит `AudioSource.loop` до `StopAll`.
    looping_se: HashSet<String>,
    /// `NEEDY_AUDIO_KEEP=1` — профилировочный режим: ничего не выгружать (сравнение «до/после»).
    keep_audio: bool,
}

/// Любой `SE_*` короче 26 с (проверено по `assets/audio`), поэтому 35 с — безопасный TTL:
/// играющий звук не оборвётся, а PCM отыгранных эффектов не висит вечно. Зацикленные SE
/// (`looping_se`) выгружает только `StopAll`/`StopByType`, как `AudioSource.loop` в оригинале.
const SE_TTL: f64 = 35.0;

/// Отыгравшие SE: старше [`SE_TTL`], не фоновая дорожка и не зацикленный эффект.
/// Вынесено из [`Audio::evict_se`], чтобы проверялось без звукового контекста macroquad.
fn stale_se(se_last: &HashMap<String, f64>, bgm: Option<&str>, looping: &HashSet<String>, now: f64) -> Vec<String> {
    let mut stale: Vec<String> = se_last
        .iter()
        .filter(|(k, t)| now - **t > SE_TTL && bgm != Some(k.as_str()) && !looping.contains(k.as_str()))
        .map(|(k, _)| k.clone())
        .collect();
    stale.sort(); // детерминированный порядок выгрузки (тесты/логи)
    stale
}

impl Audio {
    async fn load(&mut self, id: &str) -> Option<&macroquad::audio::Sound> {
        if !self.loaded.contains_key(id) {
            let sd = needy::audio::find(&self.catalog, id)?;
            let snd = macroquad::audio::load_sound(&needy::audio::path(sd)).await.ok()?;
            self.loaded.insert(id.to_string(), snd);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO loaded {id} ({})", sd.file); }
        }
        self.loaded.get(id)
    }

    async fn se(&mut self, id: &str) {
        self.se_looped(id, false).await;
    }

    /// `AudioManager.PlaySeByType(type, isLoop)`: `PlayOneShot` для обычного эффекта,
    /// `AudioSource.loop = true` для зацикленного (`haishin_horror_day5`).
    async fn se_looped(&mut self, id: &str, looped: bool) {
        // `AudioSource` -> `SE`/`CLICK`-группа микшера (`SeVolume`), затем группа категории и `Master`
        let vol = needy::audio::find(&self.catalog, id)
            .map_or(needy::audio::mixer_gain("SE_REGULAR"), |s| s.volume())
            * self.se_vol;
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO se {id} vol {vol} loop {looped}"); }
        self.channels.play_se(id);
        if looped { self.looping_se.insert(id.to_string()); }
        if let Some(s) = self.load(id).await {
            macroquad::audio::play_sound(s, macroquad::audio::PlaySoundParams { looped, volume: vol });
        }
        let now = get_time();
        self.se_last.insert(id.to_string(), now);
        self.evict_se(now);
    }

    /// `EndingManager.Awake`: `StopAll()` затем `PlaySeByType(SE_bluescreen)`.
    /// Оба действия выполняются до кадра: если отложить `StopAll` в конец кадра (`want_stop_all`),
    /// он оборвёт только что запущенный звук синего экрана (было слышно тишину).
    async fn enter_ending_screen(&mut self) {
        let (stop_all, se) = needy::audio::ending_screen_audio();
        if stop_all { self.stop_all(); }
        self.se(se).await;
    }

    /// Выгрузить PCM отыгравших эффектов: играющий SE моложе [`SE_TTL`] не трогаем.
    fn evict_se(&mut self, now: f64) {
        if self.keep_audio { return; }
        for id in stale_se(&self.se_last, self.channels.bgm.as_deref(), &self.looping_se, now) {
            if let Some(s) = self.loaded.remove(&id) { macroquad::audio::stop_sound(&s); }
            self.se_last.remove(&id);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO evict se {id}"); }
        }
    }

    /// `AudioManager.PlayBgmByType(type, isLoop)`: `isLoop` по умолчанию `false`
    /// (`PlayBgmByType(SoundType.BGM_ending_kenjo)` не зацикливается, `isLoop: true` — только явно).
    async fn bgm(&mut self, id: &str, looped: bool) {
        let previous = match self.channels.switch_bgm(id) {
            needy::audio::BgmUpdate::Unchanged => return,
            needy::audio::BgmUpdate::Switched { previous } => previous,
        };
        // `AudioManager.ChangeVolume(BGM/BANK, Settings.BgmVolume)` × группа микшера категории
        // (`BGM_LOUD` -10.87 dB / `BGM_REGULAR` 0 dB / `BGM_SMALL` +8.61 dB) × `Master` (-8.36 dB).
        let volume = needy::audio::find(&self.catalog, id)
            .map_or(needy::audio::mixer_gain("BGM_REGULAR"), |s| s.volume())
            * self.bgm_vol;
        // смена `_playingBgm` в `AudioManager` сначала останавливает прежний источник
        if let Some(old) = previous {
            if let Some(s) = self.loaded.get(&old) { macroquad::audio::stop_sound(s); }
            // PCM старой дорожки больше не нужен: следующая смена перезагрузит её с диска.
            if !self.keep_audio { self.loaded.remove(&old); }
            self.se_last.remove(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop bgm {old} (unloaded)"); }
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO bgm {id} vol {volume} loop {looped}"); }
        if let Some(s) = self.load(id).await {
            macroquad::audio::play_sound(s, macroquad::audio::PlaySoundParams { looped, volume });
        }
    }

    /// Громкость настроек применяется сразу и к играющей музыке.
    fn set_volumes(&mut self, bgm: f32, se: f32) {
        self.bgm_vol = bgm;
        self.se_vol = se;
        // `AudioManager.ChangeVolume(BGM/BANK)` — только текущая фоновая дорожка
        let bgm_id = self.channels.bgm.clone();
        if let Some(id) = bgm_id.as_ref() {
            let cat = needy::audio::find(&self.catalog, id).map_or(needy::audio::mixer_gain("BGM_REGULAR"), |s| s.volume());
            if let Some(s) = self.loaded.get(id) { macroquad::audio::set_sound_volume(s, bgm * cat); }
        }
        // `AudioManager.ChangeSeVolume`: группа `SE` микшера, поэтому уже загруженные эффекты тоже
        for (id, s) in &self.loaded {
            if Some(id) == bgm_id.as_ref() { continue; }
            let cat = needy::audio::find(&self.catalog, id).map_or(needy::audio::mixer_gain("SE_REGULAR"), |x| x.volume());
            macroquad::audio::set_sound_volume(s, se * cat);
        }
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO volumes bgm {bgm:.3} se {se:.3}"); }
    }

    /// `AudioManager.StopBgm`.
    fn stop(&mut self) {
        if let Some(old) = self.channels.stop_bgm() {
            if let Some(s) = self.loaded.get(&old) { macroquad::audio::stop_sound(s); }
            if !self.keep_audio { self.loaded.remove(&old); }
            self.se_last.remove(&old);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop bgm {old} (unloaded)"); }
        }
    }

    /// `AudioManager.StopByType`: BGM/BANK гасит текущую дорожку, SE — свой эффект.
    fn stop_by_type(&mut self, id: &str) {
        let category = needy::audio::find(&self.catalog, id).map_or("", |s| s.category.as_str());
        if self.channels.stop_by_type(id, category) {
            if let Some(s) = self.loaded.get(id) { macroquad::audio::stop_sound(s); }
            // остановленный BGM сразу выгружаем; SE доживёт до TTL (может зазвучать снова)
            if needy::audio::stop_target(category) == needy::audio::StopTarget::Bgm && !self.keep_audio {
                self.loaded.remove(id);
                self.se_last.remove(id);
            }
            self.looping_se.remove(id);
            if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop-type {id}"); }
        }
    }

    /// `AudioManager.StopAll`: останавливает все загруженные источники и оба канала.
    fn stop_all(&mut self) {
        self.channels.stop_all();
        for s in self.loaded.values() { macroquad::audio::stop_sound(s); }
        // StopAll в оригинале гасит всё — PCM освобождаем, звуки перезагрузятся при надобности.
        if !self.keep_audio { self.loaded.clear(); }
        self.se_last.clear();
        self.looping_se.clear();
        if std::env::var("NEEDY_AUDIO_LOG").is_ok() { eprintln!("AUDIO stop-all (unloaded)"); }
    }
}

/// Сколько кадров текстура живёт без обращения, прежде чем её можно выгрузить.
/// Всё, что рисуется в кадре, попадает в `USED_TEX` и не выгружается вообще.
const TEX_GRACE_TICKS: u64 = 4;
/// Жёсткие пределы кеша текстур (страховка от разовых всплесков).
const TEX_MAX_COUNT: usize = 192;
const TEX_MAX_BYTES: usize = 192 * 1024 * 1024;

/// Кеш текстур с LRU-вытеснением. Весит `Texture2D`×RGBA8 (4 байта на пиксель).
/// Ключ — путь спрайта (`pics/...`, `../tex/...`, иконки сцены). `Deref` на `HashMap`
/// сохранён, чтобы отрисовка (`draw_items`) не знала о кеше.
struct TexCache {
    map: HashMap<String, Option<Texture2D>>,
    /// Кадр последнего обращения к текстуре (загрузка/`ensure`).
    last_used: HashMap<String, u64>,
    /// Байты по каждой записи (`None` — 0).
    sizes: HashMap<String, usize>,
    bytes: usize,
    frame: u64,
}

impl std::ops::Deref for TexCache {
    type Target = HashMap<String, Option<Texture2D>>;
    fn deref(&self) -> &Self::Target { &self.map }
}
impl std::ops::DerefMut for TexCache {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.map }
}

impl TexCache {
    fn new() -> Self {
        Self { map: HashMap::new(), last_used: HashMap::new(), sizes: HashMap::new(), bytes: 0, frame: 0 }
    }

    fn tick(&mut self) -> u64 { self.frame += 1; self.frame }

    /// Отметить обращение к уже загруженной текстуре.
    fn touch(&mut self, png: &str) {
        if let Some(v) = self.last_used.get_mut(png) { *v = self.frame; }
    }

    fn put(&mut self, png: String, t: Option<Texture2D>) {
        let bytes = t.as_ref().map(|t| t.width() as usize * t.height() as usize * 4).unwrap_or(0);
        self.insert_sized(png, t, bytes);
    }

    /// Вставка с явным размером (в тестах текстуры нет — `None`, размер задаётся вручную).
    fn insert_sized(&mut self, png: String, t: Option<Texture2D>, bytes: usize) {
        if let Some(old) = self.sizes.insert(png.clone(), bytes) { self.bytes = self.bytes.saturating_sub(old); }
        self.bytes += bytes;
        self.map.insert(png.clone(), t);
        self.last_used.insert(png, self.frame);
    }

    fn remove(&mut self, png: &str) {
        if let Some(b) = self.sizes.remove(png) { self.bytes = self.bytes.saturating_sub(b); }
        self.map.remove(png);
        self.last_used.remove(png);
    }

    fn total_bytes(&self) -> usize { self.bytes }
    fn len(&self) -> usize { self.map.len() }

    /// План вытеснения: старые неиспользуемые текстуры + (при превышении пределов)
    /// самые давние из неиспользуемых. `used`/`pinned` не выгружаются никогда.
    fn evict_plan(&self, used: &HashSet<String>, pinned: &HashSet<String>) -> Vec<String> {
        let mut plan: Vec<String> = self
            .last_used
            .iter()
            .filter(|(k, last)| !used.contains(*k) && !pinned.contains(*k) && self.frame.saturating_sub(**last) > TEX_GRACE_TICKS)
            .map(|(k, _)| k.clone())
            .collect();
        let mut keep_bytes = self.bytes;
        let mut keep_count = self.map.len();
        for k in &plan {
            keep_bytes = keep_bytes.saturating_sub(*self.sizes.get(k).unwrap_or(&0));
            keep_count = keep_count.saturating_sub(1);
        }
        if keep_count > TEX_MAX_COUNT || keep_bytes > TEX_MAX_BYTES {
            let mut rest: Vec<(String, u64)> = self
                .last_used
                .iter()
                .filter(|(k, _)| !used.contains(*k) && !pinned.contains(*k) && !plan.iter().any(|p| p == *k))
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            rest.sort_by_key(|(_, v)| *v);
            for (k, _) in rest {
                if keep_count <= TEX_MAX_COUNT && keep_bytes <= TEX_MAX_BYTES { break; }
                keep_bytes = keep_bytes.saturating_sub(*self.sizes.get(&k).unwrap_or(&0));
                keep_count = keep_count.saturating_sub(1);
                plan.push(k);
            }
        }
        plan
    }

    /// Конец кадра: сдвинуть счётчик и выгрузить всё, что не нужно. Возвращает число выгруженных.
    fn finish_frame(&mut self, used: HashSet<String>, pinned: &HashSet<String>) -> usize {
        self.tick();
        let plan = self.evict_plan(&used, pinned);
        for k in &plan { self.remove(k); }
        plan.len()
    }
}

/// Шрифты по языкам (`LanguageFontChanger`): грузим только нужный язык, остальные — когда
/// реально встречаются в подписях (переключатели языка в настройках).
fn font_path(key: &str) -> &'static str {
    match key {
        "jp" => "assets/font/PixelMplus10-Regular.ttf",
        "zh" => "assets/font/zpix.ttf",
        "ko" => "assets/font/NotoSansKR-Medium.otf",
        _ => "assets/font/LiberationSans.ttf",
    }
}

async fn ensure_font(key: &'static str) {
    if FONTS.with(|m| m.borrow().contains_key(key)) { return; }
    if let Ok(f) = load_ttf_font(font_path(key)).await { FONTS.with(|m| m.borrow_mut().insert(key, f)); }
}

/// Оставить только шрифт текущего языка. Вызывается в начале кадра после закрытия настроек:
/// атласы чужих языков к этому моменту уже отрисованы и сброшены `next_frame`, поэтому их можно отпустить.
fn retain_current_font() {
    let keep = font_key(needy::settings::current_lang());
    FONTS.with(|m| {
        let mut m = m.borrow_mut();
        // если шрифт текущего языка не загрузился (запасной «jp»), ничего не выбрасываем
        if m.len() > 1 && m.contains_key(keep) { m.retain(|k, _| *k == keep); }
    });
}

async fn ensure_tex(tex: &mut TexCache, png: &str) {
    if tex.map.contains_key(png) {
        tex.touch(png);
        return;
    }
    if std::env::var("NEEDY_TEX_LOG").is_ok() { eprintln!("TEX load {png} t={:.3}", get_time()); }
    let t = load_texture(&format!("assets/scene/{png}")).await.ok().map(|t| { t.set_filter(FilterMode::Nearest); t });
    tex.put(png.to_string(), t);
}

/// Загрузить текстуры всех спрайтов списка, включая `ImageFit` (фан-арты `MyPictureContent`:
/// обычная картинка и вписанная в рамку — обе `Kind`).
async fn ensure_item_tex(items: &[scene::Item], tex: &mut TexCache) {
    for it in items {
        if let Some(sp) = it.sprite() { ensure_tex(tex, &sp.png).await; }
    }
}

/// Текстуры, которые рисуются напрямую (не через `draw_items`) или нужны позже без `ensure`:
/// их нельзя выгружать никогда.
fn pinned_textures() -> HashSet<String> {
    let mut p: HashSet<String> = needy::notifications::TEXTURES.iter().map(|s| s.to_string()).collect();
    p.insert("icon_pinkheart.png".into());
    // кадры `m_PPtrCurves` окна `Train*` меняются каждые 1/6 с: неиспользуемый кадр вытеснялся бы
    // через `TEX_GRACE_TICKS` и перезагружался с диска на каждом переключении — держим их в кеше.
    for f in needy::goout::TRAIN_FRAMES_DAY
        .iter()
        .chain(needy::goout::TRAIN_FRAMES_EVENING.iter())
        .chain(needy::goout::TRAIN_FRAMES_NIGHT.iter())
        .chain(needy::goout::TRAIN_FRAMES_GALAXY.iter())
    {
        p.insert((*f).to_string());
    }
    p
}

/// Сколько байт PCM занимает звук в микшере: quad-snd декодирует в `f32` stereo 44.1 кГц
/// (см. `data/sound_pcm.json` — длительность из `ffprobe`).
fn sound_pcm_bytes(id: &str) -> usize {
    thread_local! {
        static TABLE: std::cell::OnceCell<HashMap<String, usize>> = const { std::cell::OnceCell::new() };
    }
    TABLE.with(|t| {
        let m = t.get_or_init(|| serde_json::from_str(include_str!("../../data/sound_pcm.json")).unwrap_or_default());
        *m.get(id).unwrap_or(&0)
    })
}

fn read_vm_rss_kb() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines().find_map(|l| l.strip_prefix("VmRSS:").and_then(|r| r.split_whitespace().next()?.parse().ok()))
}

/// `NEEDY_MEM_LOG=1` (`=N` — интервал в секундах): RSS и содержимое кешей раз в N секунд.
fn mem_log(tex: &TexCache, audio: &Audio, clips: usize) {
    let Ok(v) = std::env::var("NEEDY_MEM_LOG") else { return };
    let interval: f64 = v.parse().unwrap_or(2.0_f64).max(0.25);
    let now = get_time();
    let last = MEM_LAST.with(|c| c.get());
    if last.is_finite() && now - last < interval { return; }
    MEM_LAST.with(|c| c.set(now));
    let rss = read_vm_rss_kb().map(|kb| kb as f64 / 1024.0).unwrap_or(f64::NAN);
    let audio_bytes: usize = audio.loaded.keys().map(|k| sound_pcm_bytes(k)).sum();
    let bgm = audio.loaded.keys().filter(|k| sound_pcm_bytes(k) > 8 * 1024 * 1024).count();
    let fonts = FONTS.with(|m| m.borrow().len());
    eprintln!(
        "MEM t={now:.1} rss={rss:.1}MB tex={} ({:.1}MB) audio={} ({:.1}MB, big={bgm}) fonts={fonts} clips={clips}",
        tex.len(), tex.total_bytes() as f64 / 1048576.0,
        audio.loaded.len(), audio_bytes as f64 / 1048576.0,
    );
}

/// Конец кадра: выгрузить ненужные текстуры, освободить отыгравший SE, напечатать `NEEDY_MEM_LOG`.
fn finish_frame(tex: &mut TexCache, audio: &Audio, clips: usize) {
    let used = USED_TEX.with(|u| u.take());
    // `NEEDY_TEX_KEEP=1` — профилировочный режим: кеш не чистится (сравнение «до/после»).
    if std::env::var("NEEDY_TEX_KEEP").is_ok() {
        tex.tick();
        mem_log(tex, audio, clips);
        return;
    }
    let evicted = tex.finish_frame(used, &pinned_textures());
    if evicted > 0 && std::env::var("NEEDY_TEX_LOG").is_ok() {
        eprintln!("TEX evict {evicted} t={:.3} left={} ({:.1}MB)", get_time(), tex.len(), tex.total_bytes() as f64 / 1048576.0);
    }
    mem_log(tex, audio, clips);
}

/// Курсор игры. `CursorManager` подменял системный курсор (`Cursor.SetCursor`), порт рисует спрайт сам:
/// в экранных координатах и в собственном размере (как системный курсор, без масштаба канваса) —
/// поверх всех окон/подсказок и пост-эффектов, как курсор ОС в оригинале.
fn draw_cursor(tex: &HashMap<cursor::Kind, Texture2D>, kind: cursor::Kind, at: (f32, f32)) {
    if let Some(t) = tex.get(&kind) {
        let (x, y) = cursor::top_left(at, kind.hotspot(), 1.0);
        draw_texture_ex(t, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(cursor::SIZE, cursor::SIZE)), ..Default::default() });
    }
}

/// Курсор галереи `EndingOmake`: `cursor_hand` над кликами (`omake:zip:*`, `omake:pic:*`, `omake:continue`)
/// и над `ImageViewer` (там клик закрывает картинку), иначе обычная стрелка. Системный курсор скрыт.
fn gallery_cursor(hits: &[scene::ActionHit], viewer_open: bool, pt: (f32, f32)) -> cursor::Kind {
    let over_clickable = viewer_open || hits.iter().any(|h| h.rect.contains(pt));
    cursor::pick(cursor::Hover { over_clickable, edge: None, waiting: false, denied: false })
}

/// `cursor_hourglass` только на настоящем ожидании (`EventManager.ExecuteActionConfirmed` → `Waiting`
/// до конца `StartEvent`; `NgoEx.DelayNGO` на время загрузки). `StatusManager.Moved` для этого не годится:
/// он остаётся `true` до клика по уведомлению `TimePassing{n}`, поэтому в Poketter/на столе без загрузки
/// курсор залипал «часиками». Ждём, пока выполняется команда (`executingAction`) и реально идёт её
/// событие/эффекты (`DelaySkippable`, очередь раннера, отложенные `Fx`).
fn cursor_waiting(executing_action: bool, busy: bool) -> bool {
    executing_action && busy
}

/// Клик попал в кнопку панели задач (`Taskbar` Canvas order 31): она выше окон и перекрывает их.
fn taskbar_hit_at(hits: &[scene::Hit], pt: (f32, f32)) -> bool {
    hits.iter().any(|h| h.on_taskbar && pt.0 >= h.rect.x && pt.0 <= h.rect.x + h.rect.w && pt.1 >= h.rect.y && pt.1 <= h.rect.y + h.rect.h)
}

/// Клик по окну поднимает его (`WindowManager.Touched`) — до обработки кнопки, чтобы открытое
/// обработчиком новое окно (`TimePassDialog`, `Result`) легло сверху, а не под кликнутым.
fn raise_clicked_window(windows: &mut needy::windows::Windows, click: Option<(f32, f32)>, rects: &[(String, SRect, needy::windows::WinKind)]) {
    let Some((cx, cy)) = click else { return };
    let Some((app, _, _)) = rects.iter().rev().find(|(_, r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) else { return };
    let app = app.clone();
    if windows.list().last().map(|w| w.app.as_str()) != Some(app.as_str()) {
        windows.touched(&app);
    }
}

/// Точка холста для стенда: `x;y` (`cursor:at:x;y` / `NEEDY_CURSOR_AT`), Y вверх.
fn parse_canvas_point(s: &str) -> Option<(f32, f32)> {
    let v: Vec<f32> = s.split([';', 'x']).filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] { [x, y] => Some((x, y)), _ => None }
}

fn env_cursor_at() -> Option<(f32, f32)> {
    std::env::var("NEEDY_CURSOR_AT").ok().and_then(|v| parse_canvas_point(&v))
}

/// Причина, по которой `EventManager.ExecuteAction` ничего не сделал: показываем игроку,
/// а не молчим (порт `ActionButton.SetStatus` + `Taskmanager_Tanegire`).
fn action_block_text(b: needy::game::ActionBlock) -> String {
    use needy::game::ActionBlock::*;
    match b {
        Invisible => "Это действие сейчас недоступно".into(),
        Ending => "Идёт концовка".into(),
        AwaitingTimePass => "Сначала нажмите уведомление «дальше»".into(),
        Moved => "Действие уже выполняется".into(),
        UnknownCommand => "Нет такой команды".into(),
    }
}

/// `ExecuteActionConfirmed` после `endEvent()`: `ApplyStatus` порт применяет сразу, а очередь твитов
/// (`Result`), подсказка ネта и `TimePass` открываются только после тела `Action_*`.
#[derive(Debug, Clone, Default)]
struct ActionPost {
    due: u64,
    tweet: String,
    hinted: Vec<String>,
    timepass: bool,
    /// Счётчик 6+: `AddEventQueue<Ending_Lust>` вместо твита (`Action_PlayMakeLove/PlayKimeLove`).
    ending: Option<String>,
    /// `UpdateStatus(MadeLoveCounter, 1)` после твита/концовки.
    love_step: bool,
}

/// `NadeNade` (`Action_PlayIchatukuIchatuku/Kizu`): `endEvent` только после трёх поглаживаний.
/// Клики по голове не трогают `baseAnim` и очередь эффектов действия (`App_Webcam.Nade`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct NadeTask {
    id: String,
    seen: u32,
    need: u32,
}

impl NadeTask {
    fn new(id: &str) -> Self {
        // `NadeNade`: `nadeCount.Where(v >= firstValue + 3).Take(1)` — три клика по голове
        Self { id: id.to_string(), seen: 0, need: 3 }
    }

    /// Один клик `Amehead._button`. `true` — третье поглаживание (`SE_nadenade_2`, `endEvent`).
    fn nade(&mut self) -> bool {
        if self.seen >= self.need {
            return false;
        }
        self.seen += 1;
        self.seen >= self.need
    }
}

/// `Constants.FAST` — задержка `NadeNade` перед первой подсказкой (`await DelaySkippable(FAST)`).
const NADE_FAST: f64 = 1.1;

/// Текст первой подсказки `NadeNade`: `Tooltip_nadenade`, а если строки нет — `Tooltip_more`
/// (в оригинале `NgoEx.getToolTip` на отсутствующей строке уронил бы NRE; порт просто не рисует пузырь).
fn nade_tip_from(first: Option<scene::HoverTip>, more: Option<scene::HoverTip>) -> Option<scene::HoverTip> {
    first.or(more)
}

/// `Scenario_loop1_day0_night`/`_AfterLogin`/`_AfterHaisin`/`_day1_day`: `Moved = true` и
/// `SetShortcutState(false, 0.2f)` из `startEvent`; снимает их выбор опции `Day1_JINE008_Option00x`
/// (`Scenario_loop1_day1_day`: `Moved.Value = false`, `SetShortcutState(isEnable: true)`).
fn tutorial_holds_turn(event: &str) -> bool {
    matches!(event, "Scenario_loop1_day0_night" | "Scenario_loop1_day0_night_AfterLogin" | "Scenario_loop1_day0_night_AfterHaisin" | "Scenario_loop1_day1_day")
}

/// `NadeNade` → `TooltipManager.Show(Tooltip_nadenade)`: пузырь `Tooltip2D` у курсора появляется
/// через `Constants.FAST` после старта события, на первом поглаживании его заменяет `Tooltip_more`,
/// на третьем — `TooltipManager.Hide()`. Подсказка только рисуется (как `raycastTarget = false`):
/// в список попаданий окна она не попадает, поэтому клик по голове Аме проходит сквозь неё.
#[derive(Debug, Clone)]
struct NadeTip {
    tip: scene::HoverTip,
    show_at: f64,
    visible: bool,
}

impl NadeTip {
    /// `Show` с задержкой `FAST`. Текст — `Tooltip_nadenade` (или `Tooltip_more`, если первой нет).
    fn new(now: f64) -> Option<Self> {
        let tip = nade_tip_from(scene::tooltip_by_id("Tooltip_nadenade"), scene::tooltip_by_id("Tooltip_more"))?;
        Some(Self { tip, show_at: now + NADE_FAST, visible: false })
    }

    /// Кадр: `Show` срабатывает, когда истекла задержка `FAST`.
    fn tick(&mut self, now: f64) {
        if !self.visible && now >= self.show_at {
            self.visible = true;
        }
    }

    /// Первое поглаживание: `nadeCount == firstValue + 1` → `Show(Tooltip_more)` (первая подсказка меняется).
    fn more(&mut self) {
        if let Some(tip) = scene::tooltip_by_id("Tooltip_more") {
            self.tip = tip;
            self.visible = true;
        }
    }

    /// `TooltipManager.Hide()`: пузырь гаснет до следующего `Show` (первое поглаживание покажет его снова,
    /// как `nadeCount.Where(...+1).Subscribe` → `Show(Tooltip_more)`). `show_at = ∞` — `tick` не воскресит.
    fn hide(&mut self) -> bool {
        let was = self.visible;
        self.visible = false;
        self.show_at = f64::INFINITY;
        was
    }
}

/// `TooltipManager`: `_tooltip2DInstance`/`_pienTorialTooltip2DInstance` — **по одному** инстансу,
/// `Show`/`ShowTutorial` переиспользуют их, `Hide` гасит текущий пузырь. Поэтому в кадре виден ровно
/// один пузырь: наведение (`TooltipCaller.OnPointerEnter` → `Show`) важнее живущего туториала
/// (`Show` переиспользует инстанс и тем самым прячет его), туториал важнее `NadeNade`.
/// Панель `StatusTooltip2D` — отдельный вид, с пузырём не совмещается (см. кадр).
#[derive(Default)]
struct Tips {
    /// `ShowTutorial` из сценариев/событий (`tutorial_*`, `tooltip_*`)
    tutorial: Option<scene::HoverTip>,
    /// `Show(Tooltip_nadenade/Tooltip_more)` из `NadeNade`
    nade: Option<NadeTip>,
}

impl Tips {
    /// `TooltipManager.ShowTutorial(tip)`: заменяет текущий пузырь (`Hide(onlyHomingTooltip: true)` внутри).
    fn show_tutorial(&mut self, tip: Option<scene::HoverTip>) {
        if std::env::var("NEEDY_TIP_LOG").is_ok() {
            if let Some(t) = tip.as_ref() {
                eprintln!("TIP show_tutorial {}", t.body.chars().take(20).collect::<String>());
            }
        }
        self.nade = None;
        self.tutorial = tip;
    }

    /// `TooltipCaller.OnPointerEnter` → `Show`: единственный инстанс `Tooltip2D` переиспользуется,
    /// живущий туториал гаснет (иначе он висел бы поверх окна, которое описывает).
    fn hover_shown(&mut self) {
        self.tutorial = None;
    }

    /// Клик по окну (`WindowManager.Touched`) и открытие (`NewWindow`): гаснет живущий туториал
    /// события — он не должен висеть поверх окна, с которым взаимодействует игрок.
    /// `NadeNade`-подсказка живёт своей сессией (её гасит третье поглаживание/`Hide()`).
    fn hide_tutorial(&mut self, why: &str) {
        let had = self.tutorial.take().is_some();
        if had && std::env::var("NEEDY_TIP_LOG").is_ok() {
            eprintln!("TIP hide tutorial ({why})");
        }
    }

    /// `TooltipManager.Hide()`: `ExecuteActionConfirmed`, `ChipGetCover`, `login`, третье поглаживание.
    /// `why` — повод (для журнала `NEEDY_TIP_LOG`).
    fn hide(&mut self, why: &str) {
        let had = self.tutorial.is_some() || self.nade.as_ref().is_some_and(|n| n.visible);
        self.tutorial = None;
        if let Some(n) = self.nade.as_mut() {
            n.hide();
        }
        if had && std::env::var("NEEDY_TIP_LOG").is_ok() {
            eprintln!("TIP hide ({why})");
        }
    }

    /// Активный пузырь кадра — максимум один: туториал (`ShowTutorial` был последним), наведение
    /// (`Show` последним кадром), `NadeNade`.
    fn active<'a>(&'a self, hover: Option<&'a scene::HoverTip>) -> Option<&'a scene::HoverTip> {
        self.tutorial.as_ref().or(hover).or_else(|| self.nade.as_ref().filter(|n| n.visible).map(|n| &n.tip))
    }
}

/// Клик по окну = взаимодействие (`WindowManager.Touched`): подсказка гаснет, как `Hide()` в
/// `EventManager.ExecuteActionConfirmed` и `TooltipCaller.OnPointerExit` после ухода указателя.
fn click_on_window(click: Option<(f32, f32)>, rects: &[(String, SRect, needy::windows::WinKind)]) -> bool {
    click.is_some_and(|(cx, cy)| rects.iter().any(|(_, r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h))
}

/// `StatusTooltip2D` (панель `ActionButton`/плашки) и пузырь `Tooltip2D` не совмещаются:
/// пока панель на экране, пузырь (туториал/наведение/`NadeNade`) скрыт `Hide()`.
fn hide_bubble_for_panel(panel: bool, hover: &mut Option<scene::HoverTip>, tips: &mut Tips) {
    if panel {
        tips.hide("status panel");
        *hover = None;
    }
}

/// `Action_PlayMakeLove`/`PlayKimeLove`: твит по `MadeLoveCounter` и `Ending_Lust` на 7-й раз.
fn is_love_action(id: &str) -> bool {
    matches!(id, "PlayMakeLove" | "PlayKimeLove")
}

/// `NadeNade`: `Action_PlayIchatukuIchatuku`/`Action_PlayIchatukuKizu` (3 поглаживания).
fn is_nade_action(id: &str) -> bool {
    matches!(id, "PlayIchatukuIchatuku" | "PlayIchatukuKizu")
}

/// `Action_Okusuri*Overdose` с проверкой `Stress > 80` в начале `startEvent`:
/// `AddJineHistory(Event_Badtrip_Sihan_JINE001)` (Y1, PuronY2, HiPuronY3).
fn is_badtrip_od(id: &str) -> bool {
    matches!(id, "OkusuriDaypassOverdoseY1" | "OkusuriPuronOverdoseY2" | "OkusuriHiPuronOverdoseY3")
}

#[macroquad::main(conf)]
async fn main() {
    // portable-запуск: если `assets` нет в текущей папке, но лежит рядом с бинарником —
    // работаем из папки бинарника (тогда `settings.json`/`saves/` тоже рядом с ним)
    if !std::path::Path::new("assets").exists() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if dir.join("assets").exists() {
                    let _ = std::env::set_current_dir(dir);
                }
            }
        }
    }
    // шрифты по языкам (`LanguageFontChanger`): японский пиксельный, китайский zpix, корейский Noto Sans KR, вьетнамский Liberation.
    // Грузим только шрифт текущего языка (zpix — 20 МБ); остальные — лениво, если встретятся
    // в переключателях языка настроек (`ensure_font` в отрисовке окна).
    {
        let lang = needy::settings::current_lang();
        let key = font_key(lang);
        let skip = std::env::var("NEEDY_FONT_SKIP").is_ok_and(|v| v.split(',').any(|k| k == key));
        if !skip {
            if let Ok(f) = load_ttf_font(font_path(key)).await { FONTS.with(|m| m.borrow_mut().insert(key, f)); }
        }
    }
    apply_font(needy::settings::current_lang());
    let mut roots = scene::main_scene();
    let only = std::env::var("NEEDY_ROOT").unwrap_or_else(|_| "MainPanel".into());
    let mut start_open = false;
    let mut list = scene::draw_list_ex(&roots, Some(&only), start_open);
    // последний набор подсказок (`CommandManager.hints`): при изменении список сцены пересобирается,
    // чтобы вернуть/убрать значки `Hint` у ярлыков (`Shortcut.AddHint`)
    let mut last_hints: Option<Vec<String>> = None;
    // `SetShortcutState`: alpha группы ярлыков (1.0 — доступны, 0.2 — выключены в обучении)
    let mut shortcuts_alpha = 1.0f32;
    if std::env::var("NEEDY_DEBUG_LABELS").is_ok() {
        for it in &list { if let Kind::Text { text, .. } = &it.kind { if it.path.contains("ShortCutParent") { eprintln!("LABEL {} = {text}", it.path); } } }
        eprintln!("LANG = {:?}", needy::settings::current_lang());
    }
    let mut tex = TexCache::new();
    // сердечко календаря заставки дня (`DayPassing2D._heartSprite`)
    ensure_tex(&mut tex, "icon_pinkheart.png").await;
    // спрайты курсора (`CursorManager.SetCursor` / `NgoEx.ChangeCursor`): `assets/cursor/*.png`
    let mut cursor_tex: HashMap<cursor::Kind, Texture2D> = HashMap::new();
    for kind in cursor::Kind::ALL {
        if let Ok(t) = load_texture(&kind.path()).await {
            t.set_filter(FilterMode::Nearest);
            cursor_tex.insert(kind, t);
        }
    }
    // системный курсор скрыт, спрайт рисуем сами (в оригинале видимый курсор — системный из `Cursor.SetCursor`)
    show_mouse(false);
    for it in &list {
        if let Kind::Image { sprite: Some(s), .. } = &it.kind {
            if !tex.contains_key(&s.png) {
                let t = load_texture(&format!("assets/scene/{}", s.png)).await.ok().map(|t| { t.set_filter(FilterMode::Nearest); t });
                tex.put(s.png.clone(), t);
            }
        }
    }
    // плашка уведомлений (`Notification.prefab`: tuuti.png) и иконки приложений из `Apps.asset`
    for png in needy::notifications::TEXTURES {
        if !tex.contains_key(png) {
            let t = load_texture(&format!("assets/scene/{png}")).await.ok().map(|t| { t.set_filter(FilterMode::Nearest); t });
            tex.put(png.to_string(), t);
        }
    }
    let prefabs = scene::prefabs();
    // `Notification.prefab` (extra в data/prefabs.json): плашка `tuuti.png` и стиль `Text (TMP)`
    let (notif_plate, notif_color, notif_size) = {
        let tree = prefabs.extra.get("Notification").map(|v| v.as_slice()).unwrap_or(&[]);
        let image = tree.first().and_then(|r| r.children.first());
        let plate = image.and_then(|n| n.image.as_ref()).and_then(|i| i.sprite.clone());
        let tmp = image.and_then(|n| n.children.iter().find(|c| c.name == "Text (TMP)")).and_then(|n| n.tmp.as_ref());
        (plate, tmp.map(|t| t.color).unwrap_or([1.0; 4]), tmp.map(|t| t.size).unwrap_or(24.0))
    };
    let live_all = live::scenarios();
    let ten_t = needy::master::ten_comment();
    let kuso_t = needy::master::kuso_comment();
    let mobs_t = needy::master::mob_comment();
    let mut seed: u32 = 12345;
    let mut roll = move |n: u32| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 8) % n.max(1) };
    let egosa_t = needy::master::egosa();
    let yakujo_t = needy::master::yakujo();
    let mut deck: Option<needy::dinder::Deck> = None;
    let mut kthread: Option<needy::keijiban::Thread> = None;
    // три `KeijibanMini` дня 27 (`UpdateContents(0/1/2)`) — по треду на помеченный экземпляр
    let mut kmini: HashMap<i32, needy::keijiban::Thread> = HashMap::new();
    let kitune_t = needy::master::kitune();
    let mut egosa_page: Vec<String> = vec![];
    let tweets_t = needy::master::tweet();
    let krep_t = needy::master::krep();
    let kpools = needy::poketter::pools();
    let mut timeline = needy::poketter::Timeline::default();
    let mut effect: Option<(String, String, f32)> = std::env::var("NEEDY_EFFECT").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.to_string(), b.to_string(), 0.0)));
    let mut live_s: Option<live::Session> = None;
    let mut live_title = String::new();
    let mut live_jimaku = String::new();
    let mut live_jimaku_shown = 0usize;
    // Печать субтитра (`Live.ShowJimaku` → `DOText`): (время старта, секунд на символ).
    let mut live_typing: Option<(f32, f32)> = None;
    // Момент следующего элемента сценария: `LiveScenario.PlayScenario` ждёт `BASESPEED`.
    let mut live_next_at = 0f32;
    // `isGensoku`: курсор над комментарием останавливает стрим (`LiveComment.highlighted`).
    let mut live_paused = false;
    // `Live.SelectingComment`: комментарий под курсором (подсветка `LiveComment.highlighted`).
    let mut live_hover: Option<u32> = None;
    // Прямоугольники кликабельных комментариев с прошлого кадра: id и область (для наведения).
    let mut live_comment_rects: Vec<(u32, SRect)> = vec![];
    // `Live.CommentScroll`: скролл ленты вверх от последнего комментария (px), предел — по высоте `CommentParent`.
    let mut live_scroll = 0.0f32;
    // Область `Scroll View` окна `Broadcast` с прошлого кадра: над ней колесо мыши листает комментарии.
    let mut live_scroll_rect: Option<SRect> = None;
    // Заставка конца стрима (`TenchanView.OnEndStream`): (время показа).
    let mut live_end: Option<f32> = None;
    // Показывается ли `stream_cho_end` (у части концовок `OnEndStream` ничего не меняет).
    let mut live_end_card = false;
    let mut live_comments: Vec<scene::StreamComment> = vec![];
    // `LiveComment.SuperChatEffect` (`DoSperchatMove`): (время старта, цвет, смещение x/y в долях области)
    let mut live_superchats: Vec<(f32, [f32; 4], f32, f32)> = vec![];
    let mut tutorial_stream = false;
    // обучающий стрим ждёт окончания рекламы банка (`Action_HaishinStart`)
    let mut tutorial_after_bank = false;
    // обычный стрим: окно `Broadcast` открывается после банка (`startCast`), сценарий ждёт `bank_ad`
    let mut broadcast_after_bank = false;
    let clips = needy::anim::load();
    // окно веб-камеры (`WebCamManager`/`App_Webcam`): только `stream_ame_*`
    let mut ame_clip = String::from("stream_ame_idle_normal_a");
    // `WebCamManager.baseAnim`: `PlayAnim` — разовый клип, `SetBaseAnim`/`RandomizeAmeAnimation` меняют базу;
    // `PlayCurrentAnim` (после каждого JINE) возвращает именно её.
    let mut ame_base = String::from("stream_ame_idle_normal_a");
    let mut ame_t0 = 0f32;
    // окно стрима (`TenchanView`/`Live`): Кангел `stream_cho_*` (в `Yamihaishin` 5 — `stream_ame_yanda_carisma`)
    let mut ten_clip = String::from(needy::webcam::STREAM_DEFAULT_CLIP);
    let mut ten_t0 = 0f32;
    let mut audio = Audio { catalog: needy::audio::catalog(), loaded: HashMap::new(), channels: needy::audio::Channels::default(), bgm_vol: 1.0, se_vol: 1.0, se_last: HashMap::new(), looping_se: HashSet::new(), keep_audio: std::env::var("NEEDY_AUDIO_KEEP").is_ok() };
    // `PlayBgmByType(type, isLoop)`: второй элемент — `isLoop` (по умолчанию `false` в оригинале).
    let mut want_bgm: Option<(String, bool)> = None;
    // стенд профилирования памяти: `NEEDY_BGM_CYCLE=id1,id2,...` — менять BGM раз в секунду
    let mut bgm_cycle: Vec<String> = std::env::var("NEEDY_BGM_CYCLE").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
    let mut bgm_next_at = 0.0f64;
    let mut want_se: Vec<String> = vec![];
    // `PlaySeByType(type, isLoop: true)` — зацикленные эффекты (шум `haishin_horror_day5`).
    let mut want_se_looped: Vec<String> = vec![];
    let mut want_stop = false;
    let mut want_stop_type: Vec<String> = vec![];
    let mut want_stop_all = false;
    // `App_BankView`: (время открытия, играет ли `BANK_bank` из `Action_HaishinStart`, запущен ли звук)
    let mut bank_t0: Option<f64> = None;
    let mut bank_ad = false;
    // ветка `seed == 0` у `Action_HaishinStart` (9 с вместо 15)
    let mut bank_short = false;
    let mut bank_bgm = false;
    // `WristcutView`/`WristcutModel`: разрезов 3 (`FetchCutCount`), полоса ходит по 3 с, подпись `WristGO`
    let mut wrist_t0: Option<f64> = None;
    let mut wrist_bar_y: f32;
    let mut wrist_scars: Vec<f32> = vec![];
    let mut wrist_remaining = 3i32;
    let mut wrist_label: Option<String> = None;
    // `SheetView._currentDoseCount` и время последнего `Shake`
    let mut pill_dose: HashMap<String, i32> = HashMap::new();
    let mut pill_shake: HashMap<String, f64> = HashMap::new();
    let mut needy: Option<needy::needy_end::NeedyEnding> = None;
    // `Ending_Needy.OnStartNeedyEnd` уже сыграл (ночная смена BGM)
    let mut needy_night_started = false;
    let mut needy_prompt: Option<needy::needy_end::Prompt> = None;
    let mut needy_input = String::new();
    let needy_text_env = std::env::var("NEEDY_TEXT").ok();
    let mut ending_q: Vec<String> = vec![];
    let mut playback: Option<needy::ending_script::Playback> = None;
    // `ChipGetCover`: карточка новой плашки ネタ; данные последнего `ChipGet_{alpha}_{level}`
    let mut chip_get: Option<needy::chipget::ChipGet> = std::env::var("NEEDY_CHIPGET").ok().and_then(|v| {
        let (a, l) = v.split_once(':')?;
        let l = l.trim().parse().ok()?;
        needy::neta::discovered_chip(a.trim(), l)?;
        Some(needy::chipget::ChipGet::start(a.trim(), l, get_time() as f32))
    });
    let mut pending_chip: Option<(String, i32)> = None;
    // кнопка `Next` оверлея этого кадра (координаты холста)
    let mut chip_next_rect: Option<SRect>;
    // стенд: `NEEDY_ENDING_PLAY=NetShut` — сразу запустить концовку (в т.ч. `App_Ending_Netshut`)
    if let Ok(v) = std::env::var("NEEDY_ENDING_PLAY") {
        ending_q.push(if v.starts_with("Ending_") { v } else { format!("Ending_{v}") });
    }
    // `Ending_Meta.startCast`: интерактивная сцена Тен-чан (реплики/кнопки `MetaCanvas`)
    let mut meta: Option<needy::ending_script::MetaScene> = None;
    // стенд: `NEEDY_META_SPEED=20` ускоряет печать/паузы (0.3 с/символ в оригинале)
    let meta_speed: f32 = std::env::var("NEEDY_META_SPEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    // стенд: авто-клик по кнопкам `MetaCanvas` (только для снимков/логов, не влияет на игру)
    let meta_auto = std::env::var("NEEDY_META_AUTO").is_ok();
    // `DayBaketter.bakes`: подписи календаря в хорроре — один раз, без мигания между кадрами
    let mut horror_bakes: Option<Vec<String>> = None;
    // подсказки-статусы плашек ネタ берут `hits` прошлого кадра: раскладка окон считается ниже отрисовки
    let mut prev_win_hits: Vec<(SRect, Vec<scene::ActionHit>)> = vec![];
    // `WindowManager.LoveOut` (`Ending_Sukisuki`): плашки «だいしゅき»/`Status_Affection80` на весь экран
    let mut love_start: Option<f64> = None;
    let mut love_next = 0.0f64;
    let mut love_drawn: usize = 0;
    let mut love_texts: Vec<(f32, f32)> = vec![];
    // `WindowManager.DieOut` (`haishin_horror_day3`): 40 меток `DieMovable` (`SystemTextType.Die`)
    let mut die_start: Option<f64> = None;
    let mut die_next = 0.0f64;
    let mut die_drawn: usize = 0;
    let mut die_texts: Vec<(f32, f32)> = vec![];
    // экран `EndingManager` (`CallEnding` → синий экран с достижениями)
    // стенд: `NEEDY_ENDING_SCREEN=Ending_Normal` — сразу показать экран итогов
    let mut ending_screen: Option<EndingScreenState> = std::env::var("NEEDY_ENDING_SCREEN").ok().map(|id| EndingScreenState { id: ending_full_id(&id), jisatu: false, t0: get_time(), clicked: None });
    // стенд `NEEDY_ENDING_SCREEN`: звук синего экрана как в `EndingManager.Awake`, иначе экран
    // проверялся бы без `SE_bluescreen` (его слышимость — часть проверки концовки)
    if ending_screen.is_some() { audio.enter_ending_screen().await; }
    // стенд: `NEEDY_OMAKE=1` (галерея ZIP) / `NEEDY_OMAKE_OPEN=n` (открытая папка)
    // стенд экранов концовки/галереи: окно может получить синтетический клик при появлении — мышью не реагируем
    let stand_ui = std::env::var("NEEDY_ENDING_SCREEN").is_ok() || std::env::var("NEEDY_OMAKE").is_ok() || std::env::var("NEEDY_OMAKE_OPEN").is_ok();
    let omake_env_open = std::env::var("NEEDY_OMAKE_OPEN").ok().and_then(|v| v.parse::<usize>().ok());
    let mut omake: Option<OmakeState> = if std::env::var("NEEDY_OMAKE").is_ok() || omake_env_open.is_some() { Some(OmakeState::new(omake_env_open)) } else { None };
    let mut pb_wait = 0u32;
    let mut pb_prompt: Vec<String> = vec![];
    let line_t = needy::master::line();
    let mut jine_msgs: Vec<(bool, String)> = vec![];
    let mut jine_opts: Vec<String> = vec![];
    let mut jine_input: Option<String> = None;
    // `EventTekitouhenji`: авто-ответы Аме на стикеры игрока (throttle 1.5 с, 400/1000 мс)
    let mut tekitou = needy::jine::Tekitouhenji::new();
    // поле ввода окна `Login` (`TMP_InputField`)
    let mut login_text = String::new();
    let mut jine_scroll = 0.0f32;
    // `JineStampView2D`: после отправки стикер заблокирован на 500 мс (`UniTask.Delay(500)`)
    let mut jine_stamp_lock = 0u64;
    // высота `Content` в прошлом кадре: при новых сообщениях сохраняем место в ленте
    let mut jine_content_h = 0.0f32;
    // `isJinedThisTime` в `JineManager`: разделитель времени дня добавляется один раз на часть дня
    let mut jine_part: Option<i32> = None;
    // нажатие кнопки отправки `FreeForm`
    let mut jine_send = false;
    // когда и от кого пришло последнее сообщение — задержка «既読» (`OnKidoku`, 800 мс)
    let mut jine_last_frame = 0u64;
    let mut jine_last_from_player = false;
    // прокрутка статичных текстовых страниц (письма, дневники): окно → (смещение, предел по прошлому кадру)
    let mut text_scroll: HashMap<String, (f32, f32)> = HashMap::new();
    // лента `Poketter`/`Result`: окно → (прокрутка px, догруженные страницы по 10)
    let mut poke_state: HashMap<String, (f32, usize)> = HashMap::new();
    // анимации ленты (`PoketterCell2D.Show`/`SpawnTweetAll`): окно → показанные/очередь/время рождения
    let mut poke_feeds: HashMap<String, PokeFeed> = HashMap::new();
    // твиты, пришедшие уведомлением (`shootTweetAll`): при первом открытии `Poketter` они не статичны
    let mut poke_fresh: HashSet<(String, bool)> = HashSet::new();
    let mut jine_len = 0usize;
    let mut jine_shown: Option<String> = None;
    let mut jine_timer = 0u32;
    // `JineManager.AddJineHistory`: сколько ждать до следующей реплики Аме (`Body.Length * N` мс)
    let mut jine_hold = 75u32;
    // `JineManager.StartOption` поднимает окно JINE один раз, когда появляются варианты
    let mut jine_option_touched = false;
    let mut last_day = -1;
    let mut last_part = -1;
    let mut neta_page = 0usize;
    let mut neta_chosen: Option<(&'static str, i32)> = None;
    // `Action_HaishinStart`, пришедший из события: запускаем стрим как ручной на следующем кадре
    let mut pending_haishin: Option<(&'static str, i32)> = None;
    // `TimePassDialog`: действие (`ActionType`) ждёт OK/Cancel; `NewWindow` открыт, время не сдвинуто.
    let mut pending_timepass: Option<String> = None;
    /// `Action_Odekake*`: твит/окно `Result`/`BackFromOdekake` появляются после поездки (15 с).
    struct GoOutPost { action: String, id: String, due: u64, train: &'static str }
    let mut pending_goout: Option<GoOutPost> = None;
    // `OdekakeAnimation*` (`Train*`): время с момента открытия окна — кривые клипа идут от `t = 0`.
    let mut train_t0: HashMap<String, f64> = HashMap::new();
    // `Action_*`: твит/`Result`/`TimePass` — после тела действия (`ExecuteActionConfirmed` после `endEvent`)
    let mut pending_action_post: Option<ActionPost> = None;
    // `NadeNade` (`Action_PlayIchatuku*`): 3 поглаживания до `endEvent`
    let mut nade_task: Option<NadeTask> = None;
    // `TooltipManager` (`Tooltip2D`/`PienTorial2D` — один активный пузырь: `Show`/`ShowTutorial`/`Hide`).
    // Туториалы `ShowTutorial` из сценариев (`tutorial_first`/`tooltip_firstJine`/`tooltip_firstStamp`/
    // `tooltip_day2`/`tutorial_night`) и `NadeNade` живут здесь.
    let mut tips = Tips::default();
    // последняя цель наведения (`TooltipCaller.OnPointerEnter` — фронт, `Show`)
    let mut last_hover_key: Option<(String, f32, f32)> = None;
    // `NEEDY_TIP_LOG`: последнее, что показывали (только для журнала)
    let mut tip_log = String::new();
    // `Scenario_loop1_day1_day`: после выбора опции `StartStamp()` — событие ждёт стикер игрока
    // (`OnChangeHistory` → `ShowTutorial(tooltip_day2)`), только затем `endEvent()`.
    let mut day1_wait_stamp = false;
    let _ = &mut neta_page;
    let sys_text = needy::master::system_text_cached();
    let titles = needy::windows::app_data();
    let mut hits = scene::shortcuts_ex(&roots, start_open);
    let mut g = Game::new();
    let mut runner = Runner::new();
    // `WindowManager.events` на начало кадра: `NewWindow`/`Touched` после `ShowTutorial` гасят туториал
    let mut win_events = g.windows.events;
    let mut status_line = String::new();
    // Короткое сообщение игроку: почему клик по действию ничего не сделал (`Game::action_block`).
    let mut toast: Option<(String, f64)> = None;
    let mut script: Vec<String> = std::env::var("NEEDY_SCRIPT").map(|v| v.split(',').map(|x| x.to_string()).collect()).unwrap_or_default();
    script.reverse();
    // стенд: `hover:<x>,<y>` — «навести» курсор на холсте (для снимков подсказок, мышь так не двигается)
    let mut hover_at: Option<(f32, f32)> = None;
    // стенд: `cursor:at:<x>;<y>` / `NEEDY_CURSOR_AT` — нарисовать курсор в точке холста (снимки курсора)
    let mut cursor_at: Option<(f32, f32)> = env_cursor_at();
    // `CursorManager.MoveCursorToCenter` при показе экрана входа: первый кадр курсор в центре
    let mut boot_center = 0u8;
    let mut boot_cursor_shown = false;
    if std::env::var("NEEDY_MIDOKU").is_ok() { g.midokumushi = 1; g.midoku_tweet(); }
    if let Ok(c) = std::env::var("NEEDY_LOVE_COUNT") { if let Ok(c) = c.parse() { g.status.set(StatusType::MadeLoveCounter, c); } }
    if let Ok(t) = std::env::var("NEEDY_TRAUMA") { g.trauma = t.parse().ok(); }
    let mut env_events: Vec<String> = std::env::var("NEEDY_EVENT").map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    if std::env::var("NEEDY_CHIPS").is_ok() { for a in neta::ALPHAS.iter().take(4) { g.neta.got_alpha.insert((a, 1)); } }
    if let Ok(d) = std::env::var("NEEDY_DAY") { if let Ok(d) = d.parse() { g.status.set(StatusType::DayIndex, d); last_day = d; } }
    if let Ok(d) = std::env::var("NEEDY_PART") { if let Ok(d) = d.parse() { g.status.set(StatusType::DayPart, d); } }
    // стенд: `NEEDY_HORROR=1` — включить `EventManager.isHorror` без прохождения дней 25–26
    if std::env::var("NEEDY_HORROR").is_ok() { g.flags.is_horror = true; }
    // стенд `GoOut`: `Odekake.Awake` (`isTodayGangimari` + использованная плашка `Kaidan` 5)
    if std::env::var("NEEDY_GANGIMARI").is_ok() { g.status.is_today_gangimari = true; }
    if std::env::var("NEEDY_KAIDAN5").is_ok() { g.neta.used_alpha.insert(("Kaidan", 5)); }
    // стенд снимков: NEEDY_STAT="Stress:90,Love:0" — изменить статы для проверки графиков
    if let Ok(s) = std::env::var("NEEDY_STAT") {
        for p in s.split(',') { if let Some((n, v)) = p.split_once(':') { if let (Some(ty), Ok(v)) = (StatusType::from_name(n.trim()), v.trim().parse()) { g.status.set(ty, v); } } }
    }
    // `GraphManager.history`: снимки `currentValue / maxValue` раз в 2 с (`UpdateGraph`)
    let mut graph_hist = scene::GraphHistory::new();
    let mut graph_tick = 0.0f32;
    let mut last_click = String::new();
    let mut auto_open: Option<String> = std::env::var("NEEDY_APP").ok();
    let mut forced_click: Option<String> = None;
    let _ = &mut forced_click;
    let shot = std::env::var("NEEDY_SHOT").ok();
    let shot_frame: u64 = std::env::var("NEEDY_SHOT_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let mut frame = 0u64;
    // стенд производительности: среднее время 30 кадров (`NEEDY_FRAME_LOG=1`)
    let mut frame_t0 = get_time();
    let post_fx: HashMap<&'static str, PostFx> = ["OD", "OD2", "OD3", "Psyche", "Weed", "GoCrazy", "Kyouizon", "Bleeding", "SatujinNoise", "SatujinGata", "Anmaku", "Otona", "Noisy", "Invert", "horror", "Yugami", "BloomLight", "Kakusei", "Powapowa", "NetShut", "DayPassingNoise", "PoemNoise"]
        .into_iter()
        .filter_map(|k| PostFx::new(k).map(|p| (k, p)))
        .collect();
    // загрузка: BIOS → заставка → вход (предупреждение → слот → день) из сцены `BiosToLoad`
    let settings_path = std::path::PathBuf::from("settings.json");
    let mut settings = needy::settings::Settings::load(&settings_path).unwrap_or_default();
    audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
    needy::settings::select_lang(settings.lang());
    apply_font(settings.lang());
    // язык, под которым построены кэшированные подписи (`list`/ярлыки/меню): при смене пересобираем,
    // как `Settings.CurrentLanguage.Subscribe` в оригинале
    let mut shell_lang = needy::settings::current_lang();
    // стенд снимков: `NEEDY_STREAM=<alpha>:<level>` или готовое имя сценария (`Haishin_Day0`)
    if let Ok(v) = std::env::var("NEEDY_STREAM") {
        let (name, alpha, level) = match v.split_once(':') {
            Some((a, lv)) => (format!("Netatip_{a}_Level{}", lv.parse::<i32>().unwrap_or(1)), a.to_string(), lv.parse::<i32>().unwrap_or(1)),
            None => (v.clone(), String::new(), 1),
        };
        if let Some(mut sess) = live::Session::new_lang(&name, &live_all, &ten_t, &alpha, level, needy::settings::current_lang()) {
            // `LiveComment.sakujo`: в хоррор-день 29 удаление запрещено (как в `startCast`)
            sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
            sess.set_speed(settings.haishin_speed);
            sess.init_watcher(g.status.get(StatusType::Follower));
            sess.update_detail(&mut roll);
            live_title = sess.title.clone();
            live_next_at = 0.0;
            live_s = Some(sess);
            // `Live.Awake` → `Live.setSpeed` (`SE_piporo`) и `Action_HaishinStart.startCast`:
            // стенд эмулирует начало стрима, поэтому основной трек должен звучать и без рекламы банка
            want_se.push("SE_piporo".into());
            want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
            // стенд показывает стрим как `startCast`: лишние окна закрыты, JINE свёрнута
            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            g.windows.new_window("Broadcast", false);
            g.windows.uncloseable("Broadcast");
            g.windows.unmovable("Broadcast");
        }
    }
    // язык выбран — подписи ярлыков (`Shortcut.AddLabel` из `systemtext`) строятся заново
    list = scene::draw_list_ex(&roots, Some(&only), start_open);
    let (mut boot_menu, boot_info) = needy::boot::start(&settings, std::path::Path::new("saves"));
    let boot_slots = needy::boot::Slots::new(std::path::Path::new("saves"));
    let mut boot_stage: u8 = if std::env::var("NEEDY_NOBOOT").is_ok() { 3 } else { std::env::var("NEEDY_BOOT_STAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0) };
    let show_hud = std::env::var("NEEDY_HUD").is_ok();
    let mut fx_queue: Vec<(u64, needy::actionfx::Fx)> = vec![];
    // кадр, до которого событие без диалога ещё проигрывает `event_ops` (`wait`/`jine`): `finish()`/`event_meta.next`
    // нельзя применять раньше последнего эффекта (хоррор-день 27: `timePassing(2)` до `Action_HaishinStart`)
    let mut event_hold_until: u64 = 0;
    // `EndingHappyUraUra` (окно `Uratter`): подсказка, последовательность твитов, запрос на подписку
    let mut uraura_view: Option<needy::uraura::View> = None;
    let mut uraura_error = false;
    let mut uraura_osimai = false;
    // `Poem` (`Ending_Megaten` / `Scenario_horror_day4_Afterhaisin`): экран стихотворения
    let mut poem_show: Option<PoemShow> = None;
    let mut poem_queue: std::collections::VecDeque<String> = Default::default();
    // после второй поэмы хоррор-дня 4 идёт `timePassingToNextMorning()`
    let mut poem_morning_pending = false;
    let mut shader_active: Vec<&'static str> = std::env::var("NEEDY_POSTFX")
        .ok()
        .filter(|s| !s.is_empty())
        .and_then(|s| needy::postfx::canonical(&s.to_lowercase()))
        .into_iter()
        .collect();
    let mut shader_w = 1.0f32;
    let mut shader_tween: Option<needy::postfx::Tween> = None;
    let mut shader_fade_out = false;
    let mut result_timer = 0u32;
    // что уже показано в окне `Result` (`PoketterView2D` держит ячейки после `AddHistoryFromQueue`)
    let mut result_view: Vec<(String, bool)> = vec![];
    // ответы очереди, выбранные при `AddQueueWithKusoreps` (иначе `Result` показывал бы твиты без них)
    let mut result_reps: HashMap<(String, bool), Vec<String>> = HashMap::new();
    // счётчики RT/Fav очереди (`TweetData` считается один раз при постановке в очередь, как в оригинале)
    let mut result_buzz: HashMap<(String, bool), (i32, i32)> = HashMap::new();
    let mut daypass: Option<(i32, i32, i32, f32, bool)> = None;
    // вес Volume `Noise` текущего кадра заставки: применяется в конце кадра, вместе с постэффектами
    let mut daypass_noise: f32;
    // `DayPassing2D.yearsPass` (заставка «годы»): (день до скачка, время старта, `isBackObi`)
    let mut yearspass: Option<(i32, f32, bool)> = std::env::var("NEEDY_YEARS").ok().map(|v| (g.status.get(StatusType::DayIndex) - 1, 0.0, v != "0"));
    if yearspass.is_some() { want_se.push(needy::daypass::SE_YEARS.into()); }
    let mut basic_opened = false;
    // следующее открытие сцены — загрузка сохранения (`EventManager.Load`), а не новая игра:
    // `WindowManager.CleanOnLoad` закрывает прошлые окна перед `OpenBasicWindow`
    let mut load_entry = false;
    // только что загрузили сохранение: `EventManager.Load` не вызывает `FetchDayEvent`/`FetchNightEvent`
    // и не играет заставку дня. Флаг гасит их один кадр, пока `last_day`/`last_part` догоняют статусы.
    let mut just_loaded = false;
    let mut boot_frames = 0u32;
    let mut drag: Option<(String, f32, f32)> = None;
    // растяжение окна за край/угол: (приложение, схваченные края, курсор в начале, исходная геометрия x/y/w/h, 2D?)
    let mut resize: Option<(String, needy::windows::Edge, (f32, f32), (f32, f32, f32, f32), bool)> = None;
    let mut boot_slot = 1u32;
    let mut last_saved_day = -1;
    let mut boot_dm: Option<needy::boot::DayMenu> = None;
    let mut boot_dd_open = false;
    // прокрутка списка `TMP_Dropdown` (30 дней не влезают в экран)
    let mut boot_dd_scroll = 0.0f32;
    // `Boot.showWelcome` перед стартом игры: (действие, кадр старта, новая игра?)
    let mut welcome: Option<(needy::boot::Action, u64, bool)> = None;
    let mut boot_win = needy::windows::Windows::new();
    let mut img_new: Vec<String> = vec![];
    let mut video: Option<needy::video::Video> = None;
    let mut video_inside = false;
    let mut video_tex = Texture2D::empty();
    let mut mh = Manual { now: -1, ..Default::default() };
    let mut pic_scroll = 0.0f32;
    // стенд «マイピクチャ»: сразу открытая папка (`NEEDY_PICS_OPEN=n`)
    let mut pic_open: Option<usize> = std::env::var("NEEDY_PICS_OPEN").ok().and_then(|v| v.parse().ok());
    let mut viewer: Option<String> = None;
    let mut cp: Option<Cp> = None;
    // `ControllPanelView`: `SE_per` на изменение ползунка звука, `ThrottleFrame(100)`
    let mut cp_se_preview = 0u64;
    // перетаскивание ползунка громкости: (какой, прямоугольник слайдера) — `OnValueChanged` каждый кадр
    let mut cp_drag: Option<(String, SRect)> = None;
    let mut boot_sound_stage = 255u8;
    let mut boot_script: Vec<String> = std::env::var("NEEDY_BOOT_SCRIPT").map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    boot_script.reverse();
    let mut res_applied = false;
    loop {
        clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
        // настройки закрыты — не держим в памяти шрифты чужих языков (лениво грузятся при открытии панели)
        if !g.windows.is_app_open("ControlPanel") { retain_current_font(); }
        if !res_applied && frame > 2 { res_applied = true; apply_resolution(&settings.resolution); }
        // язык текстов уведомлений (`Settings.CurrentLanguage`) — до выполнения действий кадра
        g.notifications.lang = Some(needy::settings::current_lang());
        if boot_stage < 3 {
            let k = (screen_width() / CANVAS_W).min(screen_height() / CANVAS_H);
            boot_frames += 1;
            let mut roots_b = scene::bios_scene();
            let mut click_b: Option<(f32, f32)> = None;
            if is_mouse_button_pressed(MouseButton::Left) { let (mx, my) = mouse_position(); click_b = Some((mx / k, CANVAS_H - my / k)); }            let only = ["Bios", "Splash", "Login"][boot_stage as usize];
            // `Boot.Start`: `NSO.SetActive(CurrentLanguage == EN)` — лого «Needy Streamer Overload» только для английского
            scene::set_active(&mut roots_b, "nso", needy::settings::current_lang() == needy::stream::Lang::En);
            // `splashSequence`: появление 2.2 с, пауза 7 с, исчезновение 0.2 с (`Splash.DOFade`)
            let bt = boot_frames as f32 / 60.0;
            let splash_a = if boot_stage == 1 {
                if bt < 2.2 { bt / 2.2 } else if bt > 9.2 { ((9.4 - bt) / 0.2).max(0.0) } else { 1.0 }
            } else { 1.0 };
            scene::set_alpha(&mut roots_b, "Splash", splash_a);
            scene::set_alpha(&mut roots_b, "Login", 1.0);
            if boot_stage == 2 {
                scene::set_active(&mut roots_b, "Login", true);
                scene::set_active(&mut roots_b, "WindowParent", false); // окна панели управления/подсказки открывает только пользователь
                let (c, u, d, w) = if welcome.is_some() {
                    (false, false, false, true)
                } else {
                    match boot_menu.screen {
                        needy::boot::Screen::Caution => (true, false, false, false),
                        needy::boot::Screen::ChooseUser => (false, true, false, false),
                        needy::boot::Screen::ChooseDay { .. } => (false, false, true, false),
                        _ => (false, false, false, true),
                    }
                };
                for (n, on) in [("Caution", c), ("ChooseUser", u), ("ChooseDay", d), ("Welcome", w)] { scene::set_active(&mut roots_b, n, on); scene::set_alpha(&mut roots_b, n, 1.0); }
            }
            // звуки загрузки (`boot_timeline`): писк и HDD в BIOS, затем звук заставки
            if boot_sound_stage != boot_stage { boot_sound_stage = boot_stage; boot_frames = 0; match boot_stage {
                // `Boot.Awake`/`biosSequence.OnStart`: StopAll перед писком
                0 => { audio.stop_all(); audio.se(needy::audio::BOOT_SE_PIKO).await }
                1 => audio.se(needy::audio::BOOT_SE_BOOT).await,
                // `Boot.waitAccept`: `StopByType(SE_Boot)`, предупреждение и музыка экрана входа
                // (`Boot.cs: PlayBgmById("BGM_OP_PV")` — `isLoop` по умолчанию `true`)
                _ => { audio.stop_by_type(needy::audio::BOOT_SE_BOOT); audio.se(needy::audio::BOOT_SE_CAUTION).await; audio.bgm(needy::audio::BOOT_BGM_PV, true).await; }
            } }
            if boot_stage == 0 && boot_frames == 84 { audio.se(needy::audio::BOOT_SE_HDD).await; }
            let mut list_b = scene::draw_list(&roots_b, Some(only));
            // `Boot.SetCaution`: заголовок, текст и кнопки предупреждения — из `systemtext` на языке игрока
            for it in list_b.iter_mut() {
                if let Kind::Text { text, .. } = &mut it.kind {
                    let p = it.path.as_str();
                    let id = if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP) (1)") { Some("System_caution") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/Text (TMP)") { Some("System_caution_title") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/OK/ButtonText") { Some("Dialog_OK") }
                        else if p.ends_with("/Caution/WindowBase/Nakami/Cancel/ButtonText") { Some("Dialog_Cancell") }
                        else { None };
                    if let Some(id) = id { if let Some(t) = scene::sys_text(id) { *text = t; } }
                }
            }
            if let (2, Some(dm), needy::boot::Screen::ChooseDay { slot }) = (boot_stage, boot_dm.as_ref(), boot_menu.screen) {
                // `Boot.WaitChooseDay`: Back = «◀», _Hyouji = «DataN», кнопка — `Start_Menu_Continue/Newgame00/01`
                for it in list_b.iter_mut() {
                    if let Kind::Text { text, .. } = &mut it.kind {
                        if it.path.ends_with("/datachosen/Text (TMP)") { *text = format!("Data{slot}"); }
                        if it.path.ends_with("/ChooseDay/Back") { *text = "◀".into(); }
                        if it.path.ends_with("/kettei/ButtonText") { if let Some(t) = scene::sys_text(dm.start_label) { *text = t; } }
                    }
                    // `DataIcon.sprite = ten/ame` (`Boot.ame`/`Boot.ten`): у слота с сохранением Аме, у пустого — иконка Аме-заглушки
                    if it.path.ends_with("/datachosen/Image") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: if dm.new_account_button { "icon_cho.png".into() } else { "icon_ame.png".into() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }
                // `NewAccount.gameObject.SetActive(has_game)`; `Data0` — только когда открыты все концовки
                scene::set_active(&mut roots_b, "tensei", dm.new_account_button);
            }
            if boot_stage == 2 {
                scene::set_active(&mut roots_b, "data0", boot_info.data0_visible);
                // иконки слотов `ChooseUser`: есть `DataN_Day1` → ten, иначе ame (`Boot.WaitChooseUser`)
                let slots = needy::boot::Slots::new(std::path::Path::new("saves"));
                for it in list_b.iter_mut() {
                    let p = it.path.as_str();
                    let slot = if p.contains("/ChooseUser/data1/") { Some(1) } else if p.contains("/ChooseUser/data2/") { Some(2) } else if p.contains("/ChooseUser/data3/") { Some(3) } else { None };
                    if let Some(n) = slot {
                        if p.ends_with("/Image") {
                            if let Kind::Image { sprite, .. } = &mut it.kind {
                                let ten = slots.exists(n, 1);
                                *sprite = Some(scene::SpriteRef { png: if ten { "icon_cho.png".into() } else { "icon_ame.png".into() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                            }
                        }
                    }
                }
            }
            // `Boot.BootOS`: для английского заставка `enBoot` (`bg_boot_en.png`), иначе префабная
            if boot_stage == 1 && needy::settings::current_lang() == needy::stream::Lang::En {
                for it in list_b.iter_mut() {
                    if it.path.ends_with("/Splash") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: "bg_boot_en.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }
            }
            for it in &list_b { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }
            // `Boot.showWelcome`: текст `Window_Welcome`, иконка Аме/Тё и анимация DOScale при новой игре
            if let Some((_, t0, new_game)) = welcome {
                let t = (frame.saturating_sub(t0)) as f32 / 60.0;
                scene::set_active(&mut roots_b, "Welcome", true);
                if let Some(txt) = scene::sys_text("Window_Welcome") {
                    for it in list_b.iter_mut() {
                        if it.path.ends_with("/Welcome/Text (TMP)") { if let Kind::Text { text, .. } = &mut it.kind { *text = txt.clone(); } }
                    }
                }
                let (icon, sx, sy) = if !new_game {
                    ("icon_cho.png", 2.0, 2.0)
                } else if t < 0.2 {
                    ("icon_ame.png", 1.0 - t / 0.2, 1.0 + t / 0.2)
                } else {
                    ("icon_cho.png", 2.0 * ((t - 0.2) / 0.2).min(1.0), 2.0)
                };
                scene::set_scale(&mut roots_b, "data", sx, sy);
                for it in list_b.iter_mut() {
                    if it.path.ends_with("/Welcome/data/Image") {
                        if let Kind::Image { sprite, .. } = &mut it.kind {
                            *sprite = Some(scene::SpriteRef { png: icon.into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                        }
                    }
                }
            }
            draw_items(&list_b, &tex, k);
            if let (2, Some(dm), Some(r)) = (boot_stage, boot_dm.as_ref(), list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect)) {
                text(&format!("DAY {}", dm.chosen), (r.x + 14.0) * k, (CANVAS_H - r.y - r.h * 0.35) * k, 26.0 * k, Color::new(0.3, 0.14, 0.8, 1.0));
                if boot_dd_open {
                    // `TMP_Dropdown` → `Template/Viewport/Content` со `ScrollRect`: строки `Item` по 48 px,
                    // в кадре не больше 8; колесо листает `Content` под кнопкой.
                    let rows = dd_visible_rows(dm.days.len());
                    let max_scroll = dd_max_scroll(dm.days.len());
                    let list = dd_list_rect(r, dm.days.len());
                    let (mx, my) = mouse_position();
                    let pt = (mx / k, CANVAS_H - my / k);
                    let over = pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= list.y && pt.1 <= r.y + r.h;
                    if over {
                        boot_dd_scroll = (boot_dd_scroll - mouse_wheel().1 * DD_ROW_H * 2.0).clamp(0.0, max_scroll);
                    }
                    boot_dd_scroll = boot_dd_scroll.clamp(0.0, max_scroll);
                    let start = dd_start(boot_dd_scroll, dm.days.len());
                    for (i, d) in dm.days.iter().enumerate().skip(start).take(rows) {
                        let rr = dd_row_rect(r, i - start);
                        let sel = *d == dm.chosen;
                        draw_rectangle(rr.x * k, (CANVAS_H - rr.y - rr.h) * k, rr.w * k, rr.h * k, if sel { Color::new(0.85, 0.75, 1.0, 1.0) } else { Color::new(0.97, 0.9, 1.0, 1.0) });
                        draw_rectangle_lines(rr.x * k, (CANVAS_H - rr.y - rr.h) * k, rr.w * k, rr.h * k, 2.0, Color::new(0.3, 0.14, 0.8, 1.0));
                        text(&format!("DAY {d}"), (rr.x + 14.0) * k, (CANVAS_H - rr.y - rr.h * 0.35) * k, 26.0 * k, Color::new(0.3, 0.14, 0.8, 1.0));
                    }
                }
            }
            // окна экрана входа (настройки, «マイピクチャ», ручной стрим) поверх сцены `Login`
            let mut boot_hits: Vec<scene::ActionHit> = vec![];
            let mut boot_rects: Vec<SRect> = vec![];
            if boot_stage == 2 {
                let wl: Vec<(String, f32, f32, f32, f32, Option<String>)> = boot_win.list().iter().filter(|w| w.state != State::Minimized).map(|w| (w.app.clone(), w.x, w.y, w.w, w.h, w.tag.clone())).collect();
                for (app, x, y, w, h, _tag) in &wl {
                    let rect = SRect { x: 242.0 + x, y: y - h, w: *w, h: *h };
                    let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
                    if app == "ControlPanel" && cp.is_none() { cp = Some(Cp::from(&settings)); }
                    let pnl = (app == "ControlPanel").then(|| cp.as_ref().map(|c| scene::PanelView { bgm: c.bgm, se: c.se, lang: c.lang, res: c.res })).flatten();
                    if app == "MyPicture" { pic_scroll = (pic_scroll - mouse_wheel().1 * 40.0).max(0.0); }
                    let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
                    if app == "ManualHaishin" {
                        // `TextInputItem`: ввод в выбранную строку, ↑/↓ — выбор строки, Enter — новая строка,
                        // Delete/Backspace на пустой строке — удалить её (`Live_gen.Start`).
                        while let Some(c) = get_char_pressed() { if !c.is_control() { mh.text_mut().push(c); } }
                        if is_key_pressed(KeyCode::Backspace) { if mh.text_mut().pop().is_none() { mh.delete_item(); } }
                        if is_key_pressed(KeyCode::Delete) { mh.delete_item(); }
                        if is_key_pressed(KeyCode::Up) { mh.act("mh:up", frame); }
                        if is_key_pressed(KeyCode::Down) { mh.act("mh:down", frame); }
                        if is_key_pressed(KeyCode::Enter) { mh.act("mh:enter", frame); }
                    }
                    let mhv = (app == "ManualHaishin").then(|| mh.view(frame, &clips));
                    let (mut items, mut hits) = scene::window_layout_dyn(&prefabs, app, &title, rect, &|_| None, &scene::Dyn { panel: pnl.as_ref(), pics: pcv.as_ref(), manual: mhv.as_ref(), ..Default::default() });
            localize_dialog(app, &mut items);
                    lastend_buttons(app, &mut items, &mut hits);
                    for h in hits.iter_mut() { if h.action.starts_with("win:") { h.action = format!("{}:{app}", h.action); } }
                    for it in &items { if let Some(sp) = it.sprite() { ensure_tex(&mut tex, &sp.png).await; } }
                    draw_items(&items, &tex, k);
                    boot_hits = hits;
                    boot_rects.push(rect);
                }
            }
            // галерея концовок (`ShowEnds`): блоки 32×40 в горизонтальной раскладке `endingparent` (отступ 8, по центру),
            // пройденные белые, остальные синие; название и «jisseki» показываются подсказкой при наведении
            let mut boot_gal_hover = false;
            if boot_stage == 2 && matches!(boot_menu.screen, needy::boot::Screen::ChooseUser) {
                let gal = needy::boot::ending_gallery(&settings, &needy::master::ending(), needy::settings::current_lang());
                let strip = SRect { x: 242.0, y: 6.0, w: 1436.0, h: 124.0 };
                let lay = scene::Layout { vertical: false, pad: [0.0; 4], spacing: 8.0, align: 4, control_w: false, control_h: false, expand_w: false, expand_h: false };
                let slots = scene::layout_slots(&lay, strip, &vec![[32.0, 40.0]; gal.len()]);
                let (mx, my) = mouse_position();
                let mut tip: Option<String> = None;
                for (e, r) in gal.iter().zip(&slots) {
                    let (x, y, w, h) = (r.x * k, (CANVAS_H - r.y - r.h) * k, r.w * k, r.h * k);
                    draw_rectangle(x, y, w, h, if e.achieved { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.09, 0.0, 0.996, 1.0) });
                    if mx >= x && mx <= x + w && my >= y && my <= y + h { tip = Some(format!("{}\n{}", e.name, e.jisseki)); boot_gal_hover = true; }
                }
                if let Some(t) = tip {
                    // ширина подсказки — по реальному шрифту (кириллица шире оценки, иначе текст вылезал за плашку)
                    let msz = (18.0 * k) as u16;
                    let measure = |s: &str| FONT.with(|f| measure_text(s, f.borrow().as_ref(), msz, 1.0).width);
                    let mut lines: Vec<String> = vec![];
                    for (i, para) in t.lines().enumerate() {
                        let w = if i == 0 { 340.0 * k } else { 320.0 * k };
                        lines.extend(wrap_measured(para, w, &measure));
                    }
                    let bw = lines.iter().map(|l| measure(l)).fold(0.0_f32, f32::max) + 16.0;
                    let bh = lines.len() as f32 * 22.0 * k + 10.0 * k;
                    let (bx, by) = ((mx + 12.0).min(screen_width() - bw).max(0.0), (my - bh - 8.0).max(0.0));
                    draw_rectangle(bx, by, bw, bh, Color::new(0.1, 0.0, 0.15, 0.92));
                    for (i, l) in lines.iter().enumerate() { text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE); }
                }
            }
            // клик по элементу: объединение прямоугольников элементов под путём `/name/` (или с именем `name`)
            let area = |name: &str| -> Option<SRect> {
                // кнопка `TMP_Dropdown` 300×60 — сам узел (по нему же рисуется список): зона клика должна
                // совпадать со строками, а не с объединением `Label`/`Arrow`
                if name == "Dropdown" {
                    return list_b.iter().find(|i| i.path.ends_with("/Dropdown")).map(|i| i.rect);
                }
                let mut r: Option<SRect> = None;
                for it in list_b.iter().filter(|i| i.path.ends_with(&format!("/{name}")) || i.path.contains(&format!("/{name}/"))) {
                    r = Some(match r { None => it.rect, Some(a) => {
                        let (x0, y0) = (a.x.min(it.rect.x), a.y.min(it.rect.y));
                        let (x1, y1) = ((a.x + a.w).max(it.rect.x + it.rect.w), (a.y + a.h).max(it.rect.y + it.rect.h));
                        SRect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
                    } });
                }
                r
            };
            let mut pressed: Option<String> = None;
            if boot_frames % 20 == 0 { if let Some(st) = boot_script.pop() { pressed = Some(st); } }
            if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("at:")) {
                let v: Vec<f32> = p.split([';', 'x']).filter_map(|x| x.trim().parse().ok()).collect();
                if let [x, y] = v[..] { click_b = Some((x, y)); }
            }
            // стенд снимка курсора: `cursor:at:<x>;<y>` — нарисовать курсор в точке холста
            if let Some(p) = pressed.as_deref().and_then(|p| p.strip_prefix("cursor:at:")) {
                if let Some(pt) = parse_canvas_point(p) { cursor_at = Some(pt); }
            }
            // стенд: "cp:bgm@40" / "cp:lang:0" / "cp:ok" вместо клика мышью
            if let (Some(st), Some(c)) = (pressed.as_deref().filter(|p| p.starts_with("cp:")), cp.as_mut()) {
                let (act, v) = st.split_once('@').map_or((st, 0.0), |(a, v)| (a, v.parse().unwrap_or(0.0)));
                match cp_action(act, SRect { x: 0.0, y: 0.0, w: 100.0, h: 1.0 }, v, c) {
                    Some(true) => { settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]); let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se)); boot_win.close_app("ControlPanel"); cp = None; }
                    Some(false) => { audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume)); boot_win.close_app("ControlPanel"); cp = None; }
                    None => {
                        if act == "cp:bgm" || act == "cp:se" {
                            audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                        }
                    }
                }
            }
            if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("mh:")) { mh.act(st, frame); }
            if let Some(st) = pressed.as_deref().filter(|p| p.starts_with("pic:")) {
                if let Some(f) = pic_action(st, &mut pic_open, &mut pic_scroll) { ensure_tex(&mut tex, &format!("pics/{f}.png")).await; viewer = Some(f); }
            }
            let mut click_b = if viewer.is_some() && click_b.is_some() { viewer = None; None } else { click_b };
            if let Some((cx, cy)) = click_b {
                if let Some(h) = boot_hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h) {
                    if let Some(app) = h.action.strip_prefix("win:close:") { boot_win.close_app(app); }
                    else if let Some(app) = h.action.strip_prefix("win:min:") { boot_win.minify_app(app); }
                    else if let Some(app) = h.action.strip_prefix("win:max:") { boot_win.toggle_maximize(app); }
                    else if h.action.starts_with("mh:") { mh.act(&h.action, frame); }
                    else if h.action.starts_with("pic:") {
                        if let Some(f) = pic_action(&h.action, &mut pic_open, &mut pic_scroll) { ensure_tex(&mut tex, &format!("pics/{f}.png")).await; viewer = Some(f); }
                    }
                    else if h.action.starts_with("cp:") {
                        if let Some(c) = cp.as_mut() {
                            match cp_action(&h.action, h.rect, cx, c) {
                                Some(true) => { settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]); let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se)); boot_win.close_app("ControlPanel"); cp = None; }
                                Some(false) => { audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume)); boot_win.close_app("ControlPanel"); cp = None; }
                                None => {
                                    if h.action == "cp:bgm" || h.action == "cp:se" {
                                        audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                                    }
                                }
                            }
                        }
                    }
                    else if h.action == "lastend:cancel" {
                        // `adieuDialog.Close`: окно `LastEnd` закрывается, остаёмся на экране входа
                        boot_win.close_app("LastEnd");
                        boot_win.close_app("sayonalastDialog");
                    }
                    else if h.action == "lastend:ok" {
                        // `adieuDialog.OnSubmit`: `CleanAll`, `saveNumber = 0`, `LoadScene("WindowUITestScene")`
                        boot_win.clean_all();
                        g = Game::new();
                        runner = Runner::new();
                        boot_stage = 3;
                        boot_frames = 0;
                        boot_sound_stage = u8::MAX;
                        last_day = -1;
                        last_part = -1;
                        last_saved_day = -1;
                        // сцена входа новая (`StartOver`), а не загрузка: окна откроет `WindowManager.Start`
                        load_entry = false;
                        basic_opened = false;
                        boot_dm = None;
                        boot_dd_open = false;
                        status_line = "LastEnd: новая игра".into();
                    }
                    click_b = None;
                } else if boot_rects.iter().any(|r| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    click_b = None; // клик по окну не доходит до кнопок под ним
                }
            }
            let hit = |name: &str| -> bool {
                area(name).is_some_and(|r| click_b.is_some_and(|(cx, cy)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h))
            };
            match boot_stage {
                // `Boot.BootOS`: BIOS = 1.4 с (HDD) + 8 с набора текста, заставка = 2.2 + 7 + 0.2 с; клик пропускает (assets загружены)
                0 => if boot_frames > 564 || click_b.is_some() { boot_stage = 1; boot_frames = 0; },
                1 => if boot_frames > 564 || click_b.is_some() { boot_stage = 2; boot_frames = 0; },
                _ => {
                    use needy::boot::{Action, Screen};
                    let is = |n: &str| pressed.as_deref() == Some(n) || hit(n);
                    // кнопки внизу экрана входа (`Shortcut_boot`): настройки, «マイピクチャ», ручной стрим
                    if !matches!(boot_menu.screen, Screen::Caution) {
                        for (btn, app) in [("button_setting", "ControlPanel"), ("button_picture", "MyPicture"), ("button_livestream_generator", "ManualHaishin")] {
                            // `Live_gen.Start`: `StopBgm()` при открытии ручного стрим-генератора
                            if is(btn) { if app == "ManualHaishin" { audio.stop(); } boot_win.new_window(app, false); }
                        }
                    }
                    let mut act: Option<Action> = None;
                    match boot_menu.screen {
                        Screen::Caution => {
                            // `Boot.WaitChooseUser`/`Cancel`: SE_piporo на подтверждении и на выходе
                            // `Boot.WaitChooseUser`: `StopByType(SE_BIOS_HDD)` и `SE_piporo`
                            if is("OK") { audio.stop_by_type(needy::audio::BOOT_SE_HDD); audio.se("SE_piporo").await; boot_menu.accept(); }
                            if is("Cancel") { audio.se("SE_piporo").await; act = boot_menu.cancel(); }
                        }
                        Screen::ChooseUser => {
                            // `Shortcut` на `ChooseUser/data0` (`MainPanel/liveend` в игре): выход в титул
                            if is("data0") && boot_info.data0_visible {
                                boot_win.new_window("LastEnd", false);
                            }
                            for slot in 1..=3u32 { if is(&format!("data{slot}")) { boot_dm = boot_menu.choose_slot(slot); } }
                        }
                        Screen::ChooseDay { .. } => {
                            let mut dd_used = false;
                            // `TMP_Dropdown` выбора дня: клик открывает список «DAY n» (30..2, затем Day1), клик по пункту выбирает его
                            if let (Some(dm), Some(r)) = (boot_dm.as_ref(), area("Dropdown")) {
                                if boot_dd_open {
                                    if let Some(pt) = click_b {
                                        if let Some(d) = dd_day_at(&dm.days, boot_dd_scroll, r, pt) { boot_dm = boot_menu.choose_day(d); }
                                        boot_dd_open = false;
                                        boot_dd_scroll = 0.0;
                                        dd_used = true;
                                    }
                                } else if is("Dropdown") {
                                    // список открывается и с одним днём (в оригинале TMP_Dropdown показывает все свои OptionData);
                                    // `TMP_Dropdown.Show` подводит прокрутку к выбранному дню
                                    boot_dd_open = true;
                                    let idx = dm.days.iter().position(|d| *d == dm.chosen).unwrap_or(0);
                                    boot_dd_scroll = dd_scroll_to_show(idx, dm.days.len());
                                }
                            }
                            if !dd_used && is("kettei") { act = boot_menu.press_start(); }
                            // `Boot.press_new_account`: «アカ転生» / «Завести новую учетку» поверх сохранения
                            if !dd_used && is("tensei") { act = boot_menu.press_new_account(); }
                            if !dd_used && is("Back") { boot_menu.back(); boot_dd_open = false; }
                        }
                        _ => {}
                    }
                    match act {
                        // `Boot.StartGame`/`Resume`: сначала `showWelcome` (текст, иконка, анимация), потом загрузка
                        Some(a @ Action::NewGame { .. }) | Some(a @ Action::Resume { .. }) => {
                            audio.stop();
                            audio.se("SE_command_execute").await;
                            let new_game = matches!(a, Action::NewGame { .. });
                            welcome = Some((a, frame, new_game));
                        }
                        Some(Action::Quit) => break,
                        None => {}
                    }
                }
            }
            // `showWelcome` держится `0.4 с` анимации + `Constants.FAST` (1100 мс), затем старт игры
            if let Some((a, t0, _)) = welcome.clone() {
                if frame.saturating_sub(t0) > 90 {
                    welcome = None;
                    match a {
                        Action::NewGame { slot } => {
                            boot_slot = slot;
                            load_entry = false;
                            // `StartOver`: сцена стартует с пустым `WindowManager`, автосейв дня 1 ещё не сделан
                            basic_opened = false;
                            last_saved_day = -1;
                            boot_stage = 3;
                        }
                        Action::Resume { slot, file } => {
                            boot_slot = slot;
                            if let Ok(loaded) = boot_slots.load_file(&file) { g = loaded; }
                            // `EventManager.Load`: без повторного `FetchDayEvent`/заставки дня
                            just_loaded = true;
                            // `Settings.isBackToLoad`: после загрузки Save(day) не перезаписывает слот
                            last_saved_day = g.status.get(StatusType::DayIndex);
                            if slot == 0 { g.flags.now_ending = true; g.flags.ending_completed = true; g.flags.now_ending_name = Some("Completed".into()); }
                            // `EventManager.Load` открывает окна заново, даже если в этом процессе игра уже шла
                            load_entry = true;
                            basic_opened = false;
                            boot_stage = 3;
                        }
                        _ => {}
                    }
                }
            }
            if let Some(f) = &viewer { draw_viewer(&tex, f); }
            // курсор `CursorManager`: `Boot.Start` скрывает его (`SetCursorShowHide(false)`) до экрана входа,
            // на входе показывает и ставит в центр (`MoveCursorToCenter`); дальше — под мышью.
            if boot_stage >= 2 && welcome.is_none() {
                if !boot_cursor_shown { boot_cursor_shown = true; boot_center = 1; }
                let pt = cursor_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); (mx / k, CANVAS_H - my / k) });
                let inside = |r: SRect| pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= r.y && pt.1 <= r.y + r.h;
                let mut over_click = boot_hits.iter().any(|h| inside(h.rect));
                for n in ["OK", "Cancel", "data1", "data2", "data3", "Dropdown", "kettei", "Back", "button_setting", "button_picture", "button_livestream_generator"] {
                    if area(n).is_some_and(inside) { over_click = true; }
                }
                over_click |= boot_gal_hover;
                let kind = cursor::pick(cursor::Hover { over_clickable: over_click, edge: None, waiting: false, denied: false });
                // `MoveCursorToCenter`: первый кадр экрана входа курсор в центре холста
                let at = if boot_center > 0 { boot_center -= 1; (CANVAS_W * 0.5 * k, CANVAS_H * 0.5 * k) } else { (pt.0 * k, (CANVAS_H - pt.1) * k) };
                if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} click={over_click}"); }
                draw_cursor(&cursor_tex, kind, at);
            }
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }
        // `EndingOmake` (`ChooseZip.unity`): галерея ZIP-папок и фан-артов после концовки
        if let Some(om) = omake.as_mut() {
            let k = (screen_width() / CANVAS_W).min(screen_height() / CANVAS_H);
            // `startOpen`: картинки появляются по одной, `SE_tweet_load` каждые 120 мс, затем `OpenZip`
            if let Some(z) = om.open {
                let pics = scene::omake_pics(z);
                if om.revealed < pics.len() {
                    if get_time() >= om.next_reveal {
                        om.revealed += 1;
                        om.next_reveal = get_time() + 0.12;
                        audio.se("SE_tweet_load").await;
                    }
                } else if !om.finished_open {
                    om.finished_open = true;
                    om.show_continue = true;
                    if !settings.unlocked_zip.contains(&(z as i32)) { settings.unlocked_zip.push(z as i32); }
                    for (_, f) in &pics { settings.add_image(f); }
                    let _ = settings.save(&settings_path);
                }
            }
            let (items, hits) = scene::omake_items(&prefabs, om.open, om.revealed, om.show_continue, &settings.unlocked_zip);
            ensure_item_tex(&items, &mut tex).await;
            draw_items(&items, &tex, k);
            let (mx, my) = mouse_position();
            // стендовый курсор (`NEEDY_CURSOR_AT`) важнее мыши — по нему делаются снимки
            let mut pt = cursor_at.unwrap_or_else(|| (mx / k, CANVAS_H - my / k));
            let mut clicked = is_mouse_button_pressed(MouseButton::Left) && !stand_ui;
            // стенд: `NEEDY_OMAKE_CLICK=x;y` на 10-м кадре и `NEEDY_OMAKE_CLICK2` на 150-м
            if (frame == 10 && std::env::var("NEEDY_OMAKE_CLICK").is_ok()) || (frame == 150 && std::env::var("NEEDY_OMAKE_CLICK2").is_ok()) {
                let v = if frame == 10 { std::env::var("NEEDY_OMAKE_CLICK").unwrap_or_default() } else { std::env::var("NEEDY_OMAKE_CLICK2").unwrap_or_default() };
                if let Some(p) = parse_canvas_point(&v) { pt = p; clicked = true; }
            }
            if let Some(file) = viewer.clone() {
                // `MyPictureContentView` клик → `ImageViewer` (полноэкранный просмотр)
                ensure_tex(&mut tex, &format!("pics/{file}.png")).await;
                draw_viewer(&tex, &file);
                if clicked { viewer = None; }
            } else if clicked {
                let hit = hits.iter().rev().find(|h| pt.0 >= h.rect.x && pt.0 <= h.rect.x + h.rect.w && pt.1 >= h.rect.y && pt.1 <= h.rect.y + h.rect.h).map(|h| h.action.clone());
                if let Some(act) = hit {
                    if let Some(n) = act.strip_prefix("omake:zip:").and_then(|v| v.parse::<usize>().ok()) {
                        // `startOpen`: `SE_piporo`, показать `open`, подпись номера
                        audio.se("SE_piporo").await;
                        om.open = Some(n);
                        om.revealed = 0;
                        om.next_reveal = get_time();
                        om.show_continue = false;
                        om.finished_open = false;
                    } else if let Some(f) = act.strip_prefix("omake:pic:") {
                        viewer = Some(f.to_string());
                    } else if act == "omake:continue" {
                        // `_continue` → `SceneManager.LoadScene("BiosToLoad")`
                        g = Game::new();
                        runner = Runner::new();
                        ending_q.clear();
                        playback = None;
                        omake = None;
                        needy = None;
                        needy_prompt = None;
                        live_s = None;
                        timeline = needy::poketter::Timeline::default();
                        jine_msgs.clear();
                        jine_opts.clear();
                        tekitou = needy::jine::Tekitouhenji::new();
                        poke_state.clear();
                        poke_feeds.clear();
                        poke_fresh.clear();
                        daypass = None;
                        last_day = -1;
                        last_part = -1;
                        result_view.clear();
                        result_reps.clear();
                        start_open = false;
                        boot_menu = needy::boot::start(&settings, std::path::Path::new("saves")).0;
                        boot_dm = None;
                        boot_dd_open = false;
                        boot_stage = 0;
                        boot_frames = 0;
                        boot_sound_stage = u8::MAX;
                        status_line = "галерея: BiosToLoad".into();
                    }
                }
            }
            // `CursorManager`: в `EndingOmake` курсор виден (в отличие от синего экрана `EndingManager`) —
            // спрайт над галереей и полноэкранным просмотром; рука над картинками, папками и «Continue».
            let kind = gallery_cursor(&hits, viewer.is_some(), pt);
            if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} omake"); }
            draw_cursor(&cursor_tex, kind, (pt.0 * k, (CANVAS_H - pt.1) * k));
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }
        // `EndingManager`: синий экран итогов (`CallEnding` → `EndingBlue.prefab`), клик — выход в BIOS
        if let Some(scr) = ending_screen.as_mut() {
            let k = (screen_width() / CANVAS_W).min(screen_height() / CANVAS_H);
            let (items, blocks) = scene::ending_screen_items(&prefabs, &scr.id, &settings.mita_end);
            ensure_item_tex(&items, &mut tex).await;
            draw_items(&items, &tex, k);
            // `TooltipCaller` плиток: название концовки и её «jisseki»
            let (mx, my) = mouse_position();
            let pt = (mx / k, CANVAS_H - my / k);
            if let Some(b) = blocks.iter().find(|b| pt.0 >= b.rect.x && pt.0 <= b.rect.x + b.rect.w && pt.1 >= b.rect.y && pt.1 <= b.rect.y + b.rect.h) {
                let t = needy::master::ending();
                let lang = needy::settings::current_lang();
                let name = needy::endings::title(&t, &b.id, lang).unwrap_or_default();
                let js = t.find(&b.id).map(|r| needy::stream::body_with(r, "Jisseki", lang).to_string()).unwrap_or_default();
                let label = if js.is_empty() || js == "N/A" { name } else { format!("{name}\n{js}") };
                let lines: Vec<&str> = label.lines().collect();
                let bw = lines.iter().map(|l| needy::ui::text_width(l, 18.0)).fold(0.0_f32, f32::max) * k + 16.0;
                let bh = (lines.len() as f32 * 22.0 + 10.0) * k;
                let bx = (mx + 12.0).min(screen_width() - bw).max(0.0);
                let by = (my - bh - 8.0).max(0.0);
                draw_rectangle(bx, by, bw, bh, Color::new(0.0, 0.0, 0.1, 0.92));
                for (i, l) in lines.iter().enumerate() { text(l, bx + 8.0, by + (22.0 + i as f32 * 22.0) * k, 18.0 * k, WHITE); }
            }
            // клик по любому месту (`EndingManager` Button → `OnAnykeyAsync`)
            // первые ~0.4 с клик игнорируется: окно получает фокус и ОС может прислать нажатие
            let stand_click = frame == 30 && std::env::var("NEEDY_ENDING_CLICK").is_ok();
            if (stand_click || (is_mouse_button_pressed(MouseButton::Left) && !stand_ui)) && scr.clicked.is_none() && (stand_click || get_time() - scr.t0 > 0.4) {
                scr.clicked = Some(get_time());
                // `EndingManager.OnAnykeyAsync`: `StopAll()` сразу по клику; экран живёт ещё 1.4 с
                // в отдельной ветке (`continue`), поэтому `want_stop_all` кадра здесь не дошёл бы.
                audio.stop_all();
                if scr.jisatu {
                    // `Ending_Jisatu`: снова `Event_Rentan_Comeback`, день продолжается
                    runner.enqueue("Event_Rentan_Comeback");
                    ending_screen = None;
                    status_line = "концовка-обманка: день продолжается".into();
                }
            } else if let Some(t) = scr.clicked {
                // не-Jisatu: `nowEnding = None`, задержка 1.4 с, затем `LoadScene("BiosToLoad"/"ChooseZip")`
                if get_time() - t > 1.4 {
                    let mut zips: Vec<i32> = settings.unlocked_zip.clone();
                    zips.sort();
                    zips.dedup();
                    if zips.len() < 30 {
                        // `EndingManager.Awake`: не все ZIP открыты → сцена `ChooseZip` (`EndingOmake`)
                        ending_screen = None;
                        omake = Some(OmakeState::new(None));
                        status_line = "галерея: ChooseZip".into();
                    } else {
                    g = Game::new();
                    runner = Runner::new();
                    ending_q.clear();
                    playback = None;
                    ending_screen = None;
                    needy = None;
                    needy_prompt = None;
                    live_s = None;
                    timeline = needy::poketter::Timeline::default();
                    jine_msgs.clear();
                    jine_opts.clear();
                    tekitou = needy::jine::Tekitouhenji::new();
                    poke_state.clear();
                    poke_feeds.clear();
                    poke_fresh.clear();
                    fx_queue.clear();
                    daypass = None;
                    last_day = -1;
                    last_part = -1;
                    result_view.clear();
                    result_reps.clear();
                    start_open = false;
                    boot_menu = needy::boot::start(&settings, std::path::Path::new("saves")).0;
                    boot_dm = None;
                    boot_dd_open = false;
                    boot_stage = 0;
                    boot_frames = 0;
                    boot_sound_stage = u8::MAX;
                    status_line = "концовка: BiosToLoad".into();
                    }
                }
            }
            frame += 1;
            if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
            finish_frame(&mut tex, &audio, clips.len());
            next_frame().await;
            continue;
        }
        let k = (screen_width() / CANVAS_W).min(screen_height() / CANVAS_H);
        // туториал уже висел к началу кадра: если ниже окно откроют/поднимут — `Hide()`
        let tutorial_at_start = tips.tutorial.is_some();
        // `Slider.OnValueChanged`: пока кнопка мыши удерживается на ползунке громкости, значение и звук
        // меняются каждый кадр, а не только в момент нажатия
        if let Some((kind, r)) = cp_drag.clone() {
            if is_mouse_button_down(MouseButton::Left) {
                if let Some(c) = cp.as_mut() {
                    let mx = mouse_position().0 / k;
                    let v = (((mx - r.x) / r.w.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as i32;
                    let changed = if kind == "cp:bgm" { let old = c.bgm; c.bgm = v; old != v } else { let old = c.se; c.se = v; old != v };
                    if changed {
                        audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                        if kind == "cp:se" && frame >= cp_se_preview {
                            want_se.push("SE_per".into());
                            cp_se_preview = frame + 100;
                        }
                    }
                }
            } else {
                cp_drag = None;
            }
        }
        // `CommandManager.hints` меняются после действий/стримов: пересобираем список, чтобы значки `Hint`
        // у ярлыков («Войти», «Досуг», «Сон», «Колесники», «Интернет», «Прогулка») не висели всегда.
        let hints_now: Vec<String> = needy::neta::next_hints(&g.neta, g.status.get(StatusType::Follower)).into_iter().map(|h| h.0).collect();
        if last_hints.as_ref() != Some(&hints_now) {
            last_hints = Some(hints_now);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }
        // `Shortcut.cs` / `EventManager.SetShortcutState(false)`: недоступные ярлыки гаснут
        // (`isEnable: false, 0.2f` в обучающей ночи), как в оригинале — иначе под `LoginShortCut`
        // (та же позиция) остаётся яркая подпись `Live` и текст налезает.
        let want_shortcuts_alpha = if g.shortcuts_enabled { 1.0f32 } else { 0.2f32 };
        if (shortcuts_alpha - want_shortcuts_alpha).abs() > 0.001 {
            shortcuts_alpha = want_shortcuts_alpha;
            scene::set_alpha(&mut roots, "ShortCutParent", shortcuts_alpha);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
            hits = scene::shortcuts_ex(&roots, start_open);
        }
        if let Some(h) = &last_hints {
            apply_sidebar_hints(&mut list, h, g.status.get(StatusType::Yami));
        }
        // `Settings.CurrentLanguage.Subscribe`: смена языка обновляет уже открытые окна и подписи стола
        // (заголовки окон и `sys`-строки считаются на каждом кадре; кэш — ярлыки/меню и тела твитов Poketter)
        if needy::settings::current_lang() != shell_lang {
            shell_lang = needy::settings::current_lang();
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
            hits = scene::shortcuts_ex(&roots, start_open);
            timeline.relocalize(&tweets_t, &krep_t, shell_lang);
        }
        // панель задач: `StartButton.OnLanguageUpdated` и `DayView.UpdateDay` — подписи из `systemtext` на языке игрока, «????» после дня 30
        let day_now_label = g.status.get(StatusType::DayIndex);
        for it in list.iter_mut() {
            if let Kind::Text { text, .. } = &mut it.kind {
                if it.path.ends_with("/Taskbar/StartButton/Text (TMP)") {
                    *text = scene::sys_text("Start_Menu_Open").unwrap_or_else(|| "スタート".into());
                } else if it.path.ends_with("/Taskbar/DayButton/Text (TMP)") {
                    *text = if day_now_label > 30 { "????".into() } else { scene::day_text(day_now_label, false) };
                }
            }
        }
        // `Ending_Meta.startCast`: печать реплик Тен-чан (`DOText` 0.3 с/символ), кнопки
        // `MetaCanvas/Meta/Metacover/Button1|2` и `DOScale(6f, 60f)` у `chotenchanbody`.
        let mut meta_finished = false;
        if let Some(m) = meta.as_mut() {
            m.tick((1.0 / 60.0) * meta_speed);
            if meta_auto && m.waiting_click {
                m.click(1);
            }
            meta_sync_scene(&mut roots, m, 1.0 + 5.0 * (m.elapsed / 60.0).min(1.0));
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
            // плашка `jimaku` (в префабе цвет 0.30/0.14/0.81, спрайт не выгружен) — solid под текстом
            if let Some(idx) = list.iter().position(|i| i.path.ends_with("/jimakuText")) {
                let r = list[idx].rect;
                let text = m.visible_text();
                let tw = text.lines().map(|l| needy::ui::text_width(l, 24.0)).fold(0.0_f32, f32::max) + 28.0;
                let pw = tw.clamp(120.0, r.w);
                let ph = if text.lines().count() > 1 { r.h } else { 44.0 };
                list.insert(idx, scene::Item {
                    path: "meta/jimaku_plate".into(),
                    rect: SRect { x: r.x + (r.w - pw) / 2.0, y: r.y + (r.h - ph) / 2.0, w: pw, h: ph },
                    alpha: 0.9,
                    kind: Kind::Image { sprite: Some(scene::SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 1.0 }), color: [0.3019608, 0.13725491, 0.8117647, 0.8], sliced: false },
                });
            }
            for e in m.take_events() {
                if std::env::var("NEEDY_CUE_LOG").is_ok() {
                    eprintln!("META f={frame} {e}");
                }
            }
            meta_finished = m.finished;
        }
        if meta_finished {
            // `AchievementStatsUpdater.UpdateStats("Ending_Meta")` → `EventManager.CallEnding()`
            if !g.achievements.iter().any(|a| a == "Ending_Meta") {
                g.achievements.push("Ending_Meta".into());
            }
            meta = None;
            want_stop_all = true;
            status_line = "концовка Meta: CallEnding".into();
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("META end → CallEnding");
            }
        }
        // после boot/галереи LRU мог выгрузить текстуры рабочего стола (`FHDbg`, иконки ярлыков):
        // список `list` строится один раз, поэтому перед отрисовкой догружаем всё, чего нет в кеше
        ensure_item_tex(&list, &mut tex).await;
        let split = scene::taskbar_index(&list);
        draw_items(&list[..split], &tex, k);
        if frame == 3 {
            // стенд: `NEEDY_TWEET=Tweet049[,Tweet009]` — сразу положить твиты в ленту;
            // `NEEDY_POKE_REPS=1` — с ответами `pick_kusoreps` (для кадров `ShowKusoReps`)
            if let Ok(v) = std::env::var("NEEDY_TWEET") {
                for t in v.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    let reps = if std::env::var("NEEDY_POKE_REPS").is_ok() {
                        needy::poketter::pick_kusoreps(&kpools, g.status.get(StatusType::Follower), false, true, &mut roll)
                    } else {
                        vec![]
                    };
                    timeline.post(&tweets_t, &krep_t, t, &reps, true, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll);
                }
            }
        }
        // стенд: `NEEDY_ENDING_DIALOG=Normal` — открыть окно `EndingDialog` для текущей концовки
        if frame == 4 {
            if let Ok(v) = std::env::var("NEEDY_ENDING_DIALOG") {
                g.flags.now_ending = true;
                g.flags.now_ending_name = Some(v.trim_start_matches("Ending_").to_string());
                g.windows.new_window("EndingDialog", true);
                g.windows.uncloseable("EndingDialog");
            }
            // стенды рамок: `NEEDY_COMPACT=Asobu,...`, `NEEDY_NOINTERACTIVE=PillPuron_Horror,...`
            if let Ok(v) = std::env::var("NEEDY_COMPACT") {
                for app in v.split(',').filter(|s| !s.is_empty()) { g.windows.new_window_compact(app.trim(), false, false); }
            }
            if let Ok(v) = std::env::var("NEEDY_NOINTERACTIVE") {
                for app in v.split(',').filter(|s| !s.is_empty()) { g.windows.new_window_nointeractive(app.trim()); }
            }
            // стенд `DieOut`: сразу 40 меток «死ね»
            if std::env::var("NEEDY_DIE").is_ok() {
                let now = get_time();
                die_start = Some(now);
                die_next = now;
                die_drawn = 0;
                die_texts.clear();
            }
        }
        if frame == 5 {
            if let Ok(n) = std::env::var("NEEDY_VIDEO") { fx_queue.push((frame, needy::actionfx::Fx::Video(n))); }
            // стенд полного пути `getChip`: `SetJineSeparator`, `ChipGet_{alpha}_{level}`, `ChipGet_Show`
            if let Ok(v) = std::env::var("NEEDY_CHIPGET_EVENT") {
                if let Some((a, l)) = v.split_once(':').and_then(|(a, l)| Some((a.trim().to_string(), l.trim().parse::<i32>().ok()?))) {
                    if needy::neta::discovered_chip(&a, l).is_some() {
                        runner.enqueue("SetJineSeparator");
                        runner.enqueue(&format!("ChipGet_{a}_{l}"));
                        runner.enqueue("ChipGet_Show");
                    }
                }
            }
        }
        // `ShortcutInputManager.ControllerMode.MV_Playing`: Esc во время ролика прерывает песню
        // и возвращает на рабочий стол (а не закрывает игру)
        let mv_shown = video.as_ref().is_some_and(|v| v.w > 400);
        if mv_shown && is_key_pressed(KeyCode::Escape) {
            video = None;
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
            want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
        }

        // `ChipGetCover`: DOTween-последовательность без DOTween — фазы по времени кадра.
        // `EndGet` заканчивает `ChipGet_Show` (`isGetting == false` → `endEvent` в оригинале).
        let chip_now = get_time() as f32;
        if let Some(cg) = chip_get.as_mut() {
            if let Some(se) = cg.update(chip_now) {
                want_se.push(se.into());
            }
            if cg.finished() {
                chip_get = None;
                event_hold_until = 0;
            }
        }
        chip_next_rect = None;
        // окна приложений поверх рабочего стола, снизу вверх по z-порядку
        let result_open = g.windows.is_app_open("Result");
        if !result_open {
            result_view.clear();
            result_reps.clear();
            result_buzz.clear();
            // `PoketterView2D.OnPicked`: `_Waku.localPosition.y = 0` — лента открывается сверху
            poke_state.remove("Result");
        } else {
            for q in &g.tweet_queue {
                if !result_view.iter().any(|(id, om)| id == &q.0 && *om == q.1) {
                    // `PoketterView2D.shootTweetOne` ставит каждую новую ячейку `SetAsFirstSibling`:
                    // в `Result` новые твиты сверху, старые ниже (как в ленте Poketter).
                    result_view.insert(0, q.clone());
                    let reps = needy::poketter::pick_kusoreps(&kpools, g.status.get(StatusType::Follower), false, q.1, &mut roll);
                    result_reps.insert(q.clone(), reps);
                    let buzz = tweets_t.find(&q.0).map(|r| {
                        let (rt, fav) = needy::poketter::buzz_numbers(g.status.get(StatusType::Follower), r.int("BuzzPowerFav") as i32, r.int("BuzzPowerRT") as i32, &mut roll);
                        if q.1 { (rt, fav) } else { (0, 0) }
                    }).unwrap_or((0, 0));
                    result_buzz.insert(q.clone(), buzz);
                }
            }
        }
        // `PoketterView2D.OnPicked`: при открытии лента прокручена к самым новым твитам
        if !g.windows.is_app_open("Poketter") { poke_state.remove("Poketter"); }
        // `TinderView.Start`: колода создаётся заново при каждом открытии окна (`OnChoosed` прячет кнопки,
        // а закрытое окно в оригинале уничтожается). Иначе после одного лайка `chosen` остаётся навсегда:
        // повторный `InternetDeai` невозможен, и следующая подсказка (`Taiken 4`) висит на «Интернет» зря.
        if g.windows.get("Dinder").is_none() { deck = None; }
        let wl: Vec<(String, f32, f32, f32, f32, Option<String>, needy::windows::WinKind)> = g.windows.list().iter().filter(|w| w.state != State::Minimized).map(|w| (w.app.clone(), w.x, w.y, w.w, w.h, w.tag.clone(), w.kind)).collect();
        // кнопки каждого окна отдельно (снизу вверх): клик получает самое верхнее окно под курсором, нижние им перекрыты
        let mut win_hits: Vec<(SRect, Vec<scene::ActionHit>)> = vec![];
        let mut win_rects: Vec<(String, SRect, needy::windows::WinKind)> = vec![];
        if !g.windows.is_app_open("ControlPanel") && !boot_win.is_app_open("ControlPanel") {
            cp_drag = None;
            // `ControllPanelView._close` → `ResetVolume`: крестик возвращает звук к значениям из настроек
            if cp.take().is_some() {
                audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
            }
        }
        pill_dose.retain(|a, _| g.windows.is_app_open(a));
        pill_shake.retain(|a, _| g.windows.is_app_open(a));
        let real_now = get_time();
        // окна поездки: запоминаем момент появления (`Animator` запускает клип с `t = 0`)
        train_t0.retain(|app, _| g.windows.is_app_open(app));
        for w in g.windows.list() {
            if needy::goout::is_train_window(&w.app) {
                train_t0.entry(w.app.clone()).or_insert(real_now);
            }
        }
        // `EndingHappyUraUra` (окно `Uratter`): DOTween-последовательности по времени — пульсация
        // `_uraUraHint` с `Awake`, пять твитов после клика по аккаунту, `SE_Error`/`osimai`
        // после запроса на подписку. Окно живёт только с концовкой `Ending_Happy`.
        if !g.windows.is_app_open("Uratter") {
            uraura_view = None;
        }
        let uraura_frame = if g.windows.is_app_open("Uratter") {
            let v = uraura_view.get_or_insert_with(|| {
                uraura_error = false;
                uraura_osimai = false;
                needy::uraura::View::open(real_now)
            });
            let f = v.frame(real_now);
            if f.blocked > 0.5 && !uraura_error {
                // `await Delay(MIDDLE); SE_Error; _blocked.alpha = 1`
                uraura_error = true;
                want_se.push("SE_Error".into());
            }
            if v.osimai_due(real_now) && !uraura_osimai {
                // `await Delay(MIDDLE); osimai(); UpdateStats("Ending_Happy")`
                uraura_osimai = true;
                if !g.achievements.iter().any(|a| a == "Ending_Happy") { g.achievements.push("Ending_Happy".into()); }
                if !g.windows.is_app_open("EndingDialog") {
                    g.windows.new_window("EndingDialog", true);
                    g.windows.uncloseable("EndingDialog");
                }
                status_line = "Uratter: osimai".into();
            }
            Some(f)
        } else {
            None
        };
        // `App_BankView`: кадр клипа `BankAnimation*` по времени; в `Action_HaishinStart` окно висит 15 с
        // (9 с, если `alpha == Darkness` и концовки нет — случай seed == 0), звук `BANK_bank` только из начала стрима.
        let mut bank_frame: Option<String> = None;
        if g.windows.is_app_open("Bank") {
            let t0 = *bank_t0.get_or_insert(real_now);
            if bank_ad && !bank_bgm {
                want_bgm = Some(("BANK_bank".into(), false));
                bank_bgm = true;
            }
            let angel6 = g.flags.alpha.as_deref() == Some("Angel") && g.flags.alpha_level == 6;
            let clip = bank_clip(needy::settings::current_lang(), angel6 || g.flags.now_ending_name.as_deref() == Some("DarkAngel"));
            bank_frame = clips.get(&clip).map(|c| c.frame_at((real_now - t0) as f32).to_string());
            let dur = bank_ad_duration(bank_short);
            if real_now - t0 >= dur {
                if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE bank close f={frame} t={real_now:.2} t0={t0:.2} dur={dur}"); }
                g.windows.close_app("Bank");
                if bank_bgm || bank_close_stops(audio.channels.bgm.as_deref()) {
                    // `Action_HaishinStart.startCast`: после рекламы банка играет основной трек стрима
                    // (на дне 1 — `BGM_mainloop_kenjo`, без «тишины» `Event_CheckBGM`)
                    want_stop = true;
                    want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                    bank_bgm = false;
                }
                bank_ad = false;
                bank_short = false;
            }
        } else {
            if bank_bgm || bank_close_stops(audio.channels.bgm.as_deref()) {
                want_stop = true;
                want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                bank_bgm = false;
            }
            bank_t0 = None;
            bank_ad = false;
            bank_short = false;
        }
        // `Action_HaishinStart` обучающего стрима: `NewWindow(Bank)` → `BANK_bank` → 15 с (или клик по экрану),
        // затем `startCast` закрывает `Login`/`Bank` и открывает `Broadcast` со сценарием `Haishin_Day0`.
        if broadcast_after_bank && !g.windows.is_app_open("Bank") {
            broadcast_after_bank = false;
            live_next_at = frame as f32 / 60.0;
            // `startCast` → `NewWindow(Broadcast)` → `Live.Awake` → `SetScenario` (`isTodayHaishined`, серия)
            // `Action_HaishinStart`: `CleanOnCommand`, свернуть `Jine`/`Poketter`, закрыть `Webcam`/`NetaChoose`
            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            g.windows.close_app("NetaChoose");
            g.stream_started();
            want_se.push("SE_piporo".into());
            // `Action_HaishinStart.startCast`: основной трек стрима (не `Event_CheckBGM` с тишиной на дне 1).
            // `StartScenario` в источнике вызывается уже после `NewWindow(Broadcast)` и своим
            // `PlayBgmByType` перекрывает mainloop; если трек сценария уже звучит, не затираем его.
            if let Some(b) = live::start_cast_bgm_after_bank(live_s.as_ref().is_some_and(|s| s.bgm_started), g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)) {
                want_bgm = Some((b.to_string(), true));
            }
            g.windows.new_window("Broadcast", false);
            // `startCast`: `Uncloseable(Broadcast)` + `UnMovable(Broadcast)`
            g.windows.uncloseable("Broadcast");
            g.windows.unmovable("Broadcast");
            // `Action_HaishinStart.startCast`: `ResetShaderCalmly()` при `alpha == Darkness` —
            // 16 с Linear от текущего веса (в т.ч. `Invert` после резки). Запускается по закрытию банка,
            // а не по расписанию события: клик по рекламе сбрасывает эффект раньше.
            if g.flags.alpha.as_deref() == Some("Darkness") {
                if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE startCast calm from={shader_w:.2} active={shader_active:?} f={frame}"); }
                shader_fade_out = true;
                shader_tween = Some(needy::postfx::Tween::new(shader_w, 0.0, 16.0, needy::postfx::Ease::Linear, get_time()));
            }
        }
        if tutorial_after_bank && !g.windows.is_app_open("Bank") {
            tutorial_after_bank = false;
            g.windows.close_app("Login");
            g.windows.clean_on_command(false, false);
            g.windows.close_app("Webcam");
            g.windows.minify_app("Jine");
            g.windows.minify_app("Poketter");
            if let Some(mut sess) = live::Session::new_lang("Haishin_Day0", &live_all, &ten_t, "", 0, needy::settings::current_lang()) {
                sess.set_speed(settings.haishin_speed);
                sess.init_watcher(g.status.get(StatusType::Follower));
                sess.update_detail(&mut roll);
                live_title = sess.title.clone();
                live_jimaku.clear();
                live_jimaku_shown = 0;
                live_typing = None;
                live_comments.clear();
                live_scroll = 0.0;
                live_end = None;
                live_end_card = false;
                live_next_at = frame as f32 / 60.0;
                live_s = Some(sess);
                tutorial_stream = true;
                // `Live.SetScenario` обучающего стрима тоже копит серию (`RenzokuHaishinCount`)
                g.stream_started();
                want_se.push("SE_piporo".into());
                // `Live.Awake` → `setSpeed` (`SE_piporo`) и `startCast` — музыка стрима;
                // у `Haishin_Day0` своего `PlayBgmByType` нет, поэтому основной трек не должен гаснуть
                want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
                g.windows.new_window("Broadcast", false);
                g.windows.uncloseable("Broadcast");
                g.windows.unmovable("Broadcast");
            }
        }
        // `App_WristCut`: `MoveBar` (3 с к +200, 3 с обратно), подпись `WristGO` до первого клика
        let mut wrist_view: Option<scene::WristView> = None;
        if g.windows.is_app_open("Darkness") {
            let t0 = *wrist_t0.get_or_insert(real_now);
            let phase = ((real_now - t0) % 6.0) as f32;
            wrist_bar_y = -100.0 + wrist_bar_offset(phase);
            if wrist_label.is_none() { wrist_label = Some(scene::sys_text("WristGO").unwrap_or_else(|| "GO!".into())); }
            wrist_view = Some(scene::WristView { bar_y: wrist_bar_y, scars: wrist_scars.clone(), label: wrist_label.clone().unwrap_or_default() });
        } else {
            wrist_t0 = None;
            wrist_bar_y = -100.0;
            wrist_scars.clear();
            wrist_remaining = 3;
            wrist_label = None;
        }
        // `TMP_InputField` окна `Login`: символы с клавиатуры и Backspace
        if g.windows.is_app_open("Login") {
            while let Some(c) = get_char_pressed() { if !c.is_control() { login_text.push(c); } }
            if is_key_pressed(KeyCode::Backspace) { login_text.pop(); }
        } else if !login_text.is_empty() {
            login_text.clear();
        }
        // `GraphManager.Update`: раз в `interval` снимаем `currentValue / maxValue` в историю (30 полос).
        // В префабе `interval = 2` с; компонент живёт в окне `TaskManager` (Initialize при открытии) и тикает,
        // пока GameObject существует — свёрнутое окно в Unity тоже активно (`Minimize` не выключает объект).
        let graph_open = g.windows.get("TaskManager").is_some_and(|w| w.state != State::Closed);
        if graph_open {
            graph_tick += 1.0 / 60.0;
        } else {
            graph_tick = 0.0;
            graph_hist.clear();
        }
        let graph_sample = graph_open && graph_tick >= scene::GRAPH_INTERVAL;
        if graph_sample { graph_tick -= scene::GRAPH_INTERVAL; }
        scene::update_graphs(
            &mut graph_hist,
            |t| StatusType::from_index(t).map_or((0, 0), |ty| (g.status.get(ty), g.status.get_max(ty))),
            |t| StatusType::from_index(t).and_then(|ty| needy::scene::sys_text(&format!("{ty:?}"))).unwrap_or_default(),
            1.0 / 60.0,
            graph_sample,
        );
        // `Live.CommentScroll`: колесо мыши над `Scroll View` листает ленту (`verticalNormalizedPosition`),
        // предел — `contentHeight - viewportHeight`; новые комментарии сбрасывают прокрутку (`NewComment`).
        if let Some(r) = live_scroll_rect {
            let (mx, my) = mouse_position();
            if mx >= r.x * k && mx <= (r.x + r.w) * k && my >= (CANVAS_H - r.y - r.h) * k && my <= (CANVAS_H - r.y) * k {
                live_scroll += mouse_wheel().1 * 40.0;
            }
        }
        live_scroll = live_scroll.clamp(0.0, scene::stream_scroll_limit(&live_comments));
        let (hmx, hmy) = mouse_position();
        let hover_point = hover_at.unwrap_or((hmx / k, CANVAS_H - hmy / k));
        // подсказка `TooltipCaller` верхнего окна под курсором (перезаписывается по мере роста z-порядка)
        let mut hover_tip: Option<scene::HoverTip> = None;
        // `TooltipManager.ShowAction`: панель `StatusTooltip2D` у действия/плашки (префаб, не текстовый бокс)
        let mut hover_status: Option<scene::StatusTooltipView> = None;
        let mut hover_status_right = false;
        // `CommandManager.disableAllCommands()`/`ActionButton.SetStatus`: какие кнопки действий сейчас
        // `Yada` (гаснут, клик возвращает причину) и `Invisible` (не ловят клик)
        let disabled_acts = g.blocked_actions();
        let hidden_acts = g.hidden_actions();
        // `Odekake.Awake`: станция `Ginga` включается только в «гангимари» с использованной `Kaidan` 5
        let goout_view = scene::GoOutView { ginga: needy::goout::ginga_visible(g.status.is_today_gangimari, g.neta.used_alpha.contains(&("Kaidan", 5))) };
        for (app, x, y, w, h, tag, win_kind) in &wl {
            // `FirstPos` — левый верх в координатах `WindowParent` (начало на 242 px от левого края), Y вверх
            // 2D-окна (`Window2DParent`, масштаб 0.926): центр окна = центр холста + локальная позиция
            let rect = if titles.get(app).is_some_and(|a| a.is2d) {
                let sc = 0.926;
                SRect { x: 960.0 + x * sc - w * sc / 2.0, y: 540.0 + y * sc - h * sc / 2.0, w: w * sc, h: h * sc }
            } else {
                SRect { x: 242.0 + x, y: y - h, w: *w, h: *h }
            };
            let title = titles.get(app).map_or_else(|| app.to_string(), |a| a.title());
            // `CommandManager.hints`: действия, после которых откроется следующая плашка ネタ (значок `Badge` у пункта)
            // `ActionButton.SetStatus`/`Shortcut.AddHint` во всех окнах: `!` только у действий с подсказкой
            let hinted_acts: Vec<String> = needy::neta::next_hints(&g.neta, g.status.get(StatusType::Follower)).into_iter().map(|h| h.0).collect();
            // `TooltipCaller.OnPointerEnter`: подсказка узла под курсором (`ActionButton` — только у «подсказанных» действий)
            // `TaskManagerManager.SetToolTip(false)` в `Ending_Ideon` выключает подсказки графиков
            let tooltips_off = app == "TaskManager" && g.flags.now_ending_name.as_deref() == Some("Ideon");
            if !tooltips_off && hover_point.0 >= rect.x && hover_point.0 <= rect.x + rect.w && hover_point.1 >= rect.y && hover_point.1 <= rect.y + rect.h {
                let hovers_here = scene::window_hovers(&prefabs, app, rect, &hinted_acts);
                if std::env::var("NEEDY_TIP_DEBUG").is_ok() {
                    for t in &hovers_here {
                        eprintln!("TIP target {app} {:?} rect={:?}", t.body.chars().take(16).collect::<String>(), t.rect);
                    }
                }
                for tip in hovers_here {
                    if hover_point.0 >= tip.rect.x && hover_point.0 <= tip.rect.x + tip.rect.w && hover_point.1 >= tip.rect.y && hover_point.1 <= tip.rect.y + tip.rect.h {
                        hover_tip = Some(tip);
                    }
                }
                // `ActionButton.OnPointerEnter` → `TooltipManager.ShowAction`: префабная панель статусов.
                // `ActionButton.SetStatus` с `isHinted` дополнительно показывает обычную подсказку `System_NewNeta`.
                if let Some(a) = scene::action_at_dyn(&prefabs, app, rect, hover_point, Some(&goout_view)) {
                    if let Some(v) = action_tooltip(&g, &a) {
                        if hinted_acts.iter().any(|h| h == &a) {
                            if let Some(t) = scene::sys_text("System_NewNeta") {
                                hover_tip = Some(scene::HoverTip {
                                    rect: scene::Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 },
                                    speaker: scene::sys_text("Tooltip_Ame").unwrap_or_default(),
                                    body: t,
                                    icon: Some(scene::TIP_ICON_AME),
                                    tutorial: false,
                                });
                            }
                        }
                        hover_status = Some(v);
                        hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                    }
                }
                // `NetaChipAlpha.OnPointerEnter` → `CommandManager.OnActionHovered(type, level):
                // открытая плашка ネタ показывает подсказку `Haishin` со списком бонусов
                // (`ChipStatus` — hit прошлого кадра, чтобы не пересчитывать раскладку окна)
                if let Some((_, hs)) = prev_win_hits.iter().find(|(r, _)| (r.x - rect.x).abs() < 0.5 && (r.y - rect.y).abs() < 0.5 && (r.w - rect.w).abs() < 0.5 && (r.h - rect.h).abs() < 0.5) {
                    if let Some(h) = hs.iter().rev().find(|h| h.action.starts_with("chipstatus:") && hover_point.0 >= h.rect.x && hover_point.0 <= h.rect.x + h.rect.w && hover_point.1 >= h.rect.y && hover_point.1 <= h.rect.y + h.rect.h) {
                        let mut it = h.action.split(':').skip(1);
                        let alpha = it.next().unwrap_or_default();
                        let level = it.next().and_then(|l| l.parse().ok()).unwrap_or(0);
                        if let Some(tip) = chip_tooltip(&g, alpha, level) {
                            hover_status = Some(tip);
                            hover_status_right = hover_point.0 > CANVAS_W / 2.0;
                        }
                    }
                }
            }
            let stat = |t: i32| StatusType::from_index(t).map(|ty| (g.status.get(ty), g.status.get_max(ty), sys_text.find(&format!("{ty:?}")).map_or(String::new(), |r| r.str("BodyJp").to_string())));
            let sv = (app == "Broadcast").then(|| {
                let watcher = live_s.as_ref().map_or((g.status.get(StatusType::Follower) / 5).max(192), |s| s.watcher);
                // единые метрики: перенос, ширина плашки и отрисовка — по реальному шрифту (как `Kind::Text`)
                let (jimaku, jimaku_plate) = if live_s.is_some() && !live_jimaku.is_empty() {
                    let measure = |s: &str, size: f32| FONT.with(|f| measure_text(s, f.borrow().as_ref(), (size * k) as u16, 1.0).width / k);
                    let (_, plate) = scene::jimaku_layout(&live_jimaku, &measure);
                    let visible: String = live_jimaku.chars().take(live_jimaku_shown).collect();
                    let shown = if visible.is_empty() {
                        String::new()
                    } else {
                        scene::wrap_measure(&scene::jimaku_display(&visible), scene::JIMAKU_TEXT_W, 24.0, &measure).join("\n")
                    };
                    (shown, Some(plate))
                } else {
                    (String::new(), None)
                };
                scene::StreamView {
                    title: live_title.clone(),
                    detail: scene::live_detail_for(watcher, g.status.get(StatusType::DayIndex), g.flags.now_ending_name.as_deref() == Some("Meta")),
                    jimaku,
                    jimaku_plate,
                    comments: live_comments.clone(),
                    // `Live.hirowareta`: подобранные комментарии в ячейках `YomucommentParent` (`ReadCommentParent`)
                    read_comments: live_s.as_ref().map_or_else(Vec::new, |s| s.read_list.iter().map(|c| scene::StreamComment {
                        id: c.id,
                        text: c.text.clone(),
                        clickable: false,
                        pickable: false,
                        bg: None,
                        height: live::slot_height(&c.text, false),
                        deleted: false,
                    }).collect()),
                    hover: live_hover,
                    scroll: live_scroll,
                    // `tenArea` окна `Broadcast` — кадр Кангел из `TenchanView`, а не веб-камеры Аме
                    ame_frame: if live_end_card { None } else { clips.get(&ten_clip).map(|c| c.frame_at(frame as f32 / 60.0 - ten_t0).to_string()) },
                    bg: {
                        let al = g.flags.alpha.clone().unwrap_or_default();
                        Some(live::stream_background(g.status.get(StatusType::Follower), g.status.get(StatusType::DayIndex), &al, g.flags.alpha_level, g.flags.now_ending_name.as_deref(), g.flags.is_horror))
                    },
                    no_chair: {
                        let al = g.flags.alpha.clone().unwrap_or_default();
                        live::stream_no_chair(g.status.get(StatusType::DayIndex), &al, g.flags.alpha_level)
                    },
                    speed: live_s.as_ref().map_or(settings.haishin_speed, |s| s.speed),
                    paused: live_paused,
                    start_read: live_s.as_ref().is_some_and(|s| s.is_start_read),
                    uncontrollable: live_s.as_ref().is_some_and(|s| s.uncontrollable || s.is_oiwai),
                    progress: if g.flags.now_ending_name.as_deref() == Some("Meta") { 0.0 } else { live_s.as_ref().map_or(0.0, |s| s.progress()) },
                    end_card: live_end_card,
                }
            });
            if app == "EgosaResult" && egosa_page.is_empty() {
                // открытие окна без команды (отладочный сценарий): страница поиска как после `InternetPoketterEgosa`
                let last = g.day_action_history.iter().rev().find(|s| s.contains('_')).map(String::as_str);
                let ectx = needy::egosa::EgosaCtx { followers: g.status.get(StatusType::Follower), day: g.status.get(StatusType::DayIndex), day_part: g.status.get(StatusType::DayPart), horror: g.flags.is_horror, last_haishin_cmd: last, hint_pr5: false };
                egosa_page = needy::egosa::page(&egosa_t, needy::settings::current_lang(), &ectx, &mut roll);
            }
            let el: Option<&[String]> = (app == "EgosaResult").then_some(egosa_page.as_slice());
            let pv = (app == "Result" || app == "Poketter").then(|| {
                let lang = needy::settings::current_lang();
                let acct = |omote: bool| scene::sys_text(if omote { "Account_Omote" } else { "Account_Ura_Name" }).unwrap_or_default();
                let lbody = |r: &needy::master::Row, prefix: &str| -> String {
                    for l in [lang, needy::stream::Lang::En, needy::stream::Lang::Jp] {
                        let t = needy::stream::body_with(r, prefix, l);
                        if !t.is_empty() && t != "N/A" { return t.to_string(); }
                    }
                    String::new()
                };
                // `PoketterView2D.Start`/`LoadTweet` держат список ячеек в том же порядке, что и окно:
                // `Result` — очередь `AddHistoryFromQueue`, `Poketter` — история (`timeline`, новые сверху).
                let entries: Vec<(String, bool)> = if app == "Result" {
                    result_view.clone()
                } else {
                    timeline.tweets.iter().map(|t| (t.id.clone(), t.omote)).collect()
                };
                let mk = |id: &str, omote: bool| -> Option<scene::PokeTweet> {
                    if app == "Result" {
                        tweets_t.find(id).map(|r| {
                            let img = r.str(if omote { "OmoteImageId" } else { "UraImageId" });
                            let replies = result_reps.get(&(id.to_string(), omote)).map(|ids| ids.iter().filter_map(|k| krep_t.find(k)).map(|k| (lbody(k, "Body"), k.str("UserId").to_string(), { let v = k.str("IconId"); if v.is_empty() || v == "N/A" { String::new() } else { format!("{v}.png") } })).filter(|(t, _, _)| !t.is_empty()).collect()).unwrap_or_default();
                            let (rt, fav) = result_buzz.get(&(id.to_string(), omote)).copied().unwrap_or((0, 0));
                            scene::PokeTweet {
                                text: lbody(r, if omote { "OmoteBody" } else { "UraBody" }),
                                user: acct(omote),
                                icon: { let v = r.str("IconId"); if v.is_empty() || v == "N/A" { String::new() } else { format!("{v}.png") } },
                                image: if img == "N/A" { String::new() } else { img.to_string() },
                                cmd: r.str("CommandID").to_string(),
                                omote,
                                rt,
                                fav,
                                replies,
                                bare: false,
                                no_date: false,
                            }
                        })
                    } else {
                        timeline.tweets.iter().find(|t| t.id == id && t.omote == omote).map(|t| scene::PokeTweet {
                            text: t.text.clone(),
                            user: acct(t.omote),
                            icon: t.icon.clone(),
                            image: t.image.clone(),
                            cmd: t.cmd.clone(),
                            omote: t.omote,
                            rt: t.rt,
                            fav: t.fav,
                            replies: t.replies.iter().map(|r| (r.text.clone(), r.user.clone(), r.icon.clone())).collect(),
                            bare: false,
                            no_date: false,
                        })
                    }
                };
                // время анимации — в кадрах/60 (`DOScaleY`/`DOFade`), так кадры стенда детерминированы
                let now = frame as f64 / 60.0;
                // окно только что открыли (`OnPicked`): очередь продолжается с паузы `Constants.FAST`
                let just_opened = !poke_state.contains_key(app);
                // `SpawnTweetAll`: `Input.GetMouseButtonDown(0)` сразу пропускает паузу `Constants.FAST`
                let accel = is_mouse_button_pressed(MouseButton::Left);
                let st = poke_feeds.entry(app.clone()).or_default();
                if !st.initialized {
                    st.initialized = true;
                    // `PoketterView2D.Start` → `MakeTweet(..., SetDataStatic)`: уже лежащие в истории твиты
                    // показываются без анимации. Твиты, пришедшие уведомлением, ещё нигде не показаны —
                    // их выстрелит `shootTweetAll` при открытии (OnPicked).
                    if app == "Poketter" {
                        for (id, omote) in &entries {
                            if !poke_fresh.contains(&(id.clone(), *omote)) {
                                st.static_ids.insert((id.clone(), *omote));
                            }
                        }
                    }
                }
                // новые ячейки: в списке они сверху, поэтому в очередь идут с конца — старые первыми,
                // как `AddHistoryFromQueue` + `SetAsFirstSibling` (каждая следующая становится выше).
                for (id, omote) in entries.iter().rev() {
                    let key = (id.clone(), *omote);
                    if st.static_ids.contains(&key) || st.births.contains_key(&key) || st.queue.contains(&key) { continue; }
                    st.queue.push(key, now);
                }
                if just_opened { st.queue.resume(now); }
                if let Some((id, omote)) = st.queue.front().cloned() {
                    let len = mk(&id, omote).map_or(0, |t| t.text.chars().count());
                    let show = scene::poke_cell_show_duration(len);
                    if st.queue.tick(now, accel, show).is_some() {
                        st.births.insert((id.clone(), omote), now);
                        poke_fresh.remove(&(id.clone(), omote));
                        // `AudioManager.PlaySeByType(SoundType.SE_tweet_load)`
                        want_se.push("SE_tweet_load".into());
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            let n = mk(&id, omote).map_or(0, |t| t.replies.len());
                            let first_reply = if n > 0 { now + f64::from(show) + f64::from(needy::scene::POKE_REPLY_DELAY_S) } else { f64::NAN };
                            eprintln!("POKE {app} spawn {id} omote={omote} f={frame} t={now:.2} show={show:.2} replies={n} first_reply={first_reply:.2} queue {}", st.queue.len());
                        }
                    }
                }
                let mut tweets: Vec<scene::PokeTweet> = vec![];
                let mut anims: Vec<scene::CellAnim> = vec![];
                for (id, omote) in &entries {
                    let key = (id.clone(), *omote);
                    let age = if let Some(b) = st.births.get(&key) {
                        Some((now - b) as f32)
                    } else if st.static_ids.contains(&key) {
                        None
                    } else {
                        continue; // ещё в очереди `SpawnTweetAll`
                    };
                    let Some(t) = mk(id, *omote) else { continue };
                    anims.push(match age {
                        Some(a) => scene::CellAnim::at(a, t.text.chars().count(), t.replies.len()),
                        None => scene::CellAnim::default(),
                    });
                    tweets.push(t);
                }
                // `Result` открыт отладочным сценарием без очереди: показываем ленту (в игре окно всегда с очередью)
                if app == "Result" && tweets.is_empty() && result_view.is_empty() {
                    tweets = timeline.tweets.iter().map(|t| scene::PokeTweet {
                        text: t.text.clone(),
                        user: acct(t.omote),
                        icon: t.icon.clone(),
                        image: t.image.clone(),
                        cmd: t.cmd.clone(),
                        omote: t.omote,
                        rt: t.rt,
                        fav: t.fav,
                        replies: t.replies.iter().map(|r| (r.text.clone(), r.user.clone(), r.icon.clone())).collect(),
                        bare: false,
                        no_date: false,
                    }).collect();
                    anims.clear();
                }
                // `_loading` (`icon_ loading_poketter2D`, 0.6 с, цикл): виден, пока очередь не пуста
                let loading = if st.queue.loading() {
                    clips.get("icon_ loading_poketter2D").map(|c| c.frame_at(now as f32).to_string())
                } else {
                    None
                };
                let e = poke_state.entry(app.clone()).or_insert((0.0, 0usize));
                let view_h = (rect.h - 90.0).max(40.0);
                let mut max = (scene::poke_content_height(&tweets, e.1) - view_h).max(0.0);
                let (mx, my) = mouse_position();
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    e.0 = (e.0 - mouse_wheel().1 * 40.0).clamp(0.0, max);
                }
                // `PoketterPaging2D`: у нижнего края догружаем по 10 старых, у верхнего — прячем страницу
                if e.0 >= max - 0.5 && scene::poke_visible(&tweets, e.1) < tweets.len() {
                    e.1 += 1;
                } else if e.0 <= 0.5 && e.1 > 0 {
                    e.1 -= 1;
                }
                max = (scene::poke_content_height(&tweets, e.1) - view_h).max(0.0);
                e.0 = e.0.clamp(0.0, max);
                scene::PokeView { tweets, day: g.status.get(StatusType::DayIndex), scroll: e.0, extra: e.1, clip_bottom: 0.0, anims, loading }
            });
            if app == "Jine" {
                // диапазон прокрутки — по реальной высоте `Content` (`VerticalGridLayout2D`), не эвристика
                let area_w = (rect.w - 8.0).max(0.0);
                let area_h = (rect.h - 248.0).max(0.0);
                let limit = scene::jine_scroll_limit(&jine_msgs, area_w, area_h);
                let content_h = scene::jine_content_height(&jine_msgs, area_w);
                if jine_msgs.len() != jine_len {
                    // `JineView2D.ScrollToLatest`: ответ игрока — всегда вниз; иначе только у нижнего края
                    // (`verticalNormalizedPosition <= 0.15`) или пока история короткая (<= 20)
                    let from_player = jine_msgs.last().is_some_and(|(ame, _)| !*ame);
                    if from_player || jine_msgs.len() <= 20 || jine_scroll <= limit * 0.15 {
                        jine_scroll = 0.0;
                    } else {
                        // `Content` прижат к верху: новые сообщения снизу не сдвигают видимые старые
                        jine_scroll += (content_h - jine_content_h).max(0.0);
                    }
                    jine_len = jine_msgs.len();
                    jine_last_frame = frame;
                    jine_last_from_player = from_player;
                }
                jine_content_h = content_h;
                let (mx, my) = mouse_position();
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    jine_scroll = (jine_scroll + mouse_wheel().1 * 40.0).clamp(0.0, limit);
                }
                jine_scroll = jine_scroll.clamp(0.0, limit);
            }
            let jv = (app == "Jine").then(|| scene::JineView { msgs: jine_msgs.clone(), options: jine_opts.clone(), input: jine_input.clone(), scroll: jine_scroll, read_last: !jine_last_from_player || frame.saturating_sub(jine_last_frame) > 48 });
            let nv = (app == "NetaChoose").then(|| neta::view(&g.neta, neta_page, neta_chosen));
            if app == "Dinder" && deck.is_none() { deck = needy::dinder::Deck::new(needy::dinder::card_files(), &mut roll); }
            let kc = needy::keijiban::Ctx { followers: g.status.get(StatusType::Follower), day: g.status.get(StatusType::DayIndex), day_part: g.status.get(StatusType::DayPart), horror: g.flags.is_horror, ending: g.flags.now_ending_name.as_deref(), jien: "" };
            if app == "Keijiban" && kthread.is_none() {
                kthread = needy::keijiban::update_contents(&kc, -1, &sys_text, &kitune_t, needy::settings::current_lang());
            }
            // `Scenario_horror_day3_day`: три `KeijibanMini` показывают `UpdateContents(0/1/2)` (пометка экземпляра)
            let mini_num = (app == "KeijibanMini").then(|| tag.as_deref().and_then(|t| t.parse::<i32>().ok()).unwrap_or(-1));
            if let Some(n) = mini_num {
                if n >= 0 && !kmini.contains_key(&n) {
                    if let Some(t) = needy::keijiban::update_contents(&kc, n, &sys_text, &kitune_t, needy::settings::current_lang()) {
                        kmini.insert(n, t);
                    }
                }
            }
            let kv = if app == "Keijiban" {
                kthread.as_ref().map(|t| scene::KeijibanView { title: t.title.clone(), replies: t.replies.iter().map(|r| (r.no, r.handle.clone(), r.text.clone())).collect(), read_only: t.read_only })
            } else {
                mini_num.and_then(|n| kmini.get(&n)).map(|t| scene::KeijibanView { title: t.title.clone(), replies: t.replies.iter().map(|r| (r.no, r.handle.clone(), r.text.clone())).collect(), read_only: t.read_only })
            };
            let drug = match app.as_str() { "PillDypass" => Some("dypass"), "PillPuron" | "PillPuron_Horror" => Some("puron"), "PillHipron" => Some("hyporon"), "PillHappa" => Some("happa"), "PillPsyche" => Some("psyche"), _ => None };
            let pillv = drug.map(|d| {
                let f = ["namae", "tekiryo", "kounou", "hukusayou", "memo"];
                let g = |kind: &str, c: &str| needy::yakujo::entry(&yakujo_t, kind, c, needy::settings::current_lang()).unwrap_or_default();
                scene::PillView { headers: f.map(|c| g("midasi", c)), values: f.map(|c| g(d, c)) }
            });
            // `PronView`/`HyporonView`/`SheetView`: лист с таблетками, кнопки дозы и передоза
            let pill_sheet = pill_tekiryou(app).map(|tekiryou| scene::PillSheetView {
                app: app.as_str(),
                dose: *pill_dose.get(app).unwrap_or(&0),
                tekiryou,
                shake: pill_shake.get(app).map(|t0| pill_shake_offset((get_time() - t0) as f32)).unwrap_or(0.0),
            });
            let wc_frame = (app == "Webcam").then(|| clips.get(&ame_clip).map(|c| c.frame_at(frame as f32 / 60.0 - ame_t0).to_string())).flatten();
            if app == "ControlPanel" && cp.is_none() { cp = Some(Cp::from(&settings)); }
            let pnl = (app == "ControlPanel").then(|| cp.as_ref().map(|c| scene::PanelView { bgm: c.bgm, se: c.se, lang: c.lang, res: c.res })).flatten();
            if app == "MyPicture" { pic_scroll = (pic_scroll - mouse_wheel().1 * 40.0).max(0.0); }
            let pcv = (app == "MyPicture").then(|| pic_view(&settings, pic_open, pic_scroll));
            let mhv = (app == "ManualHaishin").then(|| mh.view(frame, &clips));
            let ldv = (app == "LoadData").then(|| scene::LoadView { slots: [1u32, 2, 3].map(|n| { let d: Vec<u32> = (1..=30).rev().filter(|d| boot_slots.exists(n, *d)).collect(); let has1 = d.contains(&1); (d, has1) }) });
            let lgv = (app == "Login").then(|| scene::LoginView { text: login_text.clone(), caret: frame / 30 % 2 == 0 });
            let dv = (app == "Dinder").then(|| deck.as_ref().map(|d| scene::DinderView { front: d.front().to_string(), chosen: d.chosen })).flatten();
            // колесо над окном-страницей двигает `Content` (`RewiredScrollReceiver`), предел — по высоте текста с прошлого кадра
            let page_scroll = if scene::TEXT_PAGES.contains(&app.as_str()) {
                let (mx, my) = mouse_position();
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    e.0 -= mouse_wheel().1 * 40.0;
                }
                e.0 = e.0.clamp(0.0, e.1);
                e.0
            } else if app == "App_Ending_Grand" || app == "App_Ending_Netshut" {
                let (mx, my) = mouse_position();
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                let max = (scene::ending_content_height(&app) - (rect.h - 40.0).max(40.0)).max(0.0);
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    e.0 -= mouse_wheel().1 * 40.0;
                }
                e.0 = e.0.clamp(0.0, max);
                e.0
            } else if app == "EgosaResult" {
                let (mx, my) = mouse_position();
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                let max = (scene::egosa_content_height(&egosa_page) - (rect.h - 80.0).max(40.0)).max(0.0);
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    e.0 -= mouse_wheel().1 * 40.0;
                }
                e.0 = e.0.clamp(0.0, max);
                e.0
            } else if app == "Keijiban" {
                // `ScrollRect` треда: колесо двигает `Content`, предел считает `keijiban_items`
                let (mx, my) = mouse_position();
                let e = text_scroll.entry(app.clone()).or_insert((0.0, 0.0));
                if mx >= rect.x * k && mx <= (rect.x + rect.w) * k && my >= (CANVAS_H - rect.y - rect.h) * k && my <= (CANVAS_H - rect.y) * k {
                    e.0 -= mouse_wheel().1 * 40.0;
                }
                e.0.max(0.0)
            } else { 0.0 };
            // текущая концовка для окна `EndingDialog` (`EndingManager.nowEnding` → `Reason*`)
            let end_id = g.flags.now_ending_name.as_ref().map(|n| if n.starts_with("Ending_") { n.clone() } else { format!("Ending_{n}") });
            // `OdekakeAnimation*`: поза кривых окна поездки от момента открытия
            let train_pose = train_t0.get(app).and_then(|t0| needy::goout::odekake_pose(app, (real_now - t0) as f32));
            let (mut items, mut hits_w) = scene::window_layout_dyn(&prefabs, app, &title, rect, &stat, &scene::Dyn { scroll: page_scroll, neta: nv.as_ref(), graph: Some(&graph_hist), stream: sv.as_ref(), jine: jv.as_ref(), poke: pv.as_ref(), lines: el, dinder: dv.as_ref(), keijiban: kv.as_ref(), pill: pillv.as_ref(), webcam: wc_frame.as_deref(), panel: pnl.as_ref(), pics: pcv.as_ref(), manual: mhv.as_ref(), load: ldv.as_ref(), login: lgv.as_ref(), hinted: Some(hinted_acts.as_slice()), disabled: Some(disabled_acts.as_slice()), hidden: Some(hidden_acts.as_slice()), goout: Some(&goout_view), train: train_pose.as_ref(), bank_frame: bank_frame.as_deref(), wrist: wrist_view.as_ref(), pill_sheet: pill_sheet.as_ref(), ending: end_id.as_deref(), uraura: uraura_frame.as_ref(), win_kind: Some(*win_kind) });
            localize_dialog(app, &mut items);
            lastend_buttons(app, &mut items, &mut hits_w);
            if scene::TEXT_PAGES.contains(&app.as_str()) {
                if let Some(e) = text_scroll.get_mut(app.as_str()) {
                    e.1 = scene::text_page_max_scroll(&items, page_scroll, &|t, w, sz| needy::ui::wrap_px(t, w, sz).len().max(1) as f32 * sz * 1.25);
                }
            }
            // письма и «вирусные» окна: подпись кнопки из `EventTextType` (`MeiwakuMail`/`Burakura`), нет строки —
            // плейсхолдер префаба «Button» (в выгрузке нет ассета `EventTextMaster`)
            let label = if app == "CrashMail" {
                Some(scene::sys_text("Event_Ayashii_System001").unwrap_or_else(|| "Button".into()))
            } else if app == "CrashNakami" {
                Some(scene::sys_text("Event_Ayashii_System004").unwrap_or_else(|| "Button".into()))
            } else { None };
            if let Some(l) = label {
                if let Some(h) = scene::app_button(&mut items, &l, &format!("crash:{app}")) { hits_w.push(h); }
            }
            for h in hits_w.iter_mut() { if h.action.starts_with("win:") { h.action = format!("{}:{app}", h.action); } }
            if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                for h in hits_w.iter().filter(|h| h.action == "ame:nade") { eprintln!("NADE zone {:?} window {:?} clip={ame_clip}", h.rect, rect); }
                for it in items.iter().filter(|i| i.path.ends_with("/ame")) { eprintln!("NADE ame image {:?}", it.rect); }
                if let Some(h) = hits_w.iter().find(|h| h.action == "ame:nade") {
                    let (hx, hy) = (h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0);
                    for o in hits_w.iter().filter(|o| hx >= o.rect.x && hx <= o.rect.x + o.rect.w && hy >= o.rect.y && hy <= o.rect.y + o.rect.h) {
                        eprintln!("NADE over head: {} {:?}", o.action, o.rect);
                    }
                }
            }
            win_rects.push((app.clone(), rect, *win_kind));
            win_hits.push((rect, hits_w));
            if app == "Broadcast" || std::env::var("NEEDY_DUMP_ALL").is_ok() {
                // кликабельные комментарии (`LiveComment.hirou`/`sakujo`): их области для наведения `isGensoku`
                live_comment_rects = win_hits.last().map(|(_, hs)| hs.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok()).map(|id| (id, h.rect))).collect()).unwrap_or_default();
                // область `Scroll View` (`live:scroll` из `stream_overrides`): по ней колесо листает комментарии
                live_scroll_rect = win_hits.last().and_then(|(_, hs)| hs.iter().find(|h| h.action == "live:scroll").map(|h| h.rect));
                // отладка ленты комментариев: слоты/иконки/панель чтения в логике канвы (не экранные px)
                if std::env::var("NEEDY_DUMP_ITEMS").is_ok() {
                    eprintln!("FRAME {frame} win {:?} screen {:.0}x{:.0} dpr {:.3} k {:.4}", (rect.x, rect.y, rect.w, rect.h), screen_width(), screen_height(), screen_dpi_scale(), k);
                    for it in &items {
                        if it.path.contains("/CommentParent") || it.path.contains("/Yomu") || it.path.starts_with("stream/") || std::env::var("NEEDY_DUMP_ALL").is_ok() {
                            let rect = (it.rect.x, it.rect.y, it.rect.w, it.rect.h);
                            match &it.kind {
                                Kind::Image { sprite: Some(s), color, .. } => eprintln!("ITEM {rect:?} {} {} {:?}", it.path, s.png, color),
                                Kind::Image { color, .. } => eprintln!("ITEM {rect:?} {} <solid> {:?}", it.path, color),
                                Kind::ImageFit { sprite: Some(s), color } => eprintln!("ITEM {rect:?} {} {} fit {:?}", it.path, s.png, color),
                                Kind::ImageFit { color, .. } => eprintln!("ITEM {rect:?} {} <fit-solid> {:?}", it.path, color),
                                Kind::Text { text, size, .. } => eprintln!("ITEM {rect:?} {} text={text:?} size={size}", it.path),
                            }
                        }
                    }
                    for (id, r) in &live_comment_rects { eprintln!("HIT comment:{id} {:?}", (r.x, r.y, r.w, r.h)); }
                }
            }
            for it in &items {
                if let Some(sp) = it.sprite() { ensure_tex(&mut tex, &sp.png).await; }
                // переключатели языка в настройках — свой шрифт каждого языка (ленивая загрузка)
                if let Some(k) = label_font_key(&it.path) { ensure_font(k).await; }
            }
            draw_items(&items, &tex, k);
            // `LiveComment.SuperChatEffect`: цветная плашка суперчата летит над Аме (`DoSperchatMove`)
            if app == "Broadcast" && !live_superchats.is_empty() {
                let tnow = frame as f32 / 60.0;
                live_superchats.retain(|(t0, ..)| tnow - *t0 < live::SUPERCHAT_MOVE_S);
                if let Some(area) = items.iter().find(|i| i.path.contains("/tenArea/")).map(|i| i.rect) {
                    for (t0, color, ox, oy) in &live_superchats {
                        let t = (tnow - *t0).max(0.0);
                        let (dy, scale, rot) = live::superchat_move(t, area.h);
                        let cx = area.x + area.w * (0.5 + ox);
                        let cy = area.y + area.h * (0.5 + oy) + dy;
                        let (w, h) = ((160.0 * scale).max(1.0), (56.0 * scale).max(1.0));
                        let (sx, sy) = (cx * k, (CANVAS_H - cy) * k);
                        draw_rectangle_ex(sx, sy, w * k, h * k, DrawRectangleParams {
                            offset: vec2(0.5, 0.5),
                            rotation: rot,
                            color: Color::new(color[0], color[1], color[2], 0.95),
                        });
                        draw_rectangle_lines(sx - w * k / 2.0, sy - h * k / 2.0, w * k, h * k, 2.0 * k, WHITE);
                    }
                }
            }
            // отладка зоны поглаживания: контур `Amehead` поверх окна (снимок доказывает геометрию)
            if app == "Webcam" && std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                if let Some((_, hs)) = win_hits.last() {
                    for h in hs.iter().filter(|h| h.action == "ame:nade") {
                        draw_rectangle_lines(h.rect.x * k, (CANVAS_H - h.rect.y - h.rect.h) * k, h.rect.w * k, h.rect.h * k, 2.0, RED);
                    }
                }
            }
        }
        // hits окон этого кадра — источник подсказок плашек ネタ на следующем кадре
        prev_win_hits = win_hits.clone();
        draw_items(&list[split..], &tex, k);
        // `MetaCanvas` — отдельный Canvas с order 65 (выше `EndingCover`/`Taskbar`): кнопки выбора
        if meta.is_some() {
            let mc = scene::draw_list(&roots, Some("MetaCanvas"));
            draw_items(&mc, &tex, k);
        }
        // боковые полосы: картинка зависит от части дня (`Ending_Meta` гасит `Obi`/полосы)
        if g.flags.now_ending_name.as_deref() != Some("Meta") {
            let png = scene::side_bar_sprite(g.status.get(StatusType::DayPart));
            ensure_tex(&mut tex, png).await;
            if let Some(Some(t)) = tex.get(png) {
                for x in [0.0, CANVAS_W - scene::SIDE_BAR_W] {
                    draw_texture_ex(t, x * k, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(scene::SIDE_BAR_W * k, CANVAS_H * k)), ..Default::default() });
                }
            }
        }
        // эффект по краям экрана (`ChanceEffectController`): макет `ChanceEffect_{id}Layout`, кадры клипа по времени
        if let Some((id, clip_name, t0)) = effect.clone() {
            let mut rr = roots.clone();
            let t = frame as f32 / 60.0 - t0;
            let clip = clips.get(&clip_name);
            if scene::chance_effect(&mut rr, &id, clip.map(|c| (c, t))) {
                let el = scene::draw_list(&rr, Some(&format!("ChanceEffect_{id}Layout")));
                for it in &el { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }
                draw_items(&el, &tex, k);
            }
            if clip_name == "out" && clip.is_some_and(|c| t > c.stop) { effect = None; }
        }
        // `WindowManager.LoveOut`: 200 плашек `LoveMovable` поверх рабочего стола (`CoverForGamen`),
        // текст `Status_Affection80` на языке игрока, позиция — `setRandomPosition`
        if love_start.is_some() && g.flags.now_ending_name.as_deref() == Some("Sukisuki") {
            let now = get_time();
            while love_drawn < needy::endings::LOVE_COUNT && now >= love_next {
                let rx = macroquad::rand::gen_range(0.0f32, 1.0);
                let ry = macroquad::rand::gen_range(0.0f32, 1.0);
                love_texts.push(needy::endings::love_position((CANVAS_W, CANVAS_H), (200.0, 40.0), rx, ry));
                love_next += needy::endings::love_delay_ms(love_drawn) as f64 / 1000.0;
                love_drawn += 1;
            }
        }
        if !love_texts.is_empty() && g.flags.now_ending_name.as_deref() == Some("Sukisuki") {
            let t = scene::sys_text("Status_Affection80").unwrap_or_default();
            for (x, y) in &love_texts {
                text(&t, x * k, (CANVAS_H - y) * k, 38.0 * k, Color::new(1.0, 0.4575, 0.9044, 1.0));
            }
        }
        // `WindowManager.DieOut`: 40 меток `DieMovable` с шагом 20 мс, `setRandomPosition` в `WindowParent`
        if die_start.is_some() {
            let now = get_time();
            while die_drawn < needy::endings::DIE_COUNT && now >= die_next {
                let rx = macroquad::rand::gen_range(0.0f32, 1.0);
                let ry = macroquad::rand::gen_range(0.0f32, 1.0);
                // `WindowParent` — 1436×1080 (`BORDER_W`), как у обычных окон
                die_texts.push(needy::endings::die_position((1436.0, CANVAS_H), (200.0, 60.0), rx, ry));
                die_next += needy::endings::DIE_DELAY_MS as f64 / 1000.0;
                die_drawn += 1;
            }
            // метки живут до смены дня (`TimePassing1`/`DayPassing` перекрывает рабочий стол)
            if now - die_start.unwrap_or(now) > 5.0 {
                die_start = None;
                die_texts.clear();
            }
        }
        if !die_texts.is_empty() {
            let t = scene::sys_text("Die").unwrap_or_default();
            for (x, y) in &die_texts {
                text(&t, x * k, (CANVAS_H - y) * k, 52.0 * k, Color::new(0.85, 0.05, 0.08, 1.0));
            }
        }
        // `ChipGetCover`: карточка новой плашки ネタ (canvas order 41 — над окнами, под `MetaCanvas`).
        if let Some(cg) = chip_get.as_ref() {
            if let Some(chip) = needy::neta::discovered_chip(&cg.alpha, cg.level) {
                let (card, card_hits) = scene::chip_get_layout(&roots, &chip, cg.cover_alpha(chip_now));
                for it in &card {
                    if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                        ensure_tex(&mut tex, &sp.png).await;
                    }
                }
                draw_items(&card, &tex, k);
                if let Some(h) = card_hits.iter().find(|h| h.action == "chipget:next") {
                    chip_next_rect = Some(SRect { x: h.rect.x, y: h.rect.y, w: h.rect.w, h: h.rect.h });
                }
            }
        }
        // `TooltipManager` (`Tooltip2D`/`PienTorial2D`): в кадре один пузырь у курсора (`SetHomingPos`),
        // с прижатием к краям холста. `ChipGetCover.getNewChip` прячет подсказку
        // (`_newChipA._tooltip.isShowTooltip = false`).
        // `Show`/`ShowTutorial` переиспользуют единственный инстанс, поэтому туториал/`NadeNade`/наведение
        // друг друга заменяют: `active` возвращает ровно один, `hide_on_window_change` гасит по `Hide()`.
        if let Some(t) = tips.nade.as_mut() {
            t.tick(get_time());
        }
        // `TooltipCaller.OnPointerEnter` → `Show`: только на фронте наведения (новая цель), иначе туториал
        // снова перебивал бы наведение каждый кадр (`Show` в оригинале — событие, а не состояние)
        let hover_key = hover_tip.as_ref().map(|t| (t.body.clone(), t.rect.x, t.rect.y));
        if hover_key.is_some() && hover_key != last_hover_key {
            if std::env::var("NEEDY_TIP_LOG").is_ok() { eprintln!("TIP hover edge {:?} (was {:?})", hover_key.as_ref().map(|k| k.0.chars().take(12).collect::<String>()), last_hover_key.as_ref().map(|k| k.0.chars().take(12).collect::<String>())); }
            tips.hover_shown();
        }
        last_hover_key = hover_key;
        // `StatusTooltip2D` — отдельный вид (панель `ActionButton`/плашки): пузырь с ней не совмещаем,
        // иначе на экране две подсказки разом
        hide_bubble_for_panel(hover_status.is_some(), &mut hover_tip, &mut tips);
        let active_tip = tips.active(hover_tip.as_ref());
        // `NEEDY_TIP_LOG=1`: журнал показа/смены/скрытия подсказки (проверка «наложений» у игрока)
        if std::env::var("NEEDY_TIP_LOG").is_ok() {
            let now = if let Some(t) = active_tip {
                format!("{}:{}", if t.tutorial { "PienTorial2D" } else { "Tooltip2D" }, t.body.chars().take(24).collect::<String>())
            } else if hover_status.is_some() {
                "StatusTooltip2D".to_string()
            } else {
                String::new()
            };
            if now != tip_log {
                eprintln!("TIP {} {}", if now.is_empty() { "hide" } else { "show" }, now);
                tip_log = now;
            }
        }
        if let Some(tip) = active_tip.filter(|_| chip_get.as_ref().is_none_or(|c| !c.blocks_clicks())) {
            // курсор в координатах холста (Y вверх) — как для попаданий `TooltipCaller`
            let cursor = hover_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); (mx / k, CANVAS_H - my / k) });
            // метрика тем же шрифтом и кеглем, что и `Kind::Text` (иначе перенос/ширина разъедутся)
            let measure = |s: &str, size: f32| FONT.with(|f| measure_text(s, f.borrow().as_ref(), (size * k) as u16, 1.0).width / k);
            let items = scene::tooltip_layout(tip, cursor, scene::Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H }, &measure);
            for it in &items {
                if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                    ensure_tex(&mut tex, &sp.png).await;
                }
            }
            draw_items(&items, &tex, k);
        }
        // `StatusTooltip2D`: панель по префабу (`tuuti.png` 600×826, строки `DiffParent`) на противоположной
        // курсору половине экрана (`SlidePosition`, x = ±406 от центра). `ChipGetCover` её скрывает.
        if let Some(v) = hover_status.as_ref().filter(|_| chip_get.as_ref().is_none_or(|c| !c.blocks_clicks())) {
            let items = scene::status_tooltip_layout(v, scene::Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H }, hover_status_right);
            for it in &items {
                if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                    ensure_tex(&mut tex, &sp.png).await;
                }
            }
            draw_items(&items, &tex, k);
        }
        // сценарий для автоматической проверки: open:<App> | click:<Action> | note
        let mut click: Option<(f32, f32)> = None;
        let mut forced_action: Option<String> = None;
        let mut forced_note: Option<usize> = None;
        let mut forced_adv = false;
        let mut forced_pick: Option<usize> = None;
        let mut forced_point: Option<(f32, f32)> = None;
        if frame % 6 == 0 {
            if let Some(step) = script.pop() {
                if let Some(a) = step.strip_prefix("open:") {
                    // `Shortcut.openPillWindows`: ярлык «おくすり» открывает окна препаратов по «ями»
                    if a == "Pills" {
                        let yami = g.status.get(StatusType::Yami);
                        for (w, need) in [("PillDypass", 0), ("PillPuron", 20), ("PillHipron", 40), ("PillHappa", 60), ("PillPsyche", 80)] {
                            if yami >= need { g.windows.new_window(w, false); }
                        }
                    } else {
                        g.windows.new_window(a, false);
                    }
                }
                if step == "start" { forced_click = Some("@start".into()); }
                if step == "completed" { g.flags.now_ending = true; g.flags.ending_completed = true; g.flags.now_ending_name = Some("Completed".into()); } // режим `Ending_Completed` (слот Data0)
                if let Some(a) = step.strip_prefix("sc:") { forced_click = Some(a.to_string()); }
                if let Some(a) = step.strip_prefix("click:") { forced_action = Some(a.to_string()); }
                // стенд: "stat:Stress:90" — изменить стат на ходу (для снимка `+N` в графике)
                if let Some(s) = step.strip_prefix("stat:") {
                    if let Some((n, v)) = s.split_once(':') {
                        if let (Some(ty), Ok(v)) = (StatusType::from_name(n.trim()), v.trim().parse()) { g.status.set(ty, v); }
                    }
                }
                if let Some(i) = step.strip_prefix("note") { forced_note = Some(i.parse().unwrap_or(0)); }
                if step == "adv" || step == "w" { forced_adv = true; }
                if let Some(t) = step.strip_prefix("type:") { if g.windows.is_app_open("Login") { login_text.push_str(t); } }
                if let Some(i) = step.strip_prefix("pick:").and_then(|i| i.parse().ok()) { forced_pick = Some(i); }
                if let Some(p) = step.strip_prefix("hover:") {
                    if let Some((x, y)) = parse_canvas_point(p) { hover_at = Some((x, y)); }
                }
                if let Some(p) = step.strip_prefix("at:") {
                    if let Some((x, y)) = parse_canvas_point(p) { forced_point = Some((x, y)); }
                }
                // стенд: `wheel:<px>` — прокрутить ленту комментариев (`Live.CommentScroll`) для снимка
                if let Some(d) = step.strip_prefix("wheel:").and_then(|v| v.parse::<f32>().ok()) { live_scroll = (live_scroll + d).max(0.0); }
                // стенд снимка курсора: `cursor:at:<x>;<y>` — нарисовать курсор в точке холста
                if let Some(p) = step.strip_prefix("cursor:at:") {
                    if let Some((x, y)) = parse_canvas_point(p) { cursor_at = Some((x, y)); }
                }
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) { let (mx, my) = mouse_position(); click = Some((mx / k, CANVAS_H - my / k)); }
        // `ImageViewer`: открытая картинка перекрывает всё, клик закрывает её (а не окна под ней)
        if viewer.is_some() && click.is_some() { viewer = None; click = None; }
        if let Some(target) = forced_click.take() {
            if let Some(h) = hits.iter().find(|h| h.app == target) { click = Some((h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0)); }
        }
        // стенд: `at:<x>,<y>` — клик по точке холста (например, по голове Аме)
        if let Some(p) = forced_point.take() { click = Some(p); }
        // клик этого кадра (до того, как его заберёт окно/кнопка): `DelaySkippable` в оригинале
        // прерывается любым нажатием мыши
        let any_click = click.is_some();
        // `Event_ClickSe` (компонент на `GameManager`): `SE_poko` на любое нажатие мыши/Click
        let click_se = any_click;
        // `Ending_Meta`: кнопки `MetaCanvas` (клик или стендовые `pick:N`/`adv`)
        if let Some(m) = meta.as_mut() {
            if forced_adv {
                m.skip();
            }
            if let Some(i) = forced_pick {
                if m.waiting_click && m.click(i + 1) {
                    click = None;
                }
            }
            if m.waiting_click {
                if let Some((cx, cy)) = click {
                    let (b1, b2) = meta_button_rects(&roots);
                    let inside = |r: SRect| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h;
                    if b1.is_some_and(inside) {
                        m.click(1);
                        click = None;
                    } else if b2.is_some_and(inside) {
                        m.click(2);
                        click = None;
                    }
                }
            }
        }
        // `ChipGetCover`: `_cover.blocksRaycasts` — пока карточка видна (и пока гаснет), клики до окон не доходят.
        // `Next` (`_next.OnClickAsObservable`) → `EndGet()`; остальной экран просто съедает клик.
        if let Some(cg) = chip_get.as_ref() {
            if cg.blocks_clicks() {
                if let Some((cx, cy)) = click {
                    let on_next = chip_next_rect.is_some_and(|r| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h);
                    if on_next {
                        if let Some(c) = chip_get.as_mut() { c.begin_close(chip_now); }
                    }
                }
                click = None;
            }
        }
        // `NgoEvent.DelaySkippable(224000)`: клик мышью прерывает ролик (`PlayMV`),
        // не проваливаясь в окна под ним; дальше играет `BGM_InternetOverdose8bit`
        if mv_shown && click.is_some() {
            video = None;
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
            want_bgm = Some(("BGM_InternetOverdose8bit".into(), true));
            click = None;
        }
        if daypass.is_some() || yearspass.is_some() { click = None; } // `RaycastBlocker` заставок
        // `Poem`: полноэкранный `PoemCover` перекрывает окна; клик — `SkipPoem` (`sequence.Kill(complete: true)`).
        // В оригинале кнопка `ClickToSkip` не подключена (у Button пустой `m_OnClick`), но экран по заданию скипается.
        if poem_show.is_some() {
            if click.is_some() {
                if let Some(p) = poem_show.as_mut() {
                    if poem_finish(p, get_time()) && p.blocking { pb_wait = 0; }
                }
            }
            click = None;
        }
        // `Action_HaishinStart`: клик по экрану во время рекламы банка отменяет ожидание (`cts.Cancel`)
        if bank_ad && g.windows.is_app_open("Bank") && click.is_some() {
            if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE bank skip by click {:?} f={frame}", click); }
            g.windows.close_app("Bank");
            want_stop = true;
            want_bgm = Some((needy::audio::start_cast_bgm(g.status.get(StatusType::DayIndex), g.status.get(StatusType::Follower)).to_string(), true));
            bank_ad = false;
            bank_bgm = false;
            click = None;
        }
        // зона растяжения у границы окна лежит поверх его кнопок (`_*Edge`, `_*Point` в `WindowBase`): верхнее окно под курсором
        let edge_at = |hits: &[scene::Hit], cx: f32, cy: f32| -> Option<(String, needy::windows::Edge, bool)> {
            if taskbar_hit_at(hits, (cx, cy)) { return None; } // панель задач выше окон
            for (app, r, kind) in win_rects.iter().rev() {
                let is2d = titles.get(app).is_some_and(|a| a.is2d);
                let sc = if is2d { 0.926 } else { 1.0 };
                // `Window_Compact`/`Window_NoInteractive` без `Edges`: растягивать нечего, но клик они всё равно перекрывают
                if *kind == needy::windows::WinKind::Normal {
                    if let Some(e) = needy::windows::Edge::hit(is2d, r.w / sc, r.h / sc, (cx - r.x) / sc, (cy - r.y) / sc) { return Some((app.clone(), e, is2d)); }
                }
                if cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h { return None; } // окно накрыто телом верхнего
            }
            None
        };
        // клик по кнопке окна (крестик/свернуть/развернуть) важнее зоны растяжения: в префабе `Button_*` лежат внутри
        // `Header`, и растяжение не должно их перекрывать (иначе «крестик» не закрывает окно)
        let on_window_button = click.is_some_and(|(cx, cy)| {
            win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
                .is_some_and(|(_, hs)| hs.iter().any(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h))
        });
        if resize.is_none() && !on_window_button {
            if let Some((cx, cy)) = click {
                if let Some((app, e, is2d)) = edge_at(&hits, cx, cy) {
                    if !g.windows.is_app_open("EndingDialog") || app == "EndingDialog" {
                        g.windows.touched(&app);
                        if let Some(w) = g.windows.get(&app) { resize = Some((app, e, (cx, cy), (w.x, w.y, w.w, w.h), is2d)); click = None; }
                    }
                }
            }
        }
        // курсор над зоной растяжения рисуется своим спрайтом в конце кадра (`src/cursor.rs`), системный скрыт
        // кнопка действия в окне
        let mut do_rect: Option<(SRect, f32)> = None;
        if std::env::var("NEEDY_DEBUG_HITS").is_ok() {
            for (r, hs) in &win_hits { for h in hs { if h.action.contains("close") { eprintln!("HIT {} {:?} r={:?}", h.action, h.rect, r); } } }
        }
        let mut do_action: Option<String> = forced_action;
        // `TimePassDialog.OnSubmit` подтверждает уже выбранную команду (без повторного `SE_command_execute`).
        let mut confirm_now = false;
        // клик, попавший в кнопку окна/интерфейс, не должен ещё и листать реплику JINE
        let mut ui_click = false;
        // стрим, который запросило событие (`Action_HaishinStart`), выполняем тем же путём, что и ручной
        if let Some((a, l)) = pending_haishin.take() { neta_chosen = Some((a, l)); do_action = Some("haishin_start".into()); }
        if let Some((cx, cy)) = click {
            // панель задач рисуется над окнами (`Taskbar` Canvas order 31): её кнопки получают клик первыми
            if !taskbar_hit_at(&hits, (cx, cy)) {
                // верхнее окно, накрывающее точку, и только его кнопки (иначе «крестик» работал лишь у самого верхнего окна)
                if let Some((_, hs)) = win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    if let Some(h) = hs.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h) { do_action = Some(h.action.clone()); do_rect = Some((h.rect, cx)); ui_click = true; }
                }
            }
            if std::env::var("NEEDY_DEBUG_HITS").is_ok() {
                eprintln!("CLICK {cx:.0},{cy:.0} → {do_action:?}");
                if win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h).is_none() {
                    eprintln!("  windows: {:?}", win_hits.iter().map(|(r, _)| (r.x, r.y, r.w, r.h)).collect::<Vec<_>>());
                }
                if let Some((wr, hs)) = win_hits.iter().rev().find(|(r, _)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h) {
                    eprintln!("  window r={wr:?}: {:?}", hs.iter().map(|h| (h.action.as_str(), h.rect.x, h.rect.y, h.rect.w, h.rect.h)).collect::<Vec<_>>());
                    for (i, h) in hs.iter().enumerate() {
                        let inside = cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h;
                        if inside { eprintln!("    #{i} {} {:?}", h.action, h.rect); }
                    }
                }
            }
        }
        // клик по окну поднимает его наверх (самое верхнее из накрытых точкой) — ДО обработки кнопки.
        // Иначе `ActionButton` открывает новое окно (`TimePassDialog`, `Result`, `Jine`), а `Touched`
        // кликнутого окна срабатывает после и кладёт его поверх только что открытого: игрок видит,
        // что «кнопка ничего не сделала» (окно сна впереди подтверждения «до завтра»).
        raise_clicked_window(&mut g.windows, click.filter(|p| !taskbar_hit_at(&hits, *p)), &win_rects);
        // клик по окну = взаимодействие с окном (`WindowManager.Touched`): подсказка гаснет
        // (`EventManager.ExecuteActionConfirmed` → `TooltipManager.Hide()`; ввод указателя на окно
        // снимает `TooltipCaller` и прячет подсказку через `OnPointerExit`)
        if click_on_window(click, &win_rects) {
            tips.hide_tutorial("click on window");
        }
        if let Some(act) = do_action.clone() {
            if act == "timepass:ok" {
                // `TimePassDialog.OnSubmit`: закрыть окно и `await ExecuteActionConfirmed(actionType, cmdType)`
                do_action = None;
                g.windows.close_app("TimePassDialog");
                if let Some(a) = pending_timepass.take() {
                    do_action = Some(a);
                    confirm_now = true;
                    ui_click = true;
                }
            } else if act == "timepass:cancel" {
                // `Close()`: только закрывает подтверждение — время, статы и `Moved` не меняются
                do_action = None;
                g.windows.close_app("TimePassDialog");
                pending_timepass = None;
                ui_click = true;
            } else if act == "ame:nade" {
                // `App_Webcam.Nade` + `WebCamManager.happy`: поглаживание головы Аме в окне веб-камеры
                do_action = None;
                let yami = g.status.get(StatusType::Yami);
                let love = g.status.get(StatusType::Love);
                let before = ame_clip.clone();
                // `hidegirl` в порте не включается; текущий клип — `ame_clip`
                let n = needy::webcam::nade(g.flags.is_horror, &ame_clip, false, yami, love);
                if n.sound {
                    want_se.push("SE_nadenade_1".into());
                }
                if let Some(c) = n.clip {
                    // клип `happy` может отсутствовать в выгрузке — берём ближайший существующий, чтобы Аме реагировала
                    if let Some(clip) = needy::webcam::first_existing(&[c, "stream_ame_smile", "stream_ame_idle_happy_a", "stream_ame_idle"], |name| clips.contains_key(name)) {
                        ame_clip = clip.to_string();
                        ame_t0 = frame as f32 / 60.0;
                    }
                }
                if std::env::var("NEEDY_DEBUG_NADE").is_ok() {
                    eprintln!("NADE hit clip {before} → {ame_clip} horror={} yami={yami} love={love} sound={} want={:?} shader={shader_active:?} video={}", g.flags.is_horror, n.sound, n.clip, video.is_some());
                }
                // `Amehead._button` → `NadeNade` (`Action_PlayIchatuku*`): считаем клики; `baseAnim`,
                // очередь эффектов действия (`fx_queue`), JINE и таймеры не трогаются — действие идёт дальше.
                if let Some(task) = nade_task.as_mut() {
                    if task.nade() {
                        let id = task.id.clone();
                        nade_task = None;
                        // `NadeNade`: `TooltipManager.Hide()` — до `SE_nadenade_2` (`tick` его уже не покажет)
                        tips.hide("nade done");
                        want_se.push("SE_nadenade_2".into());
                        // `NadeNade` → callback: `AddQueueWithKusoreps(CommandTweet(...))` и `endEvent()`,
                        // затем `ExecuteActionConfirmed`: `ApplyStatus` → `TimePass`.
                        let _ = g.finish_nade_action();
                        let tid = g.command_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                        if !tid.is_empty() { g.add_tweet(&tweets_t, &tid); }
                        if !g.tweet_queue.is_empty() { g.windows.new_window("Result", true); result_timer = 150; }
                        let act_name = g.cmds.iter().find(|c| c.id == id).map(|c| c.parent_act.clone()).unwrap_or_else(|| id.clone());
                        for e in g.get_hinted_chip(&act_name) { enq(&mut runner, &mut ending_q, &e); }
                        g.windows.closeable("Webcam");
                        status_line = format!("{id}: поглажено 3 раза");
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NADE done {id} queue {} love={} stress={}", g.tweet_queue.len(), g.status.get(StatusType::Love), g.status.get(StatusType::Stress)); }
                    } else {
                        status_line = format!("поглаживание {}/{}", task.seen, task.need);
                        // `nadeCount.Where(v == firstValue + 1)` → `Show(Tooltip_more)`
                        if task.seen == 1 {
                            if let Some(t) = tips.nade.as_mut() {
                                t.more();
                            }
                        }
                    }
                }
            } else if act == "ending:Needy" {
                // `ActionButtonNeedy` (`AsobuNeedy`): `EventManager.AddEvent<Action_Needy>` — концовка Needy
                do_action = None;
                enq(&mut runner, &mut ending_q, "Ending_Needy");
            } else if act == "ideon:start" {
                // `ActionIdeon.OnCommand`: `EventManager.AddEvent<HaishinStart_Ideon>()` — стрим Ideon
                do_action = None;
                g.windows.close_app("Ideon_taiki");
                enq(&mut runner, &mut ending_q, "HaishinStart_Ideon");
            } else if act == "live:speed" {
                // `Live.ToggleSpeed` → `Live.setSpeed` (`SE_piporo`, `Settings.haishinSpeed`)
                do_action = None;
                if let Some(sess) = live_s.as_mut() {
                    sess.toggle_speed();
                    settings.haishin_speed = sess.speed;
                    let _ = settings.save(&settings_path);
                    want_se.push("SE_piporo".into());
                }
            } else if act == "live:skip" {
                // `LiveScenario.SkipScenario`: очередь заменяется на `SE_piyo`, затем `EndScenario`
                do_action = None;
                if let Some(sess) = live_s.as_mut() { sess.skip(); }
            } else if act == "chipget:next" {
                // `ChipGetCover._next.OnClickAsObservable` → `EndGet()`
                do_action = None;
                if let Some(c) = chip_get.as_mut() { c.begin_close(get_time() as f32); }
            } else if let Some(a) = act.strip_prefix("chip:") {
                // `NetaChipAlpha.SetChooseable` → `Chooser.Choosed(type, level)`, затем `ShowKaimaku`
                let slots = neta::slots(&g.neta, neta_page);
                neta_chosen = slots.iter().find(|(al, _)| *al == a).copied();
                do_action = None;
            } else if let Some(p) = act.strip_prefix("neta:page:") {
                // `ShowAlphaChip(page)`: смена страницы сбрасывает выбор
                let pages = neta::page_count();
                neta_page = match p {
                    "next" => (neta_page + 1).min(pages.saturating_sub(1)),
                    "prev" => neta_page.saturating_sub(1),
                    n => n.parse::<usize>().unwrap_or(neta_page).min(pages.saturating_sub(1)),
                };
                neta_chosen = None;
                do_action = None;
            } else if act == "neta:reselect" {
                // `backButton`: `ShowAlphaChip((int)alpha / MAXCHIPSHOWING)`
                do_action = None;
                if let Some((a, _)) = neta_chosen.take() {
                    neta_page = neta::ALPHAS.iter().position(|x| *x == a).unwrap_or(0) / neta::PER_PAGE;
                }
            } else if act == "dinder:nope" || act == "dinder:like" {
                do_action = None;
                if act == "dinder:nope" {
                    if let Some(d) = deck.as_mut() { d.nope(&mut roll); }
                } else {
                    // `App_Deai.prefab`: «В моем вкусе» — `ActionButton` с `actionType: 39` (`InternetDeai`),
                    // а не локальная анимация. `ActionButton.OnCommand` → `CommandAction(InternetDeai)` →
                    // `Action_InternetDeai2` (`OnChoosed`, твит, `getHintedChip`); иначе подсказка
                    // `InternetDeai` (ASMR 5 / Taiken 4) висела на «Интернет» вечно.
                    if g.action_block("InternetDeai").is_none() {
                        if let Some(d) = deck.as_mut() { let _ = d.like(); }
                    }
                    do_action = Some("InternetDeai".into());
                }
            } else if act == "login:go" {
                // кнопка `login` активна, только пока в поле пароль (`Login.couldLogin`); клик добавляет `Scenario_loop1_day0_night_AfterLogin`
                do_action = None;
                if g.windows.is_app_open("Login") && scene::login_password_ok(&login_text) {
                    tips.hide("login");
                    enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterLogin");
                    // `Scenario_loop1_day0_night_AfterLogin.startEvent`: Webcam + базовая анимация, TaskManager,
                    // закрыть Login, BGM_mainloop_normal, спрятать LoginShortCut
                    g.windows.new_window("Webcam", false);
                    ame_clip = "stream_ame_idle".to_string();
                    ame_t0 = frame as f32 / 60.0;
                    g.windows.new_window("TaskManager", false);
                    g.windows.close_app("Login");
                    want_bgm = Some(("BGM_mainloop_normal".into(), true));
                    scene::set_alpha(&mut roots, "LoginShortCut", 0.0);
                    hits = scene::shortcuts_ex(&roots, start_open);
                    list = scene::draw_list_ex(&roots, Some(&only), start_open);
                }

            } else if act.starts_with("pic:") {
                // `MyPictureController_Sprit`: папка/«назад»/картинка в обычном окне (не только boot)
                do_action = None;
                if let Some(f) = pic_action(&act, &mut pic_open, &mut pic_scroll) {
                    ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                    viewer = Some(f.to_string());
                }
            } else if let Some(f) = image_viewer_file(&act) {
                // `PoketterCell.FetchTweetImage`: клик по картинке твита → `ImageViewerHelper.OpenImageViewer`
                do_action = None;
                ensure_tex(&mut tex, &format!("pics/{f}.png")).await;
                viewer = Some(f.to_string());
            } else if act == "poke:mv" {
                // `PlayMV`: StopBgm, ролик на весь экран, через 2 с BGM, 224 с или Esc — стоп и 8-bit BGM
                do_action = None;
                fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Video(_) | needy::actionfx::Fx::Bgm(_)));
                fx_queue.push((frame, needy::actionfx::Fx::Video("INTERNETOVERDOSE".into())));
                for (ms, op) in needy::audio::mv_bgm_ops() {
                    let at = frame + (ms as f32 * 0.06) as u64;
                    match op {
                        None => want_stop = true,
                        Some(id) => fx_queue.push((at, needy::actionfx::Fx::Bgm(id.into()))),
                    }
                }
                fx_queue.push((frame + (needy::audio::MV_DURATION_MS as f32 * 0.06) as u64, needy::actionfx::Fx::Video(String::new())));
            } else if let Some(p) = act.strip_prefix("pill:dose:") {
                // `SheetView._sheet.OnClickAsObservable` → `OnDose`: звук, `Shake`, следующая таблетка, счётчик
                do_action = None;
                *pill_dose.entry(p.to_string()).or_insert(0) += 1;
                pill_shake.insert(p.to_string(), get_time());
                want_se.push("SE_piporo".into());
            } else if act == "wrist:go" {
                // `WristcutView._goButton`: разрез (`SE_zubasi`), подпись = остаток; после последнего — `_finishButton`
                do_action = None;
                if wrist_remaining > 0 {
                    wrist_scars.push(wrist_bar_y);
                    wrist_remaining -= 1;
                    wrist_label = Some(wrist_remaining.to_string());
                    want_se.push("SE_zubasi".into());
                    if wrist_remaining == 0 {
                        // `Take(cutCount).OnCompleted` → ещё один `OnGo`, 80 мс, затем `ActionButton` (команда `Darkness`)
                        wrist_scars.push(wrist_bar_y);
                        g.windows.close_app("Darkness");
                        do_action = Some("Darkness".into());
                    }
                }
            } else if let Some(r) = act.strip_prefix("ld:") {
                do_action = None;
                // `DataPrefab.Resume`/`App_LoadDataComponent.StartGame`: StopBgm + SE_command_execute
                want_stop = true;
                want_se.push("SE_command_execute".into());
                let p: Vec<&str> = r.split(':').collect();
                match p.as_slice() {
                    ["load", n, d] => if let (Ok(n), Ok(d)) = (n.parse::<u32>(), d.parse::<u32>()) {
                        if let Ok(loaded) = boot_slots.load_file(&needy::boot::Slots::file_name(n, d)) {
                            g = loaded; boot_slot = n; runner = Runner::new();
                            last_saved_day = g.status.get(StatusType::DayIndex);
                            // новая сессия: интерфейсные истории/заставки прошлой игры не тащим
                            jine_msgs.clear(); jine_opts.clear(); jine_part = None; jine_scroll = 0.0;
                            tekitou = needy::jine::Tekitouhenji::new();
                            timeline = needy::poketter::Timeline::default(); live_s = None; live_comments.clear();
                            fx_queue.clear(); daypass = None; yearspass = None;
                            last_day = -1; last_part = -1;
                            // `App_LoadDataComponent.StartGame` перезапускает сцену: `CleanOnLoad` + `RandomizeAmeAnimation`
                            let c = load_scene_windows(&mut g, &mut roll);
                            if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = frame as f32 / 60.0; }
                            basic_opened = true;
                            load_entry = false;
                            just_loaded = true;
                            status_line = format!("загружено Data{n}_Day{d}");
                        }
                    },
                    ["new", n] => if let Ok(n) = n.parse::<u32>() {
                        g = Game::new(); boot_slot = n; runner = Runner::new();
                        last_saved_day = -1;
                        jine_msgs.clear(); jine_opts.clear(); jine_part = None; jine_scroll = 0.0;
                        tekitou = needy::jine::Tekitouhenji::new();
                        timeline = needy::poketter::Timeline::default(); live_s = None; live_comments.clear();
                        fx_queue.clear(); daypass = None; yearspass = None;
                        last_day = -1; last_part = -1;
                        // `StartOver`: пустая сцена, окна откроет `WindowManager.Start`
                        basic_opened = false;
                        load_entry = false;
                        status_line = format!("новая игра в слоте {n}");
                    },
                    _ => {}
                }
            } else if let Some(i) = act.strip_prefix("jine:opt:").and_then(|i| i.parse::<usize>().ok()) {
                do_action = None;
                if let Some(t) = jine_opts.get(i).cloned() { push_jine_msg(&mut jine_msgs, &mut jine_part, g.status.get(StatusType::DayPart), false, t); want_se.push("SE_jine_send_stamp".into()); forced_pick = Some(i); }
            } else if let Some(i) = act.strip_prefix("jine:stamp:").and_then(|i| i.parse::<usize>().ok()) {
                do_action = None;
                if frame >= jine_stamp_lock {
                    if let Some(f) = scene::stamp_file(i, needy::settings::current_lang()) {
                        push_jine_msg(&mut jine_msgs, &mut jine_part, g.status.get(StatusType::DayPart), false, format!("\u{1}stamp:{f}"));
                        want_se.push("SE_jine_send_stamp".into());
                        jine_stamp_lock = frame + 30;
                        // `JineManager.OnChangeHistory`: стикер игрока — вход `EventTekitouhenji`
                        if let Some(kind) = scene::USER_STAMPS.get(i) {
                            tekitou.on_stamp(get_time(), kind);
                        }
                        // `Scenario_loop1_day1_day`: подписка на стикер игрока — `Hide()`,
                        // `ShowTutorial(tooltip_day2)`, `endEvent()` (сам стикер уже отправлен)
                        if day1_wait_stamp && runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day1_day") {
                            day1_wait_stamp = false;
                            tips.show_tutorial(scene::tutorial_by_id("tooltip_day2"));
                        }
                    }
                }
            } else if act == "jine:bottom" {
                do_action = None;
                jine_scroll = 0.0;
            } else if act == "jine:send" {
                do_action = None;
                jine_send = true;
            } else if act.starts_with("cp:") {
                do_action = None;
                if let Some(c) = cp.as_mut() {
                    // сценарий стенда (`click:cp:lang:10`) приходит без прямоугольника: ползункам он нужен,
                    // подтверждению/отмене/языку — нет
                    let (r, cx) = do_rect.unwrap_or((SRect { x: 0.0, y: 0.0, w: 100.0, h: 1.0 }, 0.0));
                    match cp_action(&act, r, cx, c) {
                        Some(true) => {
                            settings.bgm_volume = c.bgm; settings.se_volume = c.se; settings.set_lang(CP_LANGS[c.lang]); settings.resolution = res_name(c.res).into(); apply_resolution(&settings.resolution); needy::settings::select_lang(CP_LANGS[c.lang]); apply_font(CP_LANGS[c.lang]); let _ = settings.save(&settings_path); audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                            // `Settings.CurrentLanguage.Subscribe`: подписи ярлыков/меню «Пуск» строятся заново,
                            // открытая лента Poketter переводит тела твитов
                            list = scene::draw_list_ex(&roots, Some(&only), start_open);
                            hits = scene::shortcuts_ex(&roots, start_open);
                            timeline.relocalize(&tweets_t, &krep_t, needy::settings::current_lang());
                            g.windows.close_app("ControlPanel"); cp = None;
                        }
                        Some(false) => {
                            // `ControllPanelView.dismissButton`/`ResetVolume`: вернуть звук к значениям на момент открытия
                            audio.set_volumes(needy::audio::channel_gain(settings.bgm_volume), needy::audio::channel_gain(settings.se_volume));
                            g.windows.close_app("ControlPanel"); cp = None;
                        }
                        None => {
                            // `OnValueChangedAsObservable` у слайдеров: `ChangeVolume(BGM/BANK, floor(v)*0.01)`,
                            // `ChangeSeVolume(v*0.01)` — звук меняется сразу, ещё до OK; на SE ещё `SE_per`
                            if act == "cp:bgm" || act == "cp:se" {
                                audio.set_volumes(needy::audio::channel_gain(c.bgm), needy::audio::channel_gain(c.se));
                                if do_rect.is_some() { cp_drag = Some((act.clone(), r)); }
                                if act == "cp:se" && frame >= cp_se_preview {
                                    want_se.push("SE_per".into());
                                    cp_se_preview = frame + 100;
                                }
                            }
                        }
                    }
                }
            } else if let Some(app) = act.strip_prefix("win:grab:") {
                do_action = None;
                drag = click.map(|(cx, cy)| (app.to_string(), cx, cy));
            } else if let Some(app) = act.strip_prefix("win:close:") {
                do_action = None;
                // у `Webcam` крестик сворачивает окно (в оригинале `Event_WebCamAngry` возвращает его на место)
                g.windows.close_button(app);
            } else if let Some(app) = act.strip_prefix("win:max:") {
                do_action = None;
                g.windows.toggle_maximize(app);
            } else if let Some(app) = act.strip_prefix("win:min:") {
                do_action = None;
                g.windows.minify_app(app);
            } else if act == "uraura:tweets" {
                // `_uraUraAccount.OnClickAsObservable()` (кнопка на узле `Hint`): `sequence.Play()`
                do_action = None;
                if g.windows.is_app_open("Uratter") {
                    let now = get_time();
                    uraura_view.get_or_insert_with(|| needy::uraura::View::open(now)).click_account(now);
                }
            } else if act == "uraura:follow" {
                // `_followRequest`: `SE_piporo`, `Delay(MIDDLE)`, `SE_Error` + `_blocked`, `Delay(MIDDLE)`, `osimai`
                do_action = None;
                if g.windows.is_app_open("Uratter") {
                    let now = get_time();
                    let first = uraura_view.as_ref().is_none_or(|v| v.follow_click.is_none());
                    uraura_view.get_or_insert_with(|| needy::uraura::View::open(now)).click_follow(now);
                    if first { want_se.push("SE_piporo".into()); }
                }
            } else if act == "poem:skip" {
                // стенд: `Poem.SkipPoem()` — завершить текущую поэму (текст сразу полный)
                do_action = None;
                if let Some(p) = poem_show.as_mut() {
                    if poem_finish(p, get_time()) && p.blocking { pb_wait = 0; }
                }
            } else if act == "die:submit" {
                // `Dielog.OnSubmit` (кнопки `CloseButton`/`ConfirmButton` окна `Die`): `AddEvent<Scenario_horror_day3_day_AfterSine>`
                do_action = None;
                let next = "Scenario_horror_day3_day_AfterSine";
                let already = runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
                if !already {
                    enq(&mut runner, &mut ending_q, next);
                    status_line = "Die → AfterSine".into();
                }
            } else if act == "hakkyo:submit" {
                // `HakkyoDialog.OnSubmit` (обе кнопки): `AddEvent<Scenario_horror_day4_day_hakkyoed>`;
                // окно закроет первый `["close","Hakkyo"]` самого события
                do_action = None;
                let next = "Scenario_horror_day4_day_hakkyoed";
                let already = runner.current.as_ref().is_some_and(|a| a.event == next) || runner.queued().contains(&next);
                if !already {
                    enq(&mut runner, &mut ending_q, next);
                    status_line = "Hakkyo → hakkyoed".into();
                }
            } else if act == "ending:submit" {
                // `EndingDialog.OnSubmit` → `CallEnding`: `CleanAll`, скрыть курсор, синий экран `EndingManager`
                do_action = None;
                if let Some(name) = g.flags.now_ending_name.clone() {
                    let full = ending_full_id(&name);
                    g.windows.clean_all();
                    settings.add_mita_end(&full);
                    let _ = settings.save(&settings_path);
                    // `EndingManager.Awake`: StopAll → SE_bluescreen; StopAll нельзя откладывать
                    // в конец кадра (`want_stop_all`) — он оборвал бы только что запущенный звук.
                    audio.enter_ending_screen().await;
                    ending_screen = Some(EndingScreenState { id: full, jisatu: false, t0: get_time(), clicked: None });
                    status_line = format!("экран концовки: {name}");
                }
            } else if act == "reboot:cancel" {
                do_action = None;
                g.windows.close_app("RebootDialog");
            } else if act == "reboot:ok" {
                // `RebootDialog.OnSubmit`: `StopBgm`, `CleanAll`, `ResetShader`, `LoadScene("BiosToLoad")`
                do_action = None;
                want_stop = true;
                g.windows.clean_all();
                shader_active.clear();
                shader_tween = None;
                shader_w = 0.0;
                shader_fade_out = false;
                g = Game::new();
                runner = Runner::new();
                ending_q.clear();
                playback = None;
                needy = None;
                needy_prompt = None;
                live_s = None;
                timeline = needy::poketter::Timeline::default();
                jine_msgs.clear();
                jine_opts.clear();
                tekitou = needy::jine::Tekitouhenji::new();
                poke_state.clear();
                poke_feeds.clear();
                poke_fresh.clear();
                fx_queue.clear();
                daypass = None;
                last_day = -1;
                last_part = -1;
                last_saved_day = -1;
                result_view.clear();
                result_reps.clear();
                start_open = false;
                boot_menu = needy::boot::start(&settings, std::path::Path::new("saves")).0;
                boot_dm = None;
                boot_dd_open = false;
                // BIOS заново: следующая сцена откроется `StartOver`/`Load`, флаг прошлой игры не тащим
                basic_opened = false;
                load_entry = false;
                boot_stage = 0;
                boot_frames = 0;
                boot_sound_stage = u8::MAX;
                status_line = "перезапуск: BiosToLoad".into();
            } else if act == "lastend:cancel" {
                // `adieuDialog.Close`/`sayonalastDialog.Close`: закрыть окно `LastEnd` и продолжить
                do_action = None;
                g.windows.close_app("sayonalastDialog");
                g.windows.close_app("LastEnd");
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("LASTEND cancel"); }
            } else if act == "lastend:ok" {
                // `OnSubmit`: `CleanAll`, `saveNumber = 0`, `isBackToLoad = false`, `LoadScene("WindowUITestScene")`
                // — чистая игра с первого дня, как `RebootDialog`, но без перезагрузки BIOS
                do_action = None;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("LASTEND ok → новая игра"); }
                want_stop = true;
                g.windows.clean_all();
                shader_active.clear();
                shader_tween = None;
                shader_w = 0.0;
                shader_fade_out = false;
                g = Game::new();
                runner = Runner::new();
                ending_q.clear();
                playback = None;
                meta = None;
                needy = None;
                needy_prompt = None;
                live_s = None;
                timeline = needy::poketter::Timeline::default();
                jine_msgs.clear();
                jine_opts.clear();
                tekitou = needy::jine::Tekitouhenji::new();
                poke_state.clear();
                poke_feeds.clear();
                poke_fresh.clear();
                fx_queue.clear();
                daypass = None;
                yearspass = None;
                last_day = -1;
                last_part = -1;
                last_saved_day = -1;
                result_view.clear();
                result_reps.clear();
                start_open = false;
                boot_dm = None;
                boot_dd_open = false;
                // `StartOver` на новой сцене: окна откроет `WindowManager.Start`, загрузки нет
                basic_opened = false;
                load_entry = false;
                boot_stage = 3;
                boot_frames = 0;
                boot_sound_stage = u8::MAX;
                status_line = "LastEnd: новая игра (WindowUITestScene)".into();
            } else if act == "shutdown:cancel" {
                do_action = None;
                g.windows.close_app("ShutDownDialog");
            } else if act == "shutdown:ok" {
                // `ShutDownDialog.OnSubmit`: `Application.Quit`
                break;
            } else if let Some(app) = act.strip_prefix("open:") {
                // ярлык приложения внутри окна (`Shortcut`, например «けいじばん»/«出会い系» в «Internet»): `NewWindow(app)` с звуком
                do_action = None;
                // `Live_gen.Start`: `StopBgm()` при открытии ручного стрим-генератора
                if app == "ManualHaishin" { want_stop = true; }
                if scene::shortcut_openable(app, g.flags.ending_completed || settings.all_endings_seen()) { g.windows.new_window(app, true); }
            } else if let Some(app) = act.strip_prefix("crash:") {
                do_action = None;
                g.windows.close_app(app);
                if app == "CrashMail" { enq(&mut runner, &mut ending_q, needy::mail::crash_mail_submit()); }
            } else if act == "haishin_start" {
                do_action = None;
                if let Some((alpha, level)) = neta_chosen.take() {
                    match g.start_haishin(alpha, level) {
                        Some(q) if q.iter().any(|n| n.starts_with("Ending_")) => { for n in &q { enq(&mut runner, &mut ending_q, n); } status_line = format!("стрим {alpha}_{level}: концовка"); }
                        Some(_) => {
                            // `EventManager.StartHaishin`: `isEventForcePushed` — идущее событие (ночная JINE-сцена)
                            // отменяется, его очередь очищается (`ClearEventQueue`)
                            runner.clear();
                            let al = g.flags.alpha.clone().unwrap_or_default();
                            // `Live.SetScenario`: на первом прохождении (`loop == 1`) день 1 даёт `Haishin_Day0`
                            let sctx = live::StreamCtx { day: g.status.get(StatusType::DayIndex), loop_count: 1, now_ending: g.flags.now_ending_name.as_deref(), is_gedatsu: g.is_gedatsu, is_horror: g.flags.is_horror, alpha: &al, level: g.flags.alpha_level };
                            if let Some((name, mut sess)) = live::choose_scenario(&sctx, &live_all).and_then(|n| live::Session::new_lang(&n, &live_all, &ten_t, &al, g.flags.alpha_level, needy::settings::current_lang()).map(|s| (n, s))) {
                                sess.ending = g.flags.now_ending_name.clone();
                                sess.set_speed(settings.haishin_speed);
                                sess.init_watcher(g.status.get(StatusType::Follower));
                                sess.update_detail(&mut roll);
                                // `LiveComment.sakujo`: в хоррор-день 29 удаление запрещено
                                sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
                                live_title = sess.title.clone();
                                live_jimaku.clear();
                                live_jimaku_shown = 0;
                                live_typing = None;
                                live_comments.clear();
                                live_scroll = 0.0;
                                live_end = None;
                                live_end_card = false;
                                live_next_at = frame as f32 / 60.0;
                                // `TenchanView.Start`: стрим начинается с позы Кангел (`stream_cho_akaruku`);
                                // веб-камеру (`WebCamManager`) `Action_HaishinStart` не трогает — клип Аме не меняем
                                ten_clip = needy::webcam::STREAM_DEFAULT_CLIP.into();
                                ten_t0 = frame as f32 / 60.0;
                                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP {ten_clip} (haishin {alpha}_{level})"); }
                                live_s = Some(sess);
                                // обучающий сценарий `Haishin_Day0` (даже если его запустили из `NetaChoose`)
                                // кончается `HaishinClean` + `AfterHaisin`, без `end_haishin`
                                tutorial_stream = name == "Haishin_Day0";
                                // `Action_HaishinStart`: сначала реклама банка (`NewWindow(Bank)`, `BANK_bank`),
                                // закрывается кликом (`cts.Cancel`) или через 15 с (9 с в `Darkness`), и только
                                // затем `startCast` открывает `Broadcast`; сценарий ждёт `bank_ad`
                                // `Action_HaishinStart`: `CleanOnCommand` (оставляет веб-камеру, диспетчер и плеер),
                                // `CloseApp(Webcam)`, `MinifyApp(Jine/Poketter)`, `CloseApp(NetaChoose)` —
                                // иначе открытая JINE/веб-камера остаётся поверх `Broadcast` и закрывает чат.
                                g.windows.clean_on_command(false, false);
                                g.windows.close_app("Webcam");
                                g.windows.minify_app("Jine");
                                g.windows.minify_app("Poketter");
                                g.windows.close_app("NetaChoose");
                                broadcast_after_bank = true;
                                g.windows.new_window("Bank", false);
                                bank_ad = true;
                                bank_t0 = None;
                                bank_bgm = false;
                                // `int seed = Random.Range(0, 300)`: редкая ветка `seed == 0` держит банк 9 с
                                bank_short = g.flags.alpha.as_deref() == Some("Darkness") && !g.flags.now_ending && g.roll(300) == 0;
                                // `Action_HaishinStart`: `Invert` включается только при `alpha == Darkness`
                                // (условие проверяется при применении `Fx::Shader`)
                                for (ms, fx) in needy::actionfx::shader_ops("Action_HaishinStart") { fx_queue.push((frame + (ms as f32 * 0.06) as u64, fx)); }
                                status_line = format!("стрим {alpha}_{level} идёт");
                            } else {
                                match g.end_haishin(&tweets_t, &mut roll) {
                                    Ok(q2) => { for n in &q2 { enq(&mut runner, &mut ending_q, n); } status_line = format!("стрим {alpha}_{level}: нет сценария, окончен"); }
                                    Err(e) => status_line = e,
                                }
                            }
                        }
                        None => {
                            // `StartHaishin`: `if (Moved) return;` — второй стрим за ход молча не начинается
                            let reason = if g.awaiting_notification() {
                                "Стрим: сначала нажмите уведомление «дальше»"
                            } else {
                                "Стрим: действие уже выполняется"
                            };
                            status_line = reason.into();
                            toast = Some((reason.into(), get_time()));
                        }
                    }
                    g.windows.close("NetaChoose");
                    neta_page = 0;
                }
            }
        }
        if let Some(id) = do_action.as_deref().and_then(|a| a.strip_prefix("comment:")).and_then(|i| i.parse::<u32>().ok()) {
            do_action = None;
            if let Some(sess) = live_s.as_mut() {
                // `LiveComment.sakujo` (`SE_pien`, текст гаснет, слот остаётся) или `hirou` (`SE_kirarin`)
                if sess.delete_comment(id, &mut g.status) {
                    want_se.push("SE_pien".into());
                    if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) { c.text.clear(); c.clickable = false; }
                } else if sess.pick_comment(id) {
                    // `Live.hirowareta`: `SE_kirarin` только пока в сценарии есть элементы
                    if sess.remaining() > 0 { want_se.push("SE_kirarin".into()); }
                    if let Some(c) = live_comments.iter_mut().find(|c| c.id == id) { c.clickable = false; }
                }
            }
        }
        // ход стрима: ровно как `LiveScenario.PlayScenario` — элемент, затем `UniTask.Delay(BASESPEED)`
        {
            let (mx, my) = mouse_position();
            let (cx, cy) = (mx / k, CANVAS_H - my / k);
            // `LiveComment.highlighted`: курсор над комментарием → `isGensoku`, цикл ждёт (`WaitWhile`)
            live_hover = None;
            // `LiveComment.highlighted`: при `isActiveReaction == false` (`isStartRead`, `isUncontrollable`,
            // `isOiwai`) курсор не подсвечивает и не останавливает стрим
            let reaction = live_s.as_ref().is_some_and(|s| !s.is_start_read && !s.uncontrollable && !s.is_oiwai);
            if reaction && g.windows.is_app_open("Broadcast") {
                live_hover = live_comment_rects.iter()
                    .find(|(_, r)| cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)
                    .map(|(id, _)| *id);
            }
            live_paused = live_hover.is_some();
        }
        let now = frame as f32 / 60.0;
        // печать субтитра: `TMP_Text.DOText(text, len * 0.05)` (`0.02` при `isHayakuti`)
        if let Some((t0, per)) = live_typing {
            let len = live_jimaku.chars().count();
            live_jimaku_shown = ((now - t0) / per).floor().max(0.0) as usize;
            if live_jimaku_shown >= len {
                live_jimaku_shown = len;
                live_typing = None;
            }
        }
        let mut stream_finish = false;
        // `startCast` → `NewWindow(Broadcast)` → `Live.Awake` → `SetScenario`: окно стрима открыло само
        // событие (`Status_Stress*_Night` → `Action_HaishinStart` и концовки `Ending_*_haishin` через
        // `event_ops`, `Ending_Yami`/`Ending_Completed_*` через скрипт концовки) — сессию создаёт порт.
        // Ручной запуск (`haishin_start`), тутор и стенд `NEEDY_STREAM` создают её раньше сами.
        if live_s.is_none() && !bank_ad && !broadcast_after_bank && !tutorial_after_bank && g.windows.is_app_open("Broadcast") {
            let al = g.flags.alpha.clone().unwrap_or_default();
            let sctx = live::StreamCtx { day: g.status.get(StatusType::DayIndex), loop_count: 1, now_ending: g.flags.now_ending_name.as_deref(), is_gedatsu: g.is_gedatsu, is_horror: g.flags.is_horror, alpha: &al, level: g.flags.alpha_level };
            if let Some((name, mut sess)) = live::choose_scenario(&sctx, &live_all).and_then(|n| live::Session::new_lang(&n, &live_all, &ten_t, &al, g.flags.alpha_level, needy::settings::current_lang()).map(|s| (n, s))) {
                sess.ending = g.flags.now_ending_name.clone();
                sess.set_speed(settings.haishin_speed);
                sess.init_watcher(g.status.get(StatusType::Follower));
                sess.update_detail(&mut roll);
                sess.delete_blocked = g.flags.is_horror && g.status.get(StatusType::DayIndex) == 29;
                live_title = sess.title.clone();
                live_jimaku.clear();
                live_jimaku_shown = 0;
                live_typing = None;
                live_comments.clear();
                live_scroll = 0.0;
                live_end = None;
                live_end_card = false;
                live_next_at = now;
                // `startCast`/`Ending_Yami`: `Uncloseable(Broadcast)` + `UnMovable(Broadcast)`
                g.windows.uncloseable("Broadcast");
                g.windows.unmovable("Broadcast");
                // `TenchanView.Start` + `HaishinFirstAnimation`: поза Кангел в начале стрима
                ten_clip = needy::webcam::haishin_first_animation(g.status.get(StatusType::DayIndex), g.flags.now_ending_name.as_deref(), g.flags.is_horror, &al, g.flags.alpha_level).into();
                ten_t0 = now;
                g.stream_started();
                tutorial_stream = name == "Haishin_Day0";
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP {ten_clip} (event haishin {name})"); }
                live_s = Some(sess);
            }
        }
        // `LiveScenario` существует только в открытом окне `Broadcast` (`Live.Awake` при
        // `NewWindow(Broadcast)`). Пока окна нет, сценарий не тикает: иначе после клика по рекламе
        // банка (`bank_ad = false`) его `PlayBgmByType` успел бы раньше mainloop-дорожки `startCast`,
        // и `startCast` перезаписал бы трек стрима (`BGM_event_emo`/`BGM_event_happy` → `BGM_mainloop_*`).
        let scenario_ready = live::scenario_tick_ready(g.windows.is_app_open("Broadcast"), bank_ad);
        if let Some(sess) = live_s.as_mut().filter(|_| scenario_ready) {
            // `Ending_Sucide_haishin.StartScenario`: `CloseApp(sayonalastDialog)` и ярлык `liveend` скрыт
            if sess.name == "Ending_Sucide_haishin" {
                g.windows.close_app("sayonalastDialog");
                scene::set_active(&mut roots, "liveend", false);
            }
            if let Some(t0) = live_end {
                // `LiveScenario.EndScenario`: `MIDDLE` мс на заставку, затем `Live.EndHaishin`
                if now - t0 >= live::MIDDLE as f32 / 1000.0 { stream_finish = true; }
            } else if !live_paused && !bank_ad && now >= live_next_at {
                // пока идёт реклама банка (`Action_HaishinStart`), сценарий стрима ещё не начался
                // `LiveScenario.StartScenario`: первой строкой сценарий включает свою музыку
                // (`PlayBgmByType` — единый слот: mainloop-дорожка `startCast` гаснет сама)
                if !sess.bgm_started {
                    sess.bgm_started = true;
                    // `Ending_Sucide_haishin.StartScenario`: `StopAll()` перед `BGM_wind`
                    if scenario_starts_with_stop_all(&sess.name) { want_stop_all = true; }
                    if let Some(b) = sess.bgm { want_bgm = Some((b.to_string(), sess.bgm_looped)); }
                }
                let followers = g.status.get(StatusType::Follower);
                if let Some(step) = sess.play_one(followers, &ten_t, &kuso_t, &mobs_t, &mut roll) {
                    live_next_at = now + step.delay_ms as f32 / 1000.0;
                    if let Some(t) = step.typing {
                        live_typing = Some((now, t.per_char_ms as f32 / 1000.0));
                        live_jimaku_shown = 0;
                    }
                    for o in step.outs {
                        match o {
                            live::Out::Jimaku { text, anim } => {
                                live_jimaku = text;
                                // `LiveScenario` → `Live.ChotenAnimation`: клип Кангел в `Broadcast` (не веб-камера!)
                                if !anim.is_empty() && clips.contains_key(&anim) {
                                    ten_clip = anim;
                                    ten_t0 = now;
                                    if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TEN CLIP → {ten_clip}"); }
                                }
                            }
                            live::Out::Comment(c) => {
                                let sup = c.kind() == live::CommentKind::Super;
                                // `Live.NewComment`: `CommentScroll.verticalNormalizedPosition = 0` — новый комментарий
                                // всегда виден, прокрутка сбрасывается к хвосту
                                live_scroll = 0.0;
                                // `LiveComment.SetContent`: цветной суперчат или комментарий с ответом → `SuperChatEffect` (`SE_haisin_superchat`)
                                if c.color.is_some() {
                                    want_se.push("SE_haisin_superchat".into());
                                    // `SuperChatEffect`: цветная плашка вылетает над Аме (`DoSperchatMove`)
                                    let bg = live::superchat_color(c.color.as_deref().unwrap_or("Red"));
                                    live_superchats.push((now, bg, roll(1000) as f32 / 1000.0 - 0.5, roll(1000) as f32 / 1000.0 - 0.5));
                                }
                                // высота плашки — по той же метрике шрифта, что и отрисовка (`30 * lineCount`)
                                let slot_h = FONT.with(|f| {
                                    let m = |s: &str, size: f32| measure_text(s, f.borrow().as_ref(), (size * k) as u16, 1.0).width / k;
                                    live::slot_height_measured(&c.text, sup, &m)
                                });
                                live_comments.push(scene::StreamComment {
                                    id: c.id,
                                    text: c.text.clone(),
                                    clickable: !sup,
                                    pickable: c.kind() == live::CommentKind::Pickable,
                                    bg: c.color.as_deref().map(live::superchat_color),
                                    height: slot_h,
                                    deleted: c.deleted,
                                });
                            }
                            // `LiveScenario.Play`: `Playing(SoundType, isloop)` — `isLoopAnim` это `isLoop`
                            // у `PlaySeByType` (`haishin_horror_day5`: `SE_zarazaranoise_lv2` зацикливается)
                            live::Out::Sound { id, looped } => {
                                if looped { want_se_looped.push(id); } else { want_se.push(id); }
                            }
                            live::Out::Effect { id, inout } => effect = Some((id, inout, now)),
                        }
                    }
                }
                if sess.finished() {
                    // `LiveScenario.EndScenario`: Grand/Ideon закрываются сразу; остальные ждут `MIDDLE` мс,
                    // а `TenchanView.OnEndStream` показывает `stream_cho_end` не для всех концовок.
                    let ending = g.flags.now_ending_name.as_deref();
                    if matches!(ending, Some("Grand") | Some("Ideon")) {
                        stream_finish = true;
                    } else {
                        live_end = Some(now);
                        live_end_card = !matches!(ending, Some("Meta") | Some("KowaiInternet") | Some("Kyouso") | Some("Grand") | Some("Sucide") | Some("Ginga"));
                        // `TenchanView.OnEndStream` → `ShowEndView`: `SE_endHaishin` только там, где
                        // действительно показывается конец стрима (DarkAngel — `cover`, Yami JP — `_uchikiri`)
                        if live::stream_end_se(ending, needy::settings::current_lang()) { want_se.push("SE_endHaishin".into()); }
                    }
                }
            }
        }
        if stream_finish {
            // `LiveScenario.StartScenario` концовочных стримов завершается не `EndHaishin`, а своим
            // событием (`Netatip_Yamihaishin_Level5` → `Ending_Yami_AfterHaishin` и т.д.) — без `Action_HaishinEnd`
            let scenario_followup = live_s.as_ref().and_then(|s| live::scenario_next(&s.name)).map(|e| e.to_string());
            let ended_scenario = live_s.as_ref().map(|s| s.name.clone());
            live_s = None;
            live_end = None;
            live_end_card = false;
            live_comment_rects.clear();
            live_comments.clear();
            live_superchats.clear();
            live_scroll = 0.0;
            live_scroll_rect = None;
            live_jimaku.clear();
            live_jimaku_shown = 0;
            live_typing = None;
            live_paused = false;
            // `haishin_horror_day3.StartScenario`: после `HaishinClean` — `DieOut()` (40 меток «死ね»)
            if ended_scenario.as_deref() == Some("haishin_horror_day3") {
                let now = get_time();
                die_start = Some(now);
                die_next = now;
                die_drawn = 0;
                die_texts.clear();
            }
            g.windows.close("Broadcast");
            if let Some(ev) = scenario_followup {
                // `Ending_Happy_AfterHaishin.startEvent`: после стрима —
                // `NotificationManager.AddUrauraNotifier(Ending_Happy_System001)` (плашка с иконкой
                // выезжает справа, клик открывает `Uratter` и глушит BGM).
                if ev == "Ending_Happy_AfterHaishin" {
                    let text = needy::scene::sys_text("Ending_Happy_System001").unwrap_or_default();
                    g.notifications.add_uraura(&text);
                }
                enq(&mut runner, &mut ending_q, &ev);
                status_line = format!("стрим окончен: {ev}");
            } else if tutorial_stream {
                // обучающий стрим кончается событием `AfterHaisin` (+1000 подписчиков, новый день), без `end_haishin`
                tutorial_stream = false;
                enq(&mut runner, &mut ending_q, "Scenario_loop1_day0_night_AfterHaisin");
            } else {
                // `Action_HaishinEnd` проверяет уведомления (`_notiferParent.childCount`) до `TimePass`
                let had_notifications = !g.notifications.is_empty();
                match g.end_haishin(&tweets_t, &mut roll) {
                    Ok(q2) => {
                        for n in &q2 { enq(&mut runner, &mut ending_q, n); }
                        // `Action_HaishinEnd`: `NewWindow(Webcam)`, твиты «после стрима» → окно `Result`,
                        // уведомления → окно `JINE`; затем `TimePass` (он и добавил уведомление «дальше»)
                        g.windows.new_window("Webcam", false);
                        if !g.tweet_queue.is_empty() { g.windows.new_window("Result", false); }
                        if had_notifications { g.windows.new_window("Jine", false); }
                        status_line = "стрим окончен".into();
                    }
                    Err(e) => status_line = e,
                }
            }
        }
        if let Some(act) = do_action {
            // `ExecuteActionConfirmed`: `TooltipManager.Hide()` перед телом действия
            if act != "timepass:ok" { tips.hide("action"); }
            match choose_command(&act, &g.status, g.status.is_today_gangimari) {
                Some(id) if g.action_block(&act).is_some() => {
                    // `ActionButton.SetStatus` = `Yada`/`Invisible`: кнопка погашена, звука `SE_command_execute`
                    // нет (в оригинале `_button.interactable = false` не даёт `OnClick`), но причина видна.
                    let reason = action_block_text(g.action_block(&act).unwrap());
                    toast = Some((reason.clone(), get_time()));
                    status_line = format!("{act} → {id}: {reason}");
                }
                Some(id) if is_nade_action(&id) => {
                    // `Action_PlayIchatukuIchatuku/Kizu`: тело действия — `NadeNade` (3 поглаживания),
                    // `ApplyStatus`/`TimePass`/твит наступают только после `endEvent()`.
                    let from_dialog = std::mem::take(&mut confirm_now);
                    if !from_dialog { want_se.push("SE_command_execute".into()); }
                    let fits = if from_dialog { Some(true) } else { g.action_fits(&id) };
                    match fits {
                        Some(true) => {
                            if g.begin_nade_action(&id) {
                                // `ExecuteActionConfirmed` → `CleanOnCommand`: Asobu закрывается, веб-камера остаётся
                                g.windows.clean_on_command(false, false);
                                if id == "PlayIchatukuKizu" {
                                    // `NadeNade(isActiveAppJine: true)`: JINE открывается до веб-камеры
                                    g.windows.new_window("Jine", false);
                                }
                                // `NadeNade` → `NewWindow(Webcam).Uncloseable()`
                                g.windows.new_window("Webcam", false);
                                g.windows.uncloseable("Webcam");
                                // `NgoEvent.startEvent` → `WebCamManager.WatchSp()`
                                let c = needy::webcam::action_clip(needy::webcam::Action::WatchSp, g.status.get(StatusType::Yami), g.status.get(StatusType::Love), g.flags.is_horror);
                                if clips.contains_key(&c) { ame_clip = c; ame_t0 = frame as f32 / 60.0; }
                                nade_task = Some(NadeTask::new(&id));
                                // `NadeNade`: `await DelaySkippable(Constants.FAST)` → `Show(Tooltip_nadenade)`
                                tips.nade = NadeTip::new(get_time());
                                status_line = format!("{act} → {id}: погладьте Аме 3 раза");
                                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NADE start {id}"); }
                            } else {
                                status_line = format!("{act} → {id}: нельзя");
                            }
                        }
                        Some(false) => {
                            pending_timepass = Some(act.clone());
                            g.windows.new_window("TimePassDialog", true);
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TIMEPASS dialog for {act} → {id}"); }
                            status_line = format!("{act} → {id}: подтверждение времени");
                        }
                        None => status_line = format!("{act}: нет команды"),
                    }
                }
                Some(id) => {
                    let from_dialog = std::mem::take(&mut confirm_now);
                    // `Action_Okusuri*Overdose`: `Stress > 80` проверяется до `ApplyStatus` (в `startEvent`)
                    let stress_before = g.status.get(StatusType::Stress);
                    let r = if from_dialog {
                        // `OnSubmit` → `ExecuteActionConfirmed`: окно подтверждения уже закрыто
                        if g.confirm_action(&id) { Some(ActionResult::Done) } else { None }
                    } else {
                        g.execute_action(&id)
                    };
                    if !from_dialog { want_se.push("SE_command_execute".into()); }
                    // `EventManager.ExecuteAction`: время не влезает — сначала `TimePassDialog` (OK/Cancel),
                    // и только `OnSubmit` выполняет команду. Cancel оставляет день/часть дня как есть.
                    if r == Some(ActionResult::NeedsTimePassConfirm) {
                        pending_timepass = Some(act.clone());
                        g.windows.new_window("TimePassDialog", true);
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("TIMEPASS dialog for {act} → {id}"); }
                    }
                    if r == Some(ActionResult::Done) {
                        // эффекты `Action_{команда}`: звук, анимация вебкамеры, паузы
                        for (ms, fx) in needy::actionfx::effects(&id, &g.status, g.flags.is_horror, &mut roll).into_iter().chain(needy::actionfx::shader_ops(&format!("Action_{id}"))).chain(needy::actionfx::video_ops(&format!("Action_{id}"))) { fx_queue.push((frame + (ms as f32 * 0.06) as u64, fx)); }
                        // `if (GetStatus(Stress) > 80) await AddJineHistory(Event_Badtrip_Sihan_JINE001)`
                        if is_badtrip_od(&id) && stress_before > 80 {
                            want_se.push("SE_jine_send_stamp".into());
                            push_jine_msg(&mut jine_msgs, &mut jine_part, g.status.get(StatusType::DayPart), true, jine_token(&line_t, "Event_Badtrip_Sihan_JINE001", ""));
                            if !g.windows.is_app_open("Jine") { g.windows.new_window("Jine", false); }
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("JINE badtrip for {id} stress={stress_before}"); }
                        }
                    }
                    if r == Some(ActionResult::Done) && g.cmds.iter().any(|c| c.id == id && c.parent_act == "InternetPoketterEgosa") {
                        let ectx = needy::egosa::EgosaCtx { followers: g.status.get(StatusType::Follower), day: g.status.get(StatusType::DayIndex), day_part: g.status.get(StatusType::DayPart), horror: g.flags.is_horror, last_haishin_cmd: None, hint_pr5: false };
                        egosa_page = needy::egosa::page(&egosa_t, needy::settings::current_lang(), &ectx, &mut roll);
                        g.windows.new_window("EgosaResult", true);
                    }
                    if r == Some(ActionResult::Done) {
                        if id == "OdekakeGinga" {
                            // `Action_OdekakeGinga.startEvent`: концовка, ярлыки/окна гаснут ещё до поездки
                            g.flags.now_ending = true;
                            g.flags.now_ending_name = Some("Ginga".into());
                            g.windows.clean_all();
                            g.shortcuts_enabled = false;
                        }
                        if id.starts_with("Odekake") {
                            // `GoOut()` идёт 15 с: твит/`Result`/`BackFromOdekake` — только после поездки
                            // (иначе окно `Result` висит поверх `Train`).
                            pending_goout = Some(GoOutPost {
                                action: act.clone(),
                                id: id.clone(),
                                due: frame + 900,
                                train: needy::goout::train_app(&id, g.status.get(StatusType::DayPart)),
                            });
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT travel {id} train={} due={}", needy::goout::train_app(&id, g.status.get(StatusType::DayPart)), frame + 900); }
                        } else {
                            // `ExecuteActionConfirmed` после `endEvent()`: твит/`Result`, подсказка ネタ и
                            // `TimePass` — только когда тело `Action_*` отыграло (иначе `Result` закрывает Аме).
                            let body = needy::actionfx::duration_ms(&id, &g.status, g.flags.is_horror);
                            let mut post = ActionPost {
                                due: frame + (body as f32 * 0.06) as u64,
                                timepass: g.notifications.take_time_passing(),
                                ..Default::default()
                            };
                            if is_love_action(&id) {
                                let counter = g.status.get(StatusType::MadeLoveCounter);
                                if counter >= 6 {
                                    // `switch (MadeLoveCounter)`: `default` — `AddEventQueue<Ending_Lust>()`
                                    post.ending = Some("Ending_Lust".into());
                                    post.timepass = false;
                                } else {
                                    // `CommandTweet(Yaru_sex|kime, timesN)` по счётчику
                                    post.tweet = g.love_tweet(&tweets_t, &id, &mut roll).unwrap_or_default();
                                }
                                post.love_step = true;
                            } else {
                                post.tweet = g.command_tweet(&tweets_t, &id, &mut roll).or_else(|| g.cmds.iter().find(|c| c.id == id).map(|c| c.tweet_id.clone())).unwrap_or_default();
                            }
                            post.hinted = g.get_hinted_chip(&act);
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("ACTION post {id} due={} tweet={:?} ending={:?}", post.due, post.tweet, post.ending); }
                            pending_action_post = Some(post);
                        }
                    }
                    status_line = format!("{act} → {id}: {}", match r { Some(ActionResult::Done) => "выполнено", Some(ActionResult::NeedsTimePassConfirm) => "подтверждение времени", None => "нельзя" });
                    if from_dialog && r == Some(ActionResult::Done) { status_line.push_str(" (подтверждено)"); }
                }
                None => status_line = format!("{act}: нет команды"),
            }
        }
        // окно подтверждения закрыли крестиком/из панели задач — выбранное действие сбрасывается (`Close`)
        if pending_timepass.is_some() && !g.windows.is_app_open("TimePassDialog") { pending_timepass = None; }
        // `NgoEvent.GoOut`: `ClickableAllScreen(true)` + `cover.OnPointerDown` — клик во время поезда
        // отменяет `UniTask.Delay(13000)`; в порте досрочно выпускаем оставшиеся шаги поездки.
        if let Some(p) = pending_goout.as_mut() {
            if frame < p.due && click.is_some() && g.windows.is_app_open(p.train) {
                let due = p.due;
                for e in fx_queue.iter_mut() { if e.0 > frame && e.0 <= due { e.0 = frame; } }
                p.due = frame;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT skip train {}", p.id); }
            }
        }
        // уведомления (нижний правый угол): клик запускает `TimePassing{n}` / `DayPassing`
        // отложенные эффекты `Action_*`
        let due: Vec<needy::actionfx::Fx> = { let (d, rest): (Vec<_>, Vec<_>) = fx_queue.drain(..).partition(|(t, _)| *t <= frame); fx_queue = rest; d.into_iter().map(|(_, f)| f).collect() };
        for fx in due {
            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE fx {fx:?}"); }
            match fx {
                needy::actionfx::Fx::Se(id) => want_se.push(id),
                needy::actionfx::Fx::Bgm(id) => want_bgm = Some((id, true)),
                needy::actionfx::Fx::Anim(c) => { if clips.contains_key(&c) { ame_clip = c; ame_t0 = frame as f32 / 60.0; } }
                // `SetBaseAnim`/`RandomizeAmeAnimation`: меняется и текущий клип, и база для `PlayCurrentAnim`
                needy::actionfx::Fx::AnimBase(c) => { if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = frame as f32 / 60.0; } }
                // `StopByType` / `StopAll` из `Action_*` и концовок
                needy::actionfx::Fx::Stop(id) => want_stop_type.push(id),
                needy::actionfx::Fx::StopAll => want_stop_all = true,
                needy::actionfx::Fx::Video(name) => {
                    video = None;
                    video_inside = name == "INTERNETOVERDOSE";
                    if !name.is_empty() {
                        let file = if name == "Psyche" { format!("psyche{}", macroquad::rand::gen_range(1, 33)) } else { name };
                        video = needy::video::Video::open(&format!("assets/videos/{file}.m4v"), 960, get_time()).map(|v| { video_tex = Texture2D::from_rgba8(v.w as u16, v.h as u16, &vec![0u8; v.w * v.h * 4]); v });
                    }
                }
                needy::actionfx::Fx::Shader { op, kind, weight, dur, ease, cond, .. } if needy::actionfx::shader_cond_ok(cond.as_deref(), g.flags.alpha.as_deref()) => match op.as_str() {
                    // `SetShader`: включить Volume по семантике switch; вес — сериализованный в сцене.
                    // Otona/Noisy в `PostEffectManager.Start` сами заводят DOTween веса (1 с).
                    "set" => {
                        shader_fade_out = false;
                        needy::postfx::switch_enable(&mut shader_active, &kind);
                        if let Some(effect) = needy::postfx::canonical(&kind.to_lowercase()) {
                            shader_w = needy::postfx::default_weight(effect);
                        }
                        shader_tween = match shader_active.last().copied() {
                            Some("Otona") => Some(needy::postfx::Tween::new(0.0, 1.0, 1.0, needy::postfx::Ease::OutQuad, get_time())),
                            Some("Noisy") => Some(needy::postfx::Tween::new(0.0, 1.0, 1.0, needy::postfx::Ease::InExpo, get_time())),
                            _ => None,
                        };
                    }
                    // `DOTween.To(() => weight 0, ..., to, dur).SetEase(ease)`
                    "tween" => {
                        shader_w = 0.0;
                        shader_fade_out = false;
                        shader_tween = Some(needy::postfx::Tween::new(0.0, weight, dur, needy::postfx::Ease::parse(&ease), get_time()));
                    }
                    // `SetShaderWeight(to)` — мгновенно (все Volume).
                    "weight" => {
                        shader_w = weight;
                        shader_tween = None;
                        shader_fade_out = false;
                    }
                    // `AnmakuWeight(to)` — `_anmaku.weight = 0`, DOTween 0→to за 0.8 с OutQuad.
                    "anmaku" => {
                        needy::postfx::switch_enable(&mut shader_active, "Anmaku");
                        shader_w = 0.0;
                        shader_fade_out = false;
                        shader_tween = Some(needy::postfx::Tween::new(0.0, weight, dur, needy::postfx::Ease::OutQuad, get_time()));
                    }
                    // `ResetShaderCalmly` — 16 с Linear до 0, по завершении `EffectType.Kenjo`.
                    "calm" => {
                        shader_fade_out = true;
                        shader_tween = Some(needy::postfx::Tween::new(shader_w, 0.0, dur, needy::postfx::Ease::Linear, get_time()));
                    }
                    // `ResetShader` — мгновенно `Kenjo` (вес не трогается).
                    _ => {
                        shader_active.clear();
                        shader_tween = None;
                        shader_fade_out = false;
                    }
                },
                // условие исходника не выполнено (`alpha == Darkness` при другом жанре стрима)
                needy::actionfx::Fx::Shader { .. } => {}
                needy::actionfx::Fx::Window(app) => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx window {app} f={frame}"); }
                    if app == "KeijibanMini" {
                        // `Scenario_horror_day3_day`: три мини-треда с разным содержимым и `setRandomPosition`
                        let n = g.windows.list().iter().filter(|w| w.app == "KeijibanMini").count();
                        g.windows.new_window_tagged("KeijibanMini", &n.to_string(), &mut roll);
                        // `Dielog` должен остаться на виду: мини-окна создаются после `Die` и при случайных позициях
                        // могут накрыть его кнопки/текст (окно всё равно можно перетащить)
                        g.windows.touched("Die");
                    } else {
                        g.windows.new_window(&app, false);
                        if app == "Darkness" || app == "Train_Ginga" || app == "LiveDark" { g.windows.uncloseable(&app); }
                        if app == "LiveDark" { g.windows.unmovable(&app); }
                    }
                }
                needy::actionfx::Fx::Close(app) => { if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx close {app} f={frame}"); } g.windows.close_app(&app) }
                needy::actionfx::Fx::Clean { all } => { if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx clean all={all} f={frame}"); } if all { g.windows.clean_all(); } else { g.windows.clean_on_command(false, false); } }
                needy::actionfx::Fx::Tweet(id) => g.add_tweet(&tweets_t, &id),
                // `StatusManager.timePassing(n)` / `timePassingToNextMorning()` из `NgoEvent.startEvent`
                needy::actionfx::Fx::Time(n) => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx time {n} f={frame}"); }
                    for e in g.time_passing(n, &mut roll) { enq(&mut runner, &mut ending_q, &e); }
                }
                needy::actionfx::Fx::Morning => {
                    if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE fx morning f={frame}"); }
                    for e in g.next_morning(&mut roll) { enq(&mut runner, &mut ending_q, &e); }
                }
            }
        }
        // `Action_Odekake*`: после поездки — `CommandTweet`, `NewWindow(Webcam)`, `BackFromOdekake`
        // (JINE `HangOut_LINE00N`) и только затем `ExecuteActionConfirmed` открывает `Result`.
        if pending_goout.as_ref().is_some_and(|p| frame >= p.due) {
            let p = pending_goout.take().expect("pending_goout");
            let tweet_of = |g: &Game, id: &str| g.cmds.iter().find(|c| c.id == id).map(|c| c.tweet_id.clone()).unwrap_or_default();
            if p.id != "OdekakeGinga" {
                let mut tid = String::new();
                if p.id == "OdekakeZikka" {
                    // `Action_OdekakeZikka`: сначала `Event_Hometown_JINE001`, затем твит и `Webcam`
                    want_se.push("SE_jine_send_stamp".into());
                    push_jine_msg(&mut jine_msgs, &mut jine_part, g.status.get(StatusType::DayPart), true, jine_token(&line_t, "Event_Hometown_JINE001", ""));
                    g.add_tweet(&tweets_t, "Event_Hometown_Tweet001");
                } else {
                    tid = g.command_tweet(&tweets_t, &p.id, &mut roll).or_else(|| Some(tweet_of(&g, &p.id))).unwrap_or_default();
                    if !tid.is_empty() { g.add_tweet(&tweets_t, &tid); }
                    // `Action_OdekakeHospital` не вызывает `BackFromOdekake` (нет JINE после прогулки)
                    if p.id != "OdekakeHospital" {
                        let line = needy::goout::back_jine(roll(5));
                        want_se.push("SE_jine_send_stamp".into());
                        push_jine_msg(&mut jine_msgs, &mut jine_part, g.status.get(StatusType::DayPart), true, jine_token(&line_t, line, ""));
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT jine {line} total {}", jine_msgs.len()); }
                    }
                }
                for e in g.get_hinted_chip(&p.action) { enq(&mut runner, &mut ending_q, &e); }
                if !g.tweet_queue.is_empty() { g.windows.new_window("Result", true); result_timer = 150; }
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("GOOUT back {} tweet {tid:?} queue {}", p.id, g.tweet_queue.len()); }
            }
        }
        // `ExecuteActionConfirmed` после `endEvent()`: очередь твитов (`Result`), подсказка ネタ,
        // `TimePass` и `MadeLoveCounter` — когда тело `Action_*` уже отыграло.
        if pending_action_post.as_ref().is_some_and(|p| frame >= p.due) {
            let p = pending_action_post.take().expect("pending_action_post");
            for e in &p.hinted { enq(&mut runner, &mut ending_q, e); }
            if let Some(ending) = p.ending {
                // `AddEventQueue<Ending_Lust>()` — концовка стартует через `Runner`
                enq(&mut runner, &mut ending_q, &ending);
            }
            if !p.tweet.is_empty() {
                g.add_tweet(&tweets_t, &p.tweet);
            }
            if !g.tweet_queue.is_empty() {
                // `ExecuteActionConfirmed`: `NewWindow(Result)` и `shootTweetAll` (после `Delay(MIDDLE)`)
                g.windows.new_window("Result", true);
                result_timer = 150;
            }
            if p.timepass {
                g.time_pass();
            }
            if p.love_step {
                // `UpdateStatus(StatusType.MadeLoveCounter, 1)`
                g.status.update(StatusType::MadeLoveCounter, 1);
            }
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                eprintln!("ACTION done tweet={:?} queue {} love={} notes {:?}", p.tweet, g.tweet_queue.len(), g.status.get(StatusType::MadeLoveCounter), g.notifications.list().iter().map(|n| n.text.clone()).collect::<Vec<_>>());
            }
        }
        // `App_Webcam.OnExittedAnim`: нецикличный `stream_ame_handspinner1` (1.52 с) переходит в
        // зацикленный `stream_ame_handspinner2` — иначе вебкамера замирает на последнем кадре.
        if let Some(next) = needy::webcam::after_clip_ends(&ame_clip) {
            if clips.get(&ame_clip).is_some_and(|c| frame as f32 / 60.0 - ame_t0 > c.stop) {
                ame_clip = next.into();
                ame_t0 = frame as f32 / 60.0;
            }
        }
        // `Result`: твиты видны в окне, затем публикуются в ленту Poketter
        if result_timer > 0 {
            result_timer -= 1;
            if result_timer == 0 {
                for (tid, omote) in g.shoot_all_tweets() {
                    let reps = result_reps.get(&(tid.clone(), omote)).cloned().unwrap_or_else(|| needy::poketter::pick_kusoreps(&kpools, g.status.get(StatusType::Follower), false, omote, &mut roll));
                    if !timeline.post(&tweets_t, &krep_t, &tid, &reps, omote, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll) { timeline.post(&tweets_t, &krep_t, &tid, &reps, omote, needy::stream::Lang::En, g.status.get(StatusType::Follower), &mut roll); }
                }
            }
        }
        g.day_notifier_tick(runner.current.is_none() && runner.queued().is_empty(), true);
        // `WindowManager.OnAdd`: уведомление приложения исчезает, когда открывается его окно
        // (свёрнутое окно `OnAdd` не даёт — уведомление остаётся)
        let open_apps: Vec<String> = g.windows.list().iter().filter(|w| g.windows.is_app_open(&w.app)).map(|w| w.app.clone()).collect();
        for app in &open_apps { g.notifications.on_window_added(app); }
        let notes: Vec<(u32, Option<needy::scene::SpriteRef>, String, f32)> = g.notifications.list().iter()
            .map(|n| (n.id, n.icon.clone(), n.text.clone(), n.born.elapsed().as_secs_f32())).collect();
        let slots = needy::notifications::slot_rects(notes.len());
        for (i, (id, icon, t, age)) in notes.iter().enumerate() {
            let slot = slots[i];
            // `Notification.Show()`: `DOLocalMoveX(-320, 0.1, OutQuad)` — плашка выезжает справа
            let ease = 1.0 - (1.0 - (age / 0.1).min(1.0)).powi(2);
            let x = slot.x + 320.0 * (1.0 - ease);
            let mut items: Vec<scene::Item> = Vec::with_capacity(3);
            if let Some(plate) = &notif_plate {
                items.push(scene::Item { path: "notif/plate".into(), rect: SRect { x, y: slot.y, w: 320.0, h: 52.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(plate.clone()), color: [1.0; 4], sliced: true } });
            }
            if let Some(icon) = icon {
                items.push(scene::Item { path: "notif/icon".into(), rect: SRect { x: x + 8.0, y: slot.y + 10.0, w: 32.0, h: 32.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(icon.clone()), color: [1.0; 4], sliced: false } });
            }
            items.push(scene::Item { path: "notif/text".into(), rect: SRect { x: x + 48.0, y: slot.y + 11.0, w: 268.0, h: 30.0 }, alpha: 1.0, kind: Kind::Text { text: t.clone(), size: notif_size, color: notif_color, align: 3 } });
            draw_items(&items, &tex, k);
            let hit = click.is_some_and(|(cx, cy)| cx >= x && cx <= x + 320.0 && cy >= slot.y && cy <= slot.y + 52.0);
            if hit || forced_note == Some(i) {
                let mut tmp = std::mem::take(&mut g.notifications);
                let c = tmp.click(*id, &mut g);
                g.notifications = tmp;
                if let Some(c) = c {
                    for e in &c.events { enq(&mut runner, &mut ending_q, e); }
                    // `NotificationManager.AddUrauraNotifier`: `StopBgm()` при открытии `Uratter`
                    if c.stop_bgm { want_stop = true; }
                    if c.shoot_tweets {
                        for (tid, omote) in g.shoot_all_tweets() {
                            let reps = needy::poketter::pick_kusoreps(&kpools, g.status.get(StatusType::Follower), false, omote, &mut roll);
                            if !timeline.post(&tweets_t, &krep_t, &tid, &reps, omote, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll) {
                                timeline.post(&tweets_t, &krep_t, &tid, &reps, omote, needy::stream::Lang::En, g.status.get(StatusType::Follower), &mut roll);
                            }
                            // `PoketterView2D.Start`: старые твиты статичны, а эти только что выстрелены
                            // (`shootTweetAll`) — при открытии их ждёт `cell.Animate()`.
                            poke_fresh.insert((tid.clone(), omote));
                        }
                        g.windows.new_window("Poketter", true);
                    }
                }
            }
        }
        for n in std::mem::take(&mut env_events) { enq(&mut runner, &mut ending_q, &n); }
        if !basic_opened {
            // `WindowManager.OpenBasicWindow`: на старте открыты диспетчер задач и веб-камера
            basic_opened = true;
            if load_entry {
                // `EventManager.Load` → `WindowManager.CleanOnLoad`: закрыть окна прошлой игры и открыть
                // `TaskManager` (кроме хоррора) и `Webcam` — без проверки `DayIndex == 1`
                load_entry = false;
                if std::env::var("NEEDY_NOBASIC").is_err() { g.windows.clean_on_load(g.flags.is_horror); }
            } else {
                // `WindowManager.Start`: `OpenBasicWindow()` только если `DayIndex != 1` (в обучающую ночь окон нет,
                // их откроет `Scenario_loop1_day0_night_AfterLogin` после ввода пароля)
                let first_day = g.status.get(StatusType::DayIndex) == 1;
                if !first_day && std::env::var("NEEDY_NOBASIC").is_err() { g.windows.open_basic_window(g.flags.is_horror); }
            }
            // стенд: `NEEDY_URATTER=1` — сразу открыть окно концовки `Ending_Happy` (как после
            // клика по `AddUrauraNotifier`; BGM глушится, как в `NotificationManager`)
            if std::env::var("NEEDY_URATTER").is_ok() {
                g.windows.new_window("Uratter", false);
                g.windows.uncloseable("Uratter");
                want_stop = true;
            }
            // `WebCamManager.Start`: `RandomizeAmeAnimation` задаёт `baseAnim`
            let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
            if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = frame as f32 / 60.0; }
        }
        // реактивные события `EventManager.Start`: смена дня → событие дня, DayPart == 2 → событие ночи
        let (day, part) = (g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart));
        // `EventTekitouhenji`: throttle 1.5 с с момента последнего стикера игрока, затем ответ через
        // 400 мс (`AddJineHistory` случайного элемента пула) или `rendasuruna` через 1000 мс.
        {
            let ctx = needy::jine::Ctx {
                now_ending: g.flags.now_ending,
                moved: g.moved,
                stress: g.status.get(StatusType::Stress),
                last_is_player_stamp: jine_msgs.last().is_some_and(|(ame, t)| !*ame && t.starts_with("\u{1}stamp:")),
            };
            for r in tekitou.tick(get_time(), &ctx, &mut roll) {
                match r {
                    needy::jine::Reply::Line(id) => {
                        // `AddJineHistory`: реплика Аме (не стикер) — `SE_jine_send_stamp`
                        want_se.push("SE_jine_send_stamp".into());
                        push_jine_msg(&mut jine_msgs, &mut jine_part, part, true, jine_token(&line_t, id, ""));
                        if std::env::var("NEEDY_JINE_LOG").is_ok() { eprintln!("JINE auto line {id}"); }
                    }
                    needy::jine::Reply::Stamp(ty) => {
                        // `AddJineHistory`: стикер Аме — звука отправки нет (в оригинале `StartLooking`)
                        if let Some(f) = scene::stamp_file_type(ty, needy::settings::current_lang()) {
                            push_jine_msg(&mut jine_msgs, &mut jine_part, part, true, format!("\u{1}stamp:{f}"));
                            if std::env::var("NEEDY_JINE_LOG").is_ok() { eprintln!("JINE auto stamp {ty} -> {f}"); }
                        }
                    }
                }
            }
        }
        // `EventManager.TimePass`: пока идёт концовка (`nowEnding != None`), события дня/ночи не запускаются
        if !g.flags.now_ending {
            if day != last_day && day < 31 {
                // `DayPassing2D.dayPass`: пока заставка играет (`playingAnimation`), новый день её не перезапускает
                if !just_loaded && std::env::var("NEEDY_NODAYPASS").is_err() && daypass.is_none() { daypass = Some((if last_day < 0 { day - 1 } else { last_day }, day, 0, frame as f32 / 60.0, false)); want_se.push(needy::daypass::SE_START.into()); }
                last_day = day;
                // `JineManager.addDaySeparator`: разделитель дня в истории JINE
                jine_msgs.push((true, format!("\u{1}day:{day}")));
                jine_part = None;
                if let Some(b) = needy::audio::mainloop_bgm(day, g.status.get(StatusType::Follower), g.flags.is_horror) { want_bgm = Some((b.to_string(), true)); }
                // `EventManager.Load` не запускает `FetchDayEvent` (иначе загрузка дня 2 заново проигрывала
                // обучающий JINE, а день 3 — `Scenario_Yachin`)
                if !just_loaded { match g.day_event() {
                    needy::events::DayEvent::Event(n) => enq(&mut runner, &mut ending_q, &n),
                    needy::events::DayEvent::ForceOdekakeZikka => {
                        // `FetchDayEvent`: день 24, Love ≥ 80 → `ExecuteActionConfirmed(OdekakeZikka, isEventCommand: true)`
                        // (без `SE_command_execute`/проверки `Moved`), затем `Action_OdekakeZikka` с поездкой.
                        if g.execute_event_command("OdekakeZikka") {
                            for (ms, fx) in needy::actionfx::effects("OdekakeZikka", &g.status, g.flags.is_horror, &mut roll) { fx_queue.push((frame + (ms as f32 * 0.06) as u64, fx)); }
                            pending_goout = Some(GoOutPost {
                                action: "OdekakeZikka".into(),
                                id: "OdekakeZikka".into(),
                                due: frame + 900,
                                train: needy::goout::train_app("OdekakeZikka", g.status.get(StatusType::DayPart)),
                            });
                            status_line = "день 24: поездка домой (OdekakeZikka)".into();
                        }
                    }
                    needy::events::DayEvent::ChooseEnding => {
                        // `chooseMaturo`: сначала `EndingSeparator` (JINE «до конца»), потом сама концовка.
                        let (ending, pre) = g.choose_ending_queue();
                        for n in pre { enq(&mut runner, &mut ending_q, &n); }
                        enq(&mut runner, &mut ending_q, needy::endings::class_id(ending));
                    }
                    _ => {}
                } }
            }
            if part != last_part {
                last_part = part;
                if part == 2 && !just_loaded { for n in g.enter_night(&mut roll) { enq(&mut runner, &mut ending_q, &n); } }
            }
        } else {
            last_day = day;
            last_part = part;
        }
        just_loaded = false;
        while let Some(e) = runner.take_scripted_ending() { ending_q.push(e); }
        if runner.current.is_none() && !runner.queued().is_empty() {
            if let Some(a) = runner.start_next(&mut g) {
                let ev = a.event.clone();
                // обучающие сценарии ночи 0 и утра дня 1 держат ход (`Moved = true`) и ярлыки выключенными
                // до ответа в JINE (`Scenario_loop1_day1_day`, `OnChangeHistory` опции)
                if tutorial_holds_turn(&ev) {
                    g.moved = true;
                    g.shortcuts_enabled = false;
                }
                // `Scenario_loop1_day0_night.startEvent`: `ShowTutorial(tutorial_first)` — «нажми на иконку
                // в левом верхнем углу»; `Scenario_loop1_day1_night` — `ShowTutorial(tutorial_night)`
                if ev == "Scenario_loop1_day0_night" {
                    tips.show_tutorial(scene::tutorial_by_id("tutorial_first"));
                } else if ev == "Scenario_loop1_day1_night" {
                    tips.show_tutorial(scene::tutorial_by_id("tutorial_night"));
                }
                // `ChipGet_{alpha}_{level}` несёт данные для `ChipGet_Show.gotChipAlpha` (Level в последнем `_`).
                if let Some(ch) = needy::chipget::parse_chip_event(&ev) {
                    pending_chip = Some(ch);
                }
                // `Action_HaishinStart` из ночного события (`Status_Stress*_Night`, хоррор) порт выполняет
                // сам, как ручной стрим: `event_ops` этого класса выгружены из обеих веток seed и открывали
                // банк/`Broadcast` с чужими JINE и суммой ожиданий. Концовки идут своим скриптом — их не трогаем.
                let haishin = ev == "Action_HaishinStart" && !g.flags.now_ending;
                let alpha = g.flags.alpha.as_deref().and_then(|s| needy::neta::ALPHAS.iter().find(|a| **a == s).copied());
                if haishin && alpha.is_some() {
                    let alpha = alpha.unwrap();
                    runner.clear();
                    pending_haishin = Some((alpha, g.flags.alpha_level));
                    if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE haishin from event {alpha}_{}", g.flags.alpha_level); }
                } else {
                    status_line = format!("событие: {ev}");
                    // хоррор-дни 28/29: `Scenario_horror_day4_day_hakkyoed`/`_day5_day` гасят
                    // `HakkyoShortCutParent` (`alpha = 0`, `interactable = false`, `blocksRaycasts = false`)
                    if ev == "Scenario_horror_day4_day_hakkyoed" || ev == "Scenario_horror_day5_day" {
                        scene::set_alpha(&mut roots, "HakkyoShortCutParent", 0.0);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    }
                    // `NgoEvent.startEvent`: перед телом события — `WebCamManager.WatchSp()` (кроме `Action_*`
                    // с `skipWatchSp`): поза разговора, затем `PlayCurrentAnim` вернёт `baseAnim`.
                    if !ev.starts_with("Action_") {
                        let c = needy::webcam::action_clip(needy::webcam::Action::WatchSp, g.status.get(StatusType::Yami), g.status.get(StatusType::Love), g.flags.is_horror);
                        if clips.contains_key(&c) { ame_clip = c; ame_t0 = frame as f32 / 60.0; }
                    }
                    // `BlurWatchingSp.startEvent`: после плашки ネタ `WebCamManager.RandomizeAmeAnimation()` —
                    // случайная базовая поза (`PlayCurrentAnim` потом возвращает её же)
                    if ev == "BlurWatchingSp" {
                        let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
                        if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = frame as f32 / 60.0; }
                    }
                    // без диалога событие завершается сразу, но `endEvent()` в оригинале идёт после всех `await Delay`:
                    // держим `finish` до конца `event_ops`, чтобы `next`/`timePassing` не обгоняли эффекты
                    // `Status_Stress1_Day`: окно «だーくねす» открывается после 4 JINE и `SLOW`; без удержания
                    // событие завершалось раньше окна и `EventManager` успевал запустить следующее.
                    let hold = if a.dialogue.is_none() || ev == "Status_Stress1_Day" { needy::actionfx::event_duration_ms(&ev, &g.status, g.flags.is_horror) } else { 0 };
                    event_hold_until = frame + (hold as f32 * 0.06) as u64;
                    // `ChipGet_Show.startEvent`: показать `ChipGetCover` и держать событие до `EndGet` (`isGetting == false`).
                    if ev == "ChipGet_Show" {
                        let ch = pending_chip.clone().or_else(|| g.events_history.iter().rev().find_map(|e| needy::chipget::parse_chip_event(e)));
                        if let Some((alpha, level)) = ch.filter(|(a, l)| needy::neta::discovered_chip(a, *l).is_some()) {
                            chip_get = Some(needy::chipget::ChipGet::start(alpha, level, get_time() as f32));
                            event_hold_until = u64::MAX;
                        } else {
                            // нет данных плашки — не блокируем событие пустым оверлеем
                            event_hold_until = frame;
                        }
                    }
                    if ev == "Scenario_horror_day4_Afterhaisin" {
                        // `StartPoem(Poem1)` → `CleanPoem()` → `StartPoem(Poem2)` → `CleanPoem()` →
                        // `timePassingToNextMorning()`; поэмы блокируют событие (как `await` в источнике)
                        poem_queue.clear();
                        poem_queue.push_back(needy::poem::text(sys_text, "Ending_KowaiInternet_Day4_Poem1", needy::settings::current_lang()));
                        poem_queue.push_back(needy::poem::text(sys_text, "Ending_KowaiInternet_Day4_Poem2", needy::settings::current_lang()));
                        poem_show = poem_queue.pop_front().map(|t| PoemShow::new(t, get_time(), false));
                        poem_morning_pending = true;
                        event_hold_until = u64::MAX;
                    } else {
                        for (ms, fx) in needy::actionfx::event_effects(&ev, &g.status, g.flags.is_horror).into_iter().chain(needy::actionfx::shader_ops(&ev)) { fx_queue.push((frame + (ms as f32 * 0.06) as u64, fx)); }
                    }
                    if ev == "Scenario_loop1_day0_night_AfterHaisin" {
                        // конец обучающего стрима: `executingAction = None`, твит `Day0_Poketter_001`, +1000 подписчиков
                        g.after_tutorial_stream(&tweets_t);
                    }
                    if let Some(b) = a.bgm.first() { want_bgm = Some((b.clone(), true)); }
                }
            }
        }
        // `NotificationManager.osimai()` → окно `EndingDialog`; прямые `CallEnding` (Meta/Needy/DarkAngel) —
        // сразу синий экран. Ждём, пока очередь концовки опустеет (Happy уходит в стрим) и игрок
        // разберёт уведомления: `AddUrauraNotifier`/`AddMaturoNotifier` в оригинале ведут к `osimai`
        // только после клика, а `Action_HaishinEnd` явно ждёт `_notiferParent.childCount`.
        if ending_screen.is_none() && playback.is_none() && meta.is_none() && needy.is_none() && runner.current.is_none() && runner.queued().is_empty() && ending_q.is_empty() {
            if let Some(name) = g.flags.now_ending_name.clone() {
                if name != "None" && !name.starts_with("Completed") {
                    if ending_is_direct(&name) {
                        g.windows.clean_all();
                        let full = ending_full_id(&name);
                        settings.add_mita_end(&full);
                        let _ = settings.save(&settings_path);
                        audio.enter_ending_screen().await;
                        ending_screen = Some(EndingScreenState { id: full, jisatu: false, t0: get_time(), clicked: None });
                        status_line = format!("экран концовки: {name}");
                    } else {
                        // Концовочный стрим ещё не начался/идёт: `Action_HaishinStart` сначала открывает
                        // `Bank`, затем `Broadcast` (у концовок через `event_ops`). Не показываем итоги,
                        // пока не отыграет сам стрим и его после-стрим событие.
                        let stream_pending = live_s.is_some()
                            || bank_ad
                            || broadcast_after_bank
                            || g.windows.is_app_open("Bank")
                            || g.windows.is_app_open("Broadcast")
                            || fx_queue.iter().any(|(_, f)| matches!(f, needy::actionfx::Fx::Window(w) if w == "Bank" || w == "Broadcast"));
                        // `Ending_Happy`: итоги открывает `osimai()` после запроса на подписку в `Uratter`
                        // (`EndingHappyUraUra`), а не общий разбор уведомлений.
                        if !stream_pending && g.notifications.is_empty() && !g.windows.is_app_open("EndingDialog") && !g.windows.is_app_open("Uratter") {
                            g.windows.new_window("EndingDialog", true);
                            g.windows.uncloseable("EndingDialog");
                            status_line = format!("концовка: {name} (окно)");
                        }
                    }
                }
            }
        }
        if runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day0_night_AfterLogin") && hits.iter().any(|h| h.app == "Login") {
            // `AfterLogin`: `LoginShortCut` снова невидим и не кликается
            scene::set_alpha(&mut roots, "LoginShortCut", 0.0);
            hits = scene::shortcuts_ex(&roots, start_open);
            list = scene::draw_list_ex(&roots, Some(&only), start_open);
        }
        // диалог события (временная панель: настоящий вывод через JINE/webcam ещё не подключён)
        let mut opts_now: Vec<String> = vec![];
        let mut input_now: Option<String> = None;
        let pick: Option<usize> = forced_pick;
        let mut adv = forced_adv;
        let mut line_fire: Option<String> = None;
        // `JineManager.AddJineHistory` заканчивается `Event_WebCamSumaho.OnBlur` → `PlayCurrentAnim`
        // (`baseAnim`): разовый клип события сменяется базовой позой после реплики.
        let mut webcam_reset = false;
        // диалог уже был исчерпан до этого кадра (для скипа `DelaySkippable` отдельным кликом)
        let was_finished = runner.current.as_ref().is_some_and(|a| a.finished());
        if let Some(act) = runner.current.as_ref() {
            if let Some(d) = act.dialogue.as_ref() {
                // клик по кнопке UI (например, «войти» после пароля) скипает `DelaySkippable` только в оригинале:
                // там событие стартует следующим тиком, а порт успевает обработать его этим же кликом
                let clicked = jine_click_skips(click.is_some(), ui_click);
                match d.current().cloned() {
                    Some(needy::dialogue::Step::Say(l)) => {
                        jine_option_touched = false;
                        // реплики идут сообщениями в окно JINE: Аме слева, игрок справа
                        if jine_shown.as_deref() != Some(l.id.as_str()) {
                            jine_shown = Some(l.id.clone());
                            let from_ame = l.speaker.to_lowercase().contains("ame");
                            // `JineUserType.eventSeparator`: строка с `Speaker: separator` — плашка-разделитель
                            if l.speaker.eq_ignore_ascii_case("separator") {
                                jine_msgs.push((true, format!("\u{1}sepline:{}", l.id)));
                            } else {
                                let tok = jine_token(&line_t, &l.id, &l.text);
                                // `AddJineHistory` играет `SE_jine_send_stamp` для каждой реплики
                                // (`ame && Stamp` вместо звука запускает веб-камеру — таких строк в `line` нет)
                                want_se.push("SE_jine_send_stamp".into());
                                // задержка перед следующей репликой Аме (`IdMessage`), клик её скипает
                                if from_ame {
                                    jine_hold = (jine_hold_ms(&jine_hold_text(&tok), needy::settings::current_lang()) * 60 / 1000).max(1);
                                }
                                push_jine_msg(&mut jine_msgs, &mut jine_part, part, from_ame, tok);
                            }
                            if let Some(i) = line_image(&line_t, &l.id) { img_new.push(i); }
                            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE say {} [{}]", l.id, l.speaker); }
                            line_fire = Some(l.id.clone());
                            jine_timer = 0;
                            if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                        }
                        jine_timer += 1;
                        if clicked || jine_timer > jine_hold { adv = true; webcam_reset = true; }
                    }
                    Some(needy::dialogue::Step::Choice(opts)) => {
                        // варианты ответа показывает нижняя панель окна JINE (`Pihenji_2D/Options`)
                        opts_now = opts.iter().map(|o| jine_token(&line_t, &o.id, o.text.lines().next().unwrap_or(""))).collect();
                        // `Scenario_loop1_day0_night_AfterLogin`: `ShowTutorial(tooltip_firstJine)` в
                        // `JineManager.StartOption` — подсказка появляется вместе с вариантами
                        if act.event == "Scenario_loop1_day0_night_AfterLogin" && tips.tutorial.is_none() {
                            tips.show_tutorial(scene::tutorial_by_id("tooltip_firstJine"));
                        }
                        // `JineManager.StartOption`: `Touched(GetWindowFromApp(Jine))` — один раз
                        if !jine_option_touched { g.windows.touched("Jine"); jine_option_touched = true; }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    }
                    None => { jine_option_touched = false; }
                }
                if clicked { click = None; }
            }
        }
        // реплика-«опция» (`*_pi`): ветвь с одной опцией играется линейно — эффекты стартуют при показе
        if let Some(id) = line_fire {
            if runner.fire_line_branch(&mut g, &id) {
                for (ms, f) in runner.take_branch_fx() { fx_queue.push((frame + (ms as f32 * 0.06) as u64, f)); }
            }
        }
        // концовка по скрипту (`Playback`): реплики → JINE, твиты → Poketter, паузы, вопросы, уведомление «Maturo»
        if playback.is_none() && needy.is_none() && runner.current.is_none() && !ending_q.is_empty() {
            let id = ending_q.remove(0);
            if id == "Ending_Needy" {
                let (e, st) = needy::needy_end::NeedyEnding::start(&mut g);
                for i in &st.lines { push_jine_msg(&mut jine_msgs, &mut jine_part, part, true, jine_token(&line_t, i, "")); }
                if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                needy_night_started = false;
                needy = Some(e);
            } else {
                // `Ending_Happy`: повторный просмотр ночью проверяет интернет и при обрыве уходит в `Ending_NetShut`
                let ctx = needy::ending_script::PlayCtx {
                    happy_seen: settings.has_seen("Ending_Happy"),
                    internet_ok: std::env::var("NEEDY_NO_INTERNET").is_err(),
                };
                playback = needy::ending_script::Playback::start_with(&id, ctx);
                // `NgoEvent.startEvent` концовки начинается присваиваниями (`nowEnding`, у `Ending_Yami`
                // ещё `alpha = Yamihaishin`, `alphaLevel = 5` до `NewWindow(Broadcast)`): их несёт
                // `event_meta`, раннер их не применит — скрипт концовки исполняется без него
                runner.apply_meta_flags(&mut g, &id);
            }
            img_new.extend(ending_images(&id).iter().map(|s| s.to_string()));
            for (ms, fx) in needy::actionfx::shader_ops(&id) { fx_queue.push((frame + (ms as f32 * 0.06) as u64, fx)); }
            // `App_Ending_Netshut` (`PostEffectManagerLV1`): `VaporWaveAnimator_netshut` держит Volume включённым
            if id == "Ending_NetShut" {
                shader_active.clear();
                needy::postfx::switch_enable(&mut shader_active, "NetShut");
                shader_w = 1.0;
                shader_tween = None;
                shader_fade_out = false;
            }
            status_line = format!("концовка: {id}");
            settings.add_mita_end(&id);
            let _ = settings.save(&settings_path);
        }
        // `Ending_Needy`: «экзамен» в чате — ночью вопросы, ответ выбором или текстом
        let mut needy_dead = false;
        if let Some(e) = needy.as_mut() {
            use needy::needy_end::{Outcome, Phase, Prompt};
            let mut step: Option<needy::needy_end::Step> = None;
            // `night()` → `OnStartNeedyEnd`: обрываем текущую музыку и включаем `BGM_event_kincho`
            if e.phase == Phase::WaitNight && g.status.get(StatusType::DayPart) == 3 && !needy_night_started {
                needy_night_started = true;
                want_stop = true;
                want_bgm = Some(("BGM_event_kincho".into(), true));
            }
            if e.phase == Phase::WaitNight { step = e.on_day_part(&g); }
            let lt = |id: &str| if id.starts_with("Jine_") || id.starts_with("Ending_") { needy::needy_end::line_text(&line_t, id, needy::settings::current_lang()) } else { id.to_string() };
            match needy_prompt.clone() {
                Some(Prompt::Options(o)) => {
                    opts_now = o.iter().map(|l| { let f = lt(l); jine_token(&line_t, l, f.lines().next().unwrap_or("")) }).collect();
                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    let chosen = forced_pick;
                    if let Some(i) = chosen {
                        click = None;
                        step = e.choose(&g, i, &mut roll);
                    }
                }
                Some(Prompt::Text) => {
                    while let Some(c) = get_char_pressed() { if !c.is_control() { needy_input.push(c); } }
                    if is_key_pressed(KeyCode::Backspace) { needy_input.pop(); }
                    if let Some(t) = &needy_text_env { needy_input = t.clone(); }
                    // поле ввода рисует нижняя панель окна JINE (`FreeForm`)
                    if needy_input.chars().count() > 100 { needy_input = needy_input.chars().take(100).collect(); }
                    input_now = Some(needy_input.clone());
                    // `JineManager.StartMessage`: `Touched(GetWindowFromApp(Jine))`
                    if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") {
                        g.windows.new_window("Jine", false);
                    } else if g.windows.list().last().map(|w| w.app.as_str()) != Some("Jine") {
                        g.windows.touched("Jine");
                    }
                    if is_key_pressed(KeyCode::Enter) || jine_send || (needy_text_env.is_some() && forced_adv) {
                        jine_send = false;
                        // `JineView2D.sendMessage`: пустой текст не отправляется
                        if !needy_input.is_empty() {
                            push_jine_msg(&mut jine_msgs, &mut jine_part, part, false, needy_input.clone());
                            want_se.push("SE_jine_send_stamp".into());
                            step = e.text(&g, &needy_input);
                            needy_input.clear();
                        }
                    }
                }
                None => {}
            }
            if let Some(st) = step {
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("NEEDY step: {} lines, prompt {:?}, outcome {:?}", st.lines.len(), st.prompt.as_ref().map(|p| format!("{p:?}").chars().take(40).collect::<String>()), st.outcome); }
                for i in &st.lines { push_jine_msg(&mut jine_msgs, &mut jine_part, part, true, jine_token(&line_t, i, &lt(i))); if let Some(im) = line_image(&line_t, i) { img_new.push(im); } }
                needy_prompt = st.prompt.clone();
                match st.outcome {
                    Some(Outcome::Alive) => { status_line = "Needy: Alive route".into(); g.windows.new_window("AsobuNeedy", false); }
                    Some(Outcome::Dead { .. }) => { needy_dead = true; }
                    None => {}
                }
            }
            if e.phase == Phase::Finished || needy_dead { needy_prompt = None; }
        }
        if jine_send { jine_send = false; }
        if needy_dead {
            // `DieByNeedyEvent`: `AudioManager.StopAll()` перед анимацией смерти
            want_stop_all = true;
            needy = None;
            needy_night_started = false;
            status_line = "Needy: смерть".into();
        } else if needy.as_ref().is_some_and(|e| e.phase == needy::needy_end::Phase::Finished) {
            needy = None;
        }
        let mut pb_pick: Option<usize> = None;
        let mut started_meta = false;
        if let Some(pb) = playback.as_mut() {
            if forced_adv { pb_wait = 0; }
            if pb_wait > 0 { pb_wait -= 1; }
            if pb.awaiting_choice().is_none() && pb_wait == 0 {
                let cue = pb.next(&mut g, &mut roll);
                if std::env::var("NEEDY_CUE_LOG").is_ok() { if let Some(c) = &cue { eprintln!("CUE frame {frame}: {c:?}"); } }
                match cue {
                    Some(needy::ending_script::Cue::Jine(j)) => {
                        let who = line_t.find(&j).map_or(String::new(), |r| r.str("Speaker").to_lowercase());
                        let t = needy::needy_end::line_text(&line_t, &j, needy::settings::current_lang());
                        if who == "separator" {
                            // `JineUserType.eventSeparator` (`EndingSeparator`, `Ending_Work.Last`)
                            jine_msgs.push((true, format!("\u{1}sepline:{j}")));
                        } else if !t.is_empty() {
                            push_jine_msg(&mut jine_msgs, &mut jine_part, part, who.contains("ame"), jine_token(&line_t, &j, &t));
                            want_se.push("SE_jine_send_stamp".into());
                        }
                        if let Some(i) = line_image(&line_t, &j) { img_new.push(i); }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                        pb_wait = 40;
                    }
                    Some(needy::ending_script::Cue::Tweet { id, kuso }) => { timeline.post(&tweets_t, &krep_t, &id, &kuso, true, needy::settings::current_lang(), g.status.get(StatusType::Follower), &mut roll); }
                    Some(needy::ending_script::Cue::Wait(ms)) => pb_wait = (ms as f32 / 1000.0 * 60.0) as u32,
                    Some(needy::ending_script::Cue::Window(w)) => { g.windows.new_window(&w, false); }
                    Some(needy::ending_script::Cue::Close(w)) => g.windows.close_app(&w),
                    Some(needy::ending_script::Cue::CloseAll) => g.windows.clean_all(),
                    Some(needy::ending_script::Cue::YearsPass { back }) => {
                        // `await IDayPassing.yearsPass()`: заставка блокирует концовку на 4.61 с
                        yearspass = Some((g.status.get(StatusType::DayIndex) - 1, frame as f32 / 60.0, back));
                        want_se.push(needy::daypass::SE_YEARS.into());
                        pb_wait = (needy::daypass::YEARS_TOTAL * 60.0).ceil() as u32;
                    }
                    Some(needy::ending_script::Cue::Poem(id)) => {
                        // `await Poem.StartPoem(SystemTextFromType(id))`: пауза скрипта до конца набора
                        let text = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                        let d = needy::poem::duration(&text);
                        if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("POEM {id} {} units → {d:.2}s", needy::poem::units(&text)); }
                        poem_show = Some(PoemShow::new(text, get_time(), true));
                        pb_wait = (d * 60.0).ceil() as u32;
                    }
                    Some(needy::ending_script::Cue::PoemClean) => {
                        // `Poem.CleanPoem()` не ждёт окончания затухания
                        if let Some(p) = poem_show.as_mut() {
                            if p.clean_t0.is_none() { p.clean_t0 = Some(get_time()); }
                        }
                    }
                    Some(needy::ending_script::Cue::JineRaw { id, count }) => {
                        // `for (i < 30) AddJineHistoryFromString(jine)`: флуд одинаковых сообщений Аме
                        let t = needy::poem::text(sys_text, &id, needy::settings::current_lang());
                        for _ in 0..count {
                            push_jine_msg(&mut jine_msgs, &mut jine_part, part, true, t.clone());
                        }
                        if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                    }
                    Some(needy::ending_script::Cue::Prompt(o)) => pb_prompt = o,
                    Some(needy::ending_script::Cue::Bgm { id, looped }) => want_bgm = Some((id, looped)),
                    Some(needy::ending_script::Cue::Se(id)) => want_se.push(id),
                    // `StopByType(SE_gamePlay)` в `Ending_Completed_Day*`: звук игры гасится по таймеру
                    Some(needy::ending_script::Cue::StopSe(id)) => want_stop_type.push(id),
                    Some(needy::ending_script::Cue::StopAudio) => want_stop = true,
                    Some(needy::ending_script::Cue::StopAll) => want_stop_all = true,
                    // `Ending_Sukisuki`: после `nowEnding` код зовёт `WindowManager.LoveOut()` —
                    // 200 плашек `LoveMovable` (`Status_Affection80`) со случайной позицией
                    Some(needy::ending_script::Cue::NowEnding(n)) if n == "Ending_Sukisuki" => {
                        love_start = Some(get_time());
                        love_next = get_time();
                        love_drawn = 0;
                        love_texts.clear();
                    }
                    // `Ending_Sucide.startEvent`: `SetShortcutState(false, 0)` — ярлыки не кликаются,
                    // на их месте (`MainPanel/liveend`) появляется выход в титул
                    Some(needy::ending_script::Cue::NowEnding(n)) if n == "Ending_Sucide" => {
                        for cut in ["ShortCutParent", "HakkyoShortCutParent", "LoginShortCut"] {
                            scene::set_alpha(&mut roots, cut, 0.0);
                        }
                        hits = scene::shortcuts_ex(&roots, start_open);
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                    }
                    // `Ending_Meta.startCast()`: `CloseApp(Bank)`, `PlayBgmByType(BGM_event_emo, loop)`,
                    // окно Тен-чан, субтитр и `DOScale(6f, 60f)` — дальше интерактивная `MetaScene`
                    Some(needy::ending_script::Cue::Call(m)) if m == "startCast" => {
                        g.windows.close_app("Bank");
                        want_bgm = Some(("BGM_event_emo".into(), true));
                        meta_prepare_scene(&mut roots);
                        scene::set_active(&mut roots, "EndingCover", true);
                        scene::set_active(&mut roots, "castwindow", true);
                        scene::set_active(&mut roots, "jimaku", true);
                        scene::set_active(&mut roots, "meta", false);
                        scene::set_active(&mut roots, "chotenchanbody", true);
                        scene::set_scale(&mut roots, "chotenchanbody", 1.0, 1.0);
                        meta = Some(needy::ending_script::MetaScene::new());
                        for it in scene::draw_list(&roots, Some("EndingCover")).into_iter().chain(scene::draw_list(&roots, Some("MetaCanvas"))) {
                            if let Kind::Image { sprite: Some(sp), .. } = &it.kind {
                                ensure_tex(&mut tex, &sp.png).await;
                            }
                        }
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        started_meta = true;
                        if std::env::var("NEEDY_CUE_LOG").is_ok() {
                            eprintln!("META startCast");
                        }
                    }
                    _ => {}
                }
            }
            if pb.awaiting_choice().is_some() {
                opts_now = pb_prompt.iter().map(|o| format!("\u{1}line:{o}")).collect();
                if !g.windows.is_app_open("Jine") && !g.windows.is_app_open("Broadcast") { g.windows.new_window("Jine", false); }
                if let Some(i) = forced_pick { pb_pick = Some(i); }
                if pb_pick.is_some() { click = None; }
            }
            if let Some(i) = pb_pick { pb.choose(&g, i); }
            for e in pb.take_events() { enq(&mut runner, &mut ending_q, &e); }
            // `EndingManager.Awake`: `StopAll()` при показе итогов концовки
            if pb.finished() {
                playback = None;
                if !started_meta { want_stop_all = true; status_line = "концовка окончена".into(); }
                // `Ending_NetShut`: `endEvent` → итоговый экран, Volume `netshut1` больше не активен
                if g.flags.now_ending_name.as_deref() == Some("NetShut") {
                    shader_active.clear();
                    shader_w = 0.0;
                    shader_tween = None;
                    shader_fade_out = false;
                }
            }
            // `Ending_Sucide.night`: после четырёх JINE на столе появляется ярлык `liveend`
            // (`MainPanel/liveend` → `NewWindow(sayonalastDialog)`)
            if playback.is_none() && g.flags.now_ending_name.as_deref() == Some("Sucide") {
                scene::set_active(&mut roots, "liveend", true);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
        }
        if let Some(i) = pick {
            let was_day1_tutorial = runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day1_day");
            let picked = runner.choose(&mut g, i);
            // выбор действительно был (`runner.choose` вернул реплику): `Hide()` перед продолжением
            if picked.is_some() { tips.hide("choice"); }
            if std::env::var("NEEDY_CUE_LOG").is_ok() {
                if let Some(a) = runner.current.as_ref() { eprintln!("CUE choose {} #{}", a.event, i); }
            }
            // `Scenario_loop1_day1_day`, `OnChangeHistory` опции: `Moved.Value = false`,
            // `SetShortcutState(isEnable: true)`, `RandomizeAmeAnimation()`,
            // `ShowTutorial(tooltip_firstStamp)`, `StartStamp()`
            if was_day1_tutorial && picked.as_ref().is_some_and(|l| l.id.starts_with("Day1_JINE008_Option")) {
                g.moved = false;
                g.shortcuts_enabled = true;
                let c = needy::webcam::randomize(&g.status, g.flags.is_horror, &mut roll);
                if clips.contains_key(&c) { ame_base = c.clone(); ame_clip = c; ame_t0 = frame as f32 / 60.0; }
                tips.show_tutorial(scene::tutorial_by_id("tooltip_firstStamp"));
                day1_wait_stamp = true;
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE day1 option → Moved=false, shortcuts on"); }
            }
            // эффекты ветви выбора: окна/звук/анимации со сдвигом от момента ответа
            for (ms, f) in runner.take_branch_fx() { fx_queue.push((frame + (ms as f32 * 0.06) as u64, f)); }
        } else if adv {
            // `PlayCurrentAnim` после реплики: возвращаем `baseAnim` (`SetBaseAnim`/`RandomizeAmeAnimation`)
            if webcam_reset && clips.contains_key(&ame_base) {
                ame_clip = ame_base.clone();
                ame_t0 = frame as f32 / 60.0;
            }
            runner.advance();
        }
        // `Status_Stress1_Day`: `DelaySkippable(SLOW)` перед окном прерывается кликом. Пока диалог уже
        // закончен, но окно ещё не открылось, клик приближает окно (остальные `DelaySkippable` порта
        // пока не скипаются).
        if any_click && was_finished && !g.windows.is_app_open("Darkness")
            && runner.current.as_ref().is_some_and(|a| a.event == "Status_Stress1_Day")
        {
            if std::env::var("NEEDY_TRACE").is_ok() { eprintln!("TRACE darkness skip f={frame}"); }
            fx_queue.retain(|(_, f)| !matches!(f, needy::actionfx::Fx::Window(w) if w == "Darkness"));
            g.windows.new_window("Darkness", false);
            g.windows.uncloseable("Darkness");
            event_hold_until = frame;
        }
        if frame >= event_hold_until
            && !(day1_wait_stamp && runner.current.as_ref().is_some_and(|a| a.event == "Scenario_loop1_day1_day"))
            && runner.current.as_ref().is_some_and(|a| a.finished()) { if let Some(done) = runner.finish(&mut g) {
            if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE finish {done}"); }
            status_line = format!("событие закончено: {done}");
            if done == "Scenario_loop1_day0_night" {
                // в конце события ярлык `LoginShortCut` проявляется (alpha 1, кликается); окно `Login` открывает только он
                scene::set_alpha(&mut roots, "LoginShortCut", 1.0);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
            if done == "Scenario_loop1_day1_day" {
                // `OnChangeHistory` стикера игрока: `Hide()`, затем `ShowTutorial(tooltip_day2)`, `endEvent()`
                g.moved = false;
                g.shortcuts_enabled = true;
                tips.show_tutorial(scene::tutorial_by_id("tooltip_day2"));
            }
            if done == "Scenario_loop1_day1_night" {
                tips.hide("event done");
            }
            if done == "Scenario_horror_day4_day" {
                // конец `eventContinue1`: `HakkyoShortCutParent.alpha = 1`, `interactable`/`blocksRaycasts = true`;
                // ярлыки (`Shortcut.app == Hakkyo`) открывают окно «こんにちは» (`HakkyoDialog`)
                scene::set_alpha(&mut roots, "HakkyoShortCutParent", 1.0);
                hits = scene::shortcuts_ex(&roots, start_open);
                list = scene::draw_list_ex(&roots, Some(&only), start_open);
            }
            if done == "Scenario_loop1_day0_night_AfterLogin" {
                // `AfterLogin` уже закрыл `Login` и спрятал ярлык (alpha 0); дальше `Action_HaishinStart`:
                // реклама банка (`NewWindow(Bank)`, `BANK_bank`, 15 с или клик), затем `Haishin_Day0`.
                // `Action_HaishinStart` порт выполняет сам, а не раннером: его `event_ops` выгружены из обеих
                // веток и раньше открывали `Bank`/`Broadcast` поверх уже идущего стрима.
                runner.remove_queued("Action_HaishinStart");
                g.windows.close_app("Login");
                g.windows.new_window("Bank", false);
                bank_ad = true;
                bank_t0 = None;
                bank_bgm = false;
                bank_short = false;
                tutorial_after_bank = true;
            }
            // концовка из ветви выбора (`nowEnding = EndingType.X` внутри `OnChangeHistory`-подписки)
            if let Some(name) = runner.take_last_ending() {
                if std::env::var("NEEDY_CUE_LOG").is_ok() { eprintln!("CUE ending {name}"); }
                if name == "Jisatu" {
                    // `Event_Jisatumisui` → `CallEnding`: `CleanAll` + синий экран; клик (`EndingManager`)
                    // ставит `Event_Rentan_Comeback` — концовка-обманка, день продолжается
                    g.windows.clean_all();
                    settings.add_mita_end("Ending_Jisatu");
                    let _ = settings.save(&settings_path);
                    audio.enter_ending_screen().await;
                    ending_screen = Some(EndingScreenState { id: "Ending_Jisatu".into(), jisatu: true, t0: get_time(), clicked: None });
                    status_line = "концовка: Ending_Jisatu".into();
                } else {
                    // скриптовые концовки уходят в `ending_q` (`Playback`), прочие — обычным событием
                    enq(&mut runner, &mut ending_q, &format!("Ending_{name}"));
                }
            }
        } }
        // перетаскивание окна за заголовок: смещение в координатах холста (2D-окна живут в масштабе 0.926)
        if let Some((app, px, py)) = drag.clone() {
            if is_mouse_button_down(MouseButton::Left) {
                let (mx, my) = mouse_position();
                let (cx, cy) = (mx / k, CANVAS_H - my / k);
                let sc = if titles.get(&app).is_some_and(|a| a.is2d) { 0.926 } else { 1.0 };
                g.windows.move_window(&app, (cx - px) / sc, (cy - py) / sc);
                drag = Some((app, cx, cy));
            } else {
                drag = None;
            }
        }
        if let Ok(v) = std::env::var("NEEDY_DRAG") {
            // стенд: "App,dx,dy" на 20-м кадре
            if frame == 20 { let p: Vec<&str> = v.split(',').collect(); if p.len() == 3 { g.windows.move_window(p[0], p[1].parse().unwrap_or(0.0), p[2].parse().unwrap_or(0.0)); } }
        }
        // растяжение за край/угол: сдвиг курсора от начала захвата, окно пересчитывается от исходной геометрии
        if let Some((app, e, (sx, sy), orig, is2d)) = resize.clone() {
            if is_mouse_button_down(MouseButton::Left) {
                let (mx, my) = mouse_position();
                let sc = if is2d { 0.926 } else { 1.0 };
                g.windows.resize_window(&app, orig, e, (mx / k - sx) / sc, (CANVAS_H - my / k - sy) / sc, is2d);
            } else {
                resize = None;
            }
        }
        if let Ok(v) = std::env::var("NEEDY_RESIZE") {
            // стенд: "App,edge,dx,dy" на 20-м кадре; edge — l/r/t/b/tl/tr/bl/br, сдвиг в единицах окна (Y вверх)
            if frame == 20 {
                let p: Vec<&str> = v.split(',').collect();
                if let (4, Some(w)) = (p.len(), g.windows.get(p[0])) {
                    let e = needy::windows::Edge { left: p[1].contains('l'), right: p[1].contains('r'), top: p[1].contains('t'), bottom: p[1].contains('b') };
                    let is2d = titles.get(p[0]).is_some_and(|a| a.is2d);
                    let orig = (w.x, w.y, w.w, w.h);
                    g.windows.resize_window(p[0], orig, e, p[2].parse().unwrap_or(0.0), p[3].parse().unwrap_or(0.0), is2d);
                }
            }
        }
        // `EventKakusinikuru` на ярлыке「ひみつのこと.txt」: при наведении окно веб-камеры (`hiderAppType`)
        // получает `ResetSize()`+`DOScale(1)` и `DOLocalMove(591, 852)` (абсолют, 0.05 с) — накрывая ярлык
        // целиком. Это механика-препятствие из оригинала: файл открывается, лишь когда окна нет
        // (закрыто/свёрнуто) и пройдены все концовки (`shortcut_openable`).
        {
            let (mx, my) = mouse_position();
            let (px, py) = hover_at.unwrap_or((mx / k, CANVAS_H - my / k));
            if let Some(h) = hits.iter().find(|h| h.app == "TextEditor") {
                if px >= h.rect.x && px <= h.rect.x + h.rect.w && py >= h.rect.y && py <= h.rect.y + h.rect.h {
                    if g.windows.get("Webcam").is_some_and(|w| w.state != State::Minimized) {
                        g.windows.reset_size("Webcam");
                        g.windows.place_window("Webcam", 591.0, 852.0);
                    }
                }
            }
        }
        // клик по окну уже поднял его наверх перед обработкой кнопки (см. выше): здесь только
        // автосохранение при смене дня (как `EventManager.Save(day)`) и быстрые F5/F9
        let day_now = g.status.get(StatusType::DayIndex);
        if autosave_needed(day_now, last_saved_day) {
            last_saved_day = day_now;
            let _ = boot_slots.save_day(&g, boot_slot, day_now as u32);
        }
        if is_key_pressed(KeyCode::F5) {
            status_line = match needy::save::save_to(&g, std::path::Path::new("save.json")) { Ok(_) => "сохранено (save.json)".into(), Err(e) => format!("ошибка: {e}") };
        }
        if is_key_pressed(KeyCode::F9) {
            status_line = match needy::save::load_from(std::path::Path::new("save.json")) {
                Ok(n) => {
                    g = n; runner = Runner::new();
                    last_saved_day = g.status.get(StatusType::DayIndex);
                    jine_msgs.clear(); jine_opts.clear(); jine_part = None; jine_scroll = 0.0;
                    tekitou = needy::jine::Tekitouhenji::new();
                    timeline = needy::poketter::Timeline::default(); live_s = None; live_comments.clear();
                    fx_queue.clear(); daypass = None; yearspass = None;
                    last_day = -1; last_part = -1;
                    "загружено".into()
                }
                Err(e) => format!("ошибка: {e}"),
            }
        }
        // `Poem` (`Poem.StartPoem`): тёмный `PoemCover`, печать по символам (`DOText`), вес `YamiNoise`
        // 0.2 → 1 и `CleanPoem`; клик/`poem:skip` завершают текущую поэму (`SkipPoem`).
        let mut poem_noise = 0.0f32;
        if let Some(mut p) = poem_show.take() {
            let now = get_time();
            if p.clean_t0.is_none() {
                let f = needy::poem::frame(&p.text, (now - p.t0) as f32);
                if f.typing {
                    if f.chars > p.last_chars && needy::poem::typing_sound(&p.text, f.chars) {
                        // `OnUpdate`: новый символ — `SE_per` (по одному звуку на кадр)
                        want_se.push("SE_per".into());
                    }
                    if f.chars > p.last_chars { p.last_chars = f.chars; }
                }
                if f.done && !p.blocking {
                    // `await StartPoem` вернулся: `CleanPoem()`; следующая поэма стартует сразу
                    p.clean_t0 = Some(now);
                    if let Some(next) = poem_queue.pop_front() {
                        poem_show = Some(PoemShow::new(next, now, false));
                    } else if poem_morning_pending {
                        // `Scenario_horror_day4_Afterhaisin`: `timePassingToNextMorning()`
                        poem_morning_pending = false;
                        fx_queue.push((frame, needy::actionfx::Fx::Morning));
                        event_hold_until = frame;
                    }
                }
                if poem_show.is_none() {
                    // чистое завершение последней поэмы (без очереди) — начинаем затухание
                    poem_show = Some(p);
                }
            } else {
                let c = needy::poem::clean_frame((now - p.clean_t0.unwrap_or(now)) as f32);
                if c.done {
                    poem_show = None;
                } else {
                    poem_show = Some(p);
                }
            }
            // кадр отрисовки: набор (или уже полный текст) и затухание
            if let Some(p) = &poem_show {
                let now = get_time();
                let (alpha, chars, noise) = match p.clean_t0 {
                    Some(c0) => { let c = needy::poem::clean_frame((now - c0) as f32); (c.canvas, needy::poem::units(&p.text), c.noise) }
                    None => { let f = needy::poem::frame(&p.text, (now - p.t0) as f32); (f.canvas, f.chars, f.noise) }
                };
                poem_noise = noise;
                if alpha > 0.001 {
                    let c = needy::poem::COVER_COLOR;
                    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(c[0], c[1], c[2], alpha));
                    let shown = needy::poem::reveal(&p.text, chars);
                    let m = needy::poem::TEXT_MARGIN;
                    let items = [scene::Item {
                        path: "poem/text".into(),
                        rect: SRect { x: m, y: m, w: CANVAS_W - 2.0 * m, h: CANVAS_H - 2.0 * m },
                        alpha,
                        // TMP: Left/Middle, wrap, `Overflow` (без авто-размера), интервал TMP (1.25)
                        kind: Kind::Text { text: shown, size: needy::poem::TEXT_SIZE, color: [1.0; 4], align: 3 | 16 | scene::TEXT_NO_SHRINK },
                    }];
                    draw_items(&items, &tex, k);
                }
            }
        }
        // звук: эффекты окон и уведомлений, музыка событий
        // `Event_ClickSe` (`GameManager`): звук клика на любое нажатие мыши (кнопки окон/действий
        // добавляют свои `SE_*` отдельно — как в оригинале).
        if click_se { want_se.push("SE_poko".into()); }
        for snd in g.windows.take_sounds().into_iter().chain(g.notifications.take_sounds()) { want_se.push(snd.to_string()); }
        // остановки — раньше новых запусков, чтобы не было наложения дорожек
        if !bgm_cycle.is_empty() && get_time() >= bgm_next_at {
            want_bgm = Some((bgm_cycle.remove(0), true));
            bgm_next_at = get_time() + 1.0;
        }
        if want_stop_all { audio.stop_all(); want_stop_all = false; }
        if want_stop { audio.stop(); want_stop = false; }
        for id in std::mem::take(&mut want_stop_type) { audio.stop_by_type(&id); }
        if let Some((b, lp)) = want_bgm.take() { audio.bgm(&b, lp).await; }
        for id in std::mem::take(&mut want_se) { audio.se(&id).await; }
        for id in std::mem::take(&mut want_se_looped) { audio.se_looped(&id, true).await; }
        // клик по ярлыку рабочего стола
        if let Some((cx, cy)) = click {
            // панель задач выше окон: её ярлыки кликаются даже если окно накрыло полосу (`Taskbar` Canvas order 31)
            let on_taskbar = taskbar_hit_at(&hits, (cx, cy));
            if on_taskbar || win_rects.iter().all(|(_, r, _)| !(cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h)) {
                let inside = |h: &&scene::Hit| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h;
                let hit = if on_taskbar {
                    hits.iter().rev().find(|h| h.on_taskbar && inside(h) && (g.shortcuts_enabled || h.app == "Login" || h.app == "@start"))
                } else {
                    // `SetShortcutState(false)`: ярлыки стола не кликаются, кроме `LoginShortCut`
                    hits.iter().rev().find(|h| inside(h) && (g.shortcuts_enabled || h.app == "Login"))
                };
                if let Some(h) = hit {
                    let app = h.app.clone();
                    last_click = format!("{} → {}", h.name, app);
                    let was_open = start_open;
                    start_open = app == "@start" && !start_open;
                    if app == "@newgame" {
                        // `StartMenuView.OnNewGame`: `StopBgm`, `ResetShader`, `SE_command_execute`, `LoadScene("WindowUITestScene")`
                        audio.stop();
                        audio.se("SE_command_execute").await;
                        g = Game::new();
                        runner = Runner::new();
                        ending_q.clear();
                        playback = None;
                        needy = None;
                        needy_prompt = None;
                        live_s = None;
                        timeline = needy::poketter::Timeline::default();
                        jine_msgs.clear();
                        jine_opts.clear();
                        tekitou = needy::jine::Tekitouhenji::new();
                        poke_state.clear();
                        poke_feeds.clear();
                        poke_fresh.clear();
                        daypass = None;
                        last_day = -1;
                        last_part = -1;
                        last_saved_day = -1;
                        result_view.clear();
                        result_reps.clear();
                        shader_active.clear();
                        shader_tween = None;
                        shader_w = 0.0;
                        shader_fade_out = false;
                        status_line = "новая игра".into();
                    } else if app == "Pills" {
                        // `Shortcut.openPillWindows`: окна препаратов по «ями»; при `Angel` 5 ярлык заблокирован
                        if needy::yakujo::pills_available(&g.neta) {
                            let yami = g.status.get(StatusType::Yami);
                            for (a, need) in [("PillDypass", 0), ("PillPuron", 20), ("PillHipron", 40), ("PillHappa", 60), ("PillPsyche", 80)] {
                                if yami >= need { g.windows.new_window(a, false); }
                            }
                        } else {
                            status_line = "Pills: недоступно (Angel 5)".into();
                            toast = Some(("Таблетки: нужен другой финал (Angel 5)".into(), get_time()));
                        }
                    } else if app == "NetaChoose" && !g.neta_choose_enabled() {
                        // `Shortcut.cs`/`ActionHaishinButton`: はいしん доступен только ночью (`DayPart == 2`)
                        // и не во время перерыва (`kyuusiCount`); после стрима ярлыки ждут `TimePassing{n}`
                        let reason = if g.flags.kyuusi_count > 0 {
                            "стрим: перерыв"
                        } else if !g.shortcuts_enabled {
                            "стрим: сначала нажмите уведомление «дальше»"
                        } else {
                            "стрим: только ночью"
                        };
                        status_line = reason.into();
                        toast = Some((reason.into(), get_time()));
                    } else if app != "@start" && scene::shortcut_openable(&app, g.flags.ending_completed || settings.all_endings_seen()) {
                        g.windows.new_window(&app, false);
                    } else if app != "@start" {
                        let reason = format!("{}: ещё не открыто", scene::app_title(&app).unwrap_or_else(|| app.clone()));
                        status_line = reason.clone();
                        toast = Some((reason, get_time()));
                    }
                    if start_open != was_open {
                        list = scene::draw_list_ex(&roots, Some(&only), start_open);
                        hits = scene::shortcuts_ex(&roots, start_open);
                        for it in &list { if let Kind::Image { sprite: Some(sp), .. } = &it.kind { ensure_tex(&mut tex, &sp.png).await; } }
                    }
                }
            }
        }
        if let Some(app) = auto_open.take() { g.windows.new_window(&app, false); }
        frame += 1;
        if std::env::var("NEEDY_FRAME_LOG").is_ok() && frame % 30 == 0 {
            let now = get_time();
            eprintln!("FRAME_LOG f={frame} dt={:.1}ms clip={ame_clip} shader={shader_active:?}", (now - frame_t0) * 1000.0 / 30.0);
            frame_t0 = now;
        }
        if is_key_pressed(KeyCode::Escape) && !mv_shown { break; }
        let hud = format!("DAY {} part {} | followers {} stress {} love {} yami {}", g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart), g.status.get(StatusType::Follower), g.status.get(StatusType::Stress), g.status.get(StatusType::Love), g.status.get(StatusType::Yami));
        daypass_noise = 0.0;
        // заставка смены дня (`DayPassing2D`)
        if let Some((prev, day, part, t0, mut notified)) = daypass {
            let t = frame as f32 / 60.0 - t0;
            let f = needy::daypass::frame(prev, day, part, t);
            if t >= needy::daypass::NOTIFY_AT && !notified { notified = true; want_se.push(needy::daypass::SE_NOTIFICATION.into()); }
            daypass = if f.done { None } else { Some((prev, day, part, t0, notified)) };
            let a = f.alpha;
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.145, 0.137, 0.169, a));
            let sc = needy::daypass::COVER_SCALE * k;
            let label = scene::day_text(f.label_day, false);
            let size = 170.0 * k;
            let w = FONT.with(|ft| measure_text(&label, ft.borrow().as_ref(), size as u16, 1.0)).width;
            text(&label, (CANVAS_W * k - w) / 2.0, (540.0 - 178.0 * needy::daypass::COVER_SCALE) * k + size * 0.35, size, Color::new(1.0, 1.0, 1.0, a));
            // `Calender` двигается в абсолютную позицию `scroll`; подписи `Day` — x = 252 + 188·(i-1)
            // (центр текущего дня ≈ центр холста, над стрелкой), `_heartSprite` — x = scroll + 64.
            // `DayBaketter`: при `isHorror` номера дней подменяются мусором из `bakes` один раз.
            if g.flags.is_horror && horror_bakes.is_none() {
                horror_bakes = Some(needy::daypass::horror_calendar(g.status.get(StatusType::DayIndex) as u32));
            }
            for i in 1..=30 {
                let cx = (960.0 + (f.scroll + 252.0 + 188.0 * (i as f32 - 1.0)) * needy::daypass::COVER_SCALE) * k;
                if cx < -200.0 || cx > screen_width() + 200.0 { continue; }
                let n = if g.flags.is_horror {
                    horror_bakes.as_ref().and_then(|b| b.get((i - 1) as usize)).cloned().unwrap_or_else(|| i.to_string())
                } else {
                    i.to_string()
                };
                let nsz = 90.0 * k;
                let nw = FONT.with(|ft| measure_text(&n, ft.borrow().as_ref(), nsz as u16, 1.0)).width;
                let cur = i == f.label_day;
                text(&n, cx - nw / 2.0, (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k + nsz * 0.35, nsz, Color::new(1.0, 1.0, 1.0, a * if cur { 1.0 } else { 0.45 }));
            }
            // сердечко-метка календаря (`icon_pinkheart`, 64×64·scale 5): едет вместе с лентой
            if let Some(Some(t)) = tex.get("icon_pinkheart.png") {
                let hs = needy::daypass::HEART_SIZE * sc;
                let hx = (960.0 + needy::daypass::heart_x(f.scroll) * needy::daypass::COVER_SCALE) * k;
                let hy = (540.0 + needy::daypass::HEART_Y * needy::daypass::COVER_SCALE) * k;
                draw_texture_ex(t, hx - hs / 2.0, hy - hs / 2.0, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(hs, hs)), ..Default::default() });
            }
            let asz = 60.0 * k;
            let aw = FONT.with(|ft| measure_text("▲", ft.borrow().as_ref(), asz as u16, 1.0)).width;
            text("▲", (CANVAS_W * k - aw) / 2.0, (540.0 + 286.2 * needy::daypass::COVER_SCALE - f.arrow_dy * needy::daypass::COVER_SCALE) * k, asz, Color::new(1.0, 1.0, 1.0, a));
            // `Noise` (Volume, профиль `LCD`): вес 0.02 → 1 (`InExpo`) → 0 (`OutExpo`)
            daypass_noise = daypass_noise.max(f.noise);
        }
        // `DayPassing2D.yearsPass`: календарь скрыт, `DayText(day-1)` → «????» (4 с), затем затухание
        if let Some((prev, t0, back)) = yearspass {
            let t = frame as f32 / 60.0 - t0;
            let y = needy::daypass::years_frame(t);
            // `AppendCallback`: `UpdateStatusToNumber(StatusType.DayIndex, 100)` на 4.41 с,
            // хотя `await ypsequence.Play()` (и шум `OutExpo`) длится до 4.61 с.
            if t >= needy::daypass::YEARS_CALLBACK && g.status.get(StatusType::DayIndex) != 100 {
                g.status.set(StatusType::DayIndex, 100);
            }
            if y.done { yearspass = None; } else { yearspass = Some((prev, t0, back)); }
            let label = needy::daypass::years_label(&scene::day_text(prev, false), y.text, frame);
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.145, 0.137, 0.169, y.alpha));
            let size = 170.0 * k;
            let w = FONT.with(|ft| measure_text(&label, ft.borrow().as_ref(), size as u16, 1.0)).width;
            text(&label, (CANVAS_W * k - w) / 2.0, (540.0 - 178.0 * needy::daypass::COVER_SCALE) * k + size * 0.35, size, Color::new(1.0, 1.0, 1.0, y.alpha));
            daypass_noise = daypass_noise.max(y.noise);
        }
        if std::env::var("NEEDY_TRACE").is_ok() && frame % 30 == 0 {
            let dp = daypass.map(|(_, d, p, t0, _)| { let t = frame as f32 / 60.0 - t0; (d, p, t, needy::daypass::frame(d - 1, d, p, t).alpha) });
            eprintln!("TRACE f={frame} t={real_now:.1} day={} part={} alpha={:?} lvl={} daypass={dp:?} bank={} shader={:?} cur={:?} wins={:?} jine={} tl={} fx={} notif={}",
                g.status.get(StatusType::DayIndex), g.status.get(StatusType::DayPart),
                g.flags.alpha, g.flags.alpha_level, g.windows.is_app_open("Bank"), shader_active,
                runner.current.as_ref().map(|a| (a.event.clone(), a.dialogue.as_ref().map(|d| d.len()))),
                g.windows.list().iter().map(|w| w.app.clone()).collect::<Vec<_>>(),
                jine_msgs.len(), timeline.tweets.len(), fx_queue.len(), g.notifications.len());
        }
        jine_opts = opts_now;
        jine_input = input_now;
        // `App_TextEditor.Awake` (Himitunokoto): окно «ひみつのこと.txt» запоминает картинку `auto_ending`
        if g.windows.is_app_open("TextEditor") && !settings.has_image("auto_ending") { img_new.push("auto_ending".into()); }
        img_new.append(&mut timeline.new_images);
        if !img_new.is_empty() {
            let before = settings.image_history.len();
            // как `SetUserImage`: картинка без записи в `ResourceLocalMaster` в историю не попадает
            let known = scene::picture_list();
            for i in img_new.drain(..) { if known.iter().any(|(_, f)| *f == i) { settings.add_image(&i); } }
            if settings.image_history.len() != before { let _ = settings.save(&settings_path); }
        }
        // `VideoPlayer` главной камеры: `renderMode = CameraNearPlane` — кадр перед ближней плоскостью камеры, поверх всех
        // канвасов камеры/мира (окна, панель задач, боковые полосы); поверх только Overlay-канвас без графики. Камера на весь экран.
        // `aspectRatio`: по умолчанию в сцене FitHorizontally (Psyche), у MV на время ролика FitInside (`PlayMV`).
        if let Some(v) = video.as_mut() {
            if let Some(f) = v.frame(get_time()) { video_tex.update(&Image { bytes: f.to_vec(), width: v.w as u16, height: v.h as u16 }); }
            let sc = if video_inside { (screen_width() / v.w as f32).min(screen_height() / v.h as f32) } else { screen_width() / v.w as f32 };
            draw_texture_ex(&video_tex, (screen_width() - v.w as f32 * sc) / 2.0, (screen_height() - v.h as f32 * sc) / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(v.w as f32 * sc, v.h as f32 * sc)), ..Default::default() });
        }
        if let Some(tw) = shader_tween {
            let (v, done) = tw.sample(get_time());
            shader_w = v;
            if done {
                shader_tween = None;
                if shader_fade_out { shader_active.clear(); }
                shader_fade_out = false;
            }
        }
        if shader_w > 0.003 {
            for k in &shader_active {
                if let Some(fx) = post_fx.get(*k) { fx.apply(shader_w); }
            }
        }
        // Volume `Noise` заставки дня (`DayPassing2D`): вес задаётся таймлайном `daypass`/`yearsPass`
        if daypass_noise > 0.003 {
            if let Some(fx) = post_fx.get("DayPassingNoise") { fx.apply(daypass_noise); }
        }
        // Volume `YamiNoise` (`Poem`): профиль `poem` (Bloom, CrtBlur, HappyParticle, SidePanel*, HorizontalNoise, Boxes).
        // Вес 0.2→1 в `StartPoem`, 1→0 `OutExpo` в `CleanPoem`; применяется как остальные Volume.
        if poem_noise > 0.003 {
            if let Some(fx) = post_fx.get("PoemNoise") { fx.apply(poem_noise); }
        }
        // `ImageViewerHelper.OpenImageViewer` (картинка твита/«マイピクチャ»): поверх окон, клик закрывает
        if let Some(f) = &viewer { draw_viewer(&tex, f); }
        // курсор игры (`CursorManager.SetCursor`): спрайт поверх всего кадра (даже над пост-эффектами),
        // системный курсор скрыт. Спрайт выбирается как в префабах: зона ресайза (`MouseCursor._changed`),
        // кликабельный элемент (`cursor_hand`), ожидание (`cursor_hourglass`), запрет (`cursor_prohibition`).
        {
            let pt = cursor_at.unwrap_or_else(|| { let (mx, my) = mouse_position(); (mx / k, CANVAS_H - my / k) });
            let edge = resize.as_ref().map(|r| r.1).or_else(|| edge_at(&hits, pt.0, pt.1).map(|(_, e, _)| e));
            let inside = |r: SRect| pt.0 >= r.x && pt.0 <= r.x + r.w && pt.1 >= r.y && pt.1 <= r.y + r.h;
            // клик по окнам маршрутизируется в верхнее окно (`win_hits`), ярлыки — только вне окон
            let over_clickable = if taskbar_hit_at(&hits, pt) {
                true // панель задач выше окон
            } else if win_rects.iter().any(|(_, r, _)| inside(*r)) {
                win_hits.iter().rev().find(|(r, _)| inside(*r)).is_some_and(|(_, hs)| hs.iter().any(|h| inside(h.rect)))
            } else {
                hits.iter().any(|h| inside(h.rect))
            };
            let denied = live_s.as_ref().is_some_and(|s| s.uncontrollable || s.is_start_read || s.is_oiwai);
            // `Waiting` (`cursor_hourglass`) — только пока выполняется команда и ещё идут её событие/эффекты.
            // `g.moved` не подходит: он держится до клика по `TimePassing`, из-за чего курсор залипал в Poketter.
            let busy = runner.current.is_some() || !runner.queued().is_empty() || !fx_queue.is_empty() || event_hold_until > frame;
            let waiting = cursor_waiting(g.executing_action.is_some(), busy);
            let kind = cursor::pick(cursor::Hover { over_clickable, edge, waiting, denied });
            if std::env::var("NEEDY_CURSOR_DEBUG").is_ok() { eprintln!("CURSOR {kind:?} canvas={pt:?} edge={edge:?} click={over_clickable} exec={:?} busy={busy} denied={denied}", g.executing_action); }
            draw_cursor(&cursor_tex, kind, (pt.0 * k, (CANVAS_H - pt.1) * k));
        }
        // причина отказа действия: вместо молчания (`ActionButton.SetStatus`/`Taskmanager_Tanegire`)
        let mut toast_expired = false;
        if let Some((msg, t0)) = &toast {
            let age = get_time() - t0;
            if age < 2.5 {
                let alpha = (1.0 - (age / 2.5) as f32).clamp(0.0, 1.0);
                let size = 24.0 * k;
                let w = FONT.with(|f| measure_text(msg, f.borrow().as_ref(), size as u16, 1.0)).width;
                let pad = 16.0 * k;
                let x = (screen_width() - (w + pad * 2.0)) / 2.0;
                let y = 110.0 * k;
                draw_rectangle(x, y, w + pad * 2.0, size + pad, Color::new(0.16, 0.12, 0.22, 0.88 * alpha));
                text(msg, x + pad, y + size, size, Color::new(1.0, 0.96, 0.82, alpha));
            } else {
                toast_expired = true;
            }
        }
        if toast_expired {
            toast = None;
        }
        // отладочные строки (статы, статус, последний клик) только по `NEEDY_HUD=1`
        if show_hud {
            text(&hud, 8.0, 18.0, 16.0, RED);
            text(&status_line, 8.0, 38.0, 16.0, RED);
            if !last_click.is_empty() { text(&last_click, 8.0, 58.0, 14.0, RED); }
        }
        // `WindowManager.NewWindow`/`Touched` после `ShowTutorial` → `TooltipManager.Hide()`.
        // Туториал, показанный в этом же кадре, что и открытие окна (сценарий логина:
        // `ShowTutorial(tutorial_first)` и `NewWindow(Webcam)`), не гасится — он ещё не висел.
        if g.windows.events != win_events {
            if tutorial_at_start { tips.hide_tutorial("window opened"); }
            win_events = g.windows.events;
        }
        if let Some(p) = shot.as_deref() { if frame == shot_frame { get_screen_data().export_png(p); break; } }
        finish_frame(&mut tex, &audio, clips.len());
        next_frame().await;
    }
    FONT.with(|c| { if let Some(f) = c.borrow_mut().take() { std::mem::forget(f); } });
    FONTS.with(|m| { for (_, f) in m.borrow_mut().drain() { std::mem::forget(f); } });
}

#[cfg(test)]
mod manual_tests {
    use super::*;

    fn m() -> Manual { Manual::default() }

    /// Клик по ярлыку стола действительно создаёт окно приложения (`Shortcut.onClick` → `NewWindow`).
    #[test]
    fn desktop_shortcut_icon_opens_its_window() {
        let hits = scene::shortcuts(&scene::main_scene());
        let h = hits.iter().find(|h| h.name == "asobu").expect("ярлык «あそぶ»");
        assert_eq!(h.app, "Asobu");
        let mut w = needy::windows::Windows::new();
        assert!(w.new_window(&h.app, false).is_some(), "{} не открыл окно", h.name);
        assert!(w.is_app_open("Asobu"));
        // taskbar-ярлыки — те же `Shortcut` (Poketter/Jine/TaskManager)
        for app in ["Poketter", "Jine", "TaskManager"] {
            let h = hits.iter().find(|h| h.app == app).unwrap_or_else(|| panic!("{app}"));
            assert!(w.new_window(&h.app, false).is_some(), "{app} не открыл окно");
        }
    }

    /// Клик по кнопке окна поднимает САМО окно до открытия нового: `TimePassDialog` не остаётся под Sleep
    /// (раньше `Touched` срабатывал после обработчика и «Сон → до завтра» выглядел как ничего).
    #[test]
    fn clicked_window_is_raised_before_new_dialog() {
        let mut w = needy::windows::Windows::new();
        w.new_window("Sleep", false).unwrap();
        let rects = vec![("Sleep".to_string(), SRect { x: 590.0, y: 376.0, w: 578.0, h: 321.0 }, needy::windows::WinKind::Normal)];
        raise_clicked_window(&mut w, Some((700.0, 500.0)), &rects);
        // обработчик открывает подтверждение уже после `Touched`
        w.new_window("TimePassDialog", true).unwrap();
        assert_eq!(w.list().last().map(|x| x.app.as_str()), Some("TimePassDialog"));
        // старый порядок (сначала диалог, потом `Touched`) оставлял Sleep сверху
        let mut bad = needy::windows::Windows::new();
        bad.new_window("Sleep", false).unwrap();
        bad.new_window("TimePassDialog", true).unwrap();
        bad.touched("Sleep");
        assert_eq!(bad.list().last().map(|x| x.app.as_str()), Some("Sleep"));
    }

    /// `cursor_hourglass` не залипает: `g.moved`/`executingAction` без идущего события не считаются ожиданием.
    #[test]
    fn cursor_is_not_waiting_when_poketter_is_idle() {
        let idle = cursor::Hover { over_clickable: false, edge: None, waiting: cursor_waiting(false, true), denied: false };
        assert_eq!(cursor::pick(idle), cursor::Kind::Default, "нет команды — обычная стрелка");
        let after_action = cursor::Hover { over_clickable: true, edge: None, waiting: cursor_waiting(true, false), denied: false };
        assert_eq!(cursor::pick(after_action), cursor::Kind::Hand, "уведомление висит, но ничего не грузится");
        let loading = cursor::Hover { over_clickable: true, edge: None, waiting: cursor_waiting(true, true), denied: false };
        assert_eq!(cursor::pick(loading), cursor::Kind::Hourglass, "реальное ожидание события/эффектов");
    }

    #[test]
    fn tweet_photo_click_opens_viewer_but_mv_does_not() {
        assert_eq!(image_viewer_file("poke:img:yakiniku"), Some("yakiniku"));
        assert_eq!(image_viewer_file("poke:img:shibuya_SDIM1210"), Some("shibuya_SDIM1210"));
        assert_eq!(image_viewer_file("poke:img:"), None);
        assert_eq!(image_viewer_file("poke:img:MV_thumbnail"), None);
        assert_eq!(image_viewer_file("poke:mv"), None);
    }

    #[test]
    fn sidebar_badges_show_only_for_hinted_shortcuts() {
        let hints = vec!["OdekakeHarajuku".to_string(), "InternetPoketter".to_string()];
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        assert!(sidebar_badge_visible(&path("Odekake"), &hints, 0));
        assert!(sidebar_badge_visible(&path("internet"), &hints, 0));
        assert!(!sidebar_badge_visible(&path("Live"), &hints, 0), "Haishin не открывает ネタ");
        assert!(!sidebar_badge_visible(&path("neru"), &hints, 0));
        assert!(!sidebar_badge_visible(&path("himitu"), &hints, 0), "у «ひみつのこと.txt» значков нет");
        // `LoginShortCut` — это не `ShortCutParent/Live`: у него нет действий с подсказкой
        assert!(!sidebar_badge_visible("Main Camera/MainCanvas/MainPanel/LoginShortCut/Badge", &hints, 0));
        // не значок ярлыка (окно логина рисуется отдельным списком) — не трогаем
        assert!(sidebar_badge_visible("WindowParent/Login/WindowBase/Nakami/login/badge", &hints, 0));
        assert!(sidebar_badge_visible("Main Camera/MainCanvas/MainPanel/ShortCutParent/Live/Image", &hints, 0));
    }

    /// Пустой `CommandManager.hints` (`fetchNextActionHint` ничего не нашёл) гасит `Badge` у всех ярлыков,
    /// а не только у «Интернета»: иначе фантомный `!` остаётся после открытия всех идей.
    #[test]
    fn sidebar_badges_hidden_when_hints_empty() {
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        for name in ["Live", "asobu", "neru", "internet", "Odekake", "okusuri", "himitu", "nikki1", "taikenki1"] {
            assert!(!sidebar_badge_visible(&path(name), &[], 0), "{name}: пустые hints");
            assert!(!sidebar_badge_visible(&path(name), &[], 80), "{name}: пустые hints при Yami 80");
        }
        // те же служебные копии в `HakkyoShortCutParent` (экран «こんにちは»)
        let hakkyo = "Main Camera/MainCanvas/MainPanel/HakkyoShortCutParent/internet/Badge";
        assert!(!sidebar_badge_visible(hakkyo, &[], 0));
        // не `Badge` — не трогаем, даже если hints пусты
        assert!(sidebar_badge_visible("Main Camera/MainCanvas/MainPanel/ShortCutParent/internet/Image", &[], 0));
        assert!(sidebar_badge_visible("WindowParent/Poketter/WindowBase/Nakami/badge", &[], 0));
    }

    /// Каждый ярлык сверяется со своим `Shortcut.actionList` из префаба (`WindowUITestScene`),
    /// а не с общим списком подсказок.
    #[test]
    fn sidebar_badges_follow_each_shortcut_actions() {
        let path = |n: &str| format!("Main Camera/MainCanvas/MainPanel/ShortCutParent/{n}/Badge");
        let cases = [
            ("Live", "Haishin", "InternetPoketter"),
            ("asobu", "EntameGame", "SleepToNight"),
            ("neru", "SleepToTwilight", "InternetYoutube"),
            ("internet", "Internet2ch", "OdekakeHarajuku"),
            ("Odekake", "OdekakeGisneyland", "InternetDeai"),
            ("okusuri", "OkusuriDaypassOverdose", "EntameGame"),
        ];
        for (name, own, other) in cases {
            assert!(sidebar_badge_visible(&path(name), &[own.to_string()], 0), "{name} ← {own}");
            assert!(!sidebar_badge_visible(&path(name), &[other.to_string()], 0), "{name} ↛ {other}");
        }
        // «Колесники» зависят от Yami (`setPillsActionList`)
        assert!(!sidebar_badge_visible(&path("okusuri"), &["OkusuriPsyche".to_string()], 79));
        assert!(sidebar_badge_visible(&path("okusuri"), &["OkusuriPsyche".to_string()], 80));
        // у «ひみつのこと.txt» нет действий — значок не показываем даже при непустых hints
        assert!(!sidebar_badge_visible(&path("himitu"), &["InternetPoketter".to_string()], 0));
    }

    #[test]
    fn bank_clip_follows_language_and_dark_angel() {
        use needy::stream::Lang;
        assert_eq!(bank_clip(Lang::Jp, false), "BankAnimation");
        assert_eq!(bank_clip(Lang::Ko, false), "BankAnimation_Kor");
        assert_eq!(bank_clip(Lang::Cn, false), "BankAnimation_Chn");
        assert_eq!(bank_clip(Lang::Tw, false), "BankAnimation_Chn");
        for l in [Lang::En, Lang::Ru, Lang::Fr, Lang::Sp, Lang::Vn, Lang::It, Lang::Ge] {
            assert_eq!(bank_clip(l, false), "BankAnimation_Eng", "{l:?}");
        }
        // `_B` при Angel 6 / Ending_DarkAngel
        assert_eq!(bank_clip(Lang::Jp, true), "BankAnimation_B");
        assert_eq!(bank_clip(Lang::Ru, true), "BankAnimation_Eng_B");
    }

    #[test]
    fn wrist_bar_moves_200_up_and_back_in_3s() {
        // `WristcutView.MoveBar`: `DOAnchorPosY(_targetY=200, 3f)` → `DOAnchorPosY(-_targetY, 3f)`, loops
        assert_eq!(wrist_bar_offset(0.0), 0.0);
        assert!((wrist_bar_offset(1.0) - 66.667).abs() < 0.01);
        assert_eq!(wrist_bar_offset(3.0), 200.0);
        assert!((wrist_bar_offset(4.5) - 100.0).abs() < 0.01);
        assert_eq!(wrist_bar_offset(6.0), 0.0);
        // цикл: 10 с = 4 с внутри цикла (обратный ход)
        assert!((wrist_bar_offset(10.0) - 133.333).abs() < 0.01);
    }

    #[test]
    fn bank_ad_lasts_like_action_haishin_start() {
        // обычное ожидание `Action_HaishinStart` — 15 с (в т.ч. `Darkness`: 9 с только при seed == 0)
        assert_eq!(bank_ad_duration(false), 15.0);
        // редкая ветка `seed == 0 && nowEnding == None && alpha == Darkness`
        assert_eq!(bank_ad_duration(true), 9.0);
    }

    #[test]
    fn closing_bank_stops_bank_bgm_and_restores_desktop_music() {
        // ручной стрим и событие из концовки: закрытие окна гасит BANK_bank
        assert!(bank_close_stops(Some("BANK_bank")));
        // музыка стола/сценария при закрытии банка не глушится
        assert!(!bank_close_stops(Some("BGM_mainloop_kenjo")));
        assert!(!bank_close_stops(None));
        // `Ending_Sucide_haishin.StartScenario`: StopAll перед BGM_wind
        assert!(scenario_starts_with_stop_all("Ending_Sucide_haishin"));
        assert!(!scenario_starts_with_stop_all("Haishin_Happyend"));
        // после `StopAll`/`StopBgm` новая дорожка всё равно доигрывает в том же кадре
        let mut ch = needy::audio::Channels::default();
        ch.switch_bgm("BGM_mainloop_kenjo");
        ch.play_se("SE_gamePlay");
        ch.stop_all();
        ch.switch_bgm("BGM_wind");
        ch.play_se("SE_heartbeat");
        assert_eq!(ch.bgm.as_deref(), Some("BGM_wind"));
        assert_eq!(ch.se, vec!["SE_heartbeat".to_string()]);
    }

    #[test]
    fn pill_tekiryou_and_shake_match_sheet_view() {
        assert_eq!(pill_tekiryou("PillPuron"), Some(1));
        assert_eq!(pill_tekiryou("PillDypass"), Some(2));
        assert_eq!(pill_tekiryou("PillHipron"), Some(3));
        assert_eq!(pill_tekiryou("PillPuron_Horror"), None, "PronHorror не скрывает кнопки");
        // DOTween: -10 → +20 → -10, шаг 50 мс, 2 повтора; snapping округляет
        assert_eq!(pill_shake_offset(0.0), 0.0);
        assert_eq!(pill_shake_offset(0.025), -5.0);
        assert_eq!(pill_shake_offset(0.05), -10.0);
        assert_eq!(pill_shake_offset(0.075), 0.0);
        assert_eq!(pill_shake_offset(0.1), 10.0);
        assert_eq!(pill_shake_offset(0.125), 5.0);
        assert_eq!(pill_shake_offset(0.2), -10.0, "второй повтор повторяет сдвиг");
        assert_eq!(pill_shake_offset(0.25), 10.0);
        assert_eq!(pill_shake_offset(0.3), 0.0, "после 300 мс лист на месте");
    }

    #[test]
    fn categories_come_from_asset_without_none() {
        let cats: Vec<&str> = manual_anims().categories.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(cats, ["normal", "sensitive", "emotion", "yami", "special", "action"], "как в AnimationCategoryVODataStore");
        let normal: Vec<&str> = manual_anims().keys.iter().filter(|k| k.cat == "normal").map(|k| k.id.as_str()).collect();
        assert_eq!(normal.len(), 14);
        assert!(normal.contains(&"stream_cho_su"));
        // «мусорные» ключи категории `none` в списки не попадают
        assert!(!normal.contains(&"Base"));
    }

    #[test]
    fn clicking_category_and_key_sets_animation_of_selected_row() {
        let mut m = m();
        m.create_child();
        m.select(0);
        m.text_mut().push_str("first");
        m.act("mh:cat:1", 0); // кнопка ключа у второй строки
        assert_eq!(m.selected, 1);
        assert_eq!(m.pane, scene::ManualPane::Categories);
        m.act("mh:catid:0", 0); // normal
        assert_eq!(m.pane, scene::ManualPane::Keys);
        assert_eq!(m.keys.len(), 14);
        let picked = m.keys[0].clone();
        m.act("mh:key:0", 0);
        assert_eq!(m.fields[1].anim, picked);
        assert_eq!(m.pane, scene::ManualPane::Choten);
        assert!(m.keys.is_empty());
        assert_eq!(m.fields[0].anim, "", "ключ ставится только выбранной строке");
    }

    #[test]
    fn history_is_reversed_and_return_clears_key() {
        let mut m = m();
        m.act("mh:catid:0", 0);
        let k0 = m.keys[0].clone();
        let k1 = m.keys[1].clone();
        m.act("mh:key:0", 0);
        m.act("mh:catid:0", 0);
        m.act("mh:key:1", 0);
        assert_eq!(m.history, vec![k0.clone(), k1.clone()]);
        m.act("mh:cat", 0);
        m.act("mh:hist", 0);
        assert_eq!(m.keys, vec![k1.clone(), k0], "история показывается с конца");
        m.act("mh:ret", 0);
        assert_eq!(m.field().anim, "");
        assert_eq!(m.pane, scene::ManualPane::Choten);
        // закрыть список ключей без выбора
        m.act("mh:catid:0", 0);
        m.act("mh:close", 0);
        assert_eq!(m.pane, scene::ManualPane::Choten);
    }

    #[test]
    fn history_distinct_and_cap_follow_settings() {
        let mut m = m();
        for i in 0..20 { m.add_history(&format!("k{i}")); }
        assert_eq!(m.history.len(), 15, "не больше 15");
        assert_eq!(m.history.first().map(String::as_str), Some("k5"));
        assert_eq!(m.history.last().map(String::as_str), Some("k19"));
        m.add_history("k10");
        assert_eq!(m.history.len(), 15);
        assert_eq!(m.history.iter().filter(|k| *k == "k10").count(), 2, "баг оригинала: повторный ключ остаётся в списке");
    }

    #[test]
    fn readline_walks_readable_fields_and_shows_end_card() {
        let mut m = m();
        m.text_mut().push_str("one_two<br>three");
        m.create_child(); // пустая строка не читается
        m.create_child();
        m.text_mut().push_str("second");
        assert_eq!(m.readable(), vec![0, 2]);
        m.act("mh:next", 10);
        assert_eq!(m.full, "one\ntwo\nthree");
        assert!(!m.ended);
        m.act("mh:next", 20);
        assert_eq!(m.full, "second");
        m.act("mh:next", 30);
        assert!(m.ended, "кончились строки → ShowEndView");
        m.act("mh:replay", 40);
        assert!(!m.ended && m.now == -1 && m.full.is_empty());
    }

    #[test]
    fn anim_plays_with_line_and_rewind_returns_choten() {
        let mut m = m();
        m.text_mut().push_str("hi");
        m.act("mh:catid:0", 0);
        let key = m.keys[0].clone();
        m.act("mh:key:0", 0);
        m.act("mh:next", 120);
        assert_eq!(m.playing_anim, key);
        assert_eq!(m.anim_t0, 2.0);
        m.act("mh:replay", 300);
        assert_eq!(m.playing_anim, "", "ChotenAnimation(stream_cho_akaruku)");
        assert_eq!(m.anim_t0, 5.0);
    }

    #[test]
    fn input_fields_create_delete_and_are_followed_by_cursor() {
        let mut m = m();
        m.text_mut().push_str("a");
        m.create_child();
        assert_eq!(m.fields.len(), 2);
        assert_eq!(m.selected, 1);
        m.text_mut().push_str("b");
        m.act("mh:enter", 0); // Enter по непустой строке создаёт новую
        assert_eq!(m.fields.len(), 3);
        assert_eq!(m.selected, 2);
        m.act("mh:del", 0); // выбранная пустая — удаляется, выбор на верхнюю
        assert_eq!(m.fields.len(), 2);
        assert_eq!(m.selected, 1);
        m.act("mh:del", 0); // в строке "b" текст не пуст — не удаляется
        assert_eq!(m.fields.len(), 2);
        m.act("mh:enter", 0); // Enter по непустой строке создаёт новую
        m.text_mut().clear();
        assert_eq!(m.fields.len(), 3);
        m.act("mh:up", 0);
        m.act("mh:del", 0); // первая строка не удаляется
        assert_eq!(m.fields.len(), 3);
    }

    #[test]
    fn speed_and_gb_reset_like_new_window() {
        let mut m = m();
        m.text_mut().push_str("x");
        m.act("mh:speed", 0);
        m.act("mh:speed", 0);
        assert_eq!(m.speed, 2);
        m.act("mh:gb", 0);
        assert!(m.gb);
        m.act("mh:reset", 0);
        assert_eq!(m.speed, 2, "Settings.haishinSpeed переживает переоткрытие");
        assert_eq!(m.fields.len(), 1);
        assert!(m.fields[0].text.is_empty());
        assert!(!m.gb);
        assert_eq!(m.now, -1);
    }

    #[test]
    fn subtitle_typing_speed_matches_show_jimaku() {
        let mut m = m();
        m.full = "abcd".into();
        m.t0 = 0;
        assert_eq!(m.subtitle(3), "a", "0.05 с/знак");
        assert_eq!(m.subtitle(12), "abcd");
        m.speed = 1;
        assert_eq!(m.subtitle(2), "ab", "0.02 с/знак");
        m.speed = 2;
        assert_eq!(m.subtitle(0), "abcd", "一瞬 — сразу");
    }

    #[test]
    fn jine_hold_matches_add_history_delay() {
        // `JineManager.AddJineHistory`: JP — 180 мс/знак, Cn/Ko/Tw — 200, остальные — 120 (`string.Length`)
        use needy::stream::Lang;
        assert_eq!(jine_hold_ms("abc", Lang::En), 3 * 120);
        assert_eq!(jine_hold_ms("abc", Lang::Ru), 3 * 120);
        assert_eq!(jine_hold_ms("あいう", Lang::Jp), 3 * 180);
        assert_eq!(jine_hold_ms("가나다", Lang::Ko), 3 * 200);
        assert_eq!(jine_hold_ms("abc", Lang::Tw), 3 * 200);
        assert_eq!(jine_hold_ms("", Lang::Ru), 0);
        // токен реплики разворачивается в текст для задержки (JP/Cn/Ko/Tw — свой, иначе `BodyEn`)
        use needy::stream::Lang::*;
        let delay_lang = match needy::settings::current_lang() { Jp => Jp, Cn => Cn, Ko => Ko, Tw => Tw, _ => En };
        assert_eq!(jine_hold_text("\u{1}line:Day0_JINE002"), needy::scene::jine_line_text_lang("Day0_JINE002", delay_lang));
        assert_eq!(jine_hold_text("простой текст"), "простой текст");
        // клик по кнопке UI не скипает реплику; обычный клик по экрану — скипает
        assert!(jine_click_skips(true, false));
        assert!(!jine_click_skips(true, true));
        assert!(!jine_click_skips(false, false));
    }

    #[test]
    fn action_tooltip_shows_stat_deltas() {
        // `TooltipManager.ShowAction`/`StatusTooltip2D.SetMainStatusDiff`: +N/-N главных статов
        let g = Game::new();
        let v = action_tooltip(&g, "EntameGame").expect("кнопка «Игры»");
        assert!(!v.action.is_empty());
        assert!(!v.command.is_empty() && !v.description.is_empty(), "ActionNakami/Description");
        let stress = v.main_diffs.iter().find(|d| d.name == scene::status_label(StatusType::Stress).unwrap()).expect("Stress");
        assert_eq!(stress.delta, -4, "StressDelta EntameGame");
        let love = v.main_diffs.iter().find(|d| d.name == scene::status_label(StatusType::Love).unwrap()).expect("Love");
        assert_eq!(love.delta, 2, "FavorDelta EntameGame");
        // у кнопок без команды (`open:…`) подсказки статов нет
        assert!(action_tooltip(&g, "open:Keijiban").is_none());
    }

    #[test]
    fn action_tooltip_uses_prefab_status_layout() {
        // `TooltipManager.ShowAction` → `StatusTooltip2D`: панель 600×826.35 и строки `DiffParent`.
        // `ActionButton.OnPointerEnter` уходит в этот же путь (`action_tooltip`), а не в старый бокс.
        let g = Game::new();
        let v = action_tooltip(&g, "EntameGame").expect("кнопка «Игры»");
        let items = scene::status_tooltip_layout(&v, scene::Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 }, false);
        let root = items.iter().find(|i| i.path == "/StatusTooltip2D").expect("корень StatusTooltip2D");
        assert!((root.rect.w - 600.0).abs() < 0.5 && (root.rect.h - 826.35).abs() < 0.5, "{:?}", root.rect);
        assert!(!items.iter().any(|i| i.path.ends_with("/ActionName")), "ActionName m_IsActive=0");
        assert!(items.iter().any(|i| i.path.ends_with("/ActionNakami")), "имя команды");
        assert!(items.iter().any(|i| i.path.ends_with("/Description")), "описание");
        assert!(items.iter().any(|i| i.path.contains("/main/") && i.path.ends_with("/StatusName")), "строки статусов");
        assert!(items.iter().any(|i| i.path.ends_with("/TimeArrows") || i.path.ends_with("/Before")), "время суток");
        // главные статусы идут с иконкой, счётчики — в `DiffParent` без иконки
        assert!(items.iter().any(|i| i.path.contains("/main/") && i.path.ends_with("/Icon")), "иконка MainStatusdiff");
        assert!(items.iter().any(|i| i.path.contains("/diff/") && i.path.ends_with("/StatusName")), "строка счётчика");
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())), "пустые строки скрыты");
    }

    #[test]
    fn chip_tooltip_lists_follower_diff_and_bonuses() {
        // `NetaChipAlpha.OnPointerEnter` → `ShowAction(Haishin, c)`: стрелки подписчиков и список бонусов
        let mut g = Game::new();
        g.status.set(StatusType::RenzokuHaishinCount, 1);
        g.status.set(StatusType::Harumagedo, 5);
        let v = chip_tooltip(&g, "ASMR", 1).expect("плашка ASMR 1");
        assert!(!v.action.is_empty());
        let f = v.follower.expect("FollowerDelta");
        assert_eq!(f.arrows, "↑↑", "FollowerDelta 10 → две стрелки");
        let ratios: Vec<&str> = f.bonuses.iter().map(|(_, r)| r.as_str()).collect();
        assert!(ratios.contains(&"×2"), "連続配信 ×2: {:?}", f.bonuses);
        assert!(!ratios.contains(&"×1.2"), "SNS-бонус не взят: {:?}", f.bonuses);
        assert!(ratios.contains(&"×0.95"), "はるまげ度 → 0.95: {:?}", f.bonuses);
        assert!(chip_tooltip(&g, "ASMR", 99).is_none());
    }
}

#[cfg(test)]
mod gallery_tests {
    use super::*;

    fn hit(action: &str, x: f32, y: f32, w: f32, h: f32) -> scene::ActionHit {
        scene::ActionHit { action: action.into(), rect: scene::Rect { x, y, w, h } }
    }

    /// `EndingOmake`: курсор рисуется (в отличие от синего экрана `EndingManager`) — рука над
    /// кликабельными картинками/папками/«Continue» и над `ImageViewer`, иначе стрелка.
    #[test]
    fn omake_gallery_cursor_follows_hits_and_viewer() {
        let hits = vec![hit("omake:pic:a", 10.0, 10.0, 50.0, 40.0), hit("omake:continue", 0.0, 100.0, 100.0, 20.0)];
        assert_eq!(gallery_cursor(&hits, false, (200.0, 200.0)), cursor::Kind::Default, "пустое место — стрелка");
        assert_eq!(gallery_cursor(&hits, false, (20.0, 20.0)), cursor::Kind::Hand, "над артом — рука");
        assert_eq!(gallery_cursor(&hits, false, (90.0, 110.0)), cursor::Kind::Hand, "над Continue — рука");
        // `ImageViewer` перекрывает галерею, клик закрывает картинку
        assert_eq!(gallery_cursor(&hits, true, (900.0, 700.0)), cursor::Kind::Hand);
    }
}

#[cfg(test)]
mod poem_tests {
    use super::*;

    #[test]
    fn skip_completes_poem_and_blocks_further_skip() {
        let mut p = PoemShow::new("интернет".into(), 10.0, true);
        // до скипа текст пуст
        assert_eq!(needy::poem::frame(&p.text, (10.5 - p.t0) as f32).chars, 0);
        assert!(poem_finish(&mut p, 10.5));
        // `Kill(complete: true)`: кадр сразу завершён, текст полный
        let f = needy::poem::frame(&p.text, (10.5 - p.t0) as f32);
        assert!(f.done);
        assert_eq!(f.chars, needy::poem::units(&p.text));
        // повторный скип после `CleanPoem` ничего не меняет
        p.clean_t0 = Some(11.0);
        assert!(!poem_finish(&mut p, 12.0));
        assert_eq!(p.clean_t0, Some(11.0));
    }

    #[test]
    fn poem_runs_to_end_without_hanging() {
        // полный `StartPoem` (`Ending_Megaten_System001`) и очистка занимают конечное время
        let text = needy::poem::text(needy::master::system_text_cached(), "Ending_Megaten_System001", needy::settings::current_lang());
        assert!(!text.is_empty());
        let mut t = 0.0f32;
        let mut f = needy::poem::frame(&text, t);
        let d = needy::poem::duration(&text);
        while !f.done && t < d + 1.0 {
            t += 0.1;
            f = needy::poem::frame(&text, t);
        }
        assert!(f.done, "поэма не завершилась за {d} с");
        assert_eq!(f.chars, needy::poem::units(&text));
        let mut c = needy::poem::clean_frame(0.0);
        let mut ct = 0.0f32;
        while !c.done && ct < needy::poem::CLEAN_FADE + 1.0 {
            ct += 0.1;
            c = needy::poem::clean_frame(ct);
        }
        assert!(c.done && c.canvas == 0.0, "CleanPoem не завершился");
    }

    #[test]
    fn second_poem_starts_after_the_first() {
        // `Scenario_horror_day4_Afterhaisin`: две поэмы подряд, вторая короче («ПОМОГИТЕ»)
        let t = needy::master::system_text_cached();
        let p1 = needy::poem::text(t, "Ending_KowaiInternet_Day4_Poem1", needy::settings::current_lang());
        let p2 = needy::poem::text(t, "Ending_KowaiInternet_Day4_Poem2", needy::settings::current_lang());
        assert!(!p1.is_empty() && !p2.is_empty());
        assert!(needy::poem::duration(&p1) > needy::poem::duration(&p2));
        // после первой поэмы идёт вторая, затем утренний переход (проверяется в `desktop` вживую)
        let mut q = std::collections::VecDeque::from([p1.clone(), p2.clone()]);
        assert_eq!(q.pop_front().as_deref(), Some(p1.as_str()));
        assert_eq!(q.pop_front().as_deref(), Some(p2.as_str()));
    }

    #[test]
    fn lastend_dialogs_localize_and_bind_buttons() {
        let txt = |path: &str, t: &str| scene::Item { path: path.into(), rect: SRect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 }, alpha: 1.0, kind: Kind::Text { text: t.into(), size: 24.0, color: [0.0; 4], align: 0 } };
        let mut items = vec![
            txt("WindowBase/sayonalastDialog/Body/Text (TMP)", "ありがとう。"),
            txt("WindowBase/sayonalastDialog/Body/ButtonRoot/ConfirmButton/Text (TMP)", "ＯＫ"),
            txt("WindowBase/sayonalastDialog/Body/ButtonRoot/CloseButton/Text (TMP)", "キャンセル"),
        ];
        localize_dialog("sayonalastDialog", &mut items);
        let got = |i: usize| match &items[i].kind { Kind::Text { text, .. } => text.clone(), _ => unreachable!() };
        assert_eq!(got(0), "あと戻りできません");
        assert_eq!(Some(got(1)), scene::sys_text("Dialog_OK"));
        assert_eq!(Some(got(2)), scene::sys_text("Dialog_Cancell"));
        // `LastEnd` = `adieuDialog`: тело из `systemtext`
        let mut last = vec![txt("WindowBase/LastEnd/Body/Text (TMP)", "タイトルに戻りますか？")];
        localize_dialog("LastEnd", &mut last);
        let last_text = match &last[0].kind { Kind::Text { text, .. } => text.clone(), _ => unreachable!() };
        assert_eq!(Some(last_text), scene::sys_text("adieuDialog"));

        // `sayonalastDialog`: в выгрузке нет `CloseButton`, порт синтезирует Отмена слева от OK
        let mut items = vec![scene::Item { path: "WindowBase/sayonalastDialog/Body/ButtonRoot/ConfirmButton".into(), rect: SRect { x: 500.0, y: 100.0, w: 200.0, h: 40.0 }, alpha: 1.0, kind: Kind::Image { sprite: None, color: [1.0; 4], sliced: false } }];
        let mut hits = vec![];
        lastend_buttons("sayonalastDialog", &mut items, &mut hits);
        assert!(hits.iter().any(|h| h.action == "lastend:ok"));
        let cancel = hits.iter().find(|h| h.action == "lastend:cancel").expect("Отмена");
        assert!(items.iter().any(|i| i.path == "lastend/cancel"));
        assert!(items.iter().any(|i| i.path == "lastend/cancel/text"));
        assert_eq!(cancel.rect.w, 200.0);
        // `LastEnd`: `CloseButton` уже есть в префабе — синтетический не нужен
        let mut items = vec![
            scene::Item { path: "WindowBase/LastEnd/Body/ButtonRoot/ConfirmButton".into(), rect: SRect { x: 500.0, y: 100.0, w: 200.0, h: 40.0 }, alpha: 1.0, kind: Kind::Image { sprite: None, color: [1.0; 4], sliced: false } },
            scene::Item { path: "WindowBase/LastEnd/Body/ButtonRoot/CloseButton".into(), rect: SRect { x: 270.0, y: 100.0, w: 200.0, h: 40.0 }, alpha: 1.0, kind: Kind::Image { sprite: None, color: [1.0; 4], sliced: false } },
        ];
        let mut hits = vec![];
        lastend_buttons("LastEnd", &mut items, &mut hits);
        assert!(hits.iter().any(|h| h.action == "lastend:cancel"));
        assert_eq!(items.len(), 2, "синтетическая кнопка не добавляется");
    }
}

#[cfg(test)]
mod boot_tests {
    use super::*;

    /// Прямоугольник кнопки `Dropdown` из настоящего префаба `BiosToLoad` (как его видит окно входа).
    fn bios_dropdown_rect() -> SRect {
        let mut roots = scene::bios_scene();
        // `Boot.Start`/`waitAccept`: экран `Login` включается на входе; в сцене он стартует выключенным
        scene::set_active(&mut roots, "Login", true);
        let items = scene::draw_list_ex(&roots, Some("Login"), false);
        items.iter().find(|i| i.path.ends_with("/Dropdown")).expect("Dropdown в BiosToLoad").rect
    }

    #[test]
    fn dropdown_scrolls_by_rows_and_fits_the_screen() {
        let r = bios_dropdown_rect();
        assert_eq!((r.w, r.h), (300.0, 60.0), "кнопка TMP_Dropdown 300×60");
        // все дни, как в `SetChosenDayText` (30..2, затем Day1)
        let all: Vec<u32> = (2..=30).rev().chain([1]).collect();
        assert_eq!(dd_visible_rows(all.len()), 8, "Template 400 px ÷ Item 48 px");
        assert_eq!(dd_max_scroll(all.len()), 22.0 * DD_ROW_H);
        // прокрутка по строкам и предел: видны последние 8 (8..2, 1)
        assert_eq!(dd_start(0.0, all.len()), 0);
        assert_eq!(dd_start(dd_max_scroll(all.len()), all.len()), 22);
        assert_eq!(dd_start(10_000.0, all.len()), 22, "дальше предела не листается");
        let start = dd_start(dd_max_scroll(all.len()), all.len());
        assert_eq!(&all[start..], &[8, 7, 6, 5, 4, 3, 2, 1]);
        // список под кнопкой и целиком в кадре (не вылезает за низ экрана)
        let list = dd_list_rect(r, all.len());
        assert!(list.y >= 0.0, "низ списка {} за экраном", list.y);
        assert_eq!(list.y + list.h, r.y, "список начинается под кнопкой");
        assert!(list.y + list.h <= CANVAS_H);
    }

    #[test]
    fn dropdown_click_selects_day_2_after_scroll() {
        let r = bios_dropdown_rect();
        let days: Vec<u32> = (2..=30).rev().chain([1]).collect();
        let scroll = dd_max_scroll(days.len());
        let start = dd_start(scroll, days.len());
        // каждая видимая строка кликается в свой день (по центру нарисованной строки)
        for (i, d) in days.iter().enumerate().skip(start).take(dd_visible_rows(days.len())) {
            let row = dd_row_rect(r, i - start);
            let hit = dd_day_at(&days, scroll, r, (row.x + row.w / 2.0, row.y + row.h / 2.0));
            assert_eq!(hit, Some(*d), "строка {} (день {d})", i - start);
        }
        // «DAY 2» — вторая снизу строка: клик выбирает именно её
        let day2_row = dd_row_rect(r, dd_visible_rows(days.len()) - 2);
        assert_eq!(dd_day_at(&days, scroll, r, (day2_row.x + 1.0, day2_row.y + 1.0)), Some(2));
        // клик мимо строк (выше кнопки/левее) ничего не выбирает
        assert_eq!(dd_day_at(&days, scroll, r, (r.x - 5.0, r.y + 5.0)), None);
        assert_eq!(dd_day_at(&days, scroll, r, (r.x + 5.0, r.y + r.h + 5.0)), None);
        // раскрытие списка подводит прокрутку к текущему дню (TMP_Dropdown.Show)
        let chosen = days.iter().position(|d| *d == 2).unwrap();
        let s = dd_scroll_to_show(chosen, days.len());
        let st = dd_start(s, days.len());
        assert!((st..st + dd_visible_rows(days.len())).contains(&chosen));
        assert_eq!(dd_scroll_to_show(0, days.len()), 0.0, "верхний день — без сдвига");
    }

    #[test]
    fn load_opens_basic_windows_and_sets_ame_clip() {
        let clips = needy::anim::load();
        let mut g = Game::new();
        g.status.set(StatusType::DayIndex, 21);
        // окна прошлой игры, загрузку это не должно оставить
        g.windows.new_window("Poketter", false);
        let clip = load_scene_windows(&mut g, &mut |_n| 0);
        assert!(g.windows.is_app_open("Webcam"), "веб-камера открыта после загрузки");
        assert!(g.windows.is_app_open("TaskManager"), "диспетчер задач открыт");
        assert!(!g.windows.is_app_open("Poketter"), "окна прошлой игры закрыты (`CleanOnLoad`)");
        assert!(clip.starts_with("stream_ame_"), "клип Аме: {clip}");
        assert!(clips.contains_key(&clip), "клип есть в anims.json");
        // хоррор: `OpenBasicWindow` без диспетчера задач
        let mut h = Game::new();
        h.flags.is_horror = true;
        let hc = load_scene_windows(&mut h, &mut |_n| 0);
        assert!(h.windows.is_app_open("Webcam") && !h.windows.is_app_open("TaskManager"));
        assert!(clips.contains_key(&hc));
    }

    #[test]
    fn autosave_skips_loaded_day_then_writes_next() {
        // после загрузки `last_saved_day` = день файла: слот не перезаписывается
        assert!(!autosave_needed(20, 20));
        assert!(!autosave_needed(21, 21));
        // следующий день пишется своим файлом
        assert!(autosave_needed(21, 20));
        assert!(autosave_needed(22, 20));
        // 31-й день не сохраняется (`day < 31`)
        assert!(!autosave_needed(31, 30));
        assert!(autosave_needed(1, -1), "новая игра сохраняет день 1");
    }
}

#[cfg(test)]
mod mem_tests {
    use super::*;

    fn set(v: &[&str]) -> HashSet<String> { v.iter().map(|s| s.to_string()).collect() }

    fn dummy_audio() -> Audio {
        Audio { catalog: vec![], loaded: HashMap::new(), channels: needy::audio::Channels::default(), bgm_vol: 1.0, se_vol: 1.0, se_last: HashMap::new(), looping_se: HashSet::new(), keep_audio: false }
    }

    #[test]
    fn stale_unused_textures_are_evicted_used_and_pinned_stay() {
        let mut c = TexCache::new();
        c.insert_sized("old".into(), None, 100);
        c.insert_sized("used".into(), None, 100);
        c.insert_sized("pin".into(), None, 100);
        for _ in 0..(TEX_GRACE_TICKS + 2) { c.tick(); }
        let plan = c.evict_plan(&set(&["used"]), &set(&["pin"]));
        assert_eq!(plan, vec!["old".to_string()], "только старая неиспользуемая");
        let evicted = c.finish_frame(set(&["used"]), &set(&["pin"]));
        assert_eq!(evicted, 1);
        assert!(c.map.contains_key("used") && c.map.contains_key("pin"));
        assert!(!c.map.contains_key("old"));
        assert_eq!(c.total_bytes(), 200, "байты выгруженной учтены");
    }

    #[test]
    fn touched_texture_survives_grace() {
        let mut c = TexCache::new();
        c.insert_sized("a".into(), None, 10);
        for _ in 0..3 { c.tick(); }
        c.touch("a");
        for _ in 0..3 { c.tick(); }
        assert!(c.evict_plan(&HashSet::new(), &HashSet::new()).is_empty(), "обновлённая текстура жива");
    }

    #[test]
    fn byte_limit_evicts_oldest_not_used() {
        let mut c = TexCache::new();
        let big = 100 * 1024 * 1024;
        for n in ["a", "b", "c"] { c.insert_sized(n.into(), None, big); }
        // 300 МБ > TEX_MAX_BYTES: вытесняем a и b, используемую c не трогаем
        let plan = c.evict_plan(&set(&["c"]), &HashSet::new());
        assert!(plan.contains(&"a".to_string()) && plan.contains(&"b".to_string()));
        assert!(!plan.contains(&"c".to_string()));
    }

    #[test]
    fn se_ttl_evicts_old_but_keeps_recent_and_bgm() {
        let mut a = dummy_audio();
        a.se_last.insert("old".into(), 0.0);
        a.se_last.insert("recent".into(), 100.0);
        a.se_last.insert("bgm".into(), 0.0);
        a.channels.bgm = Some("bgm".into());
        a.evict_se(100.0);
        assert!(!a.se_last.contains_key("old"), "SE старше TTL выгружен");
        assert!(a.se_last.contains_key("recent"), "свежий SE жив");
        assert!(a.se_last.contains_key("bgm"), "BGM не трогаем");
        a.evict_se(200.0);
        assert!(a.se_last.contains_key("bgm"));
        assert!(!a.se_last.contains_key("recent"));
    }

    /// `haishin_horror_day5`: `new Playing(SoundType.SE_zarazaranoise_lv2, isloop: true)` —
    /// `AudioSource.loop = true` держится до `StopAll`; TTL не должен обрывать шум.
    #[test]
    fn looped_se_is_not_evicted_by_ttl() {
        let mut a = dummy_audio();
        a.se_last.insert("SE_zarazaranoise_lv2".into(), 0.0);
        a.se_last.insert("SE_piporo".into(), 0.0);
        a.looping_se.insert("SE_zarazaranoise_lv2".into());
        a.evict_se(10_000.0);
        assert!(a.se_last.contains_key("SE_zarazaranoise_lv2"), "зацикленный SE жив");
        assert!(!a.se_last.contains_key("SE_piporo"), "обычный SE выгружен");
        // `StopByType` снимает защиту: следующий TTL выгрузит и его
        a.channels.play_se("SE_zarazaranoise_lv2");
        a.stop_by_type("SE_zarazaranoise_lv2");
        a.evict_se(20_000.0);
        assert!(!a.se_last.contains_key("SE_zarazaranoise_lv2"));
    }

    /// `SE_bluescreen` (12.9 с в `bluescreen.ogg`) короче [`SE_TTL`] — экран концовки
    /// не должен потерять звук из-за выгрузки по TTL.
    #[test]
    fn bluescreen_se_fits_ttl() {
        // `sound_pcm.json` хранит байты декодированных сэмплов f32 stereo 44100 Гц.
        const PCM_BYTES_PER_SEC: f64 = 44100.0 * 2.0 * 4.0;
        let secs = sound_pcm_bytes(needy::audio::SE_BLUESCREEN) as f64 / PCM_BYTES_PER_SEC;
        assert!((secs - 12.9).abs() < 0.2, "{secs}");
        assert!(secs < SE_TTL);
        // порядок старта экрана концовки: StopAll, затем SE_bluescreen
        let (stop_all, se) = needy::audio::ending_screen_audio();
        assert!(stop_all);
        assert_eq!(se, needy::audio::SE_BLUESCREEN);
        assert!(sound_pcm_bytes(se) > 4 * 1024 * 1024);
    }

    #[test]
    fn pcm_table_and_pinned_textures() {
        assert!(sound_pcm_bytes("BGM_InternetOverdose") > 70 * 1024 * 1024);
        assert_eq!(sound_pcm_bytes("__nope__"), 0);
        let p = pinned_textures();
        assert!(p.contains("icon_pinkheart.png"));
        assert!(p.contains("tuuti.png"));
        assert_eq!(font_key(needy::stream::Lang::Ru), "zh");
        assert_eq!(font_path("zh"), "assets/font/zpix.ttf");
    }
}

#[cfg(test)]
mod action_flow_tests {
    use super::*;

    /// `Scenario_loop1_day0_night*`/`Scenario_loop1_day1_day` держат `Moved` до ответа в JINE:
    /// `Moved = true` в `startEvent`, `Moved = false` в подписке на опцию `Day1_JINE008_Option*`.
    #[test]
    fn tutorial_events_hold_turn_until_jine_option() {
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night"));
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night_AfterLogin"));
        assert!(tutorial_holds_turn("Scenario_loop1_day0_night_AfterHaisin"));
        assert!(tutorial_holds_turn("Scenario_loop1_day1_day"));
        // обычные события и ночь дня 1 ход не занимают
        assert!(!tutorial_holds_turn("Scenario_loop1_day1_night"));
        assert!(!tutorial_holds_turn("Event_Sea"));
        assert!(!tutorial_holds_turn("TimePassing1"));
    }

    /// `NadeNade`: `endEvent` ждёт третьего поглаживания (`nadeCount >= firstValue + 3`).
    /// Клик по голове не трогает ни `baseAnim`, ни очередь эффектов действия.
    #[test]
    fn nade_task_waits_for_three_pats() {
        let mut t = NadeTask::new("PlayIchatukuKizu");
        assert_eq!(t.need, 3);
        assert!(!t.nade(), "первое поглаживание");
        assert!(!t.nade(), "второе");
        assert!(t.nade(), "третье завершает `NadeNade` (`SE_nadenade_2`)");
        assert!(!t.nade(), "после завершения задача больше не срабатывает");
        assert_eq!(t.id, "PlayIchatukuKizu");
        assert_eq!(&NadeTask::new("PlayIchatukuIchatuku").id[..], "PlayIchatukuIchatuku");
    }

    /// `TooltipManager`: в кадре один пузырь (`Show`/`ShowTutorial`/`Hide` переиспользуют инстанс).
    /// Наведение (`Show`) гасит живущий туториал только на фронте (новой цели), сам туториал важнее
    /// наведения, пока его не перебили (`ShowTutorial` — последний `Show`).
    #[test]
    fn tips_keep_one_bubble_at_a_time() {
        let mut t = Tips::default();
        let tut = scene::tutorial_by_id("tooltip_day2").expect("tooltip_day2");
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        assert!(t.active(None).is_none(), "пусто — пузыря нет");
        // `ShowTutorial` — один пузырь `PienTorial2D`
        t.show_tutorial(Some(tut.clone()));
        assert_eq!(t.active(None).map(|x| x.body.clone()), Some(tut.body.clone()));
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(tut.body.clone()), "туториал показан последним");
        // фронт наведения (`TooltipCaller.OnPointerEnter` → `Show`) гасит туториал
        t.hover_shown();
        assert!(t.active(None).is_none(), "туториал скрыт `Show`");
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(hover.body.clone()), "остался один пузырь — наведение");
        // `ShowTutorial` после этого снова перекрывает наведение (в кадре всё равно один)
        t.show_tutorial(Some(tut.clone()));
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(tut.body.clone()));
        // `Hide()` — пусто
        t.hide("test");
        assert!(t.active(None).is_none());
        // `NadeNade` (`Show` через `Constants.FAST`) не рисуется вместе с наведением
        let mut t = Tips::default();
        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        assert!(t.active(None).is_some(), "подсказка `NadeNade` видна");
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(hover.body.clone()), "наведение важнее `NadeNade`");
    }

    /// Клик по окну (`WindowManager.Touched`) и подтверждение действия (`ExecuteActionConfirmed`) —
    /// взаимодействие с окном: `TooltipManager.Hide()`, подсказка не висит поверх окна.
    #[test]
    fn clicking_a_window_or_confirming_an_action_hides_the_tutorial() {
        let windows: Vec<(String, SRect, needy::windows::WinKind)> = vec![
            ("Webcam".into(), SRect { x: 100.0, y: 100.0, w: 300.0, h: 200.0 }, needy::windows::WinKind::Normal),
        ];
        assert!(click_on_window(Some((150.0, 150.0)), &windows), "клик внутри окна");
        assert!(!click_on_window(Some((10.0, 10.0)), &windows), "клик по столу окна не трогает");
        assert!(!click_on_window(None, &windows));
        let mut t = Tips::default();
        t.show_tutorial(scene::tutorial_by_id("tutorial_first"));
        // `NadeNade`-подсказка кликом по окну не гаснет (клик по голове Аме — тоже клик по окну)
        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        if click_on_window(Some((150.0, 150.0)), &windows) {
            t.hide_tutorial("click on window");
        }
        assert!(t.tutorial.is_none(), "туториал скрыт кликом по окну");
        assert!(t.active(None).is_some(), "подсказка `NadeNade` живёт своей сессией");
        assert_eq!(t.active(None).map(|x| x.body.clone()), scene::tooltip_by_id("Tooltip_nadenade").map(|x| x.body), "в кадре один пузырь");
        // `EventManager.ExecuteActionConfirmed` → `Hide()` — до тела действия
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        t.hide("action");
        assert!(t.active(None).is_none());
    }

    /// Панель `StatusTooltip2D` (ActionButton/плашка) и пузырь `Tooltip2D` не показываются вместе.
    #[test]
    fn status_panel_and_tooltip_bubble_are_exclusive() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        let mut hov = Some(hover.clone());
        hide_bubble_for_panel(false, &mut hov, &mut t);
        assert!(hov.is_some(), "без панели пузырь на месте");
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        hide_bubble_for_panel(true, &mut hov, &mut t);
        assert!(hov.is_none(), "панель гасит пузырь наведения");
        assert!(t.active(None).is_none(), "…и живущий туториал");
    }

    /// `TooltipManager`: `ShowTutorial` заменяет наведение (`Show`) — в кадре один пузырь,
    /// а не два одновременно.
    #[test]
    fn show_tutorial_replaces_hover() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_nadenade").expect("Tooltip_nadenade");
        let tut = scene::tutorial_by_id("tooltip_firstJine").expect("tooltip_firstJine");
        t.hover_shown();
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(hover.body.clone()), "наведение");
        t.show_tutorial(Some(tut.clone()));
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(tut.body.clone()), "`ShowTutorial` перекрывает наведение");
        assert!(t.active(Some(&hover)).is_some_and(|x| x.tutorial), "на экране `PienTorial2D`");
    }

    /// `TooltipManager`: `tutorial`/`hover`/`NadeNade` не рисуются вместе — `active` отдаёт один пузырь.
    #[test]
    fn tutorial_hover_and_nade_never_draw_together() {
        let mut t = Tips::default();
        let hover = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        t.nade = NadeTip::new(0.0);
        t.nade.as_mut().expect("nade").tick(NADE_FAST);
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        assert!(t.active(Some(&hover)).is_some_and(|x| x.tutorial), "туториал показан последним");
        t.hover_shown();
        assert_eq!(t.active(Some(&hover)).map(|x| x.body.clone()), Some(hover.body.clone()), "остался только hover");
        assert!(t.nade.is_none(), "`ShowTutorial` погасил `NadeNade`");
    }

    /// `TooltipManager.Hide()` по `WindowManager.NewWindow`/`Touched`: окно, открытое/поднятое
    /// после туториала, не остаётся под `PienTorial2D`; окно, открытое раньше (логин), его не гасит.
    #[test]
    fn opening_a_window_hides_the_tutorial() {
        let mut w = needy::windows::Windows::new();
        w.new_window("TaskManager", false).expect("TaskManager");
        let mut t = Tips::default();
        t.show_tutorial(scene::tutorial_by_id("tutorial_first"));
        // `OpenBasicWindow` → `ShowTutorial`: счётчик запомнен после открытия, туториал живёт
        let events = w.events;
        assert!(t.tutorial.is_some(), "окно, открытое до туториала, не гасит его");
        // `NewWindow` после туториала: счётчик изменился — `Hide()`
        w.new_window("Webcam", false).expect("Webcam");
        assert!(w.events > events, "`NewWindow` двигает счётчик окон");
        if t.tutorial.is_some() && w.events != events { t.hide_tutorial("window opened"); }
        assert!(t.tutorial.is_none(), "открытие окна после туториала скрывает его");
        // `Touched` (клик/поднятие) — тоже взаимодействие с окном
        t.show_tutorial(scene::tutorial_by_id("tutorial_night"));
        let events = w.events;
        w.touched("TaskManager");
        assert!(w.events > events, "`Touched` двигает счётчик окон");
        if t.tutorial.is_some() && w.events != events { t.hide_tutorial("window opened"); }
        assert!(t.tutorial.is_none(), "`Touched` скрывает туториал");
    }

    /// `NadeNade` подсказки: `Show(Tooltip_nadenade)` только через `Constants.FAST` (1100 мс),
    /// на первом поглаживании — `Tooltip_more`, на третьем — `Hide`.
    #[test]
    fn nade_tip_waits_for_fast_and_switches_to_more() {
        let mut t = NadeTip::new(0.0).expect("`Tooltip_nadenade`/`Tooltip_more` есть в data/tooltip.json");
        assert!(!t.visible, "в кадр старта события подсказки ещё нет");
        t.tick(NADE_FAST - 0.1);
        assert!(!t.visible, "до `Constants.FAST` (1100 мс) не показывается");
        t.tick(t.show_at);
        assert!(t.visible, "после `DelaySkippable(FAST)` — `Show(Tooltip_nadenade)`");
        let first = t.tip.body.clone();
        assert_eq!(t.tip.icon, Some(scene::TIP_ICON_AME), "обычный `Tooltip2D` с иконкой Аме");
        assert!(!t.tip.tutorial, "`Show`, а не `ShowTutorial`");
        // `nadeCount.Where(v == firstValue + 1)` → `Show(Tooltip_more)`
        t.more();
        assert!(t.visible, "первая подсказка заменяется сразу");
        assert_ne!(t.tip.body, first, "текст сменён на `Tooltip_more`");
        let more = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        assert_eq!(t.tip.body, more.body);
        // третье поглаживание: `TooltipManager.Hide()` — `tips.hide()` в обработчике `ame:nade`
        let mut task = NadeTask::new("PlayIchatukuKizu");
        assert!(!task.nade());
        assert!(!task.nade());
        assert!(task.nade());
    }

    /// Нет `Tooltip_nadenade` — показываем `Tooltip_more`; нет обеих — просто не рисуем (без паники).
    #[test]
    fn nade_tip_fallback_does_not_panic() {
        let more = scene::tooltip_by_id("Tooltip_more").expect("Tooltip_more");
        assert_eq!(nade_tip_from(None, Some(more.clone())).map(|t| t.body), Some(more.body));
        assert!(nade_tip_from(None, None).is_none());
        assert!(scene::tooltip_by_id("Tooltip_no_such_row").is_none());
        // тексты для текущего языка непустые и с иконкой Аме (Speaker != "Os")
        for id in ["Tooltip_nadenade", "Tooltip_more"] {
            let t = scene::tooltip_by_id(id).unwrap_or_else(|| panic!("{id}"));
            assert!(!t.body.is_empty() && !t.tutorial, "{}", t.body);
            assert_eq!(t.icon, Some(scene::TIP_ICON_AME));
        }
    }

    #[test]
    fn action_kinds_match_source_classes() {
        // `Action_PlayMakeLove`/`PlayKimeLove` — твит по `MadeLoveCounter` и `Ending_Lust`
        assert!(is_love_action("PlayMakeLove") && is_love_action("PlayKimeLove"));
        assert!(!is_love_action("PlayIchatukuKizu"));
        // `NadeNade` — только `Action_PlayIchatukuIchatuku/Kizu` (`Talk` идёт без поглаживаний)
        assert!(is_nade_action("PlayIchatukuIchatuku") && is_nade_action("PlayIchatukuKizu"));
        assert!(!is_nade_action("PlayIchatukuTalk"));
    }

    /// `ActionPost` открывает `Result`/`TimePass` после тела действия, а не в кадр клика.
    #[test]
    fn action_post_opens_result_after_the_action_body() {
        let post = ActionPost { due: 270, tweet: "Amechan_game".into(), hinted: vec![], timepass: true, ending: None, love_step: false };
        assert_eq!(post.due, 270, "4.4 с `DelaySkippable(SLOW)` у `Action_EntameGame`");
        assert!(!post.tweet.is_empty());
        assert!(post.ending.is_none());
        // 7-й любовный раз: твит пуст, ставится `Ending_Lust`, плашка времени не нужна
        let end = ActionPost { due: 12100, ending: Some("Ending_Lust".into()), love_step: true, ..Default::default() };
        assert!(end.tweet.is_empty() && end.timepass == false && end.love_step);
    }

    /// `window_layout_dyn` (путь отрисовки окна) тоже отдаёт кнопки `TimePassDialog` —
    /// по ним `NEEDY_SCRIPT=at:x;y` подтверждает действие с `PassingTime`, не влезающим в день.
    #[test]
    fn time_pass_dialog_dyn_layout_has_buttons() {
        let p = scene::prefabs();
        let r = scene::Rect { x: 567.0, y: 353.0, w: 812.0, h: 352.0 };
        let d = scene::Dyn { scroll: 0.0, ..Default::default() };
        let (_items, hits) = scene::window_layout_dyn(&p, "TimePassDialog", "T", r, &|_| None, &d);
        assert!(hits.iter().any(|h| h.action == "timepass:ok"), "{hits:?}");
        assert!(hits.iter().any(|h| h.action == "timepass:cancel"), "{hits:?}");
    }
}
