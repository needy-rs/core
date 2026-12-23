use serde::Deserialize;

const MAIN_SCENE_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/scene_main.json"));
const BIOS_SCENE_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/scene_bios.json"));
const PREFABS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/prefabs.json"));


pub const CANVAS_W: f32 = 1920.0;
pub const CANVAS_H: f32 = 1080.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    
    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 <= self.x + self.w && p.1 >= self.y && p.1 <= self.y + self.h
    }
}



pub fn fit_rect(outer: Rect, src: (f32, f32)) -> Rect {
    let (sw, sh) = src;
    if sw <= 0.0 || sh <= 0.0 || outer.w <= 0.0 || outer.h <= 0.0 {
        return outer;
    }
    let scale = (outer.w / sw).min(outer.h / sh);
    let (w, h) = (sw * scale, sh * scale);
    Rect { x: outer.x + (outer.w - w) / 2.0, y: outer.y + (outer.h - h) / 2.0, w, h }
}




pub fn picture_cell(cell: Rect) -> (Rect, Rect) {
    const IMG: [f32; 2] = [280.0, 155.0];
    const TITLE: [f32; 2] = [250.0, 26.0];
    const GAP: f32 = 12.0;
    let total = IMG[1] + GAP + TITLE[1];
    let y0 = cell.y + (cell.h - total).max(0.0) / 2.0;
    let img = Rect { x: cell.x + (cell.w - IMG[0]) / 2.0, y: y0 + TITLE[1] + GAP, w: IMG[0], h: IMG[1] };
    let title = Rect { x: cell.x + (cell.w - TITLE[0]) / 2.0, y: y0, w: TITLE[0], h: TITLE[1] };
    (img, title)
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpriteRef {
    pub png: String,
    
    pub rect: Option<[f32; 4]>,
    pub border: [f32; 4],
    pub pivot: [f32; 2],
    pub ppu: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Img {
    pub sprite: Option<SpriteRef>,
    pub color: [f32; 4],
    
    #[serde(rename = "type")]
    pub kind: i32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SpriteRenderer {
    pub sprite: Option<SpriteRef>,
    pub color: [f32; 4],
    
    #[serde(default)]
    pub draw_mode: i32,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct Txt {
    pub text: String,
    pub size: i32,
    pub color: [f32; 4],
    pub align: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tmp {
    pub text: String,
    pub size: f32,
    pub color: [f32; 4],
    
    #[serde(default = "one")]
    pub halign: i32,
    #[serde(default = "v256")]
    pub valign: i32,
    #[serde(default = "yes")]
    pub wrap: bool,
    
    #[serde(default)]
    pub margin: [f32; 4],
}

fn one() -> i32 {
    1
}

fn v256() -> i32 {
    256
}


pub fn tmp_align(t: &Tmp) -> i32 {
    let col = match t.halign { 2 => 1, 4 => 2, _ => 0 };
    let row = match t.valign { 512 => 1, 1024 | 2048 => 2, _ => 0 };
    row * 3 + col + if t.wrap { 16 } else { 0 }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CanvasGroup {
    pub alpha: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Xf {
    pub ui: bool,
    pub pos: Option<[f32; 2]>,
    pub scale: Option<[f32; 2]>,
    pub amin: Option<[f32; 2]>,
    pub amax: Option<[f32; 2]>,
    pub size: Option<[f32; 2]>,
    pub pivot: Option<[f32; 2]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActionButton {
    pub action: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Shortcut {
    pub app: String,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppPrefab {
    pub prefab: String,
    pub tree: Vec<Node>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Prefabs {
    pub apps: std::collections::HashMap<String, AppPrefab>,
    pub window_base: Vec<Node>,
    
    #[serde(default)]
    pub window_base3d: Vec<Node>,
    
    #[serde(default)]
    pub window_base_compact: Vec<Node>,
    
    #[serde(default)]
    pub window_base_nointeractive: Vec<Node>,
    
    #[serde(default)]
    pub extra: std::collections::HashMap<String, Vec<Node>>,
    
    #[serde(default)]
    pub ending_screen: Vec<Node>,
    
    #[serde(default)]
    pub ending_blocks: std::collections::HashMap<String, Vec<Node>>,
    
    #[serde(default)]
    pub omake_scene: Vec<Node>,
    
    #[serde(default)]
    pub omake_zip: Vec<Node>,
    
    #[serde(default)]
    pub omake_picture: Vec<Node>,
}


pub fn base_for<'a>(p: &'a Prefabs, app: &str) -> &'a [Node] {
    base_for_kind(p, app, crate::windows::WinKind::Normal)
}


pub fn base_for_kind<'a>(p: &'a Prefabs, app: &str, kind: crate::windows::WinKind) -> &'a [Node] {
    use crate::windows::WinKind;
    match kind {
        WinKind::Compact if !p.window_base_compact.is_empty() => return &p.window_base_compact,
        WinKind::NoInteractive if !p.window_base_nointeractive.is_empty() => return &p.window_base_nointeractive,
        _ => {}
    }
    static APPS: std::sync::OnceLock<std::collections::HashMap<String, crate::windows::AppData>> = std::sync::OnceLock::new();
    let is2d = APPS.get_or_init(crate::windows::app_data).get(app).is_some_and(|a| a.is2d);
    if is2d { &p.window_base } else if p.window_base3d.is_empty() { &p.window_base } else { &p.window_base3d }
}


pub fn bios_scene() -> Vec<Node> {
    serde_json::from_str(BIOS_SCENE_JSON).expect("data/scene_bios.json invalid")
}


pub fn sync_diaries(nodes: &mut [Node], psyche: i32, love: i32) {
    for i in 1..=4 {
        set_active(nodes, &format!("taikenki{i}"), psyche >= i);
        set_active(nodes, &format!("nikki{i}"), love == 5 - i);
    }
}

pub fn set_active(nodes: &mut [Node], name: &str, on: bool) {
    for n in nodes {
        if n.name == name {
            n.active = on;
        }
        set_active(&mut n.children, name, on);
    }
}


pub fn set_scale(nodes: &mut [Node], name: &str, sx: f32, sy: f32) {
    for n in nodes {
        if n.name == name {
            n.xf.scale = Some([sx, sy]);
        }
        set_scale(&mut n.children, name, sx, sy);
    }
}


pub fn set_alpha(nodes: &mut [Node], name: &str, alpha: f32) {
    for n in nodes {
        if n.name == name {
            if let Some(g) = n.canvas_group.as_mut() {
                g.alpha = alpha;
            }
        }
        set_alpha(&mut n.children, name, alpha);
    }
}

pub fn prefabs() -> Prefabs {
    serde_json::from_str(PREFABS_JSON).expect("data/prefabs.json invalid")
}

#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    pub vertical: bool,
    pub pad: [f32; 4],
    pub spacing: f32,
    
    #[serde(default)]
    pub align: i32,
    pub control_w: bool,
    pub control_h: bool,
    pub expand_w: bool,
    pub expand_h: bool,
}


#[derive(Debug, Clone, Deserialize)]
pub struct Grid {
    pub cell: [f32; 2],
    pub spacing: [f32; 2],
    
    pub constraint: i32,
    pub count: i32,
    
    #[serde(default)]
    pub corner: i32,
    
    #[serde(default)]
    pub axis: i32,
    #[serde(default)]
    pub align: i32,
    #[serde(default)]
    pub pad: [f32; 4],
}

#[derive(Debug, Clone, Deserialize)]
pub struct Graph {
    #[serde(rename = "type")]
    pub ty: i32,
    pub value: Option<String>,
    pub max: Option<String>,
    pub diff: Option<String>,
    pub label: Option<String>,
    
    #[serde(default)]
    pub topic: Option<String>,
    
    #[serde(default)]
    pub bars: Vec<String>,
}



#[derive(Debug, Clone, Default, PartialEq)]
pub struct GraphValue {
    pub value: i32,
    pub max: i32,
    pub label: String,
    
    pub history: Vec<f32>,
    
    pub delta: i32,
    
    pub since: f32,
    warning_phase: f32,
}


pub type GraphHistory = std::collections::HashMap<i32, GraphValue>;



pub fn status_topic(ty: i32, value: i32) -> Option<String> {
    let prefix = match ty {
        3 => "Status_Stress",    
        4 => "Status_Affection", 
        5 => "Status_Mental",    
        _ => return None,
    };
    let level = if value < 20 { "00" } else if value < 40 { "20" } else if value < 60 { "40" } else if value < 80 { "60" } else { "80" };
    sys_text(&format!("{prefix}{level}"))
}

#[derive(Debug, Clone, Deserialize)]
pub struct Node {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub graph: Option<Graph>,
    #[serde(default)]
    pub layout: Option<Layout>,
    #[serde(default)]
    pub grid: Option<Grid>,
    pub name: String,
    pub active: bool,
    pub image: Option<Img>,
    pub text: Option<Txt>,
    pub tmp: Option<Tmp>,
    #[serde(default)]
    pub sprite_renderer: Option<SpriteRenderer>,
    pub canvas_group: Option<CanvasGroup>,
    pub canvas: Option<serde_json::Value>,
    #[serde(default)]
    pub shortcut: Option<Shortcut>,
    #[serde(default)]
    pub action_button: Option<ActionButton>,
    
    #[serde(default)]
    pub sys: Option<String>,
    
    #[serde(default)]
    pub scripts: Vec<String>,
    pub xf: Xf,
    pub children: Vec<Node>,
}

pub fn main_scene() -> Vec<Node> {
    let mut roots: Vec<Node> = serde_json::from_str(MAIN_SCENE_JSON).expect("data/scene_main.json invalid");
    init_start_menu(&mut roots);
    roots
}

fn init_start_menu(nodes: &mut [Node]) {
    for node in nodes {
        if node.name == "StartMenu" {
            for child in &mut node.children {
                match child.name.as_str() {
                    "NewGameButton" | "LoadGame" | "shutdown" => child.active = true,
                    "ControllerGuide" => child.active = false,
                    _ => {}
                }
            }
        } else {
            init_start_menu(&mut node.children);
        }
    }
}


#[derive(Debug, Clone)]
pub enum Kind {
    Image { sprite: Option<SpriteRef>, color: [f32; 4], sliced: bool },
    
    ImageFit { sprite: Option<SpriteRef>, color: [f32; 4] },
    Text { text: String, size: f32, color: [f32; 4], align: i32 },
}



pub const TEXT_OVERFLOW: i32 = 32;




pub const TEXT_NO_SHRINK: i32 = 64;

#[derive(Debug, Clone)]
pub struct Item {
    pub path: String,
    pub rect: Rect,
    pub alpha: f32,
    pub kind: Kind,
}

impl Item {
    
    pub fn sprite(&self) -> Option<&SpriteRef> {
        match &self.kind {
            Kind::Image { sprite, .. } | Kind::ImageFit { sprite, .. } => sprite.as_ref(),
            Kind::Text { .. } => None,
        }
    }
}


pub fn layout(xf: &Xf, parent: Rect) -> Rect {
    if !xf.ui {
        return parent;
    }
    let amin = xf.amin.unwrap_or([0.5, 0.5]);
    let amax = xf.amax.unwrap_or([0.5, 0.5]);
    let pivot = xf.pivot.unwrap_or([0.5, 0.5]);
    let pos = xf.pos.unwrap_or([0.0, 0.0]);
    let delta = xf.size.unwrap_or([0.0, 0.0]);
    let (ax0, ay0) = (parent.x + amin[0] * parent.w, parent.y + amin[1] * parent.h);
    let (ax1, ay1) = (parent.x + amax[0] * parent.w, parent.y + amax[1] * parent.h);
    let w = (ax1 - ax0) + delta[0];
    let h = (ay1 - ay0) + delta[1];
    let px = ax0 + pivot[0] * (ax1 - ax0) + pos[0];
    let py = ay0 + pivot[1] * (ay1 - ay0) + pos[1];
    let mut r = Rect { x: px - pivot[0] * w, y: py - pivot[1] * h, w, h };
    
    if let Some(s) = xf.scale {
        if s[0] != 1.0 || s[1] != 1.0 {
            let (nw, nh) = (r.w * s[0], r.h * s[1]);
            r = Rect { x: px - pivot[0] * nw, y: py - pivot[1] * nh, w: nw, h: nh };
        }
    }
    r
}



const DEBUG_ONLY: [&str; 3] = ["DebugEventView", "DebugCanvas", "DebugButton"];




fn start_menu_geometry(n: &Node, parent: Rect) -> (Rect, Vec<Rect>) {
    let r0 = layout(&n.xf, parent);
    let kids: Vec<&Node> = n.children.iter().filter(|c| c.active).collect();
    let hs: Vec<f32> = kids.iter().map(|c| c.xf.size.map_or(0.0, |s| s[1])).collect();
    let total: f32 = hs.iter().sum();
    let top = r0.y + r0.h + 48.0 + total;
    let rect = Rect { x: r0.x, y: top - total, w: r0.w, h: total };
    let mut y = top;
    let slots = kids.iter().zip(&hs).map(|(c, h)| {
        y -= h;
        Rect { x: r0.x, y, w: c.xf.size.map_or(0.0, |s| s[0]), h: *h }
    }).collect();
    (rect, slots)
}


pub fn sys_text(id: &str) -> Option<String> {
    sys_text_lang(id, crate::settings::current_lang())
}


pub fn sys_text_lang(id: &str, lang: crate::stream::Lang) -> Option<String> {
    let r = crate::master::system_text_cached().find(id)?;
    let t = crate::stream::body(r, lang);
    (!t.is_empty()).then(|| t.to_string())
}



pub fn status_label(ty: crate::status::StatusType) -> Option<String> {
    use crate::status::StatusType::*;
    match ty {
        DayIndex => Some("Day".into()),
        MadeLoveCounter => Some("sxx Counter".into()),
        TestAlphaLevel => Some("netaLevel".into()),
        SnsZizenKokutiBonus => sys_text("SNSzizenKokutiBonus"),
        DougaTvShabekuriCountBonus => sys_text("DougaTVShabekuriCountBonus"),
        _ => sys_text(&format!("{ty:?}")),
    }
}



pub fn bonus_label(ty: crate::status::StatusType) -> String {
    let name = status_label(ty).unwrap_or_default();
    let bonus = sys_text("Bonus").unwrap_or_default();
    format!("{name}{bonus}")
}




const TOOLTIP_PREFABS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/tooltip_prefabs.json"));

#[derive(Deserialize)]
struct TooltipPrefabFile {
    status_tooltip: Vec<Node>,
    status_diff: Vec<Node>,
    main_status_diff: Vec<Node>,
    follower_diff: Vec<Node>,
    bonus: Vec<Node>,
}

fn tooltip_prefabs() -> &'static TooltipPrefabFile {
    static P: std::sync::OnceLock<TooltipPrefabFile> = std::sync::OnceLock::new();
    P.get_or_init(|| serde_json::from_str(TOOLTIP_PREFABS_JSON).expect("data/tooltip_prefabs.json invalid"))
}



#[derive(Default, Clone, Debug)]
pub struct StatusTooltipView {
    
    pub action: String,
    
    pub command: String,
    
    pub description: String,
    
    pub bonus_line: Option<String>,
    
    pub follower: Option<FollowerDiffView>,
    
    pub main_diffs: Vec<DiffRowView>,
    
    pub diffs: Vec<DiffRowView>,
    
    pub time: Option<TimeDiffView>,
}

#[derive(Default, Clone, Debug)]
pub struct FollowerDiffView {
    pub name: String,
    pub arrows: String,
    
    pub bonuses: Vec<(String, String)>,
}

#[derive(Default, Clone, Debug)]
pub struct DiffRowView {
    
    pub icon: Option<String>,
    pub name: String,
    pub current: String,
    pub arrows: String,
    pub new: String,
    
    pub delta: i32,
    
    pub positive: bool,
}

#[derive(Default, Clone, Debug)]
pub struct TimeDiffView {
    pub arrows: String,
    pub before: String,
    pub after: String,
    pub pass: String,
}



pub fn status_tooltip_layout(v: &StatusTooltipView, screen: Rect, cursor_on_right: bool) -> Vec<Item> {
    let tp = tooltip_prefabs();
    let mut out = vec![];
    let Some(root) = tp.status_tooltip.first() else { return out };
    let mut rect = layout(&root.xf, screen);
    if cursor_on_right {
        
        let off = rect.x + rect.w / 2.0 - (screen.x + screen.w / 2.0);
        rect.x -= 2.0 * off;
    }
    let mut over = Over::default();
    
    
    if let Some(n) = find_by_name(root, "ActionName") { over.off.insert(n.id.clone()); }
    if let Some(n) = find_by_name(root, "ActionNakami") { over.text.insert(n.id.clone(), v.command.clone()); }
    if let Some(n) = find_by_name(root, "Description") { over.text.insert(n.id.clone(), v.description.clone()); }
    
    if let Some(n) = find_by_name(root, "BonusLine") { over.off.insert(n.id.clone()); }
    match &v.time {
        Some(t) => {
            for (name, text) in [("TimeArrows", &t.arrows), ("Before", &t.before), ("After", &t.after), ("TimePass", &t.pass)] {
                if let Some(n) = find_by_name(root, name) {
                    over.text.insert(n.id.clone(), text.clone());
                    if text.is_empty() { over.off.insert(n.id.clone()); }
                }
            }
        }
        None => {
            for name in ["TimeArrows", "Before", "After", "TimePass"] {
                if let Some(n) = find_by_name(root, name) { over.off.insert(n.id.clone()); }
            }
        }
    }
    let mut hits = vec![];
    collect_window(root, screen, Some(rect), &[], "", 1.0, "", &mut out, &mut hits, &over, &over);
    let Some(dp) = find_by_name(root, "DiffParent").map(|n| layout(&n.xf, rect)) else { return out };
    let mut top = dp.y + dp.h;
    
    if let Some(f) = &v.follower {
        let Some(fr) = tp.follower_diff.first() else { return out };
        let row = Rect { x: dp.x + 40.0, y: top - 40.0, w: dp.w - 80.0, h: 40.0 };
        let mut o = Over::default();
        if let Some(n) = find_by_name(fr, "StatusName") {
            o.text.insert(n.id.clone(), f.name.clone());
            o.text_size.insert(n.id.clone(), 384.0);
        }
        if let Some(n) = find_by_name(fr, "arrows") {
            o.text.insert(n.id.clone(), f.arrows.clone());
            if f.arrows.is_empty() { o.off.insert(n.id.clone()); }
        }
        for name in ["Icon", "StatusName", "arrows"] {
            if let Some(n) = find_by_name(fr, name) {
                collect_tooltip_node(n, row, None, &format!("/StatusTooltip2D/follower/{name}"), &o, &mut out);
            }
        }
        top -= 40.0 + 12.0;
        if let Some(bonus) = tp.bonus.first() {
            for (title, ratio) in &f.bonuses {
                top -= 8.0;
                let br = Rect { x: row.x, y: top - 24.0, w: 260.0, h: 24.0 };
                let mut bo = Over::default();
                if let Some(n) = find_by_name(bonus, "Title_") { bo.text.insert(n.id.clone(), title.clone()); }
                if let Some(n) = find_by_name(bonus, "diff") { bo.text.insert(n.id.clone(), ratio.clone()); }
                collect_tooltip_node(bonus, br, Some(br), "/StatusTooltip2D/bonus", &bo, &mut out);
                top -= 24.0;
            }
        }
        top -= 12.0;
    }
    
    if let Some(mr) = tp.main_status_diff.first() {
        for d in v.main_diffs.iter().filter(|d| d.delta != 0) {
            let row = Rect { x: dp.x + 40.0, y: top - 40.0, w: 1840.0, h: 40.0 };
            let mut o = Over::default();
            set_diff_texts(mr, d, true, &mut o);
            collect_tooltip_node(mr, row, Some(row), "/StatusTooltip2D/main", &o, &mut out);
            top -= 40.0 + 12.0;
        }
    }
    
    if let (Some(text), Some(node)) = (&v.bonus_line, find_by_name(root, "BonusLine")) {
        let row = Rect { x: dp.x, y: top - 40.0, w: 400.0, h: 40.0 };
        let mut o = Over::default();
        o.on.insert(node.id.clone());
        o.text.insert(node.id.clone(), text.clone());
        collect_tooltip_node(node, row, Some(row), "/StatusTooltip2D/BonusLine", &o, &mut out);
        top -= 40.0 + 12.0;
    }
    
    if let Some(sr) = tp.status_diff.first() {
        for d in v.diffs.iter().filter(|d| d.delta != 0) {
            let row = Rect { x: dp.x + 40.0, y: top - 40.0, w: 1840.0, h: 40.0 };
            let mut o = Over::default();
            set_diff_texts(sr, d, false, &mut o);
            collect_tooltip_node(sr, row, Some(row), "/StatusTooltip2D/diff", &o, &mut out);
            top -= 40.0 + 12.0;
        }
    }
    out
}

fn collect_tooltip_node(n: &Node, parent: Rect, own: Option<Rect>, path: &str, over: &Over, out: &mut Vec<Item>) {
    let mut hits = vec![];
    collect_window(n, parent, own, &[], "", 1.0, path, out, &mut hits, over, over);
}



fn set_diff_texts(root: &Node, d: &DiffRowView, main: bool, o: &mut Over) {
    for (name, text) in [("StatusName", &d.name), ("StatusCurrent", &d.current), ("arrow", &d.arrows), ("->", &"→".to_string()), ("NewStatus", &d.new)] {
        if let Some(n) = find_by_name(root, name) {
            o.text.insert(n.id.clone(), text.clone());
            if text.is_empty() { o.off.insert(n.id.clone()); }
        }
    }
    if let Some(n) = find_by_name(root, "StatusName") {
        o.text_size.insert(n.id.clone(), if d.name.encode_utf16().count() >= 6 { 200.0 } else { 400.0 });
    }
    if main && d.delta > 0 {
        if let Some(n) = find_by_name(root, "arrow") {
            o.color.insert(n.id.clone(), [0.07111111, 2.0 / 9.0, 0.8977778, 1.0]);
        }
    }
    if let Some(icon) = &d.icon {
        if let Some(n) = find_by_name(root, "Icon") { o.img.insert(n.id.clone(), icon.clone()); }
    }
}


fn start_menu_entry(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "NewGameButton" => ("@newgame", "Start_Menu_Newgame00"),
        "LoadGame" => ("LoadData", "Start_Menu_Continue"),
        "MyPicture" => ("MyPicture", "Start_Menu_MyPicture"),
        "ControllPanel" => ("ControlPanel", "Start_Menu_Config"),
        "Reboot" => ("RebootDialog", "Start_Menu_Restart"),
        "shutdown" => ("ShutDownDialog", "Start_Menu_Shutdown"),
        _ => return None,
    })
}

fn hidden(n: &Node, start_open: bool) -> bool {
    !n.active || DEBUG_ONLY.contains(&n.name.as_str()) || (!start_open && n.name == "StartMenu")
}

fn collect(n: &Node, parent: Rect, alpha: f32, path: &str, out: &mut Vec<Item>, only: Option<&str>, in_only: bool, under_canvas: bool, start_open: bool, own: Option<Rect>, label: Option<&str>) {
    if hidden(n, start_open) {
        return;
    }
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    
    let menu = (n.name == "StartMenu").then(|| start_menu_geometry(n, parent));
    let rect = if let Some(o) = own { o } else if let Some((r, _)) = &menu { *r } else if n.canvas.is_some() && !under_canvas { screen } else { layout(&n.xf, parent) };
    let under_canvas = under_canvas || n.canvas.is_some();
    let a = alpha * n.canvas_group.as_ref().map_or(1.0, |g| g.alpha);
    let path = if path.is_empty() { n.name.clone() } else { format!("{path}/{}", n.name) };
    let in_only = in_only || only.is_none_or(|o| o == n.name);
    if in_only {
        if let Some(i) = &n.image {
            if i.enabled {
                out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Image { sprite: i.sprite.clone(), color: i.color, sliced: i.kind == 1 } });
            }
        }
        if let Some(sr) = &n.sprite_renderer {
            if sr.enabled && n.xf.ui {
                out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Image { sprite: sr.sprite.clone(), color: sr.color, sliced: sr.draw_mode == 1 } });
            }
        }
        if let Some(t) = &n.text {
            if !t.text.is_empty() {
                out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Text { text: t.text.clone(), size: t.size as f32, color: t.color, align: t.align } });
            }
        }
        if let Some(t) = &n.tmp {
            let text = label.map(str::to_string).or_else(|| n.sys.as_deref().and_then(sys_text)).unwrap_or_else(|| t.text.clone());
            if !text.is_empty() {
                out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Text { text, size: t.size, color: t.color, align: tmp_align(t) } });
            }
        }
    }
    let mut slot = 0;
    for c in &n.children {
        let own = match (&menu, c.active) {
            (Some((_, v)), true) => { slot += 1; v.get(slot - 1).copied() }
            _ => None,
        };
        
        let label = if n.name == "StartButton" && c.name == "Text (TMP)" {
            sys_text("Start_Menu_Open")
        } else if n.name == "StartMenu" && c.name == "logo" {
            sys_text("Common_NGO")
        } else if path.contains("/StartMenu/") && c.name == "ButtonText" {
            start_menu_entry(&n.name).and_then(|(_, id)| sys_text(id))
        } else if let Some(s) = n.shortcut.as_ref().filter(|s| s.app != "None" && s.app != "-1") {
            app_title(&s.app)
        } else {
            None
        };
        collect(c, rect, a, &path, out, only, in_only, under_canvas, start_open, own, label.as_deref());
    }
}



pub fn draw_list(roots: &[Node], only: Option<&str>) -> Vec<Item> {
    draw_list_ex(roots, only, false)
}


pub fn draw_list_ex(roots: &[Node], only: Option<&str>, start_open: bool) -> Vec<Item> {
    let mut out = vec![];
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    for r in roots {
        collect(r, screen, 1.0, "", &mut out, only, false, false, start_open, None, None);
    }
    out
}


#[derive(Debug, Clone)]
pub struct Hit {
    pub name: String,
    pub app: String,
    pub rect: Rect,
    
    
    pub on_taskbar: bool,
}

impl Hit {
    pub fn is_start_entry(&self) -> bool {
        self.on_taskbar && start_menu_entry(&self.name).is_some_and(|(app, _)| app == self.app)
    }

    pub fn enabled(&self, shortcuts_enabled: bool) -> bool {
        shortcuts_enabled || self.app == "Login" || self.on_taskbar && self.app == "@start" || self.is_start_entry()
    }
}

fn collect_hits(n: &Node, parent: Rect, path: &str, under_canvas: bool, out: &mut Vec<Hit>, start_open: bool, own: Option<Rect>, alpha: f32) {
    if hidden(n, start_open) {
        return;
    }
    let on_taskbar = n.name == "Taskbar" || path.split('/').any(|s| s == "Taskbar");
    
    let alpha = alpha * n.canvas_group.as_ref().map_or(1.0, |g| g.alpha);
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    let menu = (n.name == "StartMenu").then(|| start_menu_geometry(n, parent));
    let rect = if let Some(o) = own { o } else if let Some((r, _)) = &menu { *r } else if n.canvas.is_some() && !under_canvas { screen } else { layout(&n.xf, parent) };
    let under_canvas = under_canvas || n.canvas.is_some();
    
    let menu_app = match n.name.as_str() {
        "StartButton" => Some("@start"),
        
        name if start_open && path.ends_with("/StartMenu") => start_menu_entry(name).map(|(app, _)| app),
        _ => None,
    };
    if let Some(app) = menu_app {
        out.push(Hit { name: n.name.clone(), app: app.to_string(), rect, on_taskbar });
    }
    if let Some(s) = n.shortcut.as_ref().filter(|_| alpha > 0.0) {
        
        
        
        if s.app != "-1" && rect.w > 0.0 && rect.h > 0.0 {
            out.push(Hit { name: n.name.clone(), app: s.app.clone(), rect, on_taskbar });
        }
    }
    let p = format!("{path}/{}", n.name);
    let mut slot = 0;
    for c in &n.children {
        let own = match (&menu, c.active) {
            (Some((_, v)), true) => { slot += 1; v.get(slot - 1).copied() }
            _ => None,
        };
        collect_hits(c, rect, &p, under_canvas, out, start_open, own, alpha);
    }
}


pub fn shortcuts(roots: &[Node]) -> Vec<Hit> {
    shortcuts_ex(roots, false)
}

pub fn shortcuts_ex(roots: &[Node], start_open: bool) -> Vec<Hit> {
    let mut out = vec![];
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    for r in roots {
        collect_hits(r, screen, "", false, &mut out, start_open, None, 1.0);
    }
    out
}




pub fn shortcut_openable(app: &str, ending_completed: bool) -> bool {
    app != "TextEditor" || ending_completed
}




pub fn layout_slots(l: &Layout, r: Rect, sizes: &[[f32; 2]]) -> Vec<Rect> {
    let n = sizes.len();
    let inner = Rect { x: r.x + l.pad[0], y: r.y + l.pad[3], w: r.w - l.pad[0] - l.pad[1], h: r.h - l.pad[2] - l.pad[3] };
    let k = n.max(1) as f32;
    let gaps = l.spacing * (k - 1.0);
    let (col, row) = (l.align.rem_euclid(3), (l.align / 3).clamp(0, 2));
    let (main_ctl, cross_ctl) = if l.vertical { (l.control_h, l.control_w) } else { (l.control_w, l.control_h) };
    
    
    
    let expand_main = !l.vertical && l.expand_w;
    let main_total = if l.vertical { inner.h } else { inner.w };
    let base: Vec<f32> = (0..n).map(|i| if main_ctl { (main_total - gaps) / k } else if l.vertical { sizes[i][1] } else { sizes[i][0] }).collect();
    let extra = (main_total - gaps - base.iter().sum::<f32>()).max(0.0) / k;
    let main_size = |i: usize| -> f32 { if main_ctl || !expand_main { base[i] } else { base[i] + extra } };
    let used: f32 = (0..n).map(main_size).sum::<f32>() + gaps;
    
    let main_frac = if l.vertical { row as f32 * 0.5 } else { col as f32 * 0.5 };
    let cross_frac = if l.vertical { col as f32 * 0.5 } else { (2 - row) as f32 * 0.5 };
    let mut pos = (main_total - used).max(0.0) * main_frac;
    (0..n)
        .map(|i| {
            let ms = main_size(i);
            let cross_total = if l.vertical { inner.w } else { inner.h };
            let cs = if cross_ctl { cross_total } else if l.vertical { sizes[i][0] } else { sizes[i][1] };
            let co = (cross_total - cs) * cross_frac;
            let rect = if l.vertical {
                Rect { x: inner.x + co, y: inner.y + inner.h - pos - ms, w: cs, h: ms }
            } else {
                Rect { x: inner.x + pos, y: inner.y + co, w: ms, h: cs }
            };
            pos += ms + l.spacing;
            rect
        })
        .collect()
}


#[derive(Debug, Clone)]
pub struct EndingBlock {
    pub rect: Rect,
    
    pub id: String,
}

fn solid_sprite() -> SpriteRef {
    SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }
}



pub fn ending_screen_items(p: &Prefabs, id: &str, seen: &[String]) -> (Vec<Item>, Vec<EndingBlock>) {
    ending_screen_items_at(p, id, seen, 0.0)
}

pub fn ending_screen_items_at(p: &Prefabs, id: &str, seen: &[String], elapsed: f64) -> (Vec<Item>, Vec<EndingBlock>) {
    let mut out = vec![];
    let mut hits = vec![];
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    let title = crate::endings::title(&crate::master::ending(), id, crate::settings::current_lang())
        .unwrap_or_else(|| id.strip_prefix("Ending_").unwrap_or(id).to_string());
    fn walk(nodes: &[Node], parent: Rect, path: &str, title: &str, alpha: f32, out: &mut Vec<Item>) {
        for n in nodes {
            if !n.active {
                continue;
            }
            let rect = if n.canvas.is_some() { Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H } } else { layout(&n.xf, parent) };
            let a = alpha * n.canvas_group.as_ref().map_or(1.0, |g| g.alpha);
            let pth = if path.is_empty() { n.name.clone() } else { format!("{path}/{}", n.name) };
            if let Some(i) = &n.image {
                
                if i.enabled && i.color[3] > 0.0 {
                    out.push(Item { path: pth.clone(), rect, alpha: a, kind: Kind::Image { sprite: i.sprite.clone().or_else(|| Some(solid_sprite())), color: i.color, sliced: i.kind == 1 } });
                }
            }
            if let Some(t) = &n.tmp {
                
                if n.name != "EndingAchievement" && !t.text.is_empty() {
                    let text = if n.name == "Summary" { title.to_string() } else { t.text.clone() };
                    out.push(Item { path: pth.clone(), rect, alpha: a, kind: Kind::Text { text, size: t.size, color: t.color, align: tmp_align(t) } });
                }
            }
            walk(&n.children, rect, &pth, title, a, out);
        }
    }
    let Some(root) = p.ending_screen.first() else { return (out, hits) };
    walk(&p.ending_screen, screen, "", &title, 1.0, &mut out);
    
    if let Some(cont) = find_by_name(root, "EndingAchievement") {
        let crect = layout(&cont.xf, screen);
        let ids: Vec<&str> = crate::boot::ENDING_TYPES.iter().copied().filter(|e| *e != "Ending_Completed" && *e != "Ending_NetShut").collect();
        let sizes = vec![[32.0, 40.0]; ids.len()];
        let l = cont.layout.clone().unwrap_or(Layout { vertical: false, pad: [0.0; 4], spacing: 12.0, align: 0, control_w: false, control_h: false, expand_w: false, expand_h: false });
        let slots = layout_slots(&l, crect, &sizes);
        let white = p.ending_blocks.get("Achieved").and_then(|b| b.first()).and_then(|n| n.image.as_ref()).map_or([1.0, 1.0, 1.0, 1.0], |i| i.color);
        let blue = p.ending_blocks.get("Unachieved").and_then(|b| b.first()).and_then(|n| n.image.as_ref()).map_or([0.0902, 0.0, 0.996, 1.0], |i| i.color);
        let current = p.ending_blocks.get("JustAchieved").and_then(|b| b.first()).and_then(|n| n.image.as_ref()).map_or(white, |i| i.color);
        let phase = elapsed.max(0.0) % 2.0;
        let t = (phase - 1.0).abs() as f32;
        for (slot, eid) in slots.into_iter().zip(ids) {
            let got = seen.iter().any(|s| s == eid);
            let color = if eid == id { current } else if got { white } else { blue };
            let alpha = if eid == id { t * t } else { 1.0 };
            for (dx, dy) in [(2., -2.), (2., 2.), (-2., -2.), (-2., 2.)] {
                let rect = Rect { x: slot.x + dx, y: slot.y + dy, ..slot };
                out.push(Item { path: format!("ending/block/{eid}/outline/{dx}/{dy}"), rect, alpha, kind: Kind::Image { sprite: Some(solid_sprite()), color: [1.0; 4], sliced: false } });
            }
            out.push(Item { path: format!("ending/block/{eid}"), rect: slot, alpha, kind: Kind::Image { sprite: Some(solid_sprite()), color, sliced: false } });
            hits.push(EndingBlock { rect: slot, id: eid.to_string() });
        }
    }
    (out, hits)
}


fn rect_of(nodes: &[Node], name: &str, parent: Rect) -> Option<Rect> {
    fn walk(nodes: &[Node], name: &str, parent: Rect, under_canvas: bool) -> Option<Rect> {
        for n in nodes {
            
            let r = if n.canvas.is_some() && !under_canvas { Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H } } else { layout(&n.xf, parent) };
            let uc = under_canvas || n.canvas.is_some();
            if n.name == name {
                return Some(r);
            }
            if let Some(x) = walk(&n.children, name, r, uc) {
                return Some(x);
            }
        }
        None
    }
    walk(nodes, name, parent, false)
}

fn node_of<'a>(nodes: &'a [Node], name: &str) -> Option<&'a Node> {
    for n in nodes {
        if n.name == name {
            return Some(n);
        }
        if let Some(x) = node_of(&n.children, name) {
            return Some(x);
        }
    }
    None
}


fn omake_grid_slots(g: &Grid, area: Rect, cell: [f32; 2], n: usize) -> Vec<Rect> {
    let step_x = cell[0] + g.spacing[0];
    let step_y = cell[1] + g.spacing[1];
    let cols = (((area.w - g.pad[0] - g.pad[2] + g.spacing[0]) / step_x.max(1.0)).floor() as usize).max(1);
    (0..n)
        .map(|i| {
            let (col, row) = (i % cols, i / cols);
            Rect {
                x: area.x + g.pad[0] + col as f32 * step_x,
                y: area.y + area.h - g.pad[2] - cell[1] - row as f32 * step_y,
                w: cell[0],
                h: cell[1],
            }
        })
        .collect()
}



pub fn omake_pics(n: usize) -> Vec<(String, String)> {
    if n == 0 { return vec![]; }
    picture_list().into_iter().filter(|(i, _)| i.starts_with('@')).skip(n - 1).step_by(ZIP_COUNT).collect()
}




pub fn omake_items(p: &Prefabs, open: Option<usize>, revealed: usize, show_continue: bool, unlocked: &[i32]) -> (Vec<Item>, Vec<ActionHit>) {
    let mut roots = p.omake_scene.clone();
    fn set_active(nodes: &mut [Node], name: &str, on: bool) {
        for n in nodes {
            if n.name == name {
                n.active = on;
            }
            set_active(&mut n.children, name, on);
        }
    }
    set_active(&mut roots, "chooseZip", open.is_none());
    set_active(&mut roots, "open", open.is_some());
    set_active(&mut roots, "continue", show_continue);
    
    set_active(&mut roots, "EndingZip (1)", false);
    set_active(&mut roots, "placeholder", false);
    let mut items = draw_list(&roots, None);
    let mut hits = vec![];
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    
    if let Some(panel) = rect_of(&roots, "Panel", screen) {
        let mut bg = vec![Item { path: "omake/panel".into(), rect: panel, alpha: 1.0, kind: Kind::Image { sprite: Some(solid_sprite()), color: [0.0, 0.0, 1.0, 1.0], sliced: false } }];
        bg.extend(items);
        items = bg;
    }
    let Some(nakami) = rect_of(&roots, "Nakami", screen) else { return (items, hits) };
    let purple = [0.302, 0.137, 0.812, 1.0];
    let icon = |png: &str| Some(SpriteRef { png: png.into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
    let zip_node = node_of(&p.omake_zip, "EndingZip");
    let label = zip_node.and_then(|n| n.children.iter().find(|c| c.name.starts_with("Text")));
    let label_size = label.and_then(|n| n.tmp.as_ref()).map_or(20.0, |t| t.size);
    let label_color = label.and_then(|n| n.tmp.as_ref()).map_or(purple, |t| t.color);
    let grid = node_of(&roots, "chooseZip").and_then(|n| n.grid.clone());
    if let Some(open_n) = open {
        
        let pics = omake_pics(open_n);
        let show = 1 + revealed.min(pics.len());
        let cell = [284.0, 240.0];
        let slots = omake_grid_slots(&node_of(&roots, "open").and_then(|n| n.grid.clone()).unwrap_or(Grid { cell, spacing: [0.0, 0.0], constraint: 0, count: 2, corner: 0, axis: 0, align: 0, pad: [0.0; 4] }), nakami, cell, show);
        for (i, slot) in slots.into_iter().enumerate() {
            if slot.y < nakami.y { continue; } 
            if i == 0 {
                items.push(Item { path: "omake/open_folder".into(), rect: Rect { x: slot.x + (cell[0] - 64.0) / 2.0, y: slot.y + cell[1] - 74.0, w: 64.0, h: 64.0 }, alpha: 1.0, kind: Kind::Image { sprite: icon("icon_desktop_folder_open2.png"), color: [1.0; 4], sliced: false } });
                items.push(Item { path: "omake/open_num".into(), rect: Rect { x: slot.x, y: slot.y + cell[1] - 74.0 - 47.71, w: cell[0], h: 50.0 }, alpha: 1.0, kind: Kind::Text { text: open_n.to_string(), size: label_size, color: label_color, align: 20 } });
            } else if let Some((id, file)) = pics.get(i - 1) {
                
                
                let (img, title) = picture_cell(slot);
                items.push(Item { path: format!("omake/pic/{file}"), rect: img, alpha: 1.0, kind: Kind::ImageFit { sprite: Some(SpriteRef { png: format!("pics/{file}.png"), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }), color: [1.0; 4] } });
                items.push(Item { path: "omake/pic_title".into(), rect: title, alpha: 1.0, kind: Kind::Text { text: id.clone(), size: 20.0, color: purple, align: 20 } });
                hits.push(ActionHit { action: format!("omake:pic:{file}"), rect: img });
            }
        }
    } else if let Some(g) = grid {
        
        let slots = omake_grid_slots(&g, nakami, [64.0, 64.0], ZIP_COUNT);
        for (i, slot) in slots.into_iter().enumerate() {
            let num = i + 1;
            let unlocked = unlocked.contains(&(num as i32));
            let color = if unlocked { [0.55, 0.55, 0.6, 1.0] } else { [1.0; 4] };
            items.push(Item { path: format!("omake/zip/{num}"), rect: Rect { x: slot.x, y: slot.y, w: 64.0, h: 64.0 }, alpha: 1.0, kind: Kind::Image { sprite: icon("icon_desktop_folder_zip.png"), color, sliced: false } });
            
            items.push(Item { path: format!("omake/zip_num/{num}"), rect: Rect { x: slot.x - 68.0, y: slot.y - 47.71, w: 200.0, h: 50.0 }, alpha: 1.0, kind: Kind::Text { text: num.to_string(), size: label_size, color: label_color, align: 20 } });
            if !unlocked {
                hits.push(ActionHit { action: format!("omake:zip:{num}"), rect: Rect { x: slot.x, y: slot.y, w: 64.0, h: 64.0 } });
            }
        }
    }
    
    if show_continue {
        if let Some(r) = items.iter().find(|i| i.path.ends_with("/continue")).map(|i| i.rect) {
            hits.push(ActionHit { action: "omake:continue".into(), rect: r });
        }
    }
    (items, hits)
}



pub mod gothic;
mod jine_motion;

pub fn chance_effect(roots: &mut [Node], name: &str, clip: Option<(&crate::anim::Clip, f32)>) -> bool {
    fn find_mut<'a>(nodes: &'a mut [Node], name: &str) -> Option<&'a mut Node> {
        for n in nodes {
            if n.name == name {
                return Some(n);
            }
            if let Some(r) = find_mut(&mut n.children, name) {
                return Some(r);
            }
        }
        None
    }
    let layout = format!("ChanceEffect_{name}Layout");
    let Some(root) = find_mut(roots, &layout) else { return false };
    root.active = true;
    if let Some((clip, t)) = clip {
        for (path, file) in clip.frames_at(t) {
            let mut cur: &mut Node = root;
            let mut ok = true;
            for seg in path.split('/').filter(|s| !s.is_empty()) {
                match cur.children.iter_mut().find(|c| c.name == seg) {
                    Some(c) => cur = c,
                    None => { ok = false; break; }
                }
            }
            if !ok {
                continue;
            }
            cur.active = true;
            let sprite = SpriteRef { png: format!("../tex/{file}"), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
            match cur.image.as_mut() {
                Some(img) => img.sprite = Some(sprite),
                None => {}
            }
        }
    }
    true
}



pub fn grid_slots(g: &Grid, r: Rect, n: usize) -> Vec<Rect> {
    grid_slots_scaled(g, r, n, [1.0, 1.0])
}



pub fn grid_slots_scaled(g: &Grid, r: Rect, n: usize, scale: [f32; 2]) -> Vec<Rect> {
    let pad = [g.pad[0] * scale[0], g.pad[1] * scale[0], g.pad[2] * scale[1], g.pad[3] * scale[1]];
    let inner = Rect { x: r.x + pad[0], y: r.y + pad[3], w: r.w - pad[0] - pad[1], h: r.h - pad[2] - pad[3] };
    let (cw, ch) = (g.cell[0] * scale[0], g.cell[1] * scale[1]);
    let spacing = [g.spacing[0] * scale[0], g.spacing[1] * scale[1]];
    let fit = |avail: f32, cell: f32, sp: f32| (((avail + sp) / (cell + sp).max(1.0)).floor() as usize).max(1);
    let (cols, rows) = match (g.constraint, g.axis) {
        (1, _) => (g.count.max(1) as usize, n.div_ceil(g.count.max(1) as usize)),
        (2, _) => (n.div_ceil(g.count.max(1) as usize), g.count.max(1) as usize),
        (_, 0) => { let c = fit(inner.w, cw, spacing[0]); (c, n.div_ceil(c)) }
        (_, _) => { let rw = fit(inner.h, ch, spacing[1]); (n.div_ceil(rw), rw) }
    };
    let total_w = cols as f32 * cw + (cols.saturating_sub(1)) as f32 * spacing[0];
    let total_h = rows as f32 * ch + (rows.saturating_sub(1)) as f32 * spacing[1];
    let (col_a, row_a) = (g.align.rem_euclid(3), (g.align / 3).clamp(0, 2));
    let ox = (inner.w - total_w).max(0.0) * col_a as f32 * 0.5;
    let oy = (inner.h - total_h).max(0.0) * row_a as f32 * 0.5;
    (0..n)
        .map(|i| {
            let (mut c, mut rr) = if g.axis == 0 { (i % cols, i / cols) } else { (i / rows, i % rows) };
            if g.corner == 1 || g.corner == 3 { c = cols - 1 - c; }
            if g.corner == 2 || g.corner == 3 { rr = rows - 1 - rr; }
            let x = inner.x + ox + c as f32 * (cw + spacing[0]);
            let top = inner.y + inner.h - oy - rr as f32 * (ch + spacing[1]);
            Rect { x, y: top - ch, w: cw, h: ch }
        })
        .collect()
}



pub const SIDE_BAR_W: f32 = 242.0;

pub fn side_bar_sprite(day_part: i32) -> &'static str {
    match day_part {
        0 => "bg_side_bar_noon2.png",
        1 => "bg_side_bar_evening2.png",
        _ => "bg_side_bar_night2.png",
    }
}


#[derive(Debug, Clone)]
pub struct ActionHit {
    pub action: String,
    pub rect: Rect,
}




fn is_collapsed_viewport(n: &Node) -> bool {
    let zero = |v: Option<[f32; 2]>| v.unwrap_or([0.0, 0.0]) == [0.0, 0.0];
    n.name == "Viewport" && n.xf.ui && n.xf.amin == Some([0.0, 0.0]) && n.xf.amax == Some([0.0, 0.0]) && zero(n.xf.size) && zero(n.xf.pos)
}




fn has_stencil_mask(n: &Node) -> bool {
    n.scripts.iter().any(|s| s == "WindowStencilMask") || n.children.iter().any(has_stencil_mask)
}







fn text_page_id(app: &str) -> Option<&'static str> {
    Some(match app {
        "YachinMail" => "Event_Aim_Rent_Mail001",
        "Psyche1" => "Event_Psyche_Nikki_1",
        "Psyche2" => "Event_Psyche_Nikki_2",
        "Psyche3" => "Event_Psyche_Nikki_3",
        "Psyche4" => "Event_Psyche_Nikki_4",
        "Event_Diary001" => "Event_Diary001",
        "Event_Diary002" => "Event_Diary002",
        "Event_Diary003" => "Event_Diary003",
        "Event_Diary004" => "Event_Diary004",
        "HintTextAfterEnding" => "NetShutHint",
        "TextEditor" => "System_secret_Contents",
        _ => return None,
    })
}

fn text_page_overrides(app: &str, root: &Node, over: &mut Over) {
    let Some(text) = page_text_lang(app, crate::settings::current_lang()) else { return };
    if let Some(t) = find_by_name(root, "Text (TMP)") {
        over.text.insert(t.id.clone(), text.replace('\r', ""));
    }
    
    if app == "TextEditor" {
        if let Some(i) = find_by_name(root, "Content").and_then(|c| find_by_name(c, "Image")) {
            over.img.insert(i.id.clone(), "pics/auto_ending.png".into());
        }
    }
}


pub fn page_text_lang(app: &str, lang: crate::stream::Lang) -> Option<String> {
    sys_text_lang(text_page_id(app)?, lang)
}



fn auto_text_height(c: &Node, width: f32, over: &Over) -> Option<f32> {
    let t = c.tmp.as_ref()?;
    if c.xf.size.is_some_and(|s| s[1] != 0.0) {
        return None;
    }
    let text = over.text.get(&c.id).cloned().or_else(|| c.sys.as_deref().and_then(sys_text)).unwrap_or_else(|| t.text.clone()).replace("\\n", "\n");
    let size = if t.size > 90.0 { t.size / 10.0 } else { t.size };
    let [l, top, r, b] = t.margin;
    let w = (width - l - r).max(0.0);
    let lines: usize = text.split('\n').map(|p| crate::ui::wrap_px(p, w, size).len().max(1)).sum();
    Some(lines as f32 * size * 1.25 + top + b)
}










fn image_scale_rect(n: &Node, parent: Rect) -> Option<Rect> {
    if !n.scripts.iter().any(|s| s == "SetImageScale") {
        return None;
    }
    let size = n.xf.size?;
    let (native, whole_steps) = if near(size, [500.0, 300.0]) {
        ([500.0, 300.0], true)
    } else if near(size, [240.0, 240.0]) {
        ([240.0, 240.0], true)
    } else if near(size, [348.0, 227.0]) {
        ([348.0, 227.0], false)
    } else {
        return None;
    };
    let cover = (parent.w / native[0]).max(parent.h / native[1]).max(1.0);
    
    let s = if whole_steps { cover.ceil() } else { cover };
    let base = layout(&n.xf, parent);
    let (w, h) = (native[0] * s, native[1] * s);
    
    let pv = n.xf.pivot.unwrap_or([0.5, 0.5]);
    Some(Rect { x: base.x + pv[0] * (base.w - w), y: base.y + pv[1] * (base.h - h), w, h })
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() < 0.5
}




pub fn nade_rect(ame: Rect) -> Rect {
    const X0: f32 = 94.0 / 348.0;
    const Y0: f32 = 98.004_99 / 227.0;
    const W: f32 = 160.0 / 348.0;
    const H: f32 = 101.230_01 / 227.0;
    Rect { x: ame.x + ame.w * X0, y: ame.y + ame.h * Y0, w: ame.w * W, h: ame.h * H }
}



pub fn nade_hit(ame: Rect) -> Rect {
    const PAD_X: f32 = 0.03;
    const PAD_TOP: f32 = 0.10;
    const PAD_BOTTOM: f32 = 0.01;
    let r = nade_rect(ame);
    Rect {
        x: r.x - ame.w * PAD_X,
        y: r.y - ame.h * PAD_BOTTOM,
        w: r.w + ame.w * 2.0 * PAD_X,
        h: r.h + ame.h * (PAD_TOP + PAD_BOTTOM),
    }
}


#[derive(Debug, Clone, serde::Deserialize, Default)]
pub struct TooltipDef {
    
    #[serde(rename = "type")]
    pub kind: String,
    
    pub text: String,
    #[serde(default)]
    pub show: bool,
    #[serde(default)]
    pub tutorial: bool,
    #[serde(default)]
    pub homing: bool,
}

#[derive(serde::Deserialize)]
struct TooltipFile {
    apps: std::collections::HashMap<String, std::collections::HashMap<String, TooltipDef>>,
}

fn tooltip_defs() -> &'static std::collections::HashMap<String, std::collections::HashMap<String, TooltipDef>> {
    static D: std::sync::OnceLock<TooltipFile> = std::sync::OnceLock::new();
    &D.get_or_init(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/data/tooltips.json"))).expect("data/tooltips.json invalid")).apps
}

fn tooltip_table() -> &'static crate::master::Table {
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    T.get_or_init(crate::master::tooltip)
}


#[derive(Debug, Clone)]
pub struct HoverTip {
    
    pub rect: Rect,
    
    pub speaker: String,
    
    pub body: String,
    
    pub icon: Option<&'static str>,
    
    pub tutorial: bool,
}


pub const TIP_ICON_AME: &str = "JINE_amechan.png";

pub const TIP_ICON_OS: &str = "icon_desktop_tooltip.png";



fn tooltip_row(id: &str) -> Option<(String, String, &'static str)> {
    let lang = crate::settings::current_lang();
    let r = tooltip_table().find(id)?;
    let body = crate::stream::body(r, lang).to_string();
    if body.is_empty() {
        return None;
    }
    let os = r.str("Speaker") == "Os";
    let speaker = sys_text_lang(if os { "Tooltip_Os" } else { "Tooltip_Ame" }, lang).unwrap_or_default();
    Some((speaker, body, if os { TIP_ICON_OS } else { TIP_ICON_AME }))
}


fn literal_tip(text: &str, lang: crate::stream::Lang) -> String {
    for id in ["System_DoubleClickme", "System_Clickme"] {
        if sys_text_lang(id, crate::stream::Lang::Jp).as_deref() == Some(text) {
            return sys_text_lang(id, lang).unwrap_or_else(|| text.to_owned());
        }
    }
    text.to_owned()
}

fn tooltip_content(d: &TooltipDef) -> Option<(String, String, &'static str)> {
    if d.kind != "None" {
        return tooltip_row(&d.kind);
    }
    if d.text.is_empty() {
        return None;
    }
    let lang = crate::settings::current_lang();
    Some((sys_text_lang("Tooltip_Ame", lang).unwrap_or_default(), literal_tip(&d.text, lang), TIP_ICON_AME))
}




pub fn tooltip_by_id(id: &str) -> Option<HoverTip> {
    let (speaker, body, icon) = tooltip_row(id)?;
    Some(HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }, speaker, body, icon: Some(icon), tutorial: false })
}



pub fn tutorial_by_id(id: &str) -> Option<HoverTip> {
    let (_speaker, body, _icon) = tooltip_row(id)?;
    Some(HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }, speaker: String::new(), body, icon: None, tutorial: true })
}



mod resize;

pub fn window_hovers(p: &Prefabs, app: &str, rect: Rect, hinted: &[String]) -> Vec<HoverTip> {
    let Some(defs) = tooltip_defs().get(app) else { return vec![] };
    if defs.is_empty() {
        return vec![];
    }
    let area = base_for(p, app).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect)).unwrap_or(rect);
    let mut out = vec![];
    let source = resize::source(p, app, rect);
    for n in p.apps.get(app).map_or(&[][..], |a| &a.tree) {
        hover_walk(n, source.unwrap_or(area), None, defs, hinted, &mut out);
    }
    if let Some(src) = source {
        for tip in &mut out { resize::place(&mut tip.rect, src, area); }
    }
    out
}




pub fn hover_tip_at(hovers: Vec<HoverTip>, point: (f32, f32)) -> Option<HoverTip> {
    hovers.into_iter().filter(|t| {
        point.0 >= t.rect.x && point.0 <= t.rect.x + t.rect.w
            && point.1 >= t.rect.y && point.1 <= t.rect.y + t.rect.h
    }).last()
}




pub fn pill_sheet_rect(p: &Prefabs, app: &str, rect: Rect) -> Option<Rect> {
    let base = p.apps.get(app)?.tree.first()?;
    ["DaypassSheet_Layout", "BronLayout", "HiporonSheet_Layout"]
        .iter()
        .find_map(|name| find_by_name(base, name))
        .map(|n| {
            let area = nakami_rect(p, app, rect).unwrap_or(rect);
            let src = resize::source(p, app, rect).unwrap_or(area);
            let mut r = layout(&n.xf, src);
            resize::place(&mut r, src, area);
            r
        })
}




pub fn pill_sheet_tip(p: &Prefabs, app: &str, rect: Rect, dose: i32, tekiryou: i32) -> Option<HoverTip> {
    let r = pill_sheet_rect(p, app, rect)?;
    let id = if dose < tekiryou { "System_Clickme" } else { "Tooltip_more" };
    let mut tip = tooltip_by_id(id)?;
    tip.rect = r;
    Some(tip)
}

fn hover_walk(n: &Node, parent: Rect, own: Option<Rect>, defs: &std::collections::HashMap<String, TooltipDef>, hinted: &[String], out: &mut Vec<HoverTip>) {
    if !n.active {
        return;
    }
    let rect = own.unwrap_or_else(|| layout(&n.xf, parent));
    if let Some(d) = defs.get(&n.id) {
        
        
        let action = n.action_button.as_ref().filter(|ab| ab.action != "-1" && ab.action != "None");
        let content = match action {
            
            Some(ab) if hinted.iter().any(|h| h == &ab.action) => {
                sys_text("System_NewNeta").map(|t| (sys_text("Tooltip_Ame").unwrap_or_default(), t, TIP_ICON_AME))
            }
            Some(_) => None,
            None if d.show => tooltip_content(d),
            None => None,
        };
        if let Some((speaker, body, icon)) = content {
            
            out.push(HoverTip { rect, speaker, body, icon: (!d.tutorial).then_some(icon), tutorial: d.tutorial });
        }
    }
    let slots = n.layout.as_ref().map(|l| {
        let sizes: Vec<[f32; 2]> = n.children.iter().filter(|c| c.active).map(|c| {
            let r = layout(&c.xf, rect);
            [r.w, r.h]
        }).collect();
        layout_slots(l, rect, &sizes)
    }).or_else(|| n.grid.as_ref().map(|g| grid_slots_scaled(g, rect, n.children.iter().filter(|c| c.active).count(), n.xf.scale.unwrap_or([1.0, 1.0]))));
    let mut slot = 0;
    for c in &n.children {
        let own = match (&slots, c.active) {
            (Some(v), true) => {
                slot += 1;
                v.get(slot - 1).copied()
            }
            _ => None,
        };
        hover_walk(c, rect, own, defs, hinted, out);
    }
}



pub const TIP_FONT: f32 = 20.0;

pub const TIP_LINE: f32 = 1.25;


const TIP_ICON_W: f32 = 28.0;
const TIP_ICON_H: f32 = 29.0;
const TIP_HEADER_PAD: f32 = 12.0;
const TIP_HEADER_GAP: f32 = 18.0;



const TIP_PAD: [f32; 4] = [15.0, 10.0, 30.0, 35.0];
const TIP_PAD_TUT: [f32; 4] = [30.0, 15.0, 20.0, 35.0];
const TIP_GAP: f32 = 4.0;

const TIP_COLOR: [f32; 4] = [0.078_431_375, 0.011_764_706, 0.650_980_4, 1.0];


pub const TIP_BALLOON: &str = "tooltip_balloon.png";


pub const TIP_BALLOON_L: &str = "tooltip_balloon_l.png";

const TIP_PIEN: &str = "pien_tutorial.png";


const TIP_MIN_W: f32 = 51.0;
const TIP_MIN_H: f32 = 36.0;

fn tip_item(path: &str, rect: Rect, kind: Kind) -> Item {
    Item { path: path.to_string(), rect, alpha: 1.0, kind }
}

fn tip_image(path: &str, rect: Rect, png: &str, border: [f32; 4], sliced: bool) -> Item {
    tip_item(path, rect, Kind::Image { sprite: Some(SpriteRef { png: png.to_string(), rect: None, border, pivot: [0.5, 0.5], ppu: 1.0 }), color: [1.0; 4], sliced })
}









pub fn tooltip_layout(tip: &HoverTip, cursor: (f32, f32), screen: Rect, measure: &dyn Fn(&str, f32) -> f32) -> Vec<Item> {
    let (padl, padt, padr, padb) = if tip.tutorial {
        (TIP_PAD_TUT[0], TIP_PAD_TUT[1], TIP_PAD_TUT[2], TIP_PAD_TUT[3])
    } else {
        (TIP_PAD[0], TIP_PAD[1], TIP_PAD[2], TIP_PAD[3])
    };
    
    
    
    let cap = if tip.tutorial { 500.0_f32 } else { 400.0_f32 };
    let max_body = cap.min(screen.w - 8.0 - padl - padr);
    
    let body = tip.body.replace("\\n", "\n");
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    let widest = lines.iter().map(|l| measure(l, TIP_FONT)).fold(0.0_f32, f32::max);
    if widest > max_body {
        let wrapped = wrap_measure(&body, max_body.max(160.0), TIP_FONT, measure);
        if !wrapped.is_empty() {
            lines = wrapped;
        }
    }
    let body_w = lines.iter().map(|l| measure(l, TIP_FONT)).fold(0.0_f32, f32::max);
    
    let header_w = if tip.icon.is_some() { TIP_HEADER_PAD + TIP_ICON_W + TIP_HEADER_GAP + measure(&tip.speaker, TIP_FONT) } else { 0.0 };
    let content_w = body_w.max(header_w).max(1.0);
    let lh = TIP_FONT * TIP_LINE;
    let header_h = if tip.icon.is_some() { TIP_ICON_H + TIP_GAP } else { 0.0 };
    let bw = (content_w + padl + padr).max(TIP_MIN_W);
    let bh = (padt + padb + header_h + lines.len() as f32 * lh).max(TIP_MIN_H);
    let (right_edge, top_edge) = (screen.x + screen.w - 4.0, screen.y + screen.h - 4.0);
    let (bx, dx) = if tip.tutorial {
        
        let base = cursor.0 - bw;
        let x = base.max(screen.x + 4.0);
        (x, x - base)
    } else {
        
        let x = if cursor.0 + bw > right_edge { cursor.0 - bw } else { cursor.0 };
        let x = x.max(screen.x + 4.0);
        (x, x - cursor.0)
    };
    let by = cursor.1.min(top_edge - bh).max(screen.y + 4.0);
    
    let dy = by - cursor.1;
    
    
    let flip = !tip.tutorial && cursor.0 <= bx + bw / 2.0;
    let mut out = vec![if flip {
        tip_image("/Tooltip2D/Baloon", Rect { x: bx, y: by, w: bw, h: bh }, TIP_BALLOON_L, [42.0, 28.0, 9.0, 8.0], true)
    } else {
        tip_image("/Tooltip2D/Baloon", Rect { x: bx, y: by, w: bw, h: bh }, TIP_BALLOON, [9.0, 28.0, 42.0, 8.0], true)
    }];
    let left = bx + padl;
    let top = by + bh - padt;
    if let Some(icon) = tip.icon {
        out.push(tip_image("/Tooltip2D/Header/Icon", Rect { x: left + TIP_HEADER_PAD, y: top - TIP_ICON_H, w: TIP_ICON_W, h: TIP_ICON_H }, icon, [0.0; 4], false));
        out.push(tip_item(
            "/Tooltip2D/Header/Name",
            Rect { x: left + TIP_HEADER_PAD + TIP_ICON_W + TIP_HEADER_GAP, y: top - TIP_ICON_H, w: content_w - TIP_HEADER_PAD - TIP_ICON_W - TIP_HEADER_GAP, h: TIP_ICON_H },
            
            Kind::Text { text: tip.speaker.clone(), size: TIP_FONT, color: TIP_COLOR, align: 3 | TEXT_NO_SHRINK },
        ));
    }
    let body_h = lines.len() as f32 * lh;
    out.push(tip_item(
        "/Tooltip2D/Body",
        Rect { x: left, y: top - header_h - body_h, w: content_w, h: body_h },
        Kind::Text { text: lines.join("\n"), size: TIP_FONT, color: TIP_COLOR, align: TEXT_NO_SHRINK },
    ));
    if tip.tutorial {
        
        out.push(tip_image(
            "/PienTorial2D/Pien",
            Rect { x: cursor.0 + dx + 40.0 - 56.0, y: cursor.1 + dy + 50.0 - 55.0, w: 112.0, h: 110.0 },
            TIP_PIEN,
            [0.0; 4],
            false,
        ));
    }
    out
}



pub fn action_at(p: &Prefabs, app: &str, rect: Rect, point: (f32, f32)) -> Option<String> {
    action_at_dyn(p, app, rect, point, None)
}


pub fn action_at_dyn(p: &Prefabs, app: &str, rect: Rect, point: (f32, f32), goout: Option<&GoOutView>) -> Option<String> {
    let area = base_for(p, app).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect)).unwrap_or(rect);
    let mut out = None;
    let src = resize::source(p, app, rect).unwrap_or(area);
    let point = (src.x + (point.0 - area.x) * src.w / area.w, src.y + (point.1 - area.y) * src.h / area.h);
    for n in p.apps.get(app).map_or(&[][..], |a| &a.tree) {
        action_walk(n, src, None, point, goout, None, &mut out);
    }
    out
}

fn action_walk(n: &Node, parent: Rect, own: Option<Rect>, point: (f32, f32), goout: Option<&GoOutView>, inherited: Option<&str>, out: &mut Option<String>) {
    let enabled = n.active || (n.name == "Ginga" && goout.is_some_and(|g| g.ginga));
    if !enabled {
        return;
    }
    
    let rect = own.unwrap_or_else(|| layout(&n.xf, parent));
    
    
    let act = n.action_button.as_ref().filter(|ab| ab.action != "-1" && ab.action != "None").map(|ab| ab.action.as_str()).or(inherited);
    if let Some(a) = act {
        let visual = n.action_button.is_some() || n.image.is_some() || n.tmp.is_some() || n.text.is_some();
        if visual && point.0 >= rect.x && point.0 <= rect.x + rect.w && point.1 >= rect.y && point.1 <= rect.y + rect.h {
            *out = Some(a.to_string());
        }
    }
    let slots = n.layout.as_ref().map(|l| {
        let sizes: Vec<[f32; 2]> = n.children.iter().filter(|c| c.active).map(|c| {
            let r = layout(&c.xf, rect);
            [r.w, r.h]
        }).collect();
        layout_slots(l, rect, &sizes)
    }).or_else(|| n.grid.as_ref().map(|g| grid_slots_scaled(g, rect, n.children.iter().filter(|c| c.active).count(), n.xf.scale.unwrap_or([1.0, 1.0]))));
    let mut slot = 0;
    for c in &n.children {
        let own = match (&slots, c.active) {
            (Some(v), true) => {
                slot += 1;
                v.get(slot - 1).copied()
            }
            _ => None,
        };
        action_walk(c, rect, own, point, goout, act, out);
    }
}


fn union_rect(a: Rect, b: Rect) -> Rect {
    let x0 = a.x.min(b.x);
    let y0 = a.y.min(b.y);
    let x1 = (a.x + a.w).max(b.x + b.w);
    let y1 = (a.y + a.h).max(b.y + b.h);
    Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
}

#[allow(clippy::too_many_arguments)]
fn frame_title_size(path: &str, lang: crate::stream::Lang) -> Option<f32> {
    use crate::stream::Lang::*;
    let root = path.strip_suffix("/Header/Title")?;
    match root.strip_suffix("/Contents").unwrap_or(root) {
        "/WindowBase2D" => Some(if matches!(lang, En | Cn | Tw | Ko) { 20.0 } else { 16.0 }),
        "/WindowBase" | "/WindowBase_Compact" => Some(match lang {
            En | Cn | Tw | Ru => 20.0,
            Ko => 17.0,
            _ => 16.0,
        }),
        "/WindowBase_NoInteractive" => Some(16.0),
        _ => None,
    }
}

fn collect_window(n: &Node, parent: Rect, own: Option<Rect>, content: &[Node], title: &str, alpha: f32, path: &str, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>, over: &Over, content_over: &Over) {
    if !(n.active || over.on.contains(&n.id)) || over.off.contains(&n.id) {
        return;
    }
    
    
    let out_start = out.len();
    let node_path = format!("{path}/{}", n.name);
    let mut rect = own.unwrap_or_else(|| if over.fill.contains(&n.id) || is_collapsed_viewport(n) { parent } else { image_scale_rect(n, parent).unwrap_or_else(|| layout(&n.xf, parent)) });
    if let Some((dx, dy)) = over.shift.get(&n.id) {
        rect.x += dx;
        rect.y += dy;
    }
    
    if let Some((target, parent_pivot_x)) = over.local_x.get(&n.id) {
        let pv = n.xf.pivot.unwrap_or([0.5, 0.5])[0];
        let current = (rect.x + pv * rect.w) - (parent.x + parent_pivot_x * parent.w);
        rect.x += target - current;
    }
    
    
    if n.name == "balloon" {
        if let Some(b) = over.bounds {
            rect.x = rect.x.clamp(b.x, (b.x + b.w - rect.w).max(b.x));
        }
    }
    if let Some([w, h]) = over.size.get(&n.id) {
        let top = rect.y + rect.h;
        rect.w = *w;
        rect.h = *h;
        rect.y = top - *h;
    }
    
    if let Some(f) = over.bar.get(&n.id) {
        rect.h *= f.clamp(0.0, 1.0);
    }
    
    
    
    if let Some((bgm, se)) = over.sliders {
        if path.contains("/BGMSlider") || path.contains("/SESlider") {
            let value = (if path.contains("/BGMSlider") { bgm } else { se }).clamp(0, 100) as f32 / 100.0;
            match n.name.as_str() {
                "Fill" => rect = Rect { x: parent.x, y: parent.y, w: parent.w * value, h: parent.h },
                "Handle" => {
                    let w = n.xf.size.map_or(38.0, |s| s[0]);
                    let h = parent.h + n.xf.size.map_or(-10.0, |s| s[1]);
                    rect = Rect { x: parent.x + parent.w * value - w / 2.0, y: parent.y + (parent.h - h) / 2.0, w, h };
                }
                _ => {}
            }
        }
    }
    
    
    if let Some(j) = &over.jimaku {
        if n.name == "jimaku" {
            
            let cy = parent.y + j.y.max(54.5 + j.h / 2.0);
            rect = Rect { x: parent.x + ((parent.w - j.w) / 2.0).max(0.0), y: cy - j.h / 2.0, w: j.w, h: j.h };
        } else if n.tmp.is_some() && path.ends_with("/eizo/jimaku") {
            
            rect = Rect { x: parent.x + 30.0, y: parent.y + 12.5, w: (parent.w - 60.0).max(0.0), h: (parent.h - 20.0).max(0.0) };
        }
    }
    let action_hit = n.action_button.as_ref().and_then(|ab| {
        
        
        (ab.action != "-1" && ab.action != "None" && !over.hidden_actions.contains(&ab.action)).then(|| ab.action.clone())
    });
    
    
    if n.scripts.iter().any(|s| s == "ActionButtonInran") {
        hits.push(ActionHit { action: "ending:Lust".into(), rect });
    }
    if n.scripts.iter().any(|s| s == "ActionButtonNeedy") {
        hits.push(ActionHit { action: "ending:Needy".into(), rect });
    }
    
    if n.scripts.iter().any(|s| s == "ActionIdeon") {
        hits.push(ActionHit { action: "ideon:start".into(), rect });
    }
    if n.name == "Scroll View" && over.ending.is_some() && over.lines.is_none() && over.kthread.is_none() {
        if let Some(pk) = &over.ending {
            let start = out.len();
            poke_items(pk, rect, over.bounds, out, hits);
            retain_in_clip(out, start);
        }
    }
    if n.name == "2DScroll View" || (n.name == "Scroll View" && (over.lines.is_some() || over.kthread.is_some())) {
        if let Some(l) = &over.lines {
            
            let area = over.bounds.map_or(rect, |b| intersect(rect, b));
            egosa_items(l, area, over.scroll, out);
        }
        if let Some(k) = &over.kthread {
            keijiban_items(k, rect, path, out);
        }
        if let Some(pk) = &over.poke {
            let start = out.len();
            poke_items(pk, rect, over.bounds, out, hits);
            retain_in_clip(out, start);
        }
    }
    if let (true, Some(v)) = (n.name == "PictureVIew" || n.name == "ChooseFolderView", &over.pics) {
        pic_items(v, rect, out, hits);
    }
    if let (Some(slot), Some(v)) = (over.load_slot.get(&n.id), &over.load) {
        load_day_items(*slot, &v.slots[*slot].0, rect, out, hits);
    }
    if n.name == "Nakami2D" {
        if let Some(j) = &over.jine {
            jine_items(j, rect, parent, out);
        }
    }
    
    
    let interactive = over.win_kind != crate::windows::WinKind::NoInteractive;
    let normal_frame = over.win_kind == crate::windows::WinKind::Normal;
    match n.name.as_str() {
        "Button_Close" if interactive => hits.push(ActionHit { action: "win:close".into(), rect }),
        "Button_Minimize" | "Button_Maximize" if normal_frame => {
            hits.push(ActionHit { action: if n.name == "Button_Minimize" { "win:min".into() } else { "win:max".into() }, rect })
        }
        "MovableGrabber" if normal_frame => {
            
            
            
            hits.insert(0, ActionHit { action: "win:grab".into(), rect });
        }
        
        
        "Header" if normal_frame && (path.starts_with("WindowBase/") || path.starts_with("/WindowBase/") || path.starts_with("WindowBase_Compact/") || path.starts_with("WindowBase_NoInteractive/")) => {
            hits.push(ActionHit { action: "win:grab".into(), rect })
        }
        _ => {}
    }
    
    if over.webcam && n.name == "stream_ame_handspinner" {
        hits.push(ActionHit { action: "ame:nade".into(), rect: nade_hit(rect) });
    }
    if let Some((alpha, level)) = over.chip_hover.get(&n.id) {
        
        hits.push(ActionHit { action: format!("chipstatus:{alpha}:{level}"), rect });
    }
    if let Some(a) = over.hit.get(&n.id) {
        hits.push(ActionHit { action: a.clone(), rect });
    }
    let path = format!("{path}/{}", n.name);
    
    if n.name == "Text Area" {
        out.push(Item { path: path.clone(), rect, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
    }
    let a = alpha * over.alpha.get(&n.id).copied().or_else(|| n.canvas_group.as_ref().map(|g| g.alpha)).unwrap_or(1.0);
    if let Some((id, file)) = &over.ame {
        if *id == n.id {
            let sprite = SpriteRef { png: format!("../tex/{file}"), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
            out.push(Item { path: format!("{path}/ame"), rect, alpha: a, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: false } });
        }
    }
    if let Some(i) = &n.image {
        if i.enabled {
        let sprite = if let Some(f) = over.img_keep.get(&n.id) {
            Some(match &i.sprite {
                Some(base) => SpriteRef { png: f.clone(), ..base.clone() },
                None => SpriteRef { png: f.clone(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 },
            })
        } else {
            match over.img.get(&n.id) {
                Some(f) => Some(SpriteRef { png: f.clone(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }),
                
                None => i.sprite.clone().or_else(|| {
                    (over.solid.contains(&n.id) || path.ends_with("/Header/Icon")).then(solid_sprite)
                }),
            }
        };
            out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Image { sprite, color: over.color.get(&n.id).copied().unwrap_or(i.color), sliced: i.kind == 1 } });
        }
    }
    if let Some(sr) = &n.sprite_renderer {
        if sr.enabled && n.xf.ui {
            
            let sprite = over.img.get(&n.id).map(|f| SpriteRef { png: f.clone(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 })
                .or_else(|| sr.sprite.clone())
                .or_else(|| (sr.color[3] > 0.01).then(|| SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }));
            let rect = if path == "/WindowBase2D/Header/Icon" {
                Rect { x: rect.x - rect.w * 0.5, ..rect }
            } else { rect };
            out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Image { sprite, color: sr.color, sliced: sr.draw_mode == 1 } });
        }
    }
    
    let is_title = n.name == "Title";
    let over_text = over.text.get(&n.id);
    if let Some(t) = &n.text {
        let text = if is_title { title.to_string() } else { over_text.cloned().unwrap_or_else(|| t.text.clone()) }.replace("\\n", "\n");
        if !text.is_empty() {
            
            
            let s = n.xf.scale.unwrap_or([1.0, 1.0]);
            let scale = if s[0] != 1.0 || s[1] != 1.0 { s[1].abs() } else { 1.0 };
            let raw = over.text_size.get(&n.id).copied().unwrap_or(t.size as f32);
            let size = if is_title { (t.size as f32).min(rect.h * 0.6) } else { raw * scale };
            
            let align = if over.raw_text.contains(&n.id) {
                t.align | TEXT_OVERFLOW
            } else if over.no_shrink.contains(&n.id) {
                t.align | TEXT_NO_SHRINK
            } else {
                t.align
            };
            out.push(Item { path: path.clone(), rect, alpha: a, kind: Kind::Text { text, size, color: over.color.get(&n.id).copied().unwrap_or(t.color), align } });
        }
    }
    if let Some(t) = &n.tmp {
        let sys = n.sys.as_deref().and_then(sys_text);
        let text = strip_rich(&if is_title { title.to_string() } else { over_text.cloned().or(sys).unwrap_or_else(|| t.text.clone()) }.replace("\\n", "\n"));
        if !text.is_empty() {
            
            let raw = over.text_size.get(&n.id).copied().unwrap_or(t.size);
            let base = if raw > 90.0 { raw / 10.0 } else { raw };
            let frame_size = frame_title_size(&path, crate::settings::current_lang());
            let size = frame_size.unwrap_or_else(|| if is_title { base.min(rect.h * 0.6) } else { base });
            
            let mut trect = rect;
            if path.contains("/Scroll View/Viewport/Content/") {
                let [l, t0, r, b] = t.margin;
                trect = if rect.h > 1.0 {
                    Rect { x: rect.x + l, y: rect.y + b, w: (rect.w - l - r).max(0.0), h: (rect.h - t0 - b).max(0.0) }
                } else {
                    
                    Rect { x: rect.x + l, y: rect.y - t0, w: (rect.w - l - r).max(0.0), h: rect.h }
                };
            }
            
            
            let mut align = tmp_align(t);
            
            
            if over.text_top.contains(&n.id) {
                
                
                align = ((align & 15) % 3) | (align & !15);
            }
            
            
            if frame_size.is_some() || over.no_shrink.contains(&n.id) {
                align |= TEXT_NO_SHRINK;
            }
            
            let mut size = size;
            if frame_size.is_none() && align & 16 == 0 && trect.w > 4.0 {
                let need = crate::ui::text_width(text.lines().map(str::to_string).collect::<Vec<_>>().iter().map(String::as_str).max_by(|a, b| a.len().cmp(&b.len())).unwrap_or(""), size);
                let need = crate::ui::text_width(&text, size).max(need);
                if need > trect.w { size = (size * trect.w / need).max(13.0); }
            }
            if frame_size.is_none() && trect.w < 4.0 {
                let w = crate::ui::text_width(text.lines().next().unwrap_or(""), size) + 4.0;
                trect.w = trect.w.max(w);
                align &= !16;
            }
            
            
            
            if over.sliders.is_some() && n.name == "Label" && (path.contains("/ResRoot/") || path.contains("/langRoot/")) {
                trect.x = parent.x + 38.0;
                trect.w = (parent.w - 56.0).max(4.0);
                align &= !(16 | TEXT_OVERFLOW | TEXT_NO_SHRINK);
            }
            out.push(Item { path: path.clone(), rect: trect, alpha: a, kind: Kind::Text { text, size, color: over.color.get(&n.id).copied().unwrap_or(t.color), align } });
        }
    }
    
    
    let visible = |c: &Node| (c.active || over.on.contains(&c.id)) && !over.off.contains(&c.id);
    let slots = n.layout.as_ref().filter(|_| !over.no_layout.contains(&n.id)).map(|l| {
        
        
        let stacked = n.children.iter().filter(|c| c.active).count() > 1;
        let sizes: Vec<[f32; 2]> = n.children.iter().filter(|c| c.active).map(|c| {
            let r = layout(&c.xf, rect);
            match over.size.get(&c.id) {
                Some([w, h]) => [*w, *h],
                None => [r.w, if stacked { auto_text_height(c, r.w, over).unwrap_or(r.h) } else { r.h }],
            }
        }).collect();
        layout_slots(l, rect, &sizes)
    });
    let slots = slots.or_else(|| n.grid.as_ref().filter(|_| !over.no_layout.contains(&n.id)).map(|g| grid_slots_scaled(g, rect, n.children.iter().filter(|c| visible(c)).count(), n.xf.scale.unwrap_or([1.0, 1.0]))));
    let grid = n.layout.is_none() && n.grid.is_some();
    let mut slot = 0;
    for c in &n.children {
        let shown = if grid { visible(c) } else { c.active };
        let own = match (&slots, shown) {
            (Some(v), true) => { slot += 1; v.get(slot - 1).copied() }
            _ => None,
        };
        collect_window(c, rect, own, content, title, a, &path, out, hits, over, content_over);
    }
    
    if let (true, Some(j)) = (n.name == "Pihenji_2D", &over.jine) {
        if let Some(t) = &j.input {
            input_panel_items(rect, t, out, hits);
        } else if j.options.is_empty() && !j.stamps_hidden {
            stamp_panel_items(rect, crate::settings::current_lang(), out, hits);
        } else if !j.options.is_empty() {
            jine_motion::options(rect, &j.options, j.options_age, out, hits);
        }
    }
    
    if let (true, Some(v)) = (n.name == "AnimationInputScroll", &over.manual) {
        manual_lines(v, rect, out, hits);
    }
    if let (true, Some(v)) = (n.name == "AnimationCategoryScrollView", &over.manual) {
        manual_categories(v, rect, out, hits);
    }
    if let (true, Some(v)) = (n.name == "AnimationKeyScrollView", &over.manual) {
        manual_keys(v, rect, out, hits);
    }
    if n.name == "Nakami" {
        
        
        
        
        let clip_content = path.starts_with("/WindowBase/")
            || (path.starts_with("/WindowBase2D/") && content.iter().any(has_stencil_mask));
        if !content.is_empty() && clip_content {
            out.push(Item { path: format!("{path}/winclip"), rect, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
        }
        
        let (start, first) = (out.len(), hits.len());
        let src = content_over.resize_source.unwrap_or(rect);
        for c in content {
            collect_window(c, src, None, &[], title, a, &format!("{path}/content"), out, hits, content_over, content_over);
        }
        if content_over.resize_source.is_some() {
            resize::content(&mut out[start..], &mut hits[first..], src, rect);
        }
    }
    
    if let Some(action) = action_hit {
        let mut hit = rect;
        for it in &out[out_start..] {
            if it.path == node_path || it.path.starts_with(&(node_path.clone() + "/")) {
                hit = union_rect(hit, it.rect);
            }
        }
        hits.push(ActionHit { action, rect: hit });
    }
}



pub fn window_draw_list(p: &Prefabs, app: &str, title: &str, rect: Rect) -> Vec<Item> {
    window_layout(p, app, title, rect, &|_| None).0
}




fn graph_overrides(n: &Node, stat: &dyn Fn(i32) -> Option<(i32, i32, String)>, hist: Option<&GraphHistory>, parent_pivot_x: f32, out: &mut Over) {
    let pivot_x = n.xf.pivot.unwrap_or([0.5, 0.5])[0];
    if let Some(g) = &n.graph {
        let balloon = n.children.iter().find(|c| c.name == "balloon");
        let icon = n.children.iter().find(|c| c.name == "Moji").and_then(|m| m.children.iter().find(|c| c.name == "Image"));
        
        
        for id in [&g.label, &g.value, &g.max, &g.diff, &g.topic].into_iter().flatten() {
            out.raw_text.insert(id.clone());
        }
        
        if let (Some(ic), Some(f)) = (icon, status_icon(g.ty)) {
            out.img.insert(ic.id.clone(), f.to_string());
        }
        
        for c in n.children.iter().filter(|c| c.name == "graph") { out.solid.insert(c.id.clone()); }
        for id in &g.bars { out.solid.insert(id.clone()); }

        if let Some(gv) = hist.and_then(|h| h.get(&g.ty)) {
            if let Some(id) = &g.label { out.text.insert(id.clone(), gv.label.clone()); }
            if let Some(id) = &g.value {
                out.text.insert(id.clone(), graph_value_text(gv));
                
                let red = gv.warning(g.ty);
                if red { out.shift.insert(id.clone(), gv.warning_offset()); }
                out.color.insert(id.clone(), if red { [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0] } else { [77.0 / 255.0, 35.0 / 255.0, 207.0 / 255.0, 1.0] });
            }
            
            if let Some(id) = &g.max { out.text.insert(id.clone(), format!("/{}", gv.max)); }
            
            if let Some(ic) = icon {
                out.on.insert(ic.id.clone());
            }
            
            
            
            let follower = g.ty == 2;
            let balloon_on = gv.delta != 0 && gv.since < GRAPH_BALLOON_SECS;
            let diff_on = balloon_on && (follower || gv.since < 1.8);
            let topic_on = !follower && gv.delta != 0 && gv.since >= 1.8 && gv.since < GRAPH_BALLOON_SECS;
            if let Some(b) = balloon {
                if balloon_on {
                    out.on.insert(b.id.clone());
                    
                    
                    out.local_x.insert(b.id.clone(), (graph_balloon_x(gv.since), parent_pivot_x));
                } else {
                    out.off.insert(b.id.clone());
                }
            }
            if let Some(id) = &g.diff {
                let t = if diff_on { graph_delta_text(gv.delta, gv.since) } else { String::new() };
                out.text.insert(id.clone(), t);
            }
            if let Some(id) = &g.topic {
                if topic_on {
                    let text = status_topic(g.ty, gv.value).unwrap_or_default();
                    
                    
                    
                    let chars = text.chars().count().max(1);
                    let fit = (230.0 / chars as f32).min(20.0);
                    out.text_size.insert(id.clone(), fit * 10.0);
                    out.text.insert(id.clone(), text);
                    out.on.insert(id.clone());
                } else {
                    out.off.insert(id.clone());
                }
            }
            
            for (i, id) in g.bars.iter().enumerate() {
                out.bar.insert(id.clone(), gv.history.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0));
            }
        } else if let Some((v, m, label)) = stat(g.ty) {
            
            if let Some(id) = &g.label { out.text.insert(id.clone(), label); }
            if let Some(id) = &g.value {
                out.text.insert(id.clone(), v.to_string());
                let red = match g.ty {
                    3 => v >= 80,
                    4 => v == 0 || v == m,
                    5 => v == 0,
                    _ => false,
                };
                out.color.insert(id.clone(), if red { [231.0 / 255.0, 82.0 / 255.0, 82.0 / 255.0, 1.0] } else { [77.0 / 255.0, 35.0 / 255.0, 207.0 / 255.0, 1.0] });
            }
            if let Some(id) = &g.max { out.text.insert(id.clone(), format!("/{m}")); }
            if let Some(id) = &g.diff { out.text.insert(id.clone(), String::new()); }
            if let Some(b) = balloon { out.off.insert(b.id.clone()); }
            let ratio = if m > 0 { (v as f32 / m as f32).clamp(0.0, 1.0) } else { 0.0 };
            for id in &g.bars { out.bar.insert(id.clone(), ratio); }
        }
    }
    for c in &n.children { graph_overrides(c, stat, hist, pivot_x, out); }
}


pub fn status_icon(ty: i32) -> Option<&'static str> {
    Some(match ty {
        2 => "icon_status_follower.png", 
        3 => "icon_status_stress.png",   
        4 => "icon_status_love.png",     
        5 => "icon_status_yami.png",     
        _ => return None,
    })
}



pub const GRAPH_BARS: usize = 30;
pub const GRAPH_INTERVAL: f32 = 2.0;

pub fn graph_sample_due(timer: &mut f32, elapsed: f32, ending: Option<&str>) -> bool {
    if ending == Some("Ideon") {
        return true;
    }
    *timer += elapsed;
    if *timer < GRAPH_INTERVAL {
        return false;
    }
    *timer = 0.0;
    true
}

const GRAPH_BALLOON_SECS: f32 = 5.8;

impl GraphValue {
    
    pub fn new(value: i32, max: i32, label: String) -> Self {
        Self { value, max, label, history: vec![0.0; GRAPH_BARS], delta: 0, since: GRAPH_BALLOON_SECS, warning_phase: 0.0 }
    }

    fn warning(&self, ty: i32) -> bool {
        match ty {
            3 => self.value >= 80,
            4 => self.value == 0 || self.value == self.max,
            5 => self.value == 0,
            _ => false,
        }
    }

    fn warning_offset(&self) -> (f32, f32) {
        let t = self.warning_phase / 0.2;
        let amplitude = 5.0 * (1.0 - t) * (t * 20.0).min(1.0);
        let angle = t * 10.0 * std::f32::consts::PI;
        ((angle.sin() * amplitude).round(), (angle.cos() * amplitude).round())
    }
}



fn graph_balloon_x(since: f32) -> f32 {
    let progress = ((since - 0.8) / 0.2).clamp(0.0, 1.0);
    (-140.0 + 102.0 * crate::postfx::Ease::OutQuad.eval(progress)).round_ties_even()
}

fn graph_delta_text(delta: i32, since: f32) -> String {
    if since <= 0.0 { return String::new(); }
    let target = format!("{delta:+}");
    if since >= 0.2 { return target; }
    graph_digits(&target, since / 0.2, since)
}

pub fn graph_value_text(gv: &GraphValue) -> String {
    if gv.delta == 0 || gv.since >= 0.8 {
        return gv.value.to_string();
    }
    if gv.since < 0.2 {
        return (gv.value - gv.delta).to_string();
    }
    graph_digits(&gv.value.to_string(), (gv.since - 0.2) / 0.6, gv.since)
}

fn graph_digits(target: &str, progress: f32, since: f32) -> String {
    let shown = (progress * target.len() as f32).floor() as usize;
    let tick = (since * 60.0) as usize;
    target.chars().enumerate().map(|(i, c)| {
        if i < shown || !c.is_ascii_digit() { c } else { (b'0' + ((tick + i * 3) % 10) as u8) as char }
    }).collect()
}




pub fn update_graphs(hist: &mut GraphHistory, get: impl Fn(i32) -> (i32, i32), label: impl Fn(i32) -> String, dt: f32, sample: bool) {
    for ty in [2, 3, 4, 5] {
        let (v, m) = get(ty);
        let label = label(ty);
        let e = hist.entry(ty).or_insert_with(|| GraphValue::new(v, m, label.clone()));
        e.label = label;
        e.max = m;
        if ty == 2 {
            
            
            if v != e.value {
                e.delta = v - e.value;
                e.since = 0.0;
                e.value = v;
            } else if e.delta != 0 {
                e.since += dt;
                if e.since >= GRAPH_BALLOON_SECS { e.delta = 0; }
            }
            continue;
        }
        if v != e.value {
            e.delta = v - e.value;
            e.since = 0.0;
            e.value = v;
        } else if e.delta != 0 {
            e.since += dt;
            if e.since >= GRAPH_BALLOON_SECS { e.delta = 0; }
        }
        if e.warning(ty) {
            e.warning_phase = (e.warning_phase + dt).rem_euclid(0.2);
        }
        if sample {
            let ratio = if m > 0 { (v as f32 / m as f32).clamp(0.0, 1.0) } else { 0.0 };
            e.history.push(ratio);
            if e.history.len() > GRAPH_BARS { e.history.remove(0); }
        }
    }
}


pub fn window_layout(p: &Prefabs, app: &str, title: &str, rect: Rect, stat: &dyn Fn(i32) -> Option<(i32, i32, String)>) -> (Vec<Item>, Vec<ActionHit>) {
    window_layout_ex(p, app, title, rect, stat, None, None, None, None, None)
}



#[derive(Default)]
pub struct Over {
    pub resize_source: Option<Rect>,
    pub text: std::collections::HashMap<String, String>,
    pub on: std::collections::HashSet<String>,
    pub off: std::collections::HashSet<String>,
    pub hit: std::collections::HashMap<String, String>,
    
    
    pub chip_hover: std::collections::HashMap<String, (String, i32)>,
    
    pub color: std::collections::HashMap<String, [f32; 4]>,
    
    pub text_size: std::collections::HashMap<String, f32>,
    
    pub bar: std::collections::HashMap<String, f32>,
    pub shift: std::collections::HashMap<String, (f32, f32)>,
    
    
    
    pub local_x: std::collections::HashMap<String, (f32, f32)>,
    
    pub size: std::collections::HashMap<String, [f32; 2]>,
    pub no_layout: std::collections::HashSet<String>,
    
    pub scroll: f32,
    
    pub bounds: Option<Rect>,
    
    pub ame: Option<(String, String)>,
    
    pub jimaku: Option<JimakuPlate>,
    pub jine: Option<JineData>,
    pub poke: Option<PokeData>,
    
    pub ending: Option<PokeData>,
    pub pics: Option<PicView>,
    pub manual: Option<ManualView>,
    pub load: Option<LoadView>,
    
    pub sliders: Option<(i32, i32)>,
    
    pub load_slot: std::collections::HashMap<String, usize>,
    
    pub lines: Option<Vec<String>>,
    
    pub kthread: Option<KThreadData>,
    
    pub disabled_actions: std::collections::HashSet<String>,
    
    pub hidden_actions: std::collections::HashSet<String>,
    
    pub img: std::collections::HashMap<String, String>,
    
    
    pub img_keep: std::collections::HashMap<String, String>,
    
    pub fill: std::collections::HashSet<String>,
    
    pub webcam: bool,
    
    pub solid: std::collections::HashSet<String>,
    
    
    pub raw_text: std::collections::HashSet<String>,
    
    pub no_shrink: std::collections::HashSet<String>,
    
    pub text_top: std::collections::HashSet<String>,
    
    pub alpha: std::collections::HashMap<String, f32>,
    
    pub win_kind: crate::windows::WinKind,
}


#[derive(Clone, Default)]
pub struct KThreadData {
    pub progress: Option<f32>,
    pub title: String,
    
    pub replies: Vec<(i64, String, String)>,
    
    pub scroll: f32,
}


#[derive(Debug, Clone, Default, PartialEq)]
pub struct PokeTweet {
    pub day: Option<i32>,
    pub text: String,
    pub user: String,
    
    pub icon: String,
    pub image: String,
    pub cmd: String,
    
    pub omote: bool,
    pub rt: i32,
    pub fav: i32,
    
    pub replies: Vec<crate::poketter::ReplyView>,
    
    pub bare: bool,
    
    pub no_date: bool,
}


pub struct PokeData {
    pub tweets: Vec<PokeTweet>,
    pub day: i32,
    pub cell: Node,
    
    pub scroll: f32,
    
    pub extra: usize,
    
    pub clip_bottom: f32,
    
    pub anims: Vec<CellAnim>,
    
    pub loading: Option<String>,
    pub measure: Option<fn(&str, f32) -> f32>,
}

#[derive(Default)]
pub struct PokeView {
    
    pub tweets: Vec<PokeTweet>,
    pub day: i32,
    pub scroll: f32,
    pub extra: usize,
    
    pub clip_bottom: f32,
    
    pub anims: Vec<CellAnim>,
    
    pub loading: Option<String>,
}


pub struct JineData {
    pub stamps_hidden: bool,
    pub msgs: Vec<(bool, String)>,
    pub births: Vec<f64>,
    pub now: f64,
    pub options: Vec<String>,
    pub options_age: f64,
    pub input: Option<String>,
    pub scroll: f32,
    pub read_last: bool,
    pub ame: Node,
    pub pi: Node,
}



pub fn app_button(items: &mut [Item], label: &str, action: &str) -> Option<ActionHit> {
    let rect = items.iter().find(|i| i.path.ends_with("/ActionButton"))?.rect;
    for it in items.iter_mut().filter(|i| i.path.ends_with("/ActionButton/ButtonText")) {
        if let Kind::Text { text, .. } = &mut it.kind {
            *text = label.to_string();
        }
    }
    Some(ActionHit { action: action.to_string(), rect })
}





fn crash_mail_overrides(app: &str, root: &Node, over: &mut Over) {
    let fields: &[(&str, &str)] = match app {
        "CrashMail" => &[("ButtonText", "Event_Ayashii_System001")],
        "CrashNakami" => &[
            ("headerr", "Event_Ayashii_System002"),
            ("honbun", "Event_Ayashii_System003"),
            ("ButtonText", "Event_Ayashii_System004"),
        ],
        _ => return,
    };
    for &(name, id) in fields {
        if let (Some(node), Some(text)) = (find_by_name(root, name), sys_text(id)) {
            over.text.insert(node.id.clone(), text);
        }
    }
}




fn hakkyo_overrides(root: &Node, o: &mut Over) {
    
    if let Some(body) = find_by_name(root, "Body").and_then(|b| b.children.iter().find(|c| c.name == "Text (TMP)")) {
        o.text.insert(body.id.clone(), "Gjhf.".into());
    }
    
    for (name, sys) in [("ConfirmButton", "Dialog_OK"), ("CloseButton", "Dialog_Cancell")] {
        let Some(btn) = find_by_name(root, name) else { continue };
        o.hit.insert(btn.id.clone(), "hakkyo:submit".into());
        if let (Some(label), Some(text)) = (btn.children.iter().find(|c| c.name == "Text (TMP)"), sys_text(sys)) {
            o.text.insert(label.id.clone(), text);
        }
    }
}




fn die_overrides(root: &Node, o: &mut Over) {
    static TEN: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    let notion = crate::stream::talk(TEN.get_or_init(crate::master::ten_comment), "Ending_KowaiInternet_Day3_Title", crate::settings::current_lang())
        .map(str::to_string);
    if let (Some(body), Some(text)) = (find_by_name(root, "Body").and_then(|b| b.children.iter().find(|c| c.name == "Text (TMP)")), notion) {
        o.text.insert(body.id.clone(), text);
    }
    let ok = sys_text("Dialog_OK");
    for name in ["CloseButton", "ConfirmButton"] {
        let Some(btn) = find_by_name(root, name) else { continue };
        o.hit.insert(btn.id.clone(), "die:submit".into());
        if let (Some(label), Some(ok)) = (btn.children.iter().find(|c| c.name == "Text (TMP)"), ok.as_ref()) {
            o.text.insert(label.id.clone(), ok.clone());
        }
    }
}



const EGOSA_GAP: f32 = 18.0;
const EGOSA_TOP: f32 = 35.0;
const EGOSA_SIZE: f32 = 20.0;
const EGOSA_BODY_W: f32 = 566.0;
const EGOSA_TEXT_X: f32 = 60.0;

fn egosa_row_height(text: &str) -> f32 {
    let lines = crate::ui::wrap_px(text, EGOSA_BODY_W, EGOSA_SIZE).len().max(1);
    (lines as f32 * EGOSA_SIZE * 1.25).max(51.0)
}

pub fn egosa_icons(count: usize, roll: &mut dyn FnMut(u32) -> u32) -> Vec<String> {
    let mut icons = (0..count).map(|_| {
        let index = roll(SUTEAKA_ICONS.len() as u32) as usize;
        format!("{}.png", SUTEAKA_ICONS[index])
    }).collect::<Vec<_>>();
    icons.reverse();
    icons
}

pub fn apply_egosa_icons(items: &mut [Item], icons: &[String]) {
    for (item, png) in items.iter_mut().filter(|i| i.path == "list/icon").zip(icons) {
        if let Kind::Image { sprite: Some(sprite), .. } = &mut item.kind {
            sprite.png.clone_from(png);
        }
    }
}

fn egosa_items(lines: &[String], area: Rect, scroll: f32, out: &mut Vec<Item>) {
    out.push(Item { path: "list".into(), rect: area, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
    let mut top = area.y + area.h - EGOSA_TOP + scroll;
    for l in lines {
        let h = egosa_row_height(l);
        
        let icon = SpriteRef { png: suteaka_icon(l), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: "list/icon".into(), rect: Rect { x: area.x, y: top - 51.0, w: 51.0, h: 51.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(icon), color: [1.0; 4], sliced: false } });
        let wrapped = crate::ui::wrap_px(l, EGOSA_BODY_W, EGOSA_SIZE);
        for (i, w) in wrapped.iter().enumerate() {
            out.push(Item { path: "list/text".into(), rect: Rect { x: area.x + EGOSA_TEXT_X, y: top - (i as f32 + 1.0) * EGOSA_SIZE * 1.25, w: EGOSA_BODY_W, h: EGOSA_SIZE * 1.25 }, alpha: 1.0, kind: Kind::Text { text: w.clone(), size: EGOSA_SIZE, color: [0.078431375, 0.011764706, 0.6509804, 1.0], align: 0 } });
        }
        top -= h + EGOSA_GAP;
    }
}


pub fn egosa_content_height(lines: &[String]) -> f32 {
    if lines.is_empty() {
        return EGOSA_TOP;
    }
    lines.iter().map(|l| egosa_row_height(l)).sum::<f32>() + EGOSA_GAP * (lines.len() as f32 - 1.0) + EGOSA_TOP
}




const POKE_CELL_W: f32 = 706.0;


const POKE_TEXT_X: f32 = 63.0;

const POKE_BODY_W: f32 = 624.0;
const POKE_USER_SIZE: f32 = 20.0;
const POKE_BODY_SIZE: f32 = 20.0;
const POKE_LINE_H: f32 = 25.0;

const POKE_REPLY_SIZE: f32 = 18.0;
const POKE_REPLY_LINE_H: f32 = 22.5;

const POKE_REPLY_BODY_COLOR: [f32; 4] = [0.078431375, 0.011764706, 0.6509804, 1.0];
const POKE_REPLY_USER_COLOR: [f32; 4] = [0.068574235, 0.22741362, 0.6320754, 1.0];
const POKE_IMAGE_H: f32 = 354.0;
const POKE_IMAGE_W: f32 = 596.0;
const POKE_PAGE: usize = 50;
const POKE_PAGE_STEP: usize = 10;


pub const POKE_SCROLL_S: f32 = 0.3;

pub const POKE_CELL_FADE_S: f32 = 1.0;

pub const POKE_SPAWN_S: f32 = 1.1;

pub const POKE_REPLY_DELAY_S: f32 = 2.2;


pub const POKE_REPLY_RISE_S: f32 = 0.6;
pub const POKE_REPLY_FADE_S: f32 = 0.3;

pub const POKE_BUZZ_S: f32 = 1.0;




#[derive(Debug, Clone, PartialEq)]
pub struct CellAnim {
    pub age: f32,
    pub reply_ages: Vec<f32>,
}

impl Default for CellAnim {
    fn default() -> Self {
        Self { age: f32::INFINITY, reply_ages: Vec::new() }
    }
}

impl CellAnim {
    
    pub fn at(age: f32, text_len: usize, replies: usize) -> Self {
        Self { age, reply_ages: poke_reply_ages(age, text_len, replies) }
    }
}


fn out_quad(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}



pub fn poke_cell_show(age: f32) -> (f32, f32) {
    (out_quad((age - POKE_SCROLL_S) / POKE_CELL_FADE_S), out_quad(age / POKE_SCROLL_S))
}


pub fn poke_text_len(text: &str) -> usize {
    text.encode_utf16().count()
}

pub fn poke_cell_show_duration(text_len: usize) -> f32 {
    POKE_SCROLL_S + POKE_CELL_FADE_S + text_len as f32 * 0.01
}



pub fn poke_reply_ages(cell_age: f32, text_len: usize, replies: usize) -> Vec<f32> {
    let start = poke_cell_show_duration(text_len) + POKE_REPLY_DELAY_S;
    (0..replies).map(|i| cell_age - start - i as f32 * (POKE_REPLY_RISE_S + POKE_REPLY_FADE_S)).collect()
}


pub fn poke_reply_alpha(age: f32) -> f32 {
    out_quad((age - POKE_REPLY_RISE_S) / POKE_REPLY_FADE_S)
}



pub fn poke_buzz_text(value: i32, age: f32, start: f32, omote: bool) -> String {
    if !omote || value <= 0 || age.is_infinite() {
        return giga_number(value);
    }
    let p = ((age - start) / POKE_BUZZ_S).clamp(0.0, 1.0);
    if p >= 1.0 { return giga_number(value); }
    let mut digits = ((value as f32 * out_quad(p)).round_ties_even() as i32).to_string();
    for pos in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(pos, ',');
    }
    digits
}



#[derive(Debug)]
pub struct PokeQueue<T> {
    pending: std::collections::VecDeque<T>,
    reading_at: f64,
    
    hold_until: f64,
    
    next_at: f64,
}

impl<T> Default for PokeQueue<T> {
    fn default() -> Self {
        Self { pending: Default::default(), reading_at: 0.0, hold_until: 0.0, next_at: 0.0 }
    }
}

impl<T: PartialEq> PokeQueue<T> {
    
    pub fn push(&mut self, item: T, now: f64) {
        if self.pending.is_empty() && self.hold_until <= now {
            self.next_at = self.next_at.max(now + f64::from(POKE_SPAWN_S));
        }
        self.pending.push_back(item);
    }

    pub fn contains(&self, item: &T) -> bool {
        self.pending.contains(item)
    }

    pub fn front(&self) -> Option<&T> {
        self.pending.front()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.reading_at = 0.0;
        self.hold_until = 0.0;
        self.next_at = 0.0;
    }

    
    pub fn resume(&mut self, now: f64) {
        if !self.pending.is_empty() {
            self.next_at = self.next_at.max(now + f64::from(POKE_SPAWN_S));
        }
    }

    
    
    pub fn skip_reading(&mut self, now: f64) -> f32 {
        if now < self.reading_at || now >= self.hold_until { return 0.0; }
        let skipped = (self.hold_until - now) as f32;
        self.hold_until = now;
        self.next_at = now + f64::from(POKE_SPAWN_S);
        skipped
    }

    pub fn tick(&mut self, now: f64, clicked: bool, show: f32) -> Option<T> {
        if self.pending.is_empty() || now < self.hold_until || (!clicked && now < self.next_at) {
            return None;
        }
        let item = self.pending.pop_front()?;
        self.reading_at = now + f64::from(show.min(POKE_SCROLL_S + POKE_CELL_FADE_S));
        self.hold_until = now + f64::from(show);
        self.next_at = self.hold_until + f64::from(POKE_SPAWN_S);
        Some(item)
    }

    
    pub fn loading(&self) -> bool {
        !self.pending.is_empty()
    }
}

type WrapKey = (String, u32, u32, usize);
thread_local! {
    static WRAPS: std::cell::RefCell<std::collections::HashMap<WrapKey, Vec<String>>> = Default::default();
}

pub fn clear_poke_wraps() {
    WRAPS.with(|m| m.borrow_mut().clear());
}

fn poke_wrap(text: &str, width: f32, size: f32, measure: Option<fn(&str, f32) -> f32>) -> Vec<String> {
    let Some(measure) = measure else { return crate::ui::wrap_px(text, width, size) };
    let key = (text.to_owned(), width.to_bits(), size.to_bits(), measure as usize);
    if let Some(lines) = WRAPS.with(|m| m.borrow().get(&key).cloned()) { return lines; }
    let mut out = Vec::new();
    for para in text.lines() {
        let mut line = String::new();
        for segment in crate::emoji::segments(para, crate::emoji::map()) {
            let units: Vec<&str> = match segment {
                crate::emoji::Segment::Text(s) => s.char_indices().map(|(i, c)| &s[i..i + c.len_utf8()]).collect(),
                crate::emoji::Segment::Emoji { text, .. } => vec![text],
            };
            for unit in units {
                if line.is_empty() && unit == " " { continue; }
                let mut candidate = line.clone();
                candidate.push_str(unit);
                if !line.is_empty() && measure(&candidate, size) > width {
                    if let Some(i) = line.rfind(' ') {
                        let rest = line.split_off(i + 1);
                        out.push(line.trim_end().to_string());
                        line = rest;
                        if !line.is_empty() && measure(&format!("{line}{unit}"), size) > width {
                            out.push(std::mem::take(&mut line));
                        }
                    } else {
                        out.push(std::mem::take(&mut line));
                    }
                    if line.is_empty() && unit == " " { continue; }
                }
                line.push_str(unit);
            }
        }
        out.push(line);
    }
    WRAPS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 512 { m.clear(); }
        m.insert(key, out.clone());
    });
    out
}



fn poke_reply_height(reply: &str, user: &str, width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let lines = poke_wrap(reply, width, POKE_REPLY_SIZE, measure).len().max(1);
    let body = lines as f32 * POKE_REPLY_LINE_H + 6.0;
    let user_h = if user.is_empty() || user == "N/A" { 0.0 } else { 24.0 + 6.0 };
    (user_h + body).max(51.0)
}

mod reply_picture;

fn reply_height(reply: &crate::poketter::ReplyView, width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let text = poke_reply_height(&reply.text, &reply.user, width, measure);
    if reply.image.is_empty() { text } else { text + reply_picture::size(&reply.image, width).1 + 6.0 }
}


pub fn poke_cell_height(t: &PokeTweet) -> f32 {
    poke_cell_height_measured(t, POKE_CELL_W + 40.0, None)
}

fn poke_widths(clip_width: f32) -> (f32, f32, f32) {
    let cell = POKE_CELL_W.min((clip_width - 40.0).max(1.0));
    let body = POKE_BODY_W.min((clip_width - 20.0 - POKE_TEXT_X).max(1.0));
    let reply = 566.0f32.min((clip_width - 20.0 - 28.0 - 95.7).max(1.0));
    (cell, body, reply)
}

pub fn poke_cell_height_measured(t: &PokeTweet, clip_width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let (_, body_w, reply_w) = poke_widths(clip_width);
    let bare_w = 566.0f32.min((clip_width - 20.0 - 95.7).max(1.0));
    if t.bare {
        let lines = poke_wrap(&t.text, bare_w, POKE_BODY_SIZE, measure).len().max(1);
        let body = lines as f32 * POKE_LINE_H + 6.0;
        let user = if t.user.is_empty() || t.user == "N/A" { 0.0 } else { 30.0 };
        return (user + body).max(51.0);
    }
    let body_h = poke_wrap(&t.text, body_w, POKE_BODY_SIZE, measure).len() as f32 * POKE_LINE_H;
    let image = if t.image.is_empty() { 0.0 } else { POKE_IMAGE_H + 6.0 };
    let num = POKE_USER_SIZE + 6.0 + body_h + 6.0 + image + 20.0 + 6.0 + 30.0;
    let reps = if t.replies.is_empty() {
        0.0
    } else {
        t.replies.iter().map(|r| reply_height(r, reply_w, measure)).sum::<f32>() + 16.0 * (t.replies.len() as f32 - 1.0)
    };
    num + 12.0 + reps
}


pub fn poke_visible(tweets: &[PokeTweet], extra: usize) -> usize {
    (POKE_PAGE + extra.min(usize::MAX / POKE_PAGE_STEP) * POKE_PAGE_STEP).min(tweets.len())
}


pub fn poke_content_height(tweets: &[PokeTweet], extra: usize) -> f32 {
    poke_content_height_measured(tweets, extra, POKE_CELL_W + 40.0, None)
}

pub fn poke_content_height_measured(tweets: &[PokeTweet], extra: usize, clip_width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let n = poke_visible(tweets, extra);
    if n == 0 {
        return 90.0;
    }
    tweets.iter().take(n).map(|t| poke_cell_height_measured(t, clip_width, measure)).sum::<f32>() + 18.0 * (n as f32 - 1.0) + 35.0 + 55.0
}


fn retain_in_clip(out: &mut Vec<Item>, marker: usize) {
    let c = out[marker].rect;
    let mut i = marker + 1;
    while i < out.len() {
        let r = out[i].rect;
        let outside = r.x >= c.x + c.w || r.x + r.w <= c.x || r.y >= c.y + c.h || r.y + r.h <= c.y;
        if outside {
            out.remove(i);
        } else {
            i += 1;
        }
    }
}


fn intersect(a: Rect, b: Rect) -> Rect {
    let x0 = a.x.max(b.x);
    let y0 = a.y.max(b.y);
    let x1 = (a.x + a.w).min(b.x + b.w);
    let y1 = (a.y + a.h).min(b.y + b.h);
    Rect { x: x0, y: y0, w: (x1 - x0).max(1.0), h: (y1 - y0).max(1.0) }
}





pub fn clip_views(list: &[Item]) -> Vec<(String, Rect)> {
    list.iter().filter(|i| i.path.ends_with("/winclip")).map(|i| (format!("{}/content/", i.path.trim_end_matches("/winclip")), i.rect))
        .chain(list.iter().filter(|i| i.path.ends_with("/winclip")).flat_map(|i| {
            ["jine/stamp", "jine/input", "jine/inputtext", "jine/inputcount", "jine/send", "jine/opt", "jine/latest"]
                .into_iter().map(move |p| (p.to_string(), i.rect))
        }))
        .chain(list.iter().filter(|i| i.path.ends_with("/Scroll View") || i.path.ends_with("/2DScroll View")).map(|i| (format!("{}/Viewport/", i.path), i.rect)))
        .chain(list.iter().filter(|i| i.path.ends_with("/Text Area")).map(|i| (format!("{}/", i.path), i.rect)))
        .chain(list.iter().filter(|i| i.path == "poke").map(|i| ("poke/".to_string(), i.rect)))
        .chain(list.iter().filter(|i| i.path == "list").map(|i| ("list/".to_string(), i.rect)))
        .chain(list.iter().filter(|i| i.path == "jine/clip").flat_map(|i| ["jine/balloon", "jine/tail", "jine/icon", "jine/text", "jine/separator", "jine/stampmsg", "jine/kidoku"].into_iter().map(move |p| (p.to_string(), i.rect))))
        .collect()
}




pub fn clip_px(c: Rect, k: f32, d: f32) -> (i32, i32, i32, i32) {
    clip_px_at(c, k, d, 0.0, 0.0)
}


pub fn clip_px_at(c: Rect, k: f32, d: f32, ox: f32, oy: f32) -> (i32, i32, i32, i32) {
    let x0 = ((ox + c.x * k) * d).floor() as i32;
    let y0 = ((oy + (CANVAS_H - c.y - c.h) * k) * d).floor() as i32;
    let x1 = ((ox + (c.x + c.w) * k) * d).ceil() as i32;
    let y1 = ((oy + (CANVAS_H - c.y) * k) * d).ceil() as i32;
    (x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}


pub fn clip_for<'a>(views: &'a [(String, Rect)], path: &str) -> Option<Rect> {
    views.iter().filter(|(p, _)| path.starts_with(p.as_str())).map(|(_, r)| *r).reduce(visible_overlap)
}

pub fn clip_window_hits(items: &[Item], hits: &mut Vec<ActionHit>) {
    let Some(area) = items.iter().find(|i| i.path.ends_with("/winclip")) else { return };
    hits.retain_mut(|hit| {
        if hit.action.starts_with("win:") { return true; }
        hit.rect = visible_overlap(hit.rect, area.rect);
        hit.rect.w > 0.0 && hit.rect.h > 0.0
    });
}

fn visible_overlap(a: Rect, b: Rect) -> Rect {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    Rect { x, y, w: ((a.x + a.w).min(b.x + b.w) - x).max(0.0), h: ((a.y + a.h).min(b.y + b.h) - y).max(0.0) }
}

fn poke_items(pk: &PokeData, area: Rect, bounds: Option<Rect>, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    
    let mut clip = area;
    if let Some(b) = bounds {
        let x0 = area.x.max(b.x);
        let y0 = area.y.max(b.y);
        let x1 = (area.x + area.w).min(b.x + b.w);
        let y1 = (area.y + area.h).min(b.y + b.h);
        clip = Rect { x: x0, y: y0, w: (x1 - x0).max(1.0), h: (y1 - y0).max(1.0) };
    }
    let inset = pk.clip_bottom.clamp(0.0, (clip.h - 1.0).max(0.0));
    clip = Rect { x: clip.x, y: clip.y + inset, w: clip.w, h: (clip.h - inset).max(1.0) };
    out.push(Item { path: "poke".into(), rect: clip, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
    let spr = |name: &str| find_by_name(&pk.cell, name).and_then(|b| b.sprite_renderer.as_ref()).map(|s| (s.sprite.clone(), s.color));
    let (_icon, icon_color) = spr("Icon").unwrap_or((None, [1.0; 4]));
    let (rt_icon, rt_color) = spr("RTIcon2D").unwrap_or((None, [0.376, 0.898, 0.478, 1.0]));
    let (fav_icon, fav_color) = spr("FavIcon2D").unwrap_or((None, [1.0, 0.984, 0.514, 1.0]));
    let (sen, sen_color) = spr("SenImage_2D").unwrap_or((None, [1.0; 4]));
    let (_, body_color) = find_by_name(&pk.cell, "BodyText2D").and_then(|t| t.tmp.as_ref()).map(|t| (t.text.clone(), t.color)).unwrap_or_default();
    let rt_num_color = find_by_name(&pk.cell, "RTNumber2D").and_then(|t| t.tmp.as_ref()).map(|t| t.color).unwrap_or([0.03, 0.47, 0.11, 1.0]);
    let fav_num_color = find_by_name(&pk.cell, "FavNumber2D").and_then(|t| t.tmp.as_ref()).map(|t| t.color).unwrap_or([0.48, 0.47, 0.09, 1.0]);
    let user_color = find_by_name(&pk.cell, "UserText2D").and_then(|t| t.tmp.as_ref()).map(|t| t.color).unwrap_or([0.07, 0.23, 0.63, 1.0]);
    let left = clip.x + 20.0;
    let (cell_w, body_w, reply_w) = poke_widths(clip.w);
    let bare_w = 566.0f32.min((clip.w - 20.0 - 95.7).max(1.0));
    let x = left + POKE_TEXT_X;
    let user_w = 580.31f32.min((cell_w - POKE_TEXT_X).max(1.0));
    
    let arrow = SpriteRef { png: "image_kusorep_arrow_0.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
    let from = sys_text("From").unwrap_or_else(|| "from".into());
    
    
    let loading_shift = if pk.loading.is_some() { 58.0 } else { 0.0 };
    if let Some(frame) = &pk.loading {
        let spinner = SpriteRef { png: frame.clone(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: "poke/loading".into(), rect: Rect { x: clip.x + (clip.w - 18.0) / 2.0, y: clip.y + clip.h - 49.0 + pk.scroll, w: 18.0, h: 18.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(spinner), color: [1.0; 4], sliced: false } });
    }
    let mut top = clip.y + clip.h - 35.0 - loading_shift + pk.scroll;
    let limit = poke_visible(&pk.tweets, pk.extra);
    for (idx, t) in pk.tweets.iter().take(limit).enumerate() {
        let text = &t.text;
        
        let anim = pk.anims.get(idx);
        let age = anim.map_or(f32::INFINITY, |a| a.age);
        let show_done = poke_cell_show_duration(poke_text_len(text));
        let cell_start = out.len();
        if t.bare {
            let h = poke_cell_height_measured(t, clip.w, pk.measure);
            out.push(Item { path: "poke/reply_arrow".into(), rect: Rect { x: left, y: top - 33.0, w: 25.0, h: 33.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(arrow.clone()), color: [1.0; 4], sliced: false } });
            
            let reply_sprite = Some(SpriteRef { png: if t.icon.is_empty() { suteaka_icon(&format!("{}{}", t.user, text)) } else { t.icon.clone() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
            out.push(Item { path: "poke/reply_icon".into(), rect: Rect { x: left + 34.4, y: top - 51.0, w: 51.0, h: 51.0 }, alpha: 1.0, kind: Kind::Image { sprite: reply_sprite, color: [1.0; 4], sliced: false } });
            let mut ttop = top;
            if !t.user.is_empty() && t.user != "N/A" {
                out.push(Item { path: "poke/reply_user".into(), rect: Rect { x: left + 95.7, y: top - 24.0, w: 550.0, h: 24.0 }, alpha: 1.0, kind: Kind::Text { text: format!("{from} {}", t.user), size: 20.0, color: POKE_REPLY_USER_COLOR, align: 0 } });
                ttop -= 30.0;
            }
            let rl = poke_wrap(text, bare_w, POKE_BODY_SIZE, pk.measure);
            for (j, l) in rl.iter().enumerate() {
                out.push(Item { path: "poke/reply".into(), rect: Rect { x: left + 95.7, y: ttop - (j as f32 + 1.0) * POKE_LINE_H, w: bare_w, h: POKE_LINE_H }, alpha: 1.0, kind: Kind::Text { text: l.clone(), size: POKE_BODY_SIZE, color: POKE_REPLY_BODY_COLOR, align: TEXT_NO_SHRINK } });
            }
            poke_animate_cell(&mut out[cell_start..], top, age);
            top -= h + 18.0;
            continue;
        }
        let lines = poke_wrap(text, body_w, POKE_BODY_SIZE, pk.measure);
        let body_h = lines.len() as f32 * POKE_LINE_H;
        let has_img = !t.image.is_empty();
        let user = if t.user.is_empty() { sys_text("Account_Omote").unwrap_or_default() } else { t.user.clone() };
        
        
        let cho_icon = SpriteRef { png: "icon_cho.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        let ame_icon = SpriteRef { png: "icon_ame.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        let avatar = if !t.icon.is_empty() { Some(SpriteRef { png: t.icon.clone(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }) } else if t.omote { Some(cho_icon) } else { Some(ame_icon) };
        out.push(Item { path: "poke/icon".into(), rect: Rect { x: left, y: top - 51.0, w: 51.0, h: 51.0 }, alpha: 1.0, kind: Kind::Image { sprite: avatar, color: icon_color, sliced: false } });
        out.push(Item { path: "poke/user".into(), rect: Rect { x, y: top - POKE_USER_SIZE, w: user_w, h: POKE_USER_SIZE }, alpha: 1.0, kind: Kind::Text { text: user, size: POKE_USER_SIZE, color: user_color, align: 16 } });
        let body_top = top - 26.0;
        for (i, l) in lines.iter().enumerate() {
            out.push(Item { path: "poke/body".into(), rect: Rect { x, y: body_top - (i as f32 + 1.0) * POKE_LINE_H, w: body_w, h: POKE_LINE_H }, alpha: 1.0, kind: Kind::Text { text: l.clone(), size: POKE_BODY_SIZE, color: body_color, align: TEXT_NO_SHRINK } });
        }
        let mut y = body_top - body_h;
        if has_img {
            y -= 6.0;
            let rect = Rect { x, y: y - POKE_IMAGE_H, w: POKE_IMAGE_W.min(body_w.max(POKE_IMAGE_W)), h: POKE_IMAGE_H };
            let sprite = SpriteRef { png: format!("pics/{}.png", t.image), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
            out.push(Item { path: format!("poke/image{idx}"), rect, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: false } });
            hits.push(ActionHit { action: if t.image == "MV_thumbnail" { "poke:mv".into() } else { format!("poke:img:{}", t.image) }, rect });
            y -= POKE_IMAGE_H;
        }
        y -= 6.0;
        
        out.push(Item { path: "poke/rt_icon".into(), rect: Rect { x, y: y - 20.0, w: 20.0, h: 20.0 }, alpha: 1.0, kind: Kind::Image { sprite: rt_icon.clone(), color: rt_color, sliced: false } });
        out.push(Item { path: "poke/rt".into(), rect: Rect { x: x + 27.4, y: y - 18.0, w: 96.0, h: 16.0 }, alpha: 1.0, kind: Kind::Text { text: poke_buzz_text(t.rt, age, show_done, t.omote), size: 16.0, color: rt_num_color, align: 0 } });
        out.push(Item { path: "poke/fav_icon".into(), rect: Rect { x: x + 213.0, y: y - 20.0, w: 18.0, h: 20.0 }, alpha: 1.0, kind: Kind::Image { sprite: fav_icon.clone(), color: fav_color, sliced: false } });
        out.push(Item { path: "poke/fav".into(), rect: Rect { x: x + 213.0 + 40.83, y: y - 18.0, w: 80.0, h: 16.0 }, alpha: 1.0, kind: Kind::Text { text: poke_buzz_text(t.fav, age, show_done, t.omote), size: 16.0, color: fav_num_color, align: 0 } });
        y -= 20.0 + 6.0;
        
        let day = t.day.unwrap_or(pk.day);
        let date = if day >= 30 { "????".into() } else { let cmd = if t.cmd.is_empty() || t.cmd == "N/A" { String::new() } else { crate::needy_end::odekake_label(&t.cmd, crate::settings::current_lang()) }; format!("{} {}", day_text(day, false), cmd).trim().to_string() };
        if !t.no_date {
            out.push(Item { path: "poke/date".into(), rect: Rect { x, y: y - 30.0, w: 536.6, h: 30.0 }, alpha: 1.0, kind: Kind::Text { text: date, size: 16.0, color: [0.36, 0.37, 0.39, 1.0], align: 0 } });
        }
        y -= 30.0;
        let num = top - y;
        
        let mut cell_h = num + 12.0;
        if !t.replies.is_empty() && age >= show_done {
            cell_h += 16.0 * (t.replies.len() - 1) as f32;
            let mut ry = top - num - 6.0;
            let rx = left + 28.0;
            for (_i, reply) in t.replies.iter().enumerate().rev() {
                let (txt, user, rico) = (&reply.text, &reply.user, &reply.icon);
                let h = reply_height(reply, reply_w, pk.measure);
                
                let reply_age = anim.and_then(|a| a.reply_ages.get(_i)).copied().unwrap_or(f32::INFINITY);
                if reply_age < 0.0 { continue; }
                let rise = h * out_quad(reply_age / POKE_REPLY_RISE_S);
                cell_h += rise;
                let ra = poke_reply_alpha(reply_age);
                if ra <= 0.0 { ry -= rise + 16.0; continue; }
                out.push(Item { path: "poke/reply_arrow".into(), rect: Rect { x: rx, y: ry - 33.0, w: 25.0, h: 33.0 }, alpha: ra, kind: Kind::Image { sprite: Some(arrow.clone()), color: [1.0; 4], sliced: false } });
                
                let rs = Some(SpriteRef { png: if rico.is_empty() { suteaka_icon(&format!("{user}{txt}{_i}")) } else { rico.clone() }, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 });
                out.push(Item { path: "poke/reply_icon".into(), rect: Rect { x: rx + 34.4, y: ry - 51.0, w: 51.0, h: 51.0 }, alpha: ra, kind: Kind::Image { sprite: rs, color: [1.0; 4], sliced: false } });
                let mut ttop = ry;
                if !user.is_empty() && user != "N/A" {
                    out.push(Item { path: "poke/reply_user".into(), rect: Rect { x: rx + 95.7, y: ry - 24.0, w: 550.0, h: 24.0 }, alpha: ra, kind: Kind::Text { text: format!("{from} {user}"), size: 20.0, color: POKE_REPLY_USER_COLOR, align: 0 } });
                    ttop -= 30.0;
                }
                let rl = poke_wrap(txt, reply_w, POKE_REPLY_SIZE, pk.measure);
                for (j, l) in rl.iter().enumerate() {
                    out.push(Item { path: "poke/reply".into(), rect: Rect { x: rx + 95.7, y: ttop - (j as f32 + 1.0) * POKE_REPLY_LINE_H, w: reply_w, h: POKE_REPLY_LINE_H }, alpha: ra, kind: Kind::Text { text: l.clone(), size: POKE_REPLY_SIZE, color: POKE_REPLY_BODY_COLOR, align: TEXT_NO_SHRINK } });
                }
                if !reply.image.is_empty() {
                    let (w, height) = reply_picture::size(&reply.image, reply_w);
                    let rect = Rect { x: rx + 95.7, y: ry - h + 6.0, w, h: height };
                    let sprite = SpriteRef { png: format!("pics/{}.png", reply.image), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                    out.push(Item { path: format!("poke/reply_image{idx}_{_i}"), rect, alpha: ra, kind: Kind::ImageFit { sprite: Some(sprite), color: [1.0; 4] } });
                    if rect.y < clip.y + clip.h && rect.y + rect.h > clip.y && rect.x < clip.x + clip.w && rect.x + rect.w > clip.x {
                        hits.push(ActionHit { action: format!("poke:img:{}", reply.image), rect: intersect(rect, clip) });
                    }
                }
                ry -= h + 16.0;
            }
        }
        if let Some(sprite) = &sen {
            out.push(Item { path: "poke/sen".into(), rect: Rect { x: left, y: top - cell_h, w: (cell_w).max(1.0), h: 2.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite.clone()), color: sen_color, sliced: false } });
        }
        poke_animate_cell(&mut out[cell_start..], top, age);
        top -= cell_h * poke_cell_show(age).1 + 18.0;
    }
}




fn poke_animate_cell(items: &mut [Item], top: f32, age: f32) {
    let (alpha, scale) = poke_cell_show(age);
    if (alpha - 1.0).abs() < 1e-4 && (scale - 1.0).abs() < 1e-4 {
        return;
    }
    for it in items.iter_mut() {
        it.alpha *= alpha;
        if (scale - 1.0).abs() >= 1e-4 {
            it.rect.y = top - (top - it.rect.y) * scale;
            it.rect.h = (it.rect.h * scale).max(0.0);
            if let Kind::Text { size, .. } = &mut it.kind {
                *size *= scale;
            }
        }
    }
}


fn giga_number(n: i32) -> String {
    if n > 1_000_000_000 { format!("{}G", n / 100_000_000) }
    else if n > 1_000_000 { format!("{}M", n / 100_000) }
    else if n > 10_000 { format!("{}K", n / 1_000) }
    else { n.to_string() }
}





fn keijiban_items(k: &KThreadData, area: Rect, path: &str, out: &mut Vec<Item>) {
    const PAD: f32 = 10.0;
    const TITLE_H: f32 = 60.0;
    const GAP: f32 = 12.0;
    const RES_PAD_TOP: f32 = 40.0;
    const RES_GAP: f32 = 20.0;
    const SIZE: f32 = 20.0;
    const LINE_H: f32 = SIZE * 1.25;
    const BODY_X: f32 = 60.0;
    const BODY_W: f32 = 800.0;
    let title_color = [0.90588236, 0.32156864, 0.32156864, 1.0];
    let text_color = [0.3019608, 0.13725491, 0.8117647, 1.0];
    let handle_color = [0.0, 0.49803922, 0.50980395, 1.0];
    let inner_x = area.x + PAD;
    let inner_w = (area.w - PAD * 2.0).max(1.0);
    let base = format!("{path}/Scroll View/Viewport/Content");
    let clean = |s: &str| s.replace("\\n", "\n").replace('\r', "");
    let body_w = BODY_W.min((inner_w - BODY_X).max(1.0));
    
    
    let title = clean(&k.title);
    let title_lines = crate::ui::wrap_px(&title, inner_w, SIZE);
    let mut content_h = PAD + TITLE_H + GAP + RES_PAD_TOP;
    for (_, _, text) in &k.replies {
        content_h += crate::ui::wrap_px(&clean(text), body_w, SIZE).len() as f32 * LINE_H + 34.0 + RES_GAP;
    }
    content_h += PAD - RES_GAP;
    
    let limit = (content_h - area.h).max(0.0);
    let start = k.scroll.clamp(0.0, limit);
    let scroll = start + (limit - start) * k.progress.unwrap_or(0.0).clamp(0.0, 1.0).powi(2);
    out.push(Item { path: "thread/limit".into(), rect: Rect { x: area.x, y: area.y, w: 0.0, h: limit }, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
    
    let title_top = area.y + area.h - PAD + scroll;
    let max_title = (TITLE_H / LINE_H).floor().max(1.0) as usize;
    for (i, line) in title_lines.iter().take(max_title).enumerate() {
        out.push(Item { path: format!("{base}/title/{i}"), rect: Rect { x: inner_x, y: title_top - (i as f32 + 1.0) * LINE_H, w: inner_w, h: LINE_H }, alpha: 1.0, kind: Kind::Text { text: line.clone(), size: SIZE, color: title_color, align: 0 } });
    }
    
    let mut top = title_top - TITLE_H - GAP - RES_PAD_TOP;
    for (no, handle, text) in &k.replies {
        if top < area.y { break; }
        
        out.push(Item { path: format!("{base}/res{no}/no"), rect: Rect { x: inner_x, y: top - 24.0, w: 120.0, h: 24.0 }, alpha: 1.0, kind: Kind::Text { text: format!("{no}："), size: SIZE, color: text_color, align: 0 } });
        out.push(Item { path: format!("{base}/res{no}/handle"), rect: Rect { x: inner_x + BODY_X, y: top - 24.0, w: (inner_w - BODY_X).max(1.0), h: 24.0 }, alpha: 1.0, kind: Kind::Text { text: handle.clone(), size: SIZE, color: handle_color, align: 0 } });
        
        let body = clean(text);
        let body_lines = crate::ui::wrap_px(&body, body_w, SIZE);
        for (i, line) in body_lines.iter().enumerate() {
            out.push(Item { path: format!("{base}/res{no}/line{i}"), rect: Rect { x: inner_x + BODY_X, y: top - 34.0 - (i as f32 + 1.0) * LINE_H, w: body_w, h: LINE_H }, alpha: 1.0, kind: Kind::Text { text: line.clone(), size: SIZE, color: text_color, align: 0 } });
        }
        
        top -= body_lines.len() as f32 * LINE_H + 34.0 + RES_GAP;
    }
}


const STAMPS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/stamps.json"));

pub const USER_STAMPS: [&str; 8] = ["OK", "Saikouka", "Pien", "Waritodoudemoii", "Gomen", "Bujisibou", "Love", "Sorena"];



const JINE_SPACING: f32 = 25.0;
const JINE_MARGIN_TOP: f32 = 20.0;
const JINE_MARGIN_BOTTOM: f32 = 30.0;
const JINE_CONTENT_INSET: f32 = 28.5;

const JINE_TEXT_SIZE: f32 = 24.0;
const JINE_TEXT_COLOR: [f32; 4] = [0.078431375, 0.011764706, 0.6509804, 1.0];

const JINE_AME_BALLOON: [f32; 4] = [0.8039216, 0.9254902, 0.99215686, 1.0];
const JINE_PI_BALLOON: [f32; 4] = [0.29803923, 0.9647059, 0.3254902, 1.0];

const JINE_SEPARATOR: [f32; 4] = [0.8039216, 0.9254902, 0.99215686, 1.0];




pub const JINE_MSG_FADE_SEC: f64 = 0.4;

pub const JINE_SEPARATOR_FADE_SEC: f64 = 0.2;



pub fn jine_msg_fade(separator: bool, age: f64) -> f32 {
    let dur = if separator { JINE_SEPARATOR_FADE_SEC } else { JINE_MSG_FADE_SEC };
    let t = (age.max(0.0) / dur).clamp(0.0, 1.0);
    (1.0 - (1.0 - t) * (1.0 - t)) as f32
}


fn stamp_lang_key(l: crate::stream::Lang) -> &'static str {
    use crate::stream::Lang::*;
    match l { Jp => "jp", En => "en", Cn => "cn", Ko => "ko", Tw => "tw", Vn => "vn", Fr => "fr", It => "it", Ge => "ge", Sp => "sp", Ru => "ru" }
}


fn stamps() -> &'static std::collections::HashMap<String, serde_json::Value> {
    static T: std::sync::OnceLock<std::collections::HashMap<String, serde_json::Value>> = std::sync::OnceLock::new();
    T.get_or_init(|| serde_json::from_str(STAMPS_JSON).unwrap_or_default())
}


pub fn stamp_file_type(ty: &str, lang: crate::stream::Lang) -> Option<String> {
    let v = stamps().get(ty)?;
    [stamp_lang_key(lang), "en", "jp"].iter().find_map(|k| v.get(*k).and_then(|x| x.as_str())).map(str::to_string)
}


pub fn stamp_file(i: usize, lang: crate::stream::Lang) -> Option<String> {
    stamp_file_type(USER_STAMPS.get(i)?, lang)
}


fn stamp_panel_items(panel: Rect, lang: crate::stream::Lang, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    out.push(Item { path: "jine/panel".into(), rect: panel, alpha: 1.0, kind: Kind::Image { sprite: Some(SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }), color: [0.67058825, 0.61960787, 0.84705883, 1.0], sliced: false } });
    let (cell, gap, cols) = (112.0f32, 8.0f32, 4usize);
    let total = USER_STAMPS.len();
    let row_w = cols.min(total) as f32 * cell + (cols.min(total) as f32 - 1.0) * gap;
    let x0 = panel.x + (panel.w - row_w) / 2.0;
    for i in 0..total {
        let Some(file) = stamp_file(i, lang) else { continue };
        let (col, row) = (i % cols, i / cols);
        let rect = Rect { x: x0 + col as f32 * (cell + gap), y: panel.y + panel.h - (row as f32 + 1.0) * cell - row as f32 * gap, w: cell, h: cell };
        let sprite = SpriteRef { png: file, rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: format!("jine/stamp{i}"), rect, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: false } });
        hits.push(ActionHit { action: format!("jine:stamp:{i}"), rect });
    }
}



fn input_panel_items(panel: Rect, t: &str, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let box_r = Rect { x: panel.x + 2.0, y: panel.y + 4.0, w: (panel.w - 4.0).max(10.0), h: (panel.h - 8.0).max(10.0) };
    let pill = SpriteRef { png: "JINE_date.png".into(), rect: None, border: [7.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
    out.push(Item { path: "jine/input".into(), rect: box_r, alpha: 1.0, kind: Kind::Image { sprite: Some(pill), color: [1.0; 4], sliced: true } });
    let max_w = (box_r.w - 24.0).max(40.0);
    let mut lines = crate::ui::wrap_px(t, max_w, JINE_TEXT_SIZE);
    if lines.is_empty() { lines.push(String::new()); }
    let max_lines = (((box_r.h - 16.0) / (JINE_TEXT_SIZE * 1.35)).floor() as usize).max(1);
    if lines.len() > max_lines { lines.drain(0..lines.len() - max_lines); }
    if let Some(last) = lines.last_mut() { last.push('_'); } else { lines.push("_".into()); }
    let line_h = JINE_TEXT_SIZE * 1.35;
    let text_top = box_r.y + box_r.h - 8.0;
    for (i, l) in lines.iter().enumerate() {
        out.push(Item { path: "jine/inputtext".into(), rect: Rect { x: box_r.x + 12.0, y: text_top - (i as f32 + 1.0) * line_h, w: max_w, h: line_h }, alpha: 1.0, kind: Kind::Text { text: l.clone(), size: JINE_TEXT_SIZE, color: [0.19607843, 0.19607843, 0.19607843, 1.0], align: 0 } });
    }
    out.push(Item { path: "jine/inputcount".into(), rect: Rect { x: box_r.x + box_r.w - 210.0, y: box_r.y + 10.0, w: 196.0, h: 20.0 }, alpha: 1.0, kind: Kind::Text { text: format!("{} / 100  Enter", t.chars().count()), size: 16.0, color: [0.45, 0.45, 0.45, 1.0], align: 2 } });
    let send = Rect { x: box_r.x + box_r.w - 106.0, y: panel.y + 8.0, w: 40.0, h: (panel.h - 16.0).max(20.0) };
    out.push(Item { path: "jine/send".into(), rect: send, alpha: 1.0, kind: Kind::Text { text: "▲".into(), size: 16.0, color: [0.3019608, 0.13725491, 0.8117647, 1.0], align: 4 } });
    hits.push(ActionHit { action: "input:focus".into(), rect: box_r });
    hits.push(ActionHit { action: "jine:send".into(), rect: send });
}



fn options_panel_items(panel: Rect, options: &[String], out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let line_h = JINE_TEXT_SIZE * 1.35;
    let right = panel.x + panel.w - 20.0;
    let mut top = panel.y + panel.h - 2.0;
    let pill = SpriteRef { png: "JINE_date.png".into(), rect: None, border: [7.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
    for (i, o) in options.iter().enumerate() {
        let o = if let Some(v) = o.strip_prefix("\u{1}line:") { jine_line_text(v) } else { o.clone() };
        let lines = crate::ui::wrap_px(&strip_rich(&o), 420.0, JINE_TEXT_SIZE);
        let lines = if lines.is_empty() { vec![String::new()] } else { lines };
        let widest = lines.iter().map(|l| crate::ui::text_width(l, JINE_TEXT_SIZE)).fold(0.0, f32::max);
        let w = (widest + 30.0).clamp(70.0, 450.0);
        
        let h = lines.len() as f32 * line_h + 16.0;
        if top - h < panel.y - 2.0 {
            break;
        }
        let rect = Rect { x: right - w, y: top - h, w, h };
        out.push(Item { path: format!("jine/opt{i}"), rect, alpha: 1.0, kind: Kind::Image { sprite: Some(pill.clone()), color: JINE_PI_BALLOON, sliced: true } });
        
        let block_top = top - ((h - lines.len() as f32 * line_h) / 2.0);
        for (li, l) in lines.iter().enumerate() {
            let ly = block_top - (li as f32 + 1.0) * line_h;
            out.push(Item { path: "jine/opttext".into(), rect: Rect { x: rect.x + 15.0, y: ly, w: w - 30.0, h: line_h }, alpha: 1.0, kind: Kind::Text { text: l.clone(), size: JINE_TEXT_SIZE, color: JINE_TEXT_COLOR, align: 0 } });
        }
        hits.push(ActionHit { action: format!("jine:opt:{i}"), rect });
        top -= h + 2.0;
    }
}


enum JineMsg<'a> {
    Stamp(&'a str),
    Day(i32),
    Part(i32),
    Separator(String),
    Text { ame: bool, text: std::borrow::Cow<'a, str> },
}

fn parse_jine_msg(from_ame: bool, raw: &str) -> JineMsg<'_> {
    if let Some(v) = raw.strip_prefix("\u{1}stamp:") {
        return JineMsg::Stamp(v);
    }
    if let Some(v) = raw.strip_prefix("\u{1}day:") {
        return JineMsg::Day(v.parse().unwrap_or(0));
    }
    if let Some(v) = raw.strip_prefix("\u{1}part:") {
        return JineMsg::Part(v.parse().unwrap_or(-1));
    }
    if let Some(v) = raw.strip_prefix("\u{1}sep:") {
        return JineMsg::Separator(strip_rich(v));
    }
    if let Some(v) = raw.strip_prefix("\u{1}sepline:") {
        return JineMsg::Separator(strip_rich(&jine_line_text(v)));
    }
    
    
    if let Some(v) = raw.strip_prefix("\u{1}line:") {
        return JineMsg::Text { ame: from_ame, text: std::borrow::Cow::Owned(jine_line_text(v)) };
    }
    JineMsg::Text { ame: from_ame, text: std::borrow::Cow::Borrowed(raw) }
}


fn jine_line_table() -> &'static crate::master::Table {
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    T.get_or_init(crate::master::line)
}



fn jine_line_text(id: &str) -> String {
    jine_line_text_lang(id, crate::settings::current_lang())
}


pub fn jine_line_text_lang(id: &str, lang: crate::stream::Lang) -> String {
    jine_line_table().find(id).map(|r| crate::stream::body(r, lang).to_string()).unwrap_or_default()
}


fn jine_part_text(part: i32) -> String {
    match part {
        -1 => "---".into(),
        0..=3 => sys_text(&format!("System_Daypart{part}")).unwrap_or_default(),
        _ => sys_text("System_Daypart3").unwrap_or_default(),
    }
}


struct JineCell<'a> {
    kind: JineMsg<'a>,
    lines: Vec<String>,
    w: f32,
    h: f32,
    cell_h: f32,
    size: f32,
}

fn jine_cell<'a>(from_ame: bool, raw: &'a str, content_w: f32) -> JineCell<'a> {
    let kind = parse_jine_msg(from_ame, raw);
    match &kind {
        JineMsg::Stamp(_) => JineCell { kind, lines: vec![], w: 112.0, h: 112.0, cell_h: 112.0, size: 0.0 },
        JineMsg::Day(d) => {
            let text = day_text(*d, false);
            let w = (crate::ui::text_width(&text, 16.0) + 24.0).clamp(160.0, 450.0);
            JineCell { kind, lines: vec![text], w, h: 24.0, cell_h: 40.0, size: 16.0 }
        }
        JineMsg::Part(p) => {
            let text = jine_part_text(*p);
            let w = (crate::ui::text_width(&text, 16.0) + 24.0).clamp(160.0, 450.0);
            JineCell { kind, lines: vec![text], w, h: 20.0, cell_h: 20.0, size: 16.0 }
        }
        JineMsg::Separator(text) => {
            let lines = crate::ui::wrap_px(text, 420.0, 16.0);
            let widest = lines.iter().map(|l| crate::ui::text_width(l, 16.0)).fold(0.0, f32::max);
            let w = (widest + 24.0).clamp(160.0, 450.0);
            let h = (lines.len() as f32 * 16.0 * 1.3 + 8.0).max(20.0);
            JineCell { kind, lines, w, h, cell_h: 20.0f32.max(h), size: 16.0 }
        }
        JineMsg::Text { ame, text } => {
            
            
            let max_w = 450.0f32.min(content_w.max(80.0));
            let lines = crate::ui::wrap_px(&strip_rich(text), (max_w - 30.0).max(40.0), JINE_TEXT_SIZE);
            let lines = if lines.is_empty() { vec![String::new()] } else { lines };
            let widest = lines.iter().map(|l| crate::ui::text_width(l, JINE_TEXT_SIZE)).fold(0.0, f32::max);
            let w = (widest + 30.0).clamp(70.0, max_w);
            let line_h = JINE_TEXT_SIZE * 1.35;
            
            let h = lines.len() as f32 * line_h + if *ame { 16.0 } else { 11.0 };
            let cell_h = if *ame { h.max(50.0) } else { h };
            JineCell { kind, lines, w, h, cell_h, size: JINE_TEXT_SIZE }
        }
    }
}


struct JineHeights {
    lang: crate::stream::Lang,
    width: f32,
    rows: Vec<((bool, String), f32)>,
}

impl JineHeights {
    fn update(&mut self, msgs: &[(bool, String)]) -> f32 {
        let shared = self.rows.iter().zip(msgs).take_while(|((old, _), msg)| old == *msg).count();
        self.rows.truncate(shared);
        let mut total = self.rows.last().map_or(JINE_MARGIN_TOP + JINE_MARGIN_BOTTOM, |r| r.1);
        for msg in &msgs[shared..] {
            if !self.rows.is_empty() { total += JINE_SPACING; }
            total += jine_cell(msg.0, &msg.1, self.width).cell_h;
            self.rows.push((msg.clone(), total));
        }
        total
    }
}

pub fn jine_content_height(msgs: &[(bool, String)], area_w: f32) -> f32 {
    thread_local! {
        static HEIGHTS: std::cell::RefCell<Vec<JineHeights>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let width = (area_w - 2.0 * JINE_CONTENT_INSET).clamp(80.0, 450.0);
    let lang = crate::settings::current_lang();
    HEIGHTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(layout) = cache.iter_mut().find(|c| c.width == width && c.lang == lang) {
            return layout.update(msgs);
        }
        if cache.len() == 2 { cache.remove(0); }
        let mut layout = JineHeights { lang, width, rows: Vec::new() };
        let height = layout.update(msgs);
        cache.push(layout);
        height
    })
}


pub fn jine_scroll_limit(msgs: &[(bool, String)], area_w: f32, area_h: f32) -> f32 {
    (jine_content_height(msgs, area_w) - area_h).max(0.0)
}

fn jine_items(j: &JineData, area: Rect, bounds: Rect, out: &mut Vec<Item>) {
    
    
    let view = intersect(area, bounds);
    let top = view.y + view.h;
    
    out.push(Item {
        path: "jine/clip".into(),
        rect: view,
        alpha: 0.0,
        kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false },
    });
    let content_w = (area.w - 2.0 * JINE_CONTENT_INSET).max(80.0);
    let content_x = area.x + JINE_CONTENT_INSET;
    let content_right = content_x + content_w;
    let total = jine_content_height(&j.msgs, area.w);
    let limit = (total - area.h).max(0.0);
    
    let top_shift = (area.h - total).max(0.0);
    let scroll = j.scroll.clamp(0.0, limit);
    let sprite_of = |n: &Node, name: &str| find_by_name(n, name).and_then(|b| b.sprite_renderer.as_ref()).map(|s| (s.sprite.clone(), s.color));
    let tail_of = |n: &Node| sprite_of(n, "Tail_2D");
    let balloon = |ame: bool| sprite_of(if ame { &j.ame } else { &j.pi }, "Balloon_2D");
    let mut y = area.y + JINE_MARGIN_BOTTOM - scroll + top_shift;
    for (idx, (from_ame, raw)) in j.msgs.iter().enumerate().rev() {
        let cell = jine_cell(*from_ame, raw, content_w);
        let ch = cell.cell_h;
        if y + ch <= area.y {
            
            y += ch + JINE_SPACING;
            continue;
        }
        if y >= top {
            
            break;
        }
        let cell_top = y + ch;
        let fade = j.births.get(idx).map_or(1.0, |&born| {
            jine_msg_fade(matches!(&cell.kind, JineMsg::Day(_) | JineMsg::Part(_)), j.now - born)
        });
        match &cell.kind {
            JineMsg::Stamp(file) => {
                let h = cell.h;
                let x = if *from_ame { content_x + 58.0 } else { content_right - cell.w };
                let sprite = SpriteRef { png: file.to_string(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                out.push(Item { path: "jine/stampmsg".into(), rect: Rect { x, y: cell_top - h, w: h, h }, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: false } });
            }
            JineMsg::Day(_) | JineMsg::Part(_) | JineMsg::Separator(_) => {
                let bx = content_x + (content_w - cell.w) / 2.0;
                let by = cell_top - cell.h;
                let pill = SpriteRef { png: "JINE_date.png".into(), rect: None, border: [7.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                out.push(Item { path: "jine/separator".into(), rect: Rect { x: bx, y: by, w: cell.w, h: cell.h }, alpha: fade, kind: Kind::Image { sprite: Some(pill), color: JINE_SEPARATOR, sliced: true } });
                let line_h = cell.size * 1.35;
                let block_top = by + (cell.h + cell.lines.len() as f32 * line_h) / 2.0;
                for (i, l) in cell.lines.iter().enumerate() {
                    out.push(Item { path: "jine/separatortext".into(), rect: Rect { x: bx + 6.0, y: block_top - (i as f32 + 1.0) * line_h, w: cell.w - 12.0, h: line_h }, alpha: fade, kind: Kind::Text { text: l.clone(), size: cell.size, color: JINE_TEXT_COLOR, align: 1 } });
                }
            }
            JineMsg::Text { ame, .. } => {
                let bx = if *ame { content_x + 58.0 } else { content_right - cell.w };
                let by = cell_top - cell.h;
                let (sprite, color) = balloon(*ame).unwrap_or_else(|| {
                    let s = SpriteRef { png: "JINE_date.png".into(), rect: None, border: [7.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                    (Some(s), if *ame { JINE_AME_BALLOON } else { JINE_PI_BALLOON })
                });
                out.push(Item { path: "jine/balloon".into(), rect: Rect { x: bx, y: by, w: cell.w, h: cell.h }, alpha: fade, kind: Kind::Image { sprite, color, sliced: true } });
                if let Some((sprite, c)) = tail_of(if *ame { &j.ame } else { &j.pi }) {
                    let tail = if *ame {
                        Rect { x: bx - 7.69, y: cell_top - 24.0, w: 8.0, h: 24.0 }
                    } else {
                        Rect { x: bx + cell.w, y: cell_top - 24.0, w: 8.0, h: 24.0 }
                    };
                    out.push(Item { path: "jine/tail".into(), rect: tail, alpha: fade, kind: Kind::Image { sprite, color: c, sliced: false } });
                }
                let line_h = cell.size * 1.35;
                let block_top = if *ame { by + cell.h - 8.0 } else { by + (cell.h + cell.lines.len() as f32 * line_h) / 2.0 };
                for (i, l) in cell.lines.iter().enumerate() {
                    out.push(Item { path: "jine/text".into(), rect: Rect { x: bx + 15.0, y: block_top - (i as f32 + 1.0) * line_h, w: (cell.w - 30.0).max(10.0), h: line_h }, alpha: fade, kind: Kind::Text { text: l.clone(), size: cell.size, color: JINE_TEXT_COLOR, align: 0 } });
                }
            }
        }
        if matches!(cell.kind, JineMsg::Text { .. } | JineMsg::Stamp(_)) {
            if *from_ame {
                if let Some((sprite, c)) = sprite_of(&j.ame, "Icon2D") {
                    out.push(Item { path: "jine/icon".into(), rect: Rect { x: content_x, y: cell_top - 50.0, w: 50.0, h: 50.0 }, alpha: fade, kind: Kind::Image { sprite, color: c, sliced: false } });
                }
            } else if idx + 1 < j.msgs.len() || j.read_last {
                if let Some(t) = sys_text("JINE_Kidoku") {
                    out.push(Item { path: "jine/kidoku".into(), rect: Rect { x: content_right - cell.w, y: y - 20.0, w: 40.0, h: 16.0 }, alpha: 1.0, kind: Kind::Text { text: t, size: 16.0, color: [1.0; 4], align: 0 } });
                }
            }
        }
        y += ch + JINE_SPACING;
    }
    
}


#[derive(Default)]
pub struct JineView {
    pub show_latest: bool,
    pub stamps_hidden: bool,
    
    
    pub msgs: Vec<(bool, String)>,
    
    
    pub births: Vec<f64>,
    
    pub now: f64,
    
    pub options: Vec<String>,
    pub options_age: f64,
    
    pub input: Option<String>,
    
    pub scroll: f32,
    
    pub read_last: bool,
}

pub struct StreamView {
    pub title: String,
    pub detail: String,
    pub anti: Option<String>,
    pub speed_tint: f32,
    
    pub jimaku: String,
    
    pub jimaku_plate: Option<JimakuPlate>,
    
    pub comments: Vec<StreamComment>,
    
    pub read_comments: Vec<StreamComment>,
    
    pub hover: Option<u32>,
    pub deletion_tints: std::collections::HashMap<u32, [f32; 4]>,
    
    
    pub scroll: f32,
    
    pub ame_frame: Option<String>,
    
    pub bg: Option<&'static str>,
    
    pub no_chair: bool,
    
    pub speed: i32,
    pub speed_locked: bool,
    
    pub paused: bool,
    
    pub start_read: bool,
    pub uncontrollable: bool,
    
    pub progress: f32,
    
    pub end_card: bool,
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JimakuPlate {
    pub w: f32,
    pub h: f32,
    
    pub y: f32,
}


#[derive(Debug, Clone, PartialEq)]
pub struct StreamComment {
    pub id: u32,
    pub text: String,
    
    pub clickable: bool,
    
    pub pickable: bool,
    
    pub bg: Option<[f32; 4]>,
    pub height: f32,
    
    
    #[doc(hidden)]
    pub deleted: bool,
}


pub fn jimaku_display(text: &str) -> String {
    strip_rich(&text.replace("\\n", "\n"))
}


pub const JIMAKU_TEXT_W: f32 = 636.0;



pub fn wrap_measure(text: &str, max_px: f32, size: f32, measure: &dyn Fn(&str, f32) -> f32) -> Vec<String> {
    let out = crate::emoji::wrap_text(text, max_px, &|s| measure(s, size));
    if out.is_empty() { vec![String::new()] } else { out }
}



pub fn jimaku_plate_from(lines: &[String], measure: &dyn Fn(&str, f32) -> f32) -> JimakuPlate {
    let n = lines.len().max(1);
    let widest = lines.iter().map(|l| measure(l, 24.0)).fold(0.0, f32::max);
    
    let line_h = 24.0 * 1.25;
    
    let y = if n == 6 { 115.0 } else if n == 5 { 95.0 } else if n == 4 { 75.0 } else { 55.0 };
    JimakuPlate { w: (widest + 60.0).clamp(460.0, JIMAKU_TEXT_W + 60.0), h: n as f32 * line_h + 20.0, y }
}


pub fn jimaku_layout(text: &str, measure: &dyn Fn(&str, f32) -> f32) -> (Vec<String>, JimakuPlate) {
    let lines = wrap_measure(&jimaku_display(text), JIMAKU_TEXT_W, 24.0, measure);
    let plate = jimaku_plate_from(&lines, measure);
    (lines, plate)
}



fn stream_overrides(root: &Node, v: &StreamView, o: &mut Over) {
    if let (Some(balloon), Some(text)) = (find_by_name(root, "anti"), &v.anti) {
        o.on.insert(balloon.id.clone());
        o.solid.insert(balloon.id.clone());
        if let Some(label) = balloon.children.iter().find(|c| c.tmp.is_some()) {
            let measure = crate::ui::text_width;
            let lines = wrap_measure(text, 520.0, 24.0, &measure);
            let width = lines.iter().map(|line| measure(line, 24.0)).fold(0.0, f32::max);
            let label_width = (width + 20.0).max(176.0);
            let label_height = (30.0 * lines.len() as f32).max(51.0);
            let width = label_width + 131.0;
            let prefab_width = balloon.xf.size.map_or(width, |size| size[0]);
            o.shift.insert(balloon.id.clone(), ((prefab_width - width) / 2.0, 0.0));
            o.size.insert(balloon.id.clone(), [width, (label_height + 20.0).max(91.0)]);
            o.size.insert(label.id.clone(), [label_width, label_height]);
            o.text.insert(label.id.clone(), lines.join("\n"));
        }
    }
    if let (Some(area), Some(f)) = (find_by_name(root, "tenArea"), &v.ame_frame) {
        o.ame = Some((area.id.clone(), f.clone()));
    }
    
    if let (Some(bg), Some(file)) = (find_by_name(root, "tenBg"), v.bg) {
        o.img.insert(bg.id.clone(), file.to_string());
    }
    if !v.no_chair {
        if let Some(nc) = find_by_name(root, "nochair") { o.off.insert(nc.id.clone()); }
    }
    if v.end_card {
        
        if let Some(n) = find_by_name(root, "EndCard") { o.on.insert(n.id.clone()); }
        if let Some(a) = find_by_name(root, "tenArea") { o.off.insert(a.id.clone()); }
    }
    
    if let Some(b) = find_by_name(root, "Button") {
        if v.speed_locked { o.off.insert(b.id.clone()); }
        else { o.hit.insert(b.id.clone(), "live:speed".into()); }
        if let Some(image) = b.image.as_ref().filter(|_| v.speed_tint > 0.0) {
            let mut color = image.color;
            color[1] *= 1.0 - 0.2 * v.speed_tint;
            color[2] *= 1.0 - 0.2 * v.speed_tint;
            o.color.insert(b.id.clone(), color);
        }
    }
    if let Some(s) = find_by_name(root, "'SkipButton '") {
        if v.speed_locked { o.off.insert(s.id.clone()); }
        else { o.hit.insert(s.id.clone(), "live:skip".into()); }
    }
    if let Some(b) = find_by_name(root, "Button").filter(|b| b.children.iter().any(|c| c.name.starts_with("Text"))) {
        let label = if v.paused {
            sys_text("System_ChoosingComment")
        } else {
            sys_text(match v.speed {
                1 => "HaishinSpeed_2",
                0 | 3 => "HaishinSpeed_1",
                _ => "HaishinSpeed_3",
            })
        };
        if let (Some(t), Some(txt)) = (b.children.iter().find(|c| c.name.starts_with("Text")), label) { o.text.insert(t.id.clone(), txt); }
    }
    
    if let Some(l) = find_by_name(root, "commentLabel") {
        if let Some(t) = sys_text(if v.uncontrollable {
            "Sysyem_NotReadComment"
        } else if v.start_read {
            "Sysyem_StartRead"
        } else {
            "Sysyem_ReadComment"
        }) { o.text.insert(l.id.clone(), t); }
    }
    if v.uncontrollable {
        if let Some(y) = find_by_name(root, "YomucommentParent") { o.off.insert(y.id.clone()); }
    }
    for (name, text) in [("HaisinTitle", &v.title), ("HaisinDetail", &v.detail)] {
        if let Some(n) = find_by_name(root, name) { o.text.insert(n.id.clone(), text.clone()); }
    }
    
    if let Some(slider) = find_by_name(root, "Slider") {
        let ew = find_by_name(root, "eizo").and_then(|e| e.xf.size).map_or(696.0, |s| s[0]);
        let ss = slider.xf.size.unwrap_or([-40.0, 4.0]);
        let sw = ew + ss[0];
        let track_h = ss[1] * 0.5;
        if let Some(bg) = slider.children.iter().find(|c| c.name == "Background") {
            o.solid.insert(bg.id.clone());
            o.size.insert(bg.id.clone(), [sw, track_h]);
        }
        if let Some(fill) = find_by_name(slider, "Fill") {
            let area_w = find_by_name(slider, "Fill Area").and_then(|a| a.xf.size).map_or(sw - 20.0, |s| sw + s[0]);
            let base = fill.xf.size.map_or([10.0, 0.0], |s| s);
            o.solid.insert(fill.id.clone());
            o.size.insert(fill.id.clone(), [v.progress.clamp(0.0, 1.0) * area_w, track_h]);
            
            o.shift.insert(fill.id.clone(), (base[0] * 0.5, 0.0));
        }
    }
    if let Some(j) = find_by_name(root, "jimaku") {
        
        o.solid.insert(j.id.clone());
        
        if let Some(t) = j.children.iter().find(|c| c.name.starts_with("Text")) { o.text.insert(t.id.clone(), v.jimaku.clone()); }
        match v.jimaku_plate {
            Some(plate) if !v.jimaku.is_empty() => o.jimaku = Some(plate),
            _ => { o.off.insert(j.id.clone()); }
        }
    }
    
    
    
    
    
    if let Some(sv) = find_by_name(root, "Scroll View") {
        o.solid.insert(sv.id.clone());
        o.color.insert(sv.id.clone(), crate::live::read_panel_background(v.uncontrollable, v.start_read));
        o.hit.insert(sv.id.clone(), "live:scroll".into());
    }
    if let Some(parent) = find_by_name(root, "CommentParent") {
        let view_h = find_by_name(root, "Scroll View").and_then(|s| s.xf.size).map_or(STREAM_COMMENT_VIEW_H, |s| s[1]);
        
        let oldest = v.comments.len().saturating_sub(parent.children.len());
        let all = &v.comments[oldest..];
        let content: f32 = all.iter().map(|c| c.height).sum();
        let scroll = v.scroll.clamp(0.0, (content - view_h).max(0.0));
        
        let mut total = 0.0f32;
        let mut first = all.len();
        for c in all.iter().rev() {
            if !all.is_empty() && total >= view_h + scroll {
                break;
            }
            let prev = total;
            total += c.height;
            first -= 1;
            
            
            if scroll <= 0.01 && prev + c.height > view_h + 0.01 {
                total = prev;
                first += 1;
                break;
            }
        }
        let mut top = total - view_h - scroll;
        for (i, slot) in parent.children.iter().enumerate() {
            match all.get(first + i) {
                Some(c) if c.deleted && !v.deletion_tints.contains_key(&c.id) => {
                    
                    o.off.insert(slot.id.clone());
                    top -= c.height;
                }
                Some(c) => {
                    let sz = slot.xf.size.unwrap_or([380.0, 46.0]);
                    let pos = slot.xf.pos.unwrap_or([0.0, 0.0]);
                    let pivot = slot.xf.pivot.unwrap_or([0.5, 0.5]);
                    let prefab_top = pos[1] + (1.0 - pivot[1]) * sz[1];
                    o.on.insert(slot.id.clone());
                    o.shift.insert(slot.id.clone(), (0.0, top - prefab_top));
                    o.size.insert(slot.id.clone(), [sz[0], c.height]);
                    
                    
                    if let Some(bg) = c.bg {
                        o.solid.insert(slot.id.clone());
                        o.color.insert(slot.id.clone(), bg);
                    }
                    let hovered = v.hover == Some(c.id);
                    for ch in &slot.children {
                        if ch.name == "Text" {
                            o.text.insert(ch.id.clone(), c.text.clone());
                            if let Some(tint) = v.deletion_tints.get(&c.id) {
                                let mut color = ch.tmp.as_ref().map_or([1.0; 4], |t| t.color);
                                for (channel, factor) in color.iter_mut().zip(tint) { *channel *= factor; }
                                o.color.insert(ch.id.clone(), color);
                            }
                            
                            o.no_shrink.insert(ch.id.clone());
                            
                            
                            if c.height > 10.5 {
                                
                                
                                
                                
                                
                                
                                
                                let ts = ch.xf.size.unwrap_or([296.0, 26.0]);
                                o.size.insert(ch.id.clone(), [ts[0], c.height]);
                                
                                
                                o.shift.insert(ch.id.clone(), (0.0, c.height / 2.0 - ts[1] / 2.0));
                                o.text_top.insert(ch.id.clone());
                            }
                        }
                    }
                    if hovered {
                        
                        
                        if c.pickable {
                            o.solid.insert(slot.id.clone());
                            o.color.insert(slot.id.clone(), [250.0 / 255.0, 1.0, 141.0 / 255.0, 1.0]);
                        } else if c.clickable {
                            if let Some(alert) = slot.children.iter().find(|ch| ch.name == "Alert") {
                                o.on.insert(alert.id.clone());
                            }
                        }
                    }
                    
                    if c.clickable && top <= 0.01 && top - c.height >= -view_h - 0.01 {
                        o.hit.insert(slot.id.clone(), format!("comment:{}", c.id));
                    }
                    top -= c.height;
                }
                None => { o.off.insert(slot.id.clone()); }
            }
        }
    }
    let _ = v.progress;
}


pub const STREAM_COMMENT_VIEW_H: f32 = 440.0;


pub fn stream_content_height(comments: &[StreamComment]) -> f32 {
    comments.iter().map(|c| c.height).sum()
}


pub fn stream_scroll_limit(comments: &[StreamComment]) -> f32 {
    (stream_content_height(comments) - STREAM_COMMENT_VIEW_H).max(0.0)
}









pub fn normalize_spaces(t: &str) -> std::borrow::Cow<'_, str> {
    fn is_space(c: char) -> bool {
        matches!(c, '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{200a}' | '\u{202f}')
    }
    if t.chars().any(is_space) {
        std::borrow::Cow::Owned(t.chars().map(|c| if is_space(c) { ' ' } else { c }).collect())
    } else {
        std::borrow::Cow::Borrowed(t)
    }
}

pub fn strip_rich(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let rest: String = chars.clone().take_while(|x| *x != '>').collect();
            let tag_like = !rest.is_empty() && rest.len() < 40 && rest.trim_start_matches('/').chars().next().is_some_and(|x| x.is_ascii_alphabetic()) && chars.clone().skip(rest.chars().count()).next() == Some('>');
            if tag_like {
                
                let name = rest.trim().trim_start_matches('/').trim_end_matches('/').trim();
                if name.eq_ignore_ascii_case("br") {
                    out.push('\n');
                }
                for _ in 0..=rest.chars().count() { chars.next(); }
                continue;
            }
        }
        out.push(c);
    }
    normalize_spaces(&out).into_owned()
}


pub fn day_text(day: i32, live: bool) -> String {
    use crate::stream::Lang;
    let lang = crate::settings::current_lang();
    let base = sys_text(if live && !matches!(lang, Lang::Cn | Lang::Tw) { "Day_Live" } else { "Day" }).unwrap_or_default();
    let base = strip_rich(&base);
    if matches!(lang, Lang::Cn | Lang::Tw) { base.replace('N', &day.to_string()) } else { format!("{base} {day}") }
}


pub fn live_detail(watcher: i32, day: i32) -> String {
    live_detail_for(watcher, day, false)
}


pub fn live_detail_for(watcher: i32, day: i32, meta: bool) -> String {
    let watcher = if meta { 0 } else { watcher };
    format!("{watcher} {} ・ {} {}", sys_text("Haisin_Watching_Number").unwrap_or_default(), sys_text("Haisin_Started_Day").unwrap_or_default(), day_text(day, true))
}


#[derive(Debug, Clone, PartialEq)]
pub struct NetaChip {
    
    pub alpha: &'static str,
    
    pub level: i32,
    pub genre: String,
    pub name: String,
    
    pub discovered: bool,
    
    pub used: bool,
    
    pub clickable: bool,
}

impl NetaChip {
    
    pub fn sprite(&self) -> &'static str {
        if !self.discovered {
            return "netachip_alpha_unknown_0.png";
        }
        if self.alpha == "Angel" {
            return "netachip_005_0.png";
        }
        match self.level {
            2 => "netachip_002_0.png",
            3 => "netachip_003_0.png",
            4 => "netachip_004_0.png",
            5 => "netachip_005_0.png",
            _ => "netachip_001_0.png",
        }
    }
}


const CHIP_BLUE_BLACK: [f32; 4] = [77.0 / 255.0, 35.0 / 255.0, 207.0 / 255.0, 1.0];
const CHIP_GRAY: [f32; 4] = [124.0 / 255.0, 124.0 / 255.0, 124.0 / 255.0, 1.0];

const CHIP_USED: [f32; 4] = [0.5, 0.5, 0.5, 0.3];


pub struct NetaView {
    
    pub chips: Vec<NetaChip>,
    
    pub chosen: Option<NetaChip>,
    
    pub page: usize,
    pub pages: usize,
}

fn find_by_name<'a>(n: &'a Node, name: &str) -> Option<&'a Node> {
    if n.name == name {
        return Some(n);
    }
    n.children.iter().find_map(|c| find_by_name(c, name))
}


pub fn act_title(id: &str) -> Option<String> {
    act_title_lang(id, crate::settings::current_lang())
}


pub fn act_title_lang(id: &str, lang: crate::stream::Lang) -> Option<String> {
    let r = crate::master::act_cached().find(id)?;
    let t = crate::stream::body_with(r, "Title", lang);
    (!t.is_empty()).then(|| t.to_string())
}


pub fn app_title(app: &str) -> Option<String> {
    app_title_lang(app, crate::settings::current_lang())
}


pub fn app_title_lang(app: &str, lang: crate::stream::Lang) -> Option<String> {
    static D: std::sync::OnceLock<std::collections::HashMap<String, crate::windows::AppData>> = std::sync::OnceLock::new();
    let a = D.get_or_init(crate::windows::app_data).get(app)?;
    sys_text_lang(&a.sys, lang).or_else(|| (!a.name_jp.is_empty()).then(|| a.name_jp.clone()))
}



fn internet_overrides(n: &Node, hinted: &[String], o: &mut Over) {
    if n.name.starts_with("ShortcutPrefab") {
        let label = match (&n.action_button, &n.shortcut) {
            (Some(ab), _) => act_title(&ab.action),
            (None, Some(s)) => app_title(&s.app),
            _ => None,
        };
        let hint = n.action_button.as_ref().is_some_and(|ab| hinted.contains(&ab.action))
            || n.shortcut.as_ref().is_some_and(|s| {
                let action = match s.app.as_str() {
                    "Keijiban" => "Internet2ch",
                    "Dinder" => "InternetDeai",
                    _ => return false,
                };
                hinted.iter().any(|h| h == action)
            });
        for c in &n.children {
            match c.name.as_str() {
                "Text (TMP)" => { if let Some(t) = &label { o.text.insert(c.id.clone(), t.clone()); } }
                "Badge" => { if hint { o.on.insert(c.id.clone()); } else { o.off.insert(c.id.clone()); } }
                "Line" => { o.solid.insert(c.id.clone()); }
                _ => {}
            }
        }
        if let Some(s) = n.shortcut.as_ref().filter(|s| s.app != "None" && s.app != "-1") {
            o.hit.insert(n.id.clone(), format!("open:{}", s.app));
        }
    }
    for c in &n.children {
        internet_overrides(c, hinted, o);
    }
}




fn odekake_overrides(n: &Node, p: &crate::goout::OdekakePose, o: &mut Over) {
    
    let pos = n.xf.pos.unwrap_or([0.0, 0.0]);
    let dx = |x: f32| x - pos[0];
    let dy = |y: f32| y - pos[1];
    match n.name.as_str() {
        "Ground" => {
            o.shift.insert(n.id.clone(), (dx(p.ground_x), dy(p.ground_y)));
        }
        "Ground (1)" => {
            o.shift.insert(n.id.clone(), (dx(p.ground1_x), dy(p.ground1_y)));
        }
        "Town" => {
            o.shift.insert(n.id.clone(), (dx(p.town_x), dy(p.town_y)));
        }
        "Mountain" => {
            o.shift.insert(n.id.clone(), (dx(p.mountain_x), dy(p.mountain_y)));
        }
        "Train" => {
            o.shift.insert(n.id.clone(), (dx(p.train_x), dy(p.train_y)));
            o.img_keep.insert(n.id.clone(), p.sprite.to_string());
        }
        "Bg" => {
            o.shift.insert(n.id.clone(), (0.0, dy(p.bg_y)));
        }
        "Shine" => {
            o.shift.insert(n.id.clone(), (dx(p.shine_x), dy(p.shine_y)));
            if let Some(sprite) = p.shine_sprite {
                o.img_keep.insert(n.id.clone(), sprite.to_string());
            }
        }
        "Fence" => {
            if p.fence { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
        }
        "Pole" => {
            if p.pole { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
        }
        "Line" => {
            if p.line { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
        }
        _ => {}
    }
    for c in &n.children {
        odekake_overrides(c, p, o);
    }
}




fn goout_overrides(n: &Node, view: &GoOutView, o: &mut Over) {
    if n.name == "Ginga" && view.ginga {
        o.on.insert(n.id.clone());
    }
    if let Some(ab) = &n.action_button {
        if let Some(label) = act_title(&ab.action) {
            for c in &n.children {
                if c.tmp.is_some() || c.text.is_some() {
                    o.text.insert(c.id.clone(), label.clone());
                }
            }
        }
    }
    for c in &n.children {
        goout_overrides(c, view, o);
    }
}


fn set_chip(o: &mut Over, n: &Node, c: &NetaChip) {
    let color = if c.discovered { CHIP_BLUE_BLACK } else { CHIP_GRAY };
    for child in &n.children {
        match child.name.as_str() {
            "ChipAlpha" => {
                o.img.insert(child.id.clone(), c.sprite().to_string());
                o.color.insert(child.id.clone(), if c.used { CHIP_USED } else { [1.0; 4] });
            }
            "Genre" => {
                o.text.insert(child.id.clone(), c.genre.clone());
                o.color.insert(child.id.clone(), color);
                o.on.insert(child.id.clone());
            }
            "Name" => {
                o.text.insert(child.id.clone(), c.name.clone());
                o.color.insert(child.id.clone(), color);
                o.on.insert(child.id.clone());
            }
            _ => {}
        }
    }
    if c.clickable { o.hit.insert(n.id.clone(), format!("chip:{}", c.alpha)); }
    
    
    if c.discovered {
        o.chip_hover.insert(n.id.clone(), (c.alpha.to_string(), c.level));
    }
}

fn neta_overrides(root: &Node, v: &NetaView, o: &mut Over) {
    let go = v.chosen.is_some();
    if let Some(page) = find_by_name(root, "ChipPage") {
        if go { o.off.insert(page.id.clone()); } else { o.on.insert(page.id.clone()); }
        for (i, chip) in page.children.iter().enumerate() {
            match v.chips.get(i) {
                Some(c) => set_chip(o, chip, c),
                None => { o.off.insert(chip.id.clone()); }
            }
        }
    }
    if let Some(start) = find_by_name(root, "OnStart") {
        if go { o.on.insert(start.id.clone()); } else { o.off.insert(start.id.clone()); }
        
        if let Some(b) = find_by_name(start, "ActionButton") {
            o.hit.insert(b.id.clone(), "haishin_start".into());
            o.on.insert(b.id.clone());
            if let Some(t) = b.children.iter().find(|c| c.name == "ButtonText") {
                o.text.insert(t.id.clone(), sys_text("haisin_start_button").unwrap_or_default());
            }
        }
        
        if let Some(back) = find_by_name(start, "Image").and_then(|i| find_by_name(i, "Button")) {
            o.hit.insert(back.id.clone(), "neta:reselect".into());
        }
    }
    
    if let Some(pager) = find_by_name(root, "Pager") {
        if go || v.pages < 2 { o.off.insert(pager.id.clone()); } else { o.on.insert(pager.id.clone()); }
        if let Some(pages) = find_by_name(pager, "Page") {
            for (i, dot) in pages.children.iter().enumerate() {
                if i < v.pages {
                    o.on.insert(dot.id.clone());
                    o.img.insert(dot.id.clone(), if i == v.page { "page_now.png".into() } else { "page_blank.png".into() });
                    o.hit.insert(dot.id.clone(), format!("neta:page:{i}"));
                } else {
                    o.off.insert(dot.id.clone());
                }
            }
        }
        
        if let Some(next) = pager.children.iter().find(|c| c.name == "pager_next") { o.hit.insert(next.id.clone(), "neta:page:next".into()); }
        if let Some(prev) = pager.children.iter().find(|c| c.name == "pager_Prev") { o.hit.insert(prev.id.clone(), "neta:page:prev".into()); }
    }
    if let Some(a) = find_by_name(root, "Alpha") {
        match &v.chosen {
            Some(c) => { o.on.insert(a.id.clone()); set_chip(o, a, c); }
            None => { o.off.insert(a.id.clone()); }
        }
    }
}



pub fn chip_get_layout(roots: &[Node], chip: &NetaChip, alpha: f32) -> (Vec<Item>, Vec<ActionHit>) {
    let mut out = vec![];
    let mut hits = vec![];
    let Some(node) = roots.iter().find_map(|r| find_by_name(r, "ChipGetCover")) else { return (out, hits) };
    
    let mut root = node.clone();
    root.active = true;
    if let Some(g) = root.canvas_group.as_mut() {
        g.alpha = 1.0;
    }
    let mut over = Over::default();
    
    
    let title = sys_text("neta_get").unwrap_or_default();
    if let Some(t) = find_by_name(&root, "Nakami").and_then(|n| n.children.iter().find(|c| c.name == "Text (TMP)")) {
        over.text.insert(t.id.clone(), sys_text("System_NetaGet").unwrap_or_default());
    }
    
    if let Some(c) = find_by_name(&root, "ChipAlpha") {
        set_chip(&mut over, c, chip);
    }
    if let Some(b) = find_by_name(&root, "BaseButton") {
        over.hit.insert(b.id.clone(), "chipget:next".into());
        if let Some(t) = b.children.iter().find(|c| c.name == "ButtonText") {
            over.text.insert(t.id.clone(), sys_text("Dialog_OK").unwrap_or_else(|| "OK".into()));
        }
    }
    let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
    collect_window(&root, screen, None, &[], &title, alpha, "", &mut out, &mut hits, &over, &over);
    (out, hits)
}



#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GoOutView {
    pub ginga: bool,
}


#[derive(Default)]
pub struct Dyn<'a> {
    pub neta: Option<&'a NetaView>,
    
    pub graph: Option<&'a GraphHistory>,
    pub stream: Option<&'a StreamView>,
    pub jine: Option<&'a JineView>,
    pub poke: Option<&'a PokeView>,
    pub poke_measure: Option<fn(&str, f32) -> f32>,
    pub lines: Option<&'a [String]>,
    pub egosa_ms: Option<u64>,
    pub thread_progress: Option<f32>,
    pub dinder: Option<&'a DinderView>,
    pub keijiban: Option<&'a KeijibanView>,
    pub pill: Option<&'a PillView>,
    
    pub webcam: Option<&'a str>,
    pub blocked_poketter: bool,
    pub deleted_poketter: bool,
    pub panel: Option<&'a PanelView>,
    pub pics: Option<&'a PicView>,
    pub manual: Option<&'a ManualView>,
    pub load: Option<&'a LoadView>,
    pub login: Option<&'a LoginView>,
    
    pub bank_frame: Option<&'a str>,
    
    pub wrist: Option<&'a WristView>,
    
    pub pill_sheet: Option<&'a PillSheetView<'a>>,
    
    pub hinted: Option<&'a [String]>,
    
    pub scroll: f32,
    
    pub ending: Option<&'a str>,
    
    pub uraura: Option<&'a crate::uraura::Frame>,
    
    
    
    pub disabled: Option<&'a [String]>,
    
    
    pub hidden: Option<&'a [String]>,
    
    pub win_kind: Option<crate::windows::WinKind>,
    
    pub goout: Option<&'a GoOutView>,
    
    pub train: Option<&'a crate::goout::OdekakePose>,
}



pub const TEXT_PAGES: [&str; 11] = ["YachinMail", "TextEditor", "Psyche1", "Psyche2", "Psyche3", "Psyche4", "Event_Diary001", "Event_Diary002", "Event_Diary003", "Event_Diary004", "HintTextAfterEnding"];


pub fn nakami_rect(p: &Prefabs, app: &str, rect: Rect) -> Option<Rect> {
    base_for(p, app).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect))
}



pub fn text_page_max_scroll(items: &[Item], cur: f32, text_h: &dyn Fn(&str, f32, f32) -> f32) -> f32 {
    let Some(view) = items.iter().find(|i| i.path.ends_with("/Scroll View")) else { return 0.0 };
    let bottom = items
        .iter()
        .filter(|i| i.path.contains("/Scroll View/Viewport/Content/"))
        .map(|i| match &i.kind {
            Kind::Text { text, size, .. } => i.rect.y + i.rect.h - text_h(text, i.rect.w, *size),
            _ => i.rect.y,
        })
        .fold(f32::INFINITY, f32::min);
    if bottom.is_finite() { (view.rect.y - (bottom - cur)).max(0.0) } else { 0.0 }
}


mod apps;
pub use apps::*;

const ENDING_REPS_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/data/ending_reps.json"));

#[derive(serde::Deserialize)]
struct EndingRowJson {
    tweet: Option<String>,
    reps: Vec<String>,
}


pub(crate) const SUTEAKA_ICONS: [&str; 32] = [
    "icon_kusoripu_black", "icon_kusoripu_blue", "icon_kusoripu_cyan", "icon_kusoripu_orange", "icon_kusoripu_pink",
    "icon_kusoripu_purple", "icon_kusoripu_yellow", "icon_kusoripu8", "icon_kusoripu9", "icon_kusoripu10", "icon_kusoripu11",
    "icon_kusoripu12", "icon_kusoripu13", "icon_kusoripu14", "icon_kusoripu15", "icon_kusoripu16", "icon_kusoripu17", "icon_kusoripu18",
    "icon_kusoripu19", "icon_kusoripu20", "icon_kusoripu21", "icon_kusoripu22", "icon_kusoripu23", "icon_kusoripu24", "icon_kusoripu25",
    "icon_kusoripu26", "icon_kusoripu27", "icon_kusoripu28", "icon_kusoripu29", "icon_kusoripu30", "icon_kusoripu31", "icon_kusoripu32",
];


fn suteaka_icon(seed: &str) -> String {
    let h = seed.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    format!("{}.png", SUTEAKA_ICONS[(h as usize) % SUTEAKA_ICONS.len()])
}



fn icon_name(r: &crate::master::Row) -> String {
    let v = r.str("IconId");
    if !v.is_empty() && v != "N/A" { return format!("{v}.png"); }
    suteaka_icon(r.id())
}


fn ending_tweets(app: &str) -> Vec<PokeTweet> {
    let Ok(map) = serde_json::from_str::<std::collections::HashMap<String, Vec<EndingRowJson>>>(ENDING_REPS_JSON) else { return vec![] };
    let Some(rows) = map.get(app) else { return vec![] };
    let lang = crate::settings::current_lang();
    let tweets = crate::master::tweet();
    let krep = crate::master::krep();
    let account = sys_text("Account_Omote").unwrap_or_default();

    let localized = |r: &crate::master::Row, prefix: &str| -> String {
        for l in [lang, crate::stream::Lang::En, crate::stream::Lang::Jp] {
            let t = crate::stream::body_with(r, prefix, l);
            if !t.is_empty() && t != "N/A" {
                return t.to_string();
            }
        }
        String::new()
    };
    let mut out = Vec::new();
    for row in rows {
        if let Some(id) = &row.tweet {
            if let Some(r) = tweets.find(id) {
                let img = r.str("OmoteImageId");
                let replies = row.reps.iter().filter_map(|id| krep.find(id)).map(|k| crate::poketter::ReplyView {
                    id: k.id().into(), text: localized(k, "Body"), user: k.str("UserId").into(), icon: icon_name(k), image: crate::poketter::reply_picture(k.str("ImageId")).into(),
                }).filter(|r| !r.text.is_empty()).collect();
                out.push(PokeTweet {
                    day: None,
                    text: localized(r, "OmoteBody"),
                    user: account.clone(),
                    icon: icon_name(r),
                    image: if img == "N/A" { String::new() } else { img.to_string() },
                    cmd: r.str("CommandID").to_string(),
                    omote: true,
                    rt: 0,
                    fav: 0,
                    replies,
                    bare: false,
                    no_date: true,
                });
            }
        }
        for id in &row.reps {
            if row.tweet.is_some() {
                continue;
            }
            if let Some(k) = krep.find(id) {
                out.push(PokeTweet { day: None, text: localized(k, "Body"), user: k.str("UserId").to_string(), icon: icon_name(k), image: String::new(), cmd: String::new(), rt: 0, fav: 0, replies: vec![], bare: true, no_date: true, omote: true });
            }
        }
    }
    out
}


pub fn ending_content_height(app: &str) -> f32 {
    poke_content_height(&ending_tweets(app), 1000)
}

pub fn ending_content_height_measured(app: &str, width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    poke_content_height_measured(&ending_tweets(app), 1000, width, measure)
}

fn ending_static_overrides(root: &Node, o: &mut Over) {
    fn hide(n: &Node, o: &mut Over) {
        if n.scripts.iter().any(|s| s == "PoketterCellStatic2D" || s == "KusoRepViewStatic2D") {
            o.off.insert(n.id.clone());
        }
        for c in &n.children {
            hide(c, o);
        }
    }
    hide(root, o);
}


fn at_path<'a>(root: &'a Node, path: &str) -> Option<&'a Node> {
    let mut cur = root;
    for part in path.split('/') {
        cur = cur.children.iter().find(|c| c.name == part)?;
    }
    Some(cur)
}




fn uraura_overrides(root: &Node, f: &crate::uraura::Frame, o: &mut Over) {
    let t = crate::master::system_text_cached();
    let texts = crate::uraura::Texts::new(&t, crate::settings::current_lang());
    let label = |path: &str, s: &str, o: &mut Over| {
        if let Some(n) = at_path(root, path) {
            o.text.insert(n.id.clone(), s.to_string());
        }
    };

    for root_name in ["Followers", "Tweets", "blocked"] {
        if let Some(n) = at_path(root, root_name) {
            o.shift.insert(n.id.clone(), (0.0, crate::uraura::CONTENT_Y_SHIFT));
        }
    }

    label("Followers/BaseButton/ButtonText", &texts.follow, o);
    label("Followers/UserPrefab/Post/Body/UserText", &texts.account, o);
    label("Followers/FolloweText", &texts.follower_label, o);
    for (i, path) in ["Followers/UserPrefab (1)/Post/Body/UserText", "Followers/UserPrefab (2)/Post/Body/UserText", "Followers/UserPrefab (3)/Post/Body/UserText"].iter().enumerate() {
        label(path, &texts.followers[i], o);
    }

    label("Tweets/Button/Text (TMP)", &texts.follow_request, o);
    label("Tweets/UserPrefab (3)/Post/Body/UserText", &texts.followers[2], o);
    const VIEWS: [&str; 5] = ["UrauraTweetView (4)", "UrauraTweetView (3)", "UrauraTweetView (2)", "UrauraTweetView (1)", "UrauraTweetView"];
    for (i, v) in VIEWS.iter().enumerate() {
        let base = format!("Tweets/Scroll View/Viewport/Content/{v}");
        label(&format!("{base}/Post/Body/UserText"), &texts.followers[2], o);
        label(&format!("{base}/Post/Body/BodyText"), &texts.tweets[i], o);
        if let Some(n) = at_path(root, &base) {
            o.alpha.insert(n.id.clone(), f.tweet[i]);
        }
    }

    if let Some(n) = at_path(root, "Followers/Hint") {
        o.alpha.insert(n.id.clone(), f.hint);
        if !f.tweets {
            o.hit.insert(n.id.clone(), "uraura:tweets".into());
        }
    }
    if let Some(n) = at_path(root, "Followers") {
        if f.followers { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }

        o.solid.insert(n.id.clone());
    }

    if let Some(n) = at_path(root, "Tweets") {
        if f.tweets { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }

        o.solid.insert(n.id.clone());
    }
    if let Some(n) = at_path(root, "blocked") {
        o.alpha.insert(n.id.clone(), f.blocked);
        o.solid.insert(n.id.clone());
    }

    if f.can_follow {
        if let Some(n) = at_path(root, "Tweets/Button") {
            o.hit.insert(n.id.clone(), "uraura:follow".into());
        }
    }
}



fn dialog_overrides(app: &str, root: &Node, o: &mut Over, ending: Option<&str>) {
    if app == "EndingDialog" {


        if let Some(id) = ending {
            if let Some(body) = find_by_name(root, "Body").and_then(|b| b.children.iter().find(|c| c.name.starts_with("Text"))) {
                if let Some(r) = crate::endings::reason(&crate::master::ending(), id, crate::settings::current_lang()) {
                    o.text.insert(body.id.clone(), r);
                }
            }
            let sys = if id == "Ending_Ideon" { "System_Thankyou" } else { "Dialog_OK" };
            if let Some(b) = find_by_name(root, "ConfirmButton") {
                o.hit.insert(b.id.clone(), "ending:submit".into());
                if let (Some(t), Some(s)) = (b.children.iter().find(|c| c.name.starts_with("Text")), sys_text(sys)) {
                    o.text.insert(t.id.clone(), s);
                }
            }
        }
        return;
    }
    if app == "TimePassDialog" {


        if let Some(t) = find_by_name(root, "Body").and_then(|b| b.children.iter().find(|c| c.name == "Text (TMP)")) {
            if let Some(s) = sys_text("System_AlertHaishin") { o.text.insert(t.id.clone(), s); }
        }
        for (name, action, sys) in [("ConfirmButton", "timepass:ok", "Dialog_OK"), ("CloseButton", "timepass:cancel", "Dialog_Cancell")] {
            if let Some(b) = find_by_name(root, name) {
                o.hit.insert(b.id.clone(), action.into());
                if let (Some(t), Some(s)) = (b.children.iter().find(|c| c.name.starts_with("Text")), sys_text(sys)) {
                    o.text.insert(t.id.clone(), s);
                }
            }
        }
        return;
    }
    let (ok, cancel) = match app {
        "RebootDialog" => ("reboot:ok", "reboot:cancel"),
        "ShutDownDialog" => ("shutdown:ok", "shutdown:cancel"),
        _ => return,
    };
    if let Some(b) = find_by_name(root, "ConfirmButton") { o.hit.insert(b.id.clone(), ok.into()); }
    if let Some(b) = find_by_name(root, "CloseButton") { o.hit.insert(b.id.clone(), cancel.into()); }
}

pub fn window_layout_ex(p: &Prefabs, app: &str, title: &str, rect: Rect, stat: &dyn Fn(i32) -> Option<(i32, i32, String)>, neta: Option<&NetaView>, stream: Option<&StreamView>, jine: Option<&JineView>, poke: Option<&PokeView>, lines: Option<&[String]>) -> (Vec<Item>, Vec<ActionHit>) {
    window_layout_dyn(p, app, title, rect, stat, &Dyn { neta, stream, jine, poke, lines, dinder: None, keijiban: None, pill: None, webcam: None, panel: None, pics: None, manual: None, load: None, login: None, ..Default::default() })
}



fn dim_action_subtree(n: &Node, alpha: f32, o: &mut Over) {
    let dim = |c: [f32; 4]| [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, c[3] * alpha];
    if let Some(i) = &n.image {
        if i.enabled {
            o.color.insert(n.id.clone(), dim(i.color));
        }
    }
    if let Some(t) = &n.tmp {
        o.color.insert(n.id.clone(), dim(t.color));
    }
    for c in &n.children {
        dim_action_subtree(c, alpha, o);
    }
}



fn action_state_overrides(n: &Node, disabled: &[String], hidden: &[String], o: &mut Over) {
    if let Some(ab) = &n.action_button {
        if hidden.iter().any(|a| a == &ab.action) {
            dim_action_subtree(n, 0.3, o);
        } else if disabled.iter().any(|a| a == &ab.action) {
            dim_action_subtree(n, 0.55, o);
        }
    }
    for c in &n.children {
        action_state_overrides(c, disabled, hidden, o);
    }
}

pub fn window_layout_dyn(p: &Prefabs, app: &str, title: &str, rect: Rect, stat: &dyn Fn(i32) -> Option<(i32, i32, String)>, d: &Dyn) -> (Vec<Item>, Vec<ActionHit>) {
    let (neta, stream, jine, poke, lines) = (d.neta, d.stream, d.jine, d.poke, d.lines);
    let mut over = Over::default();
    over.win_kind = d.win_kind.unwrap_or_default();
    if over.win_kind == crate::windows::WinKind::Normal { over.resize_source = resize::source(p, app, rect); }
    over.bounds = over.resize_source.or_else(|| base_for_kind(p, app, over.win_kind).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect)));

    over.disabled_actions = d.disabled.unwrap_or(&[]).iter().cloned().collect();
    over.hidden_actions = d.hidden.unwrap_or(&[]).iter().cloned().collect();
    for n in p.apps.get(app).map_or(&[][..], |a| &a.tree) {
        graph_overrides(n, stat, d.graph, 0.5, &mut over);

        localize_action_labels(n, &mut over);

        badge_overrides(n, d.hinted.unwrap_or(&[]), &mut over);
        if let Some(v) = neta { neta_overrides(n, v, &mut over); }
        if let Some(v) = stream { stream_overrides(n, v, &mut over); }
        if let Some(v) = d.dinder { dinder_overrides(n, v, &mut over); }
        if let Some(v) = d.keijiban {
            keijiban_overrides(n, v, &mut over);
            if let Some(k) = over.kthread.as_mut() { k.scroll = d.scroll; k.progress = d.thread_progress; }
        }
        if let Some(v) = d.pill { pill_overrides(n, v, &mut over); }
        if let Some(v) = d.pill_sheet { pill_sheet_overrides(n, v, &mut over); }
        if let Some(v) = d.wrist { wrist_overrides(n, v, &mut over); }
        if let Some(f) = d.bank_frame {
            if let Some(a) = find_by_name(n, "BankAnimation") { over.img.insert(a.id.clone(), f.to_string()); }
        }
        if let Some(v) = d.panel { panel_overrides(n, v, &mut over); }
        if let Some(v) = d.load { load_overrides(n, v, &mut over); over.load = Some(v.clone()); }
        if let Some(v) = d.manual { manual_overrides(n, v, &mut over); over.manual = Some(v.clone()); }
        if let Some(v) = d.login { login_overrides(n, v, &mut over); }
        if app == "Internet" { internet_overrides(n, d.hinted.unwrap_or(&[]), &mut over); }
        if app == "GoOut" {
            let view = d.goout.copied().unwrap_or_default();
            goout_overrides(n, &view, &mut over);
        }
        if let Some(p) = d.train {
            odekake_overrides(n, p, &mut over);
        }
        if app == "AsobuLust" || app == "AsobuNeedy" { label_special_buttons(n, &mut over); }

        if app == "AsobuLust" {
            if let (Some(t), Some(label)) = (find_by_name(n, "TitleGroup").and_then(|g| g.children.iter().find(|c| c.name == "Text")), app_title("AsobuLust")) {
                over.text.insert(t.id.clone(), label);
            }
        }
        if text_page_id(app).is_some() { text_page_overrides(app, n, &mut over); }
        if app == "CrashMail" || app == "CrashNakami" { crash_mail_overrides(app, n, &mut over); }
        if app == "Die" { die_overrides(n, &mut over); }
        if app == "Hakkyo" { hakkyo_overrides(n, &mut over); }
        if let Some(v) = d.uraura { uraura_overrides(n, v, &mut over); }
        dialog_overrides(app, n, &mut over, d.ending);
        if app == "App_Ending_Grand" || app == "App_Ending_Netshut" {
            ending_static_overrides(n, &mut over);
            let tweets = ending_tweets(app);
            if let Some(c) = p.extra.get("TweetPrefab2D").and_then(|t| t.first()) {
                over.ending = Some(PokeData { tweets, day: 0, cell: c.clone(), scroll: d.scroll, extra: 1000, clip_bottom: 0.0, anims: vec![], loading: None, measure: d.poke_measure });
            }
        }
        if app == "EgosaResult" {

            if let Some(w) = find_by_name(n, "word2D") {
                over.text.insert(w.id.clone(), sys_text("Search_egosa").unwrap_or_default());
            }
            if let Some(m) = find_by_name(n, "musimegane2D") {
                if let Some(offset) = d.egosa_ms.and_then(crate::egosa::search_offset) {
                    over.on.insert(m.id.clone());
                    over.shift.insert(m.id.clone(), offset);
                } else {
                    over.off.insert(m.id.clone());
                }
            }
        }
        if let Some(v) = d.pics {
            over.pics = Some(v.clone());
            let ids = |names: &[&str]| names.iter().filter_map(|nm| find_by_name(n, nm).map(|x| x.id.clone())).collect::<Vec<_>>();
            if v.open.is_some() {
                over.on.extend(ids(&["PictureVIew"]));
                over.off.extend(ids(&["ChooseFolderView", "OpenFolder", "Placeholder"]));
            }
        }
        if let Some(f) = d.webcam {




            over.webcam = true;
            if let Some(a) = find_by_name(n, "stream_ame_handspinner") { over.img.insert(a.id.clone(), format!("../tex/{f}")); }
            for off in ["BG_nochair", "BG_screensaver"] {
                if let Some(b) = find_by_name(n, off) { over.off.insert(b.id.clone()); }
            }
        }
        over.scroll = d.scroll;
        if d.scroll != 0.0 && TEXT_PAGES.contains(&app) {
            if let Some(c) = find_by_name(n, "Scroll View").and_then(|s| find_by_name(s, "Content")) { over.shift.insert(c.id.clone(), (0.0, d.scroll)); }
        }
        if !d.egosa_ms.is_some_and(|ms| ms < crate::egosa::SEARCH_MS) { over.lines = lines.map(<[String]>::to_vec); }
        if app == "Poketter" && (d.blocked_poketter || d.deleted_poketter) {
            for name in ["2DScroll View", "Scrollbar Vertical"] {
                if let Some(node) = find_by_name(n, name) { over.off.insert(node.id.clone()); }
            }
            let keys = if d.deleted_poketter {
                ["Poketter_Deleted_Header", "Poketter_Deleteded_Description"]
            } else {
                ["Poketter_Blocked_Header", "Poketter_Blocked_Description"]
            };
            for (name, key) in ["header", "Descrition"].into_iter().zip(keys) {
                if let Some(node) = find_by_name(n, name) {
                    over.on.insert(node.id.clone());
                    over.text.insert(node.id.clone(), sys_text(key).unwrap_or_default());
                }
            }
        } else if let (Some(v), Some(c)) = (poke, p.extra.get("TweetPrefab2D").and_then(|t| t.first())) {
            over.poke = Some(PokeData { tweets: v.tweets.clone(), day: v.day, cell: c.clone(), scroll: v.scroll, extra: v.extra, clip_bottom: v.clip_bottom, anims: v.anims.clone(), loading: v.loading.clone(), measure: d.poke_measure });
        }
        if let (Some(v), Some(a), Some(pi)) = (jine, p.extra.get("App_Jine_Ame_2D").and_then(|t| t.first()), p.extra.get("App_Jine_Pi_2D").and_then(|t| t.first())) {
            if let Some(button) = find_by_name(n, "latest").filter(|_| v.show_latest) {
                over.on.insert(button.id.clone());
                over.hit.insert(button.id.clone(), "jine:bottom".into());
            }
            over.jine = Some(JineData { stamps_hidden: v.stamps_hidden, msgs: v.msgs.clone(), births: v.births.clone(), now: v.now, options: v.options.clone(), options_age: v.options_age, input: v.input.clone(), scroll: v.scroll, read_last: v.read_last, ame: a.clone(), pi: pi.clone() });
        }

        action_state_overrides(n, d.disabled.unwrap_or(&[]), d.hidden.unwrap_or(&[]), &mut over);
    }
    let mut out = vec![];
    let mut hits = vec![];
    let content: &[Node] = p.apps.get(app).map_or(&[], |a| &a.tree);


    let mut frame_over = Over::default();
    frame_over.win_kind = over.win_kind;
    for base in base_for_kind(p, app, over.win_kind) {
        collect_window(base, rect, Some(rect), content, title, 1.0, "", &mut out, &mut hits, &frame_over, &over);
    }
    if matches!(app, "CrashMail" | "CrashNakami") {
        if let Some(button) = out.iter().find(|i| i.path.ends_with("/ActionButton")) {
            hits.push(ActionHit { action: format!("crash:{app}"), rect: button.rect });
        }
    }
    if let Some(ms) = d.egosa_ms.filter(|&ms| ms >= crate::egosa::SEARCH_MS && ms < 2200) {
        if let Some(area) = out.iter().find(|it| it.path == "list").map(|it| it.rect) {
            let top = area.y + area.h - EGOSA_TOP;
            let (scale, fade) = crate::egosa::result_scale_alpha(ms);
            for item in out.iter_mut().filter(|it| it.path.starts_with("list/")) {
                item.rect.y = top - (top - item.rect.y) * scale;
                item.rect.h *= scale;
                item.alpha *= fade;
            }
        }
    }
    if app == "ManualHaishin" {
        out.retain(|i| !i.path.split('/').any(|p| matches!(p, "Button_Minimize" | "Button_Maximize")));
        hits.retain(|h| !matches!(h.action.as_str(), "win:min" | "win:max" | "win:grab"));
    }

    if let Some(v) = d.wrist {
        if let Some((wrist_path, w)) = out.iter().find(|i| i.path.ends_with("/Wrist")).map(|i| (i.path.clone(), i.rect)) {
            let prefix = format!("{wrist_path}/");
            let insert_at = out.iter().rposition(|i| i.path == wrist_path || i.path.starts_with(&prefix)).unwrap() + 1;
            let mut scars = Vec::new();
            for y in &v.scars {
                scars.push(Item {
                    path: format!("{prefix}scar"),
                    rect: Rect { x: w.x + (w.w - 140.0) / 2.0, y: w.y + w.h / 2.0 + *y - 2.0, w: 140.0, h: 4.0 },
                    alpha: 1.0,
                    kind: Kind::Image {
                        sprite: Some(SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }),
                        color: [0.90588236, 0.32156864, 0.32156864, 0.36862746],
                        sliced: false,
                    },
                });
            }
            out.splice(insert_at..insert_at, scars);
        }
    }
    if let Some(v) = stream { stream_read_items(&mut out, v); }
    (out, hits)
}





fn stream_read_items(out: &mut Vec<Item>, v: &StreamView) {
    if v.uncontrollable || v.read_comments.is_empty() {
        return;
    }
    let Some(panel) = out.iter().find(|i| i.path.ends_with("/YomucommentParent")).map(|i| i.rect) else { return };
    for (i, c) in v.read_comments.iter().take(2).enumerate() {
        let cell = Rect { x: panel.x + i as f32 * 380.0, y: panel.y, w: 360.0, h: panel.h };
        let icon = SpriteRef { png: "CommentIcon_0.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item {
            path: format!("stream/yomu/{i}/icon"),
            rect: Rect { x: cell.x + 10.0, y: cell.y + (cell.h - 16.0) / 2.0, w: 16.0, h: 16.0 },
            alpha: 1.0,
            kind: Kind::Image { sprite: Some(icon), color: [1.0; 4], sliced: false },
        });


        let disp = strip_rich(&c.text.replace("\\n", "\n"));
        let h = crate::ui::wrap_px(&disp, 296.0, 24.0).len().max(1) as f32 * 30.0;
        out.push(Item {
            path: format!("stream/yomu/{i}/text"),
            rect: Rect { x: cell.x + 32.0, y: cell.y + (cell.h - h) / 2.0, w: 296.0, h },
            alpha: 1.0,
            kind: Kind::Text { text: c.text.clone(), size: 24.0, color: [0.3019608, 0.13725491, 0.8117647, 1.0], align: 20 },
        });
    }
}



pub fn taskbar_index(list: &[Item]) -> usize {
    list.iter().position(|i| i.path.contains("MainPanel/Taskbar")).unwrap_or(list.len())
}

pub fn find<'a>(nodes: &'a [Node], name: &str) -> Option<&'a Node> {
    for n in nodes {
        if n.name == name {
            return Some(n);
        }
        if let Some(f) = find(&n.children, name) {
            return Some(f);
        }
    }
    None
}


#[cfg(test)]
mod tests;

#[cfg(test)]
mod pic_tests;

#[cfg(test)]
mod login_tests;

#[cfg(test)]
mod load_tests;

#[cfg(test)]
mod jine_scroll_tests;

#[cfg(test)]
mod mail_tests;

#[cfg(test)]
mod rich_tests;

#[cfg(test)]
mod localization_tests;
