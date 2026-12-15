use serde::Deserialize;

const MAIN_SCENE_JSON: &str = include_str!("../data/scene_main.json");
const BIOS_SCENE_JSON: &str = include_str!("../data/scene_bios.json");
const PREFABS_JSON: &str = include_str!("../data/prefabs.json");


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
    serde_json::from_str(MAIN_SCENE_JSON).expect("data/scene_main.json invalid")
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
    if ty == crate::status::StatusType::SnsZizenKokutiBonus {
        sys_text("SNSzizenKokutiBonus")
    } else if ty == crate::status::StatusType::DougaTvShabekuriCountBonus {
        
        sys_text("DougaTVShabekuriCountBonus")
    } else {
        sys_text(&format!("{ty:?}"))
    }
}



pub fn bonus_label(ty: crate::status::StatusType) -> String {
    let name = status_label(ty).unwrap_or_default();
    let bonus = sys_text("Bonus").unwrap_or_default();
    format!("{name}{bonus}")
}




const TOOLTIP_PREFABS_JSON: &str = include_str!("../data/tooltip_prefabs.json");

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
        for name in ["Icon", "StatusName"] {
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
        for d in &v.main_diffs {
            let row = Rect { x: dp.x + 40.0, y: top - 40.0, w: 1840.0, h: 40.0 };
            let mut o = Over::default();
            set_diff_texts(mr, d, &mut o);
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
        for d in &v.diffs {
            let row = Rect { x: dp.x + 40.0, y: top - 40.0, w: 1840.0, h: 40.0 };
            let mut o = Over::default();
            set_diff_texts(sr, d, &mut o);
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



fn set_diff_texts(root: &Node, d: &DiffRowView, o: &mut Over) {
    for (name, text) in [("StatusName", &d.name), ("StatusCurrent", &d.current), ("arrow", &d.arrows), ("->", &"→".to_string()), ("NewStatus", &d.new)] {
        if let Some(n) = find_by_name(root, name) {
            o.text.insert(n.id.clone(), text.clone());
            if text.is_empty() { o.off.insert(n.id.clone()); }
        }
    }
    if let Some(n) = find_by_name(root, "StatusName") {
        o.text_size.insert(n.id.clone(), if d.name.chars().count() >= 6 { 200.0 } else { 400.0 });
    }
    if d.positive && d.icon.is_some() {
        if let Some(n) = find_by_name(root, "arrow") {
            o.color.insert(n.id.clone(), [0.07111111, 2.0 / 9.0, 0.8977778, 1.0]);
        }
    }
    if let Some(icon) = &d.icon {
        if let Some(n) = find_by_name(root, "Icon") { o.img.insert(n.id.clone(), icon.clone()); }
    }
}


fn start_menu_text(parent_name: &str) -> Option<String> {
    let id = match parent_name {
        "NewGameButton" => "Start_Menu_Newgame00",
        "LoadGame" => "Start_Menu_Continue",
        "MyPicture" => "Start_Menu_MyPicture",
        "ControllPanel" => "Start_Menu_Config",
        "Reboot" => "Start_Menu_Restart",
        "shutdown" => "Start_Menu_Shutdown",
        "logo" => "Common_NGO",
        _ => return None,
    };
    sys_text(id)
}


fn in_menu_label(parent: &Node, child: &Node) -> bool {
    child.name == "ButtonText" && start_menu_text(&parent.name).is_some() || child.name == "logo" && parent.name == "StartMenu"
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
        
        let label = if in_menu_label(n, c) {
            start_menu_text(&n.name).or_else(|| start_menu_text(&c.name))
        } else if let Some(s) = n.shortcut.as_ref().filter(|s| s.app != "None" && s.app != "-1") {
            app_title(&s.app)
        } else {
            None
        };
        let _ = &label;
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
        
        "NewGameButton" if start_open => Some("@newgame"),
        "LoadGame" if start_open => Some("LoadData"),
        "MyPicture" if start_open => Some("MyPicture"),
        "ControllPanel" if start_open => Some("ControlPanel"),
        "Reboot" if start_open => Some("RebootDialog"),
        "shutdown" if start_open => Some("ShutDownDialog"),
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
        for (slot, eid) in slots.into_iter().zip(ids) {
            let got = seen.iter().any(|s| s == eid);
            let color = if got || eid == id { white } else { blue };
            
            
            out.push(Item { path: format!("ending/block/{eid}/shadow"), rect: Rect { x: slot.x + 2.0, y: slot.y + 2.0, w: slot.w, h: slot.h }, alpha: 1.0, kind: Kind::Image { sprite: Some(solid_sprite()), color: [1.0, 1.0, 1.0, 1.0], sliced: false } });
            out.push(Item { path: format!("ending/block/{eid}"), rect: slot, alpha: 1.0, kind: Kind::Image { sprite: Some(solid_sprite()), color, sliced: false } });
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
    &D.get_or_init(|| serde_json::from_str(include_str!("../data/tooltips.json")).expect("data/tooltips.json invalid")).apps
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


fn tooltip_content(d: &TooltipDef) -> Option<(String, String, &'static str)> {
    if d.kind != "None" {
        return tooltip_row(&d.kind);
    }
    if d.text.is_empty() {
        return None;
    }
    let lang = crate::settings::current_lang();
    Some((sys_text_lang("Tooltip_Ame", lang).unwrap_or_default(), d.text.clone(), TIP_ICON_AME))
}




pub fn tooltip_by_id(id: &str) -> Option<HoverTip> {
    let (speaker, body, icon) = tooltip_row(id)?;
    Some(HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }, speaker, body, icon: Some(icon), tutorial: false })
}



pub fn tutorial_by_id(id: &str) -> Option<HoverTip> {
    let (_speaker, body, _icon) = tooltip_row(id)?;
    Some(HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }, speaker: String::new(), body, icon: None, tutorial: true })
}



pub fn window_hovers(p: &Prefabs, app: &str, rect: Rect, hinted: &[String]) -> Vec<HoverTip> {
    let Some(defs) = tooltip_defs().get(app) else { return vec![] };
    if defs.is_empty() {
        return vec![];
    }
    let area = base_for(p, app).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect)).unwrap_or(rect);
    let mut out = vec![];
    for n in p.apps.get(app).map_or(&[][..], |a| &a.tree) {
        hover_walk(n, area, None, defs, hinted, &mut out);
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
        .map(|n| layout(&n.xf, rect))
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
    for n in p.apps.get(app).map_or(&[][..], |a| &a.tree) {
        action_walk(n, area, None, point, goout, None, &mut out);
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
            
            let cy = parent.y + j.y.max(j.h / 2.0);
            rect = Rect { x: parent.x + ((parent.w - j.w) / 2.0).max(0.0), y: cy - j.h / 2.0, w: j.w, h: j.h };
        } else if n.tmp.is_some() && path.ends_with("/eizo/jimaku") {
            
            rect = Rect { x: parent.x + 10.0, y: parent.y + 10.0, w: (parent.w - 20.0).max(0.0), h: (parent.h - 20.0).max(0.0) };
        }
    }
    let action_hit = n.action_button.as_ref().and_then(|ab| {
        
        
        (ab.action != "-1" && ab.action != "None" && !over.hidden_actions.contains(&ab.action)).then(|| ab.action.clone())
    });
    
    
    if n.scripts.iter().any(|s| s == "ActionButtonInran") {
        hits.push(ActionHit { action: "PlayMakeLove".into(), rect });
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
            jine_items(j, rect, parent, out, hits);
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
                
                None => i.sprite.clone().or_else(|| over.solid.contains(&n.id).then(|| SpriteRef { png: "__solid".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 })),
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
            let size = if is_title { base.min(rect.h * 0.6) } else { base };
            
            let mut trect = rect;
            if is_title && path.ends_with("/Header/Title") {
                let icon_path = format!("{}/Icon", path.trim_end_matches("/Title"));
                if let Some(icon) = out.iter().find(|item| item.path == icon_path) {
                    let left = trect.x.max(icon.rect.x + icon.rect.w + 4.0);
                    trect.w = (trect.x + trect.w - left).max(0.0);
                    trect.x = left;
                }
            }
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
            
            
            if over.no_shrink.contains(&n.id) {
                align |= TEXT_NO_SHRINK;
            }
            
            let mut size = size;
            if align & 16 == 0 && trect.w > 4.0 {
                let need = crate::ui::text_width(text.lines().map(str::to_string).collect::<Vec<_>>().iter().map(String::as_str).max_by(|a, b| a.len().cmp(&b.len())).unwrap_or(""), size);
                let need = crate::ui::text_width(&text, size).max(need);
                if need > trect.w { size = (size * trect.w / need).max(13.0); }
            }
            if trect.w < 4.0 {
                let w = crate::ui::text_width(text.lines().next().unwrap_or(""), size) + 4.0;
                trect.w = trect.w.max(w);
                align &= !16;
            }
            
            
            
            if over.sliders.is_some() && n.name == "Label" && path.contains("/ResRoot/") {
                let avail = (parent.x + parent.w - 5.0 - trect.x).max(4.0);
                if trect.w > avail {
                    trect.w = avail;
                    align &= !16;
                    
                    let need = crate::ui::text_width(&text, size);
                    if need > trect.w { size = (size * trect.w / need).max(12.0); }
                }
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
            options_panel_items(rect, &j.options, out, hits);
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
        
        for c in content {
            collect_window(c, rect, None, &[], title, a, &format!("{path}/content"), out, hits, content_over, content_over);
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
                
                let red = match g.ty {
                    3 => gv.value >= 80,                          
                    4 => gv.value == 0 || gv.value == gv.max,      
                    5 => gv.value == 0,                           
                    _ => false,
                };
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
                    
                    
                    out.local_x.insert(b.id.clone(), (-38.0, parent_pivot_x));
                } else {
                    out.off.insert(b.id.clone());
                }
            }
            if let Some(id) = &g.diff {
                let t = if diff_on { if gv.delta > 0 { format!("+{}", gv.delta) } else { gv.delta.to_string() } } else { String::new() };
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

const GRAPH_BALLOON_SECS: f32 = 5.8;

impl GraphValue {
    
    pub fn new(value: i32, max: i32, label: String) -> Self {
        Self { value, max, label, history: vec![0.0; GRAPH_BARS], delta: 0, since: GRAPH_BALLOON_SECS }
    }
}



pub fn graph_value_text(gv: &GraphValue) -> String {
    if gv.delta == 0 || gv.since >= 0.8 {
        return gv.value.to_string();
    }
    if gv.since < 0.2 {
        return (gv.value - gv.delta).to_string();
    }
    let target: Vec<char> = gv.value.to_string().chars().collect();
    let progress = ((gv.since - 0.2) / 0.6).clamp(0.0, 1.0);
    let shown = (progress * target.len() as f32).floor() as usize;
    let tick = (gv.since * 60.0) as usize;
    target.iter().enumerate().map(|(i, c)| {
        if i < shown || !c.is_ascii_digit() { *c } else { (b'0' + ((tick + i * 3) % 10) as u8) as char }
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
    let set = |n: &Node, id: &str, over: &mut Over| { if let Some(t) = sys_text(id) { over.text.insert(n.id.clone(), t); } };
    match app {
        "CrashMail" => {
            
            if sys_text("Event_Ayashii_System001").is_some() {
                if let Some(b) = find_by_name(root, "ActionButton").and_then(|b| b.children.iter().find(|c| c.name == "ButtonText")) {
                    set(b, "Event_Ayashii_System001", over);
                }
            }
        }
        "CrashNakami" => {
            for (name, id) in [("headerr", "Event_Ayashii_System002"), ("honbun", "Event_Ayashii_System003")] {
                if let Some(n) = find_by_name(root, name) { set(n, id, over); }
            }
            if sys_text("Event_Ayashii_System004").is_some() {
                if let Some(b) = find_by_name(root, "ActionButton").and_then(|b| b.children.iter().find(|c| c.name == "ButtonText")) {
                    set(b, "Event_Ayashii_System004", over);
                }
            }
        }
        _ => {}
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

fn egosa_items(lines: &[String], area: Rect, scroll: f32, out: &mut Vec<Item>) {
    out.push(Item { path: "list".into(), rect: area, alpha: 0.0, kind: Kind::Image { sprite: None, color: [0.0; 4], sliced: false } });
    let mut top = area.y + area.h - EGOSA_TOP + scroll;
    for l in lines {
        let h = egosa_row_height(l);
        
        let icon = SpriteRef { png: suteaka_icon(l), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: "list/icon".into(), rect: Rect { x: area.x, y: top - 51.0, w: 51.0, h: 51.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(icon), color: [1.0; 4], sliced: false } });
        let wrapped = crate::ui::wrap_px(l, EGOSA_BODY_W, EGOSA_SIZE);
        for (i, w) in wrapped.iter().enumerate() {
            out.push(Item { path: "list/text".into(), rect: Rect { x: area.x + EGOSA_TEXT_X, y: top - (i as f32 + 1.0) * EGOSA_SIZE * 1.25, w: EGOSA_BODY_W, h: EGOSA_SIZE * 1.25 }, alpha: 1.0, kind: Kind::Text { text: w.clone(), size: EGOSA_SIZE, color: [0.3, 0.14, 0.8, 1.0], align: 0 } });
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
    if p >= 1.0 { giga_number(value) } else { ((value as f32 * p) as i32).to_string() }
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

fn reply_height(reply: &crate::poketter::ReplyView, width: f32, measure: Option<fn(&str, f32) -> f32>) -> f32 {
    let text = poke_reply_height(&reply.text, &reply.user, width, measure);
    if reply.image.is_empty() { text } else { text + width.min(550.0) + 6.0 }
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
    views.iter().rev().find(|(p, _)| path.starts_with(p.as_str())).map(|(_, r)| *r)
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
        
        if !t.replies.is_empty() {
            let mut ry = top - num - 6.0;
            let rx = left + 28.0;
            for (_i, reply) in t.replies.iter().enumerate() {
                let (txt, user, rico) = (&reply.text, &reply.user, &reply.icon);
                let h = reply_height(reply, reply_w, pk.measure);
                
                let ra = anim.and_then(|a| a.reply_ages.get(_i)).copied().map_or(1.0, poke_reply_alpha);
                if ra <= 0.0 { ry -= h + 16.0; continue; }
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
                    let side = reply_w.min(550.0);
                    let rect = Rect { x: rx + 95.7, y: ry - h + 6.0, w: side, h: side };
                    let sprite = SpriteRef { png: format!("pics/{}.png", reply.image), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                    out.push(Item { path: format!("poke/reply_image{idx}_{_i}"), rect, alpha: ra, kind: Kind::ImageFit { sprite: Some(sprite), color: [1.0; 4] } });
                    if rect.y < clip.y + clip.h && rect.y + rect.h > clip.y && rect.x < clip.x + clip.w && rect.x + rect.w > clip.x {
                        hits.push(ActionHit { action: format!("poke:img:{}", reply.image), rect: intersect(rect, clip) });
                    }
                }
                ry -= h + 16.0;
            }
        }
        let cell_h = poke_cell_height_measured(t, clip.w, pk.measure);
        if let Some(sprite) = &sen {
            out.push(Item { path: "poke/sen".into(), rect: Rect { x: left, y: top - cell_h, w: (cell_w).max(1.0), h: 2.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite.clone()), color: sen_color, sliced: false } });
        }
        poke_animate_cell(&mut out[cell_start..], top, age);
        top -= cell_h + 18.0;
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


const STAMPS_JSON: &str = include_str!("../data/stamps.json");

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

fn jine_items(j: &JineData, area: Rect, bounds: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    
    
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
                let h = 112.0f32;
                let x = if *from_ame { content_x } else { content_right - h };
                let sprite = SpriteRef { png: file.to_string(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
                out.push(Item { path: "jine/stampmsg".into(), rect: Rect { x, y: cell_top - h, w: h, h }, alpha: fade, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: false } });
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
                if *ame {
                    if let Some((sprite, c)) = sprite_of(&j.ame, "Icon2D") {
                        out.push(Item { path: "jine/icon".into(), rect: Rect { x: content_x, y: cell_top - 50.0, w: 50.0, h: 50.0 }, alpha: fade, kind: Kind::Image { sprite, color: c, sliced: false } });
                    }
                }
                let line_h = cell.size * 1.35;
                let block_top = if *ame { by + cell.h - 8.0 } else { by + (cell.h + cell.lines.len() as f32 * line_h) / 2.0 };
                for (i, l) in cell.lines.iter().enumerate() {
                    out.push(Item { path: "jine/text".into(), rect: Rect { x: bx + 15.0, y: block_top - (i as f32 + 1.0) * line_h, w: (cell.w - 30.0).max(10.0), h: line_h }, alpha: fade, kind: Kind::Text { text: l.clone(), size: cell.size, color: JINE_TEXT_COLOR, align: 0 } });
                }
                
                if !*ame && (idx + 1 < j.msgs.len() || j.read_last) {
                    if let Some(t) = sys_text("JINE_Kidoku") {
                        out.push(Item { path: "jine/kidoku".into(), rect: Rect { x: bx, y: by - 36.0, w: 40.0, h: 16.0 }, alpha: fade, kind: Kind::Text { text: t, size: 16.0, color: [1.0; 4], align: 0 } });
                    }
                }
            }
        }
        y += ch + JINE_SPACING;
    }
    
    if j.msgs.len() > 20 && scroll > limit * 0.15 {
        let rect = Rect { x: bounds.x + bounds.w - 50.0, y: bounds.y + 255.0, w: 30.0, h: 30.0 };
        let pill = SpriteRef { png: "JINE_date.png".into(), rect: None, border: [7.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: "jine/latest".into(), rect, alpha: 1.0, kind: Kind::Image { sprite: Some(pill), color: JINE_SEPARATOR, sliced: true } });
        out.push(Item { path: "jine/latest_arrow".into(), rect: Rect { x: rect.x, y: rect.y + 7.0, w: rect.w, h: 16.0 }, alpha: 1.0, kind: Kind::Text { text: "▼".into(), size: 14.0, color: JINE_TEXT_COLOR, align: 1 } });
        hits.push(ActionHit { action: "jine:bottom".into(), rect });
    }
}


#[derive(Default)]
pub struct JineView {
    pub stamps_hidden: bool,
    
    
    pub msgs: Vec<(bool, String)>,
    
    
    pub births: Vec<f64>,
    
    pub now: f64,
    
    pub options: Vec<String>,
    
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


pub const JIMAKU_TEXT_W: f32 = 656.0;



pub fn wrap_measure(text: &str, max_px: f32, size: f32, measure: &dyn Fn(&str, f32) -> f32) -> Vec<String> {
    let out = crate::emoji::wrap_text(text, max_px, &|s| measure(s, size));
    if out.is_empty() { vec![String::new()] } else { out }
}



pub fn jimaku_plate_from(lines: &[String], measure: &dyn Fn(&str, f32) -> f32) -> JimakuPlate {
    let n = lines.len().max(1);
    let widest = lines.iter().map(|l| measure(l, 24.0)).fold(0.0, f32::max);
    
    let line_h = 24.0 * 1.25;
    
    let y = if n == 6 { 115.0 } else if n == 5 { 95.0 } else if n == 4 { 75.0 } else { 55.0 };
    JimakuPlate { w: (widest + 20.0).min(JIMAKU_TEXT_W + 20.0), h: n as f32 * line_h + 20.0, y }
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
        o.hit.insert(b.id.clone(), "live:speed".into());
        if let Some(image) = b.image.as_ref().filter(|_| v.speed_tint > 0.0) {
            let mut color = image.color;
            color[1] *= 1.0 - 0.2 * v.speed_tint;
            color[2] *= 1.0 - 0.2 * v.speed_tint;
            o.color.insert(b.id.clone(), color);
        }
    }
    if let Some(s) = find_by_name(root, "'SkipButton '") {
        o.hit.insert(s.id.clone(), "live:skip".into());
    }
    if let Some(b) = find_by_name(root, "Button").filter(|b| b.children.iter().any(|c| c.name.starts_with("Text"))) {
        let label = if v.paused {
            sys_text("System_ChoosingComment")
        } else {
            sys_text(match v.speed {
                1 => "HaishinSpeed_2",
                2 => "HaishinSpeed_3",
                _ => "HaishinSpeed_1",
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
    static T: std::sync::OnceLock<crate::master::Table> = std::sync::OnceLock::new();
    let r = T.get_or_init(crate::master::act).find(id)?;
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


#[derive(Clone, Default)]
pub struct LoadView {
    pub slots: [(Vec<u32>, bool); 3],
}

fn load_overrides(root: &Node, v: &LoadView, o: &mut Over) {
    let st = |id: &str| crate::master::system_text_cached().find(id).map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string()).unwrap_or_default();
    let mut comps: Vec<&Node> = vec![];
    fn collect<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
        if n.name.starts_with("DataComponent") { out.push(n); }
        for c in &n.children { collect(c, out); }
    }
    collect(root, &mut comps);
    for (i, c) in comps.iter().take(3).enumerate() {
        if let Some(t) = c.children.iter().find(|x| x.name == "Text (TMP)") { o.text.insert(t.id.clone(), format!("Data{}", i + 1)); }
        if let Some(b) = c.children.iter().find(|x| x.name == "ActionButton") {
            o.hit.insert(b.id.clone(), format!("ld:new:{}", i + 1));
            if let Some(t) = b.children.iter().find(|x| x.name == "ButtonText") { o.text.insert(t.id.clone(), st(if v.slots[i].1 { "Start_Menu_Newgame01" } else { "Start_Menu_Newgame00" })); }
        }
        if let Some(sv) = c.children.iter().find(|x| x.name == "Scroll View") { o.load_slot.insert(sv.id.clone(), i); }
    }
}


fn load_day_items(slot: usize, days: &[u32], area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let (w, h, gap) = (170.0f32, 36.0f32, 8.0f32);
    for (k, d) in days.iter().enumerate() {
        let x = area.x + 4.0 + k as f32 * (w + gap);
        if x + w > area.x + area.w { break; }
        let rect = Rect { x, y: area.y + area.h - h - 10.0, w, h };
        let sprite = SpriteRef { png: "BaseButton_0.png".into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
        out.push(Item { path: format!("load/day{slot}_{d}"), rect, alpha: 1.0, kind: Kind::Image { sprite: Some(sprite), color: [1.0; 4], sliced: true } });
        out.push(Item { path: "load/label".into(), rect: Rect { x: rect.x, y: rect.y + 6.0, w, h: h - 8.0 }, alpha: 1.0, kind: Kind::Text { text: format!("Data{}_Day{d}", slot + 1), size: 18.0, color: [0.3, 0.14, 0.8, 1.0], align: 4 } });
        hits.push(ActionHit { action: format!("ld:load:{}:{d}", slot + 1), rect });
    }
}


pub fn login_password_ok(text: &str) -> bool {
    text == "angelkawaii2" || text == "angelikawaii2"
}


#[derive(Clone, Default)]
pub struct LoginView {
    pub text: String,
    pub caret: bool,
}



fn login_overrides(root: &Node, v: &LoginView, o: &mut Over) {
    let Some(image) = find_by_name(root, "Image") else { return };
    let child = |n: &'_ Node, name: &str| -> Option<String> { n.children.iter().find(|c| c.name == name).map(|c| c.id.clone()) };
    for hidden in ["Pass", "Placeholder"] {
        if let Some(id) = child(image, hidden) { o.off.insert(id); }
    }
    if let Some(id) = child(image, "InputField (TMP)") { o.hit.insert(id, "input:focus".into()); }
    if let Some(area) = image.children.iter().find(|c| c.name == "InputField (TMP)").and_then(|f| f.children.iter().find(|c| c.name == "Text Area")) {
        if let Some(id) = child(area, "Placeholder") {
            if !v.text.is_empty() { o.off.insert(id); }
        }
        if let Some(id) = child(area, "Text") {
            o.text.insert(id, format!("{}{}", v.text, if v.caret { "|" } else { "" }));
        }
    }
    if let Some(b) = image.children.iter().find(|c| c.name == "ActionButton") {
        if login_password_ok(&v.text) {
            o.hit.insert(b.id.clone(), "login:go".into());
        } else if let Some(id) = child(b, "badge") {
            o.off.insert(id);
        }
    }
}


#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ManualPane {
    #[default]
    Choten,
    Categories,
    Keys,
}


#[derive(Clone, Default)]
pub struct ManualView {
    
    pub fields: Vec<(String, String)>,
    pub selected: usize,
    pub subtitle: String,
    pub speed: i32,
    pub gb: bool,
    pub ended: bool,
    
    pub pane: ManualPane,
    
    pub categories: Vec<(String, String)>,
    
    pub keys: Vec<String>,
    
    pub anim_frame: Option<String>,
}

fn solid(png: &str) -> SpriteRef {
    SpriteRef { png: png.into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 }
}

fn manual_overrides(root: &Node, v: &ManualView, o: &mut Over) {
    let st = |id: &str| crate::master::system_text_cached().find(id).map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string()).unwrap_or_default();
    
    let speed = st(["ManualHaishin_SpeedUpNormal", "ManualHaishin_SpeedUpFaster", "ManualHaishin_SpeedUpMoment"][v.speed.clamp(0, 2) as usize]);
    for (name, action, text) in [
        ("Button", "mh:speed", speed),
        ("next", "mh:next", format!("▶\n\n{}", st("ManualHaishin_Next"))),
        ("replay", "mh:replay", format!("◀◀\n\n{}", st("ManualHaishin_Replay"))),
        ("reset", "mh:reset", format!("■\n\n{}", st("ManualHaishin_Reset"))),
        ("GB", "mh:gb", format!("GB {}", st("ManualHaishin_GB"))),
    ] {
        if let Some(b) = find_by_name(root, name) {
            
            if v.pane == ManualPane::Choten { o.hit.insert(b.id.clone(), action.into()); }
            if let Some(t) = b.children.iter().find(|c| c.name.starts_with("Text")) { o.text.insert(t.id.clone(), text); }
        }
    }
    
    if let Some(t) = find_by_name(root, "editTitle").and_then(|n| n.children.iter().find(|c| c.name.starts_with("Text"))) {
        o.text.insert(t.id.clone(), st("TitleEdit"));
    }
    if let Some(n) = find_by_name(root, "HaisinDetail") {
        o.text.insert(n.id.clone(), format!("N {}", st("Haisin_Watching_Number")));
    }
    if let Some(t) = find_by_name(root, "HaishinTitleInputField (TMP)").and_then(|n| find_by_name(n, "Text")) {
        o.text.insert(t.id.clone(), st("LiveTitle"));
    }
    
    if let Some(t) = find_by_name(root, "HaisinTitle") {
        o.text.insert(t.id.clone(), st("LiveTitle"));
    }
    if let Some(j) = find_by_name(root, "jimaku").and_then(|j| j.children.first()) { o.text.insert(j.id.clone(), v.subtitle.clone()); }
    
    let cat = find_by_name(root, "AnimationCategoryScrollView");
    let key = find_by_name(root, "AnimationKeyScrollView");
    let show = |n: &Option<&Node>, on: bool, o: &mut Over| {
        if let Some(n) = n {
            if on { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
        }
    };
    show(&cat, v.pane == ManualPane::Categories, o);
    show(&key, v.pane == ManualPane::Keys, o);
    if let Some(c) = find_by_name(root, "Close") {
        o.hit.insert(c.id.clone(), "mh:close".into());
    }
    
    
    if let (Some(area), Some(f)) = (find_by_name(root, "tenArea"), &v.anim_frame) {
        if !v.ended {
            o.img.insert(area.id.clone(), format!("../tex/{f}"));
        }
    }
    if v.gb {
        if let Some(g) = find_by_name(root, "greenback") {
            o.on.insert(g.id.clone());
            
            o.solid.insert(g.id.clone());
        }
    }
    if v.ended {
        
        if let Some(g) = find_by_name(root, "EndCard") { o.on.insert(g.id.clone()); }
        if let Some(a) = find_by_name(root, "tenArea") { o.off.insert(a.id.clone()); }
    }
}


fn manual_lines(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let h = 40.0;
    let keep = ((area.h / h) as usize).max(1);
    let first = v.selected.saturating_sub(keep.saturating_sub(1));
    let placeholder = sys_text("live_gen_text_limt").unwrap_or_default();
    for i in first..(first + keep).min(v.fields.len()) {
        let (text, anim) = &v.fields[i];
        let selected = i == v.selected;
        let row = Rect { x: area.x + 4.0, y: area.y + area.h - 4.0 - (i - first + 1) as f32 * h, w: area.w - 32.0, h: h - 4.0 };
        let bg = if selected { [1.0, 0.82, 0.93, 1.0] } else { [0.97, 0.94, 1.0, 1.0] };
        out.push(Item { path: format!("manual/field/{i}"), rect: row, alpha: 1.0, kind: Kind::Image { sprite: Some(solid("__solid")), color: bg, sliced: false } });
        
        let btn = Rect { x: row.x + row.w - 96.0, y: row.y + 4.0, w: 92.0, h: row.h - 8.0 };
        let bc = if anim.is_empty() { [0.9, 0.87, 0.95, 1.0] } else { [1.0, 0.62, 0.82, 1.0] };
        out.push(Item { path: format!("manual/keybtn/{i}"), rect: btn, alpha: 1.0, kind: Kind::Image { sprite: Some(solid("__solid")), color: bc, sliced: false } });
        let label = if anim.is_empty() { "♪".to_string() } else { anim.chars().take(12).collect() };
        out.push(Item { path: format!("manual/keytext/{i}"), rect: Rect { x: btn.x, y: btn.y + btn.h - 16.0, w: btn.w, h: 16.0 }, alpha: 1.0, kind: Kind::Text { text: label, size: 13.0, color: [0.25, 0.1, 0.4, 1.0], align: 4 } });
        let body = if text.is_empty() {
            if selected { "_".to_string() } else { format!("{}. {}", i + 1, placeholder) }
        } else if selected {
            format!("{}. {}_", i + 1, text)
        } else {
            format!("{}. {}", i + 1, text)
        };
        let color = if text.is_empty() && !selected { [0.55, 0.5, 0.6, 1.0] } else { [0.3, 0.14, 0.8, 1.0] };
        out.push(Item { path: format!("manual/text/{i}"), rect: Rect { x: row.x + 6.0, y: row.y + row.h - 20.0, w: row.w - 108.0, h: 20.0 }, alpha: 1.0, kind: Kind::Text { text: body, size: 16.0, color, align: 0 } });
        hits.push(ActionHit { action: format!("mh:sel:{i}"), rect: row });
        hits.push(ActionHit { action: format!("mh:cat:{i}"), rect: btn });
    }
}


fn manual_categories(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let h = 34.0;
    let keep = ((area.h / h) as usize).max(1);
    let mut rows: Vec<(String, Option<String>, String)> = v.categories.iter().map(|(label, icon)| (label.clone(), Some(icon.clone()), String::new())).collect();
    rows.push((sys_text("live_gen_history").unwrap_or_default(), None, "mh:hist".into()));
    rows.push((sys_text("live_gen_unlock").unwrap_or_default(), None, "mh:ret".into()));
    for (i, (label, icon, action)) in rows.into_iter().enumerate().take(keep) {
        let row = Rect { x: area.x + 6.0, y: area.y + area.h - 4.0 - (i + 1) as f32 * h, w: area.w - 32.0, h: h - 4.0 };
        out.push(Item { path: format!("manual/cat/{i}"), rect: row, alpha: 1.0, kind: Kind::Image { sprite: Some(solid("__solid")), color: [0.97, 0.94, 1.0, 1.0], sliced: false } });
        if let Some(icon) = icon {
            out.push(Item { path: format!("manual/caticon/{i}"), rect: Rect { x: row.x + 4.0, y: row.y + 4.0, w: row.h - 8.0, h: row.h - 8.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(solid(&icon)), color: [1.0; 4], sliced: false } });
        }
        out.push(Item { path: format!("manual/cattext/{i}"), rect: Rect { x: row.x + 34.0, y: row.y + row.h - 20.0, w: row.w - 38.0, h: 20.0 }, alpha: 1.0, kind: Kind::Text { text: label, size: 17.0, color: [0.3, 0.14, 0.8, 1.0], align: 0 } });
        hits.push(ActionHit { action: if action.is_empty() { format!("mh:catid:{i}") } else { action }, rect: row });
    }
}


fn manual_keys(v: &ManualView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let h = 26.0;
    let keep = ((area.h / h) as usize).max(1);
    for (i, key) in v.keys.iter().enumerate().take(keep) {
        let row = Rect { x: area.x + 6.0, y: area.y + area.h - 4.0 - (i + 1) as f32 * h, w: area.w - 32.0, h: h - 2.0 };
        let bg = if i % 2 == 0 { [0.97, 0.94, 1.0, 1.0] } else { [1.0, 0.98, 1.0, 1.0] };
        out.push(Item { path: format!("manual/keyrow/{i}"), rect: row, alpha: 1.0, kind: Kind::Image { sprite: Some(solid("__solid")), color: bg, sliced: false } });
        out.push(Item { path: format!("manual/keyname/{i}"), rect: Rect { x: row.x + 4.0, y: row.y + row.h - 17.0, w: row.w - 8.0, h: 18.0 }, alpha: 1.0, kind: Kind::Text { text: key.clone(), size: 15.0, color: [0.3, 0.14, 0.8, 1.0], align: 0 } });
        hits.push(ActionHit { action: format!("mh:key:{i}"), rect: row });
    }
}


#[derive(Clone, Default)]
pub struct PicView {
    
    pub folders: Vec<(String, bool)>,
    
    pub open: Option<(String, Vec<(String, String, bool)>)>,
    
    pub scroll: f32,
}

const PICTURES_JSON: &str = include_str!("../data/pictures.json");
pub const ZIP_COUNT: usize = 30;
const PER_FOLDER: usize = 11;


pub fn picture_list() -> Vec<(String, String)> {
    let v: Vec<serde_json::Value> = serde_json::from_str(PICTURES_JSON).unwrap_or_default();
    v.iter().filter_map(|o| Some((o.get("id")?.as_str()?.to_string(), o.get("file")?.as_str()?.to_string()))).collect()
}


pub fn picture_folders(unlocked_zip: &[i32]) -> Vec<(String, bool)> {
    let all = picture_list();
    let scen = all.iter().filter(|(i, _)| !i.starts_with('@')).count();
    let base = crate::master::system_text_cached().find("PictureFolder").map(|r| crate::stream::body(r, crate::settings::current_lang()).to_string()).unwrap_or_default();
    let mut out = vec![];
    for i in 1..=scen.div_ceil(PER_FOLDER) {
        out.push((if i == 1 { base.clone() } else { format!("{base} {}", i - 1) }, false));
    }
    for z in 1..=ZIP_COUNT {
        out.push((z.to_string(), !unlocked_zip.contains(&(z as i32))));
    }
    out
}


pub fn picture_folder_cells(n: usize, seen: &dyn Fn(&str, &str) -> bool) -> Vec<(String, String, bool)> {
    let all = picture_list();
    let scen: Vec<&(String, String)> = all.iter().filter(|(i, _)| !i.starts_with('@')).collect();
    let fan: Vec<&(String, String)> = all.iter().filter(|(i, _)| i.starts_with('@')).collect();
    let folders = scen.len().div_ceil(PER_FOLDER);
    if n < folders {
        scen.iter().skip(n * PER_FOLDER).take(PER_FOLDER).map(|(i, f)| (i.clone(), f.clone(), seen(i, f))).collect()
    } else {
        fan.iter().skip(n - folders).step_by(ZIP_COUNT).map(|(i, f)| (i.clone(), f.clone(), true)).collect()
    }
}



fn pic_items(v: &PicView, area: Rect, out: &mut Vec<Item>, hits: &mut Vec<ActionHit>) {
    let (cw, ch, gap) = (284.0f32, 240.0f32, 8.0f32);
    let cols = (((area.w - 20.0) / (cw + gap)).floor() as usize).max(1);
    let icon = |name: &str| SpriteRef { png: name.into(), rect: None, border: [0.0; 4], pivot: [0.5, 0.5], ppu: 100.0 };
    let place = |i: usize| {
        let (col, row) = (i % cols, i / cols);
        Rect { x: area.x + 10.0 + col as f32 * (cw + gap), y: area.y + area.h - 10.0 - ch - row as f32 * (ch + gap) + v.scroll, w: cw, h: ch }
    };
    
    let visible = |r: &Rect| r.y >= area.y && r.y + r.h <= area.y + area.h;
    let purple = [0.302, 0.137, 0.812, 1.0];
    let label = |r: Rect, t: &str, out: &mut Vec<Item>| out.push(Item { path: "pic/title".into(), rect: Rect { x: r.x, y: r.y, w: r.w, h: 24.0 }, alpha: 1.0, kind: Kind::Text { text: t.to_string(), size: 18.0, color: [0.3, 0.14, 0.8, 1.0], align: 1 } });
    
    let pic_label = |r: Rect, t: &str, out: &mut Vec<Item>| out.push(Item { path: "pic/title".into(), rect: r, alpha: 1.0, kind: Kind::Text { text: t.to_string(), size: 20.0, color: purple, align: 4 } });
    let folder_icon = |r: Rect, name: &str, out: &mut Vec<Item>| out.push(Item { path: "pic/icon".into(), rect: Rect { x: r.x + (r.w - 64.0) / 2.0, y: r.y + (r.h - 64.0) / 2.0 + 10.0, w: 64.0, h: 64.0 }, alpha: 1.0, kind: Kind::Image { sprite: Some(icon(name)), color: [1.0; 4], sliced: false } });
    match &v.open {
        None => {
            for (i, (name, locked)) in v.folders.iter().enumerate() {
                let r = place(i);
                if !visible(&r) { continue; }
                folder_icon(r, if *locked { "icon_desktop_folder_zip_0.png" } else { "icon_desktop_folder_open1_0.png" }, out);
                label(r, name, out);
                if !locked { hits.push(ActionHit { action: format!("pic:folder:{i}"), rect: r }); }
            }
        }
        Some((name, cells)) => {
            let r = place(0);
            folder_icon(r, "icon_desktop_folder_open2_0.png", out);
            label(r, name, out);
            hits.push(ActionHit { action: "pic:back".into(), rect: r });
            for (i, (id, file, seen)) in cells.iter().enumerate() {
                let rect = place(i + 1);
                if !visible(&rect) { continue; }
                
                let (img, title) = picture_cell(rect);
                if *seen {
                    out.push(Item { path: format!("pic/{i}"), rect: img, alpha: 1.0, kind: Kind::ImageFit { sprite: Some(icon(&format!("pics/{file}.png"))), color: [1.0; 4] } });
                    pic_label(title, id, out);
                    hits.push(ActionHit { action: format!("pic:{id}"), rect });
                } else {
                    out.push(Item { path: format!("pic/{i}"), rect: img, alpha: 1.0, kind: Kind::Image { sprite: Some(icon("__solid")), color: [0.78, 0.74, 0.9, 1.0], sliced: false } });
                    pic_label(title, "?", out);
                }
            }
        }
    }
}


pub struct PanelView {
    pub bgm: i32,
    pub se: i32,
    pub lang: usize,
    
    pub res: usize,
}

const LANG_NODES: [&str; 11] = ["Japanese", "English", "Chinese", "Korean", "Taiwan", "Viet", "French", "Italian", "Germany", "Spanish", "Russia"];

fn panel_overrides(root: &Node, v: &PanelView, o: &mut Over) {
    
    for (id, node) in [("Config_BGM", "BGMText"), ("Config_SE", "SEText"), ("Config_Language", "LanguageText")] {
        if let (Some(t), Some(txt)) = (find_by_name(root, node), sys_text(id)) { o.text.insert(t.id.clone(), txt); }
    }
    for (node, id) in [("ConfirmButton", "Dialog_OK"), ("CloseButton", "Dialog_Cancell")] {
        if let (Some(t), Some(txt)) = (find_by_name(root, node).and_then(|b| find_by_name(b, "Text (TMP)")), sys_text(id)) {
            o.text.insert(t.id.clone(), txt);
        }
    }
    
    o.sliders = Some((v.bgm, v.se));
    for (slider, value, val) in [("BGMSlider", "BGMValue", v.bgm), ("SESlider", "SEValue", v.se)] {
        if let Some(t) = find_by_name(root, value) { o.text.insert(t.id.clone(), val.to_string()); }
        if let Some(sl) = find_by_name(root, slider) {
            o.hit.insert(sl.id.clone(), format!("cp:{}", if slider == "BGMSlider" { "bgm" } else { "se" }));
        }
    }
    for (i, n) in LANG_NODES.iter().enumerate() {
        if let Some(t) = find_by_name(root, n) {
            o.hit.insert(t.id.clone(), format!("cp:lang:{i}"));
            if i != v.lang {
                if let Some(c) = find_by_name(t, "Checkmark") { o.off.insert(c.id.clone()); }
            }
        }
    }
    
    
    for (i, name) in ["max", "equal", "window"].into_iter().enumerate() {
        if let Some(n) = find_by_name(root, name) {
            o.hit.insert(n.id.clone(), format!("cp:res:{i}"));
            if let Some(c) = find_by_name(n, "Checkmark") {
                if i != v.res { o.off.insert(c.id.clone()); } else { o.on.insert(c.id.clone()); }
            }
        }
    }
    if let Some(v) = find_by_name(root, "Vibration") { o.off.insert(v.id.clone()); }
    if let Some(b) = find_by_name(root, "ConfirmButton") { o.hit.insert(b.id.clone(), "cp:ok".into()); }
    if let Some(b) = find_by_name(root, "CloseButton") { o.hit.insert(b.id.clone(), "cp:cancel".into()); }
}


pub struct PillView {
    pub headers: [String; 5],
    pub values: [String; 5],
}





fn badge_overrides(n: &Node, hinted: &[String], o: &mut Over) {
    if let Some(ab) = &n.action_button {
        let on = hinted.contains(&ab.action);
        for c in &n.children {
            if c.name == "Badge" || c.name == "badge" || c.name == "_Hint" || c.name == "Hint" {
                if on { o.on.insert(c.id.clone()); } else { o.off.insert(c.id.clone()); }
            }
        }
    }
    for c in &n.children {
        badge_overrides(c, hinted, o);
    }
}



fn localize_action_labels(n: &Node, o: &mut Over) {
    if let Some(ab) = &n.action_button {
        let target = n.children.iter().find(|c| c.name == "ButtonText" && c.sys.is_none())
            .or_else(|| n.children.iter().find(|c| (c.tmp.is_some() || c.text.is_some()) && c.sys.is_none()));
        if let (Some(t), Some(label)) = (target, act_title(&ab.action)) {
            o.text.insert(t.id.clone(), label);
        }
    }
    for c in &n.children {
        localize_action_labels(c, o);
    }
}

fn label_action_buttons(n: &Node, o: &mut Over) {
    if let Some(ab) = &n.action_button {
        if let Some(t) = n.children.iter().find(|c| c.name == "ButtonText") {
            if let Some(label) = act_title(&ab.action) {
                o.text.insert(t.id.clone(), label);
            }
        }
    }
    for c in &n.children {
        label_action_buttons(c, o);
    }
}


fn label_special_buttons(n: &Node, o: &mut Over) {
    if n.scripts.iter().any(|s| s == "ActionButtonInran" || s == "ActionButtonNeedy") {
        if let (Some(t), Some(tmp)) = (act_title("PlayMakeLove"), n.children.iter().find(|c| c.tmp.is_some())) {
            o.text.insert(tmp.id.clone(), t);
        }
    }
    for c in &n.children {
        label_special_buttons(c, o);
    }
}

fn pill_overrides(root: &Node, v: &PillView, o: &mut Over) {
    
    
    let Some(unit) = find_by_name(root, "yakjoo") else { return };
    let texts: Vec<&Node> = unit.children.iter().filter(|c| c.tmp.is_some() || c.text.is_some()).collect();
    for (i, n) in texts.iter().enumerate().take(10) {
        let text = if i % 2 == 0 { v.headers[i / 2].clone() } else { v.values[i / 2].clone() };
        o.text.insert(n.id.clone(), text);
    }
    
    if let Some(b) = find_by_name(root, "ModerateButton_Dummy") { o.off.insert(b.id.clone()); }
    label_action_buttons(root, o);
}


pub struct KeijibanView {
    pub title: String,
    pub replies: Vec<(i64, String, String)>,
    
    pub read_only: bool,
}

fn keijiban_overrides(root: &Node, v: &KeijibanView, o: &mut Over) {
    
    
    for name in ["TextSuretaiLegacy", "ResNakami"] {
        if let Some(n) = find_by_name(root, name) { o.off.insert(n.id.clone()); }
    }
    if v.read_only {
        if let Some(b) = find_by_name(root, "ButtonRoot") { o.off.insert(b.id.clone()); }
        
        
        if let (Some(sv), Some(b)) = (find_by_name(root, "Scroll View"), o.bounds) {
            o.size.insert(sv.id.clone(), [(b.w - 20.0).max(1.0), b.h.max(1.0)]);
        }
    }
    o.kthread = Some(KThreadData { title: v.title.clone(), replies: v.replies.clone(), ..Default::default() });
    
    if let Some(l) = find_by_name(root, "Image (1)") { o.solid.insert(l.id.clone()); }
    
    label_action_buttons(root, o);
}


pub struct DinderView {
    pub front: String,
    pub chosen: bool,
}

fn dinder_overrides(root: &Node, v: &DinderView, o: &mut Over) {
    if let Some(n) = find_by_name(root, "otoko1") {
        o.img.insert(n.id.clone(), format!("../tinder/{}", v.front));
    }
    if let Some(n) = find_by_name(root, "otoko2") {
        o.off.insert(n.id.clone());
    }
    if let Some(n) = find_by_name(root, "Matching") {
        if v.chosen { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
    }
    if !v.chosen {
        if let Some(n) = find_by_name(root, "Nope") { o.hit.insert(n.id.clone(), "dinder:nope".into()); }
        if let Some(b) = find_by_name(root, "ButtonRoot").and_then(|r| find_by_name(r, "ActionButton")) { o.hit.insert(b.id.clone(), "dinder:like".into()); }
    }
    
    for (node, id) in [("Nope", "Dinder_Nope"), ("ActionButton", "Dinder_Like")] {
        if let (Some(t), Some(txt)) = (find_by_name(root, node).and_then(|n| n.children.iter().find(|c| c.name == "ButtonText")), sys_text(id)) {
            o.text.insert(t.id.clone(), txt);
        }
    }
}


pub struct WristView {
    
    pub bar_y: f32,
    
    pub scars: Vec<f32>,
    
    pub label: String,
}

fn wrist_overrides(root: &Node, v: &WristView, o: &mut Over) {
    
    for name in ["BackGround", "Wrist", "WristcutBar"] {
        if let Some(n) = find_by_name(root, name) { o.solid.insert(n.id.clone()); }
    }
    
    if let Some(b) = find_by_name(root, "WristcutBar") { o.shift.insert(b.id.clone(), (0.0, v.bar_y + 100.0)); }
    
    if let Some(b) = find_by_name(root, "GoButton") {
        o.hit.insert(b.id.clone(), "wrist:go".into());
        if let Some(t) = find_by_name(b, "ButtonText") { o.text.insert(t.id.clone(), v.label.clone()); }
    }
}


pub struct PillSheetView<'a> {
    pub app: &'a str,
    
    pub dose: i32,
    
    pub tekiryou: i32,
    
    pub shake: f32,
}

fn pill_tablets<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
    if n.scripts.iter().any(|s| s == "TabletView") {
        out.push(n);
        return;
    }
    for c in &n.children { pill_tablets(c, out); }
}




fn hide_sheet_badges(n: &Node, in_action: bool, o: &mut Over) {
    let in_action = in_action || n.action_button.is_some();
    if !in_action && (n.name == "Badge" || n.name == "badge") { o.off.insert(n.id.clone()); }
    for c in &n.children { hide_sheet_badges(c, in_action, o); }
}

fn pill_sheet_overrides(root: &Node, v: &PillSheetView, o: &mut Over) {
    let Some(sheet) = ["BronLayout", "DaypassSheet_Layout", "HiporonSheet_Layout"].iter().find_map(|n| find_by_name(root, n)) else { return };
    
    hide_sheet_badges(root, false, o);
    
    o.hit.insert(sheet.id.clone(), format!("pill:dose:{}", v.app));
    if v.shake != 0.0 { o.shift.insert(sheet.id.clone(), (0.0, v.shake)); }
    let mut tabs = vec![];
    pill_tablets(sheet, &mut tabs);
    if tabs.is_empty() {
        
        fn images<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
            if n.name == "Tablet" && n.image.is_some() { out.push(n); }
            for c in &n.children { images(c, out); }
        }
        images(sheet, &mut tabs);
        
        tabs.sort_by(|a, b| b.xf.pos.map_or(0.0, |p| p[1]).partial_cmp(&a.xf.pos.map_or(0.0, |p| p[1])).unwrap_or(std::cmp::Ordering::Equal));
    }
    
    tabs.sort_by(|a, b| a.name.cmp(&b.name));
    for t in tabs.iter().take(v.dose.max(0) as usize) { o.off.insert(t.id.clone()); }
    
    for (n, show) in [(find_by_name(root, "ActionButton"), v.dose == v.tekiryou), (find_by_name(root, "ActionButton (1)"), v.dose > v.tekiryou)] {
        if let Some(n) = n {
            if show { o.on.insert(n.id.clone()); } else { o.off.insert(n.id.clone()); }
        }
    }
    
    if let Some(unit) = find_by_name(root, "yakjoo") {
        fn reset(n: &Node, o: &mut Over) {
            if n.tmp.is_some() || n.text.is_some() { o.shift.insert(n.id.clone(), (0.0, 0.0)); }
            for c in &n.children { reset(c, o); }
        }
        reset(unit, o);
    }
}



const ENDING_REPS_JSON: &str = include_str!("../data/ending_reps.json");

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
    over.bounds = base_for_kind(p, app, over.win_kind).first().and_then(|b| find_by_name(b, "Nakami")).map(|n| layout(&n.xf, rect));
    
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
        if !d.egosa_ms.is_some_and(|ms| ms < 600) { over.lines = lines.map(<[String]>::to_vec); }
        if let (Some(v), Some(c)) = (poke, p.extra.get("TweetPrefab2D").and_then(|t| t.first())) {
            over.poke = Some(PokeData { tweets: v.tweets.clone(), day: v.day, cell: c.clone(), scroll: v.scroll, extra: v.extra, clip_bottom: v.clip_bottom, anims: v.anims.clone(), loading: v.loading.clone(), measure: d.poke_measure });
        }
        if let (Some(v), Some(a), Some(pi)) = (jine, p.extra.get("App_Jine_Ame_2D").and_then(|t| t.first()), p.extra.get("App_Jine_Pi_2D").and_then(|t| t.first())) {
            over.jine = Some(JineData { stamps_hidden: v.stamps_hidden, msgs: v.msgs.clone(), births: v.births.clone(), now: v.now, options: v.options.clone(), input: v.input.clone(), scroll: v.scroll, read_last: v.read_last, ame: a.clone(), pi: pi.clone() });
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
    if let Some(ms) = d.egosa_ms.filter(|&ms| ms >= 600 && ms < 2200) {
        if let Some(area) = out.iter().find(|it| it.path == "list").map(|it| it.rect) {
            let top = area.y + area.h - EGOSA_TOP;
            let scale = 1.0 - (1.0 - ((ms - 600) as f32 / 600.0).min(1.0)).powi(2);
            let fade = ms.saturating_sub(1200) as f32 / 1000.0;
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
mod tests {
    use super::*;
    use crate::live;

    #[test]
    fn scene_has_desktop_structure() {
        let s = main_scene();
        assert_eq!(s.len(), 16);
        let panel = find(&s, "MainPanel").expect("MainPanel");
        let names: Vec<&str> = panel.children.iter().map(|c| c.name.as_str()).collect();
        for want in ["ShortCutParent", "WindowParent", "Taskbar", "NotificationParent"] {
            assert!(names.contains(&want), "{want} in {names:?}");
        }
    }

    #[test]
    fn layout_rules_match_unity() {
        let parent = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
        
        let xf = Xf { ui: true, pos: Some([10.0, 20.0]), scale: None, amin: Some([0.5, 0.5]), amax: Some([0.5, 0.5]), size: Some([200.0, 100.0]), pivot: Some([0.5, 0.5]) };
        assert_eq!(layout(&xf, parent), Rect { x: 960.0 + 10.0 - 100.0, y: 540.0 + 20.0 - 50.0, w: 200.0, h: 100.0 });
        
        let xf = Xf { ui: true, pos: Some([0.0, 0.0]), scale: None, amin: Some([0.0, 0.0]), amax: Some([1.0, 1.0]), size: Some([-20.0, -40.0]), pivot: Some([0.5, 0.5]) };
        assert_eq!(layout(&xf, parent), Rect { x: 10.0, y: 20.0, w: 1900.0, h: 1040.0 });
        
        let xf = Xf { ui: true, pos: Some([8.0, -8.0]), scale: None, amin: Some([0.0, 1.0]), amax: Some([1.0, 1.0]), size: Some([-20.0, 26.0]), pivot: Some([0.0, 1.0]) };
        let r = layout(&xf, Rect { x: 100.0, y: 100.0, w: 700.0, h: 400.0 });
        assert_eq!(r, Rect { x: 108.0, y: 500.0 - 8.0 - 26.0, w: 680.0, h: 26.0 });
        
        let t = Xf { ui: false, pos: None, scale: None, amin: None, amax: None, size: None, pivot: None };
        assert_eq!(layout(&t, parent), parent);
    }

    #[test]
    fn main_panel_fills_canvas_and_taskbar_is_a_bar() {
        let s = main_scene();
        let list = draw_list(&s, Some("MainPanel"));
        let panel = list.iter().find(|i| i.path.ends_with("MainPanel")).expect("панель рисуется");
        assert_eq!((panel.rect.w, panel.rect.h), (CANVAS_W, CANVAS_H));
        let bar = list.iter().find(|i| i.path.ends_with("MainPanel/Taskbar")).expect("панель задач");
        assert_eq!(bar.rect.h, 48.0);
        assert!(bar.rect.w > 1200.0 && bar.rect.w <= CANVAS_W, "{:?}", bar.rect);
        assert!(bar.rect.y < 60.0, "панель задач прижата к низу: {:?}", bar.rect);
        
        assert!(!list.iter().any(|i| i.path.contains("liveend")));
        
        assert!(!list.iter().any(|i| i.path.contains("DebugEventView")));
    }

    #[test]
    fn diary_shortcuts_follow_progress_and_reset_on_older_save() {
        let mut roots = main_scene();
        for (psyche, love) in [(4, 1), (2, 4), (0, 0)] {
            sync_diaries(&mut roots, psyche, love);
            let hits = shortcuts(&roots);
            for i in 1..=4 {
                assert_eq!(hits.iter().any(|h| h.app == format!("Psyche{i}")), psyche >= i);
                assert_eq!(hits.iter().any(|h| h.app == format!("Event_Diary00{i}")), love == 5 - i);
            }
        }
    }

    #[test]
    fn shortcuts_map_to_real_apps() {
        let hits = shortcuts(&main_scene());
        let by: std::collections::HashMap<&str, &Hit> = hits.iter().map(|h| (h.name.as_str(), h)).collect();
        
        for (name, app) in [("asobu", "Asobu"), ("neru", "Sleep"), ("okusuri", "Pills"), ("internet", "Internet"), ("Odekake", "GoOut"), ("Live", "NetaChoose")] {
            let h = hits.iter().find(|h| h.name == name && h.app == app).unwrap_or_else(|| panic!("{name}: {:?}", by.get(name)));
            assert!(h.rect.w > 10.0 && h.rect.h > 10.0 && h.rect.x >= 0.0 && h.rect.x + h.rect.w <= CANVAS_W, "{h:?}");
        }
        
        for app in ["Poketter", "Jine", "TaskManager", "LoadData"] {
            let h = hits.iter().find(|h| h.app == app).unwrap_or_else(|| panic!("{app}"));
            assert!(h.on_taskbar, "{app} должен быть на панели задач");
        }
        assert!(!by["asobu"].on_taskbar && !by["neru"].on_taskbar, "ярлыки стола под окнами");
        assert!(by["StartButton"].on_taskbar);
        assert!(!hits.iter().any(|h| h.app == "Hakkyo"), "служебные ярлыки не кликаются");
    }

    #[test]
    fn hakkyo_window_shows_gjhf_and_submits_from_both_buttons() {
        
        let p = prefabs();
        let (items, hits) = window_layout(&p, "Hakkyo", "Hakkyo", Rect { x: 0.0, y: 0.0, w: 812.0, h: 325.0 }, &|_| None);
        assert_eq!(hits.iter().filter(|h| h.action == "hakkyo:submit").count(), 2, "{hits:?}");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Gjhf.")), "текст окна");
        let ok = sys_text("Dialog_OK").unwrap();
        let cancel = sys_text("Dialog_Cancell").unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok)), "OK");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &cancel)), "Cancel");
    }

    #[test]
    fn hakkyo_shortcuts_click_only_when_parent_alpha_is_on() {
        let roots = main_scene();
        assert!(!shortcuts(&roots).iter().any(|h| h.app == "Hakkyo"), "alpha = 0: ярлыки невидимы");
        let mut on = main_scene();
        set_alpha(&mut on, "HakkyoShortCutParent", 1.0);
        let all = shortcuts(&on);
        let hits: Vec<&Hit> = all.iter().filter(|h| h.app == "Hakkyo").collect();
        assert!(!hits.is_empty(), "день 4: кликаются как окно `Hakkyo`");
        assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "{hits:?}");
    }

    #[test]
    fn die_window_shows_horror_title_and_submits_after_sine() {
        
        let p = prefabs();
        let (items, hits) = window_layout(&p, "Die", "Die", Rect { x: 0.0, y: 0.0, w: 812.0, h: 325.0 }, &|_| None);
        assert_eq!(hits.iter().filter(|h| h.action == "die:submit").count(), 2, "{hits:?}");
        let ten = crate::master::ten_comment();
        let want = crate::stream::talk(&ten, "Ending_KowaiInternet_Day3_Title", crate::settings::current_lang()).unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == want)), "текст `DIE` из `tencomment`");
        
        let ok = sys_text("Dialog_OK").unwrap();
        let labels = items.iter().filter(|i| i.path.contains("ButtonRoot") && matches!(&i.kind, Kind::Text { .. })).count();
        assert!(labels >= 2, "подписи кнопок: {labels}");
        assert!(items.iter().filter(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &ok)).count() >= 2);
    }

    #[test]
    fn secret_txt_window_shows_system_text_with_picture_below() {
        let p = prefabs();
        let (items, _) = window_layout_dyn(&p, "TextEditor", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 }, &|_| None, &Dyn::default());
        let text = items.iter().find(|i| i.path.ends_with("/Content/Text (TMP)")).expect("текст страницы");
        let Kind::Text { text: t, size, .. } = &text.kind else { panic!("{text:?}") };
        
        assert_eq!(t.replace("\r", ""), sys_text("System_secret_Contents").unwrap().replace('\r', ""));
        assert!(!t.contains("賃料"));
        
        assert_eq!(*size, 20.0);
        
        let pic = items.iter().find(|i| i.path.ends_with("/Content/Image")).expect("картинка");
        match &pic.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "pics/auto_ending.png"),
            k => panic!("{k:?}"),
        }
        let lines: usize = t.replace('\r', "").split('\n').map(|p| crate::ui::wrap_px(p, text.rect.w, *size).len().max(1)).sum();
        let text_bottom = text.rect.y + text.rect.h - lines as f32 * size * 1.25;
        assert!(pic.rect.y + pic.rect.h <= text.rect.y + text.rect.h + 0.5, "картинка ниже верха текста");
        assert!(text_bottom + 0.5 >= pic.rect.y + pic.rect.h - 40.0, "картинка начинается у нижнего края текста: {text_bottom} / {:?}", pic.rect);
    }

    #[test]
    fn secret_txt_opens_only_in_completed_mode() {
        use crate::settings::Settings;
        
        let hits = shortcuts(&main_scene());
        let h = hits.iter().find(|h| h.name == "himitu").expect("ярлык himitu");
        assert_eq!(h.app, "TextEditor");
        
        let mut s = Settings::default();
        for e in crate::boot::ENDING_TYPES.iter().filter(|e| **e != "Ending_Completed" && **e != "Ending_NetShut").skip(1) {
            s.add_mita_end(e);
        }
        assert!(!s.all_endings_seen());
        assert!(!shortcut_openable(&h.app, false));
        
        let missing = *crate::boot::ENDING_TYPES.iter().find(|e| **e != "Ending_Completed" && **e != "Ending_NetShut" && !s.has_seen(e)).unwrap();
        s.add_mita_end(missing);
        assert!(s.all_endings_seen());
        assert!(shortcut_openable(&h.app, true));
        
        assert!(shortcut_openable("Asobu", false) && shortcut_openable("Pills", false));
    }

    #[test]
    fn kakusinikuru_webcam_covers_secret_icon() {
        
        
        
        let icon = shortcuts(&main_scene()).iter().find(|h| h.name == "himitu").expect("ярлык himitu").rect;
        let mut wins = crate::windows::Windows::new();
        wins.new_window("Webcam", false).unwrap();
        
        wins.toggle_maximize("Webcam");
        wins.reset_size("Webcam");
        wins.place_window("Webcam", 591.0, 852.0);
        let w = wins.get("Webcam").unwrap();
        assert_eq!((w.x, w.y, w.w, w.h), (591.0, 852.0, 716.0, 508.0));
        
        let win = Rect { x: 242.0 + w.x, y: w.y - w.h, w: w.w, h: w.h };
        assert!(win.x <= icon.x && icon.x + icon.w <= win.x + win.w, "ярлык по X внутри окна: {win:?} vs {icon:?}");
        assert!(win.y <= icon.y && icon.y + icon.h <= win.y + win.h, "ярлык по Y внутри окна: {win:?} vs {icon:?}");
        
        
        wins.toggle_maximize("Webcam");
        let m = wins.get("Webcam").unwrap();
        assert_eq!((m.w, m.h), (716.0, 508.0));
        wins.toggle_maximize("Webcam");
        let m = wins.get("Webcam").unwrap();
        assert_eq!((m.x, m.w, m.h), (0.0, CANVAS_W - 2.0 * SIDE_BAR_W, 1020.0));
    }

    #[test]
    fn jine_window_title_starts_after_header_icon() {
        let p = prefabs();
        let r = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
        let list = window_draw_list(&p, "Jine", "JINE", r);
        let icon = list.iter().find(|i| i.path.ends_with("/Header/Icon")).unwrap();
        let title = list.iter().find(|i| i.path.ends_with("/Header/Title")).unwrap();
        assert!(title.rect.x >= icon.rect.x + icon.rect.w, "icon={:?}, title={:?}", icon.rect, title.rect);
    }

    #[test]
    fn app_prefabs_and_window_frame() {
        let p = prefabs();
        assert_eq!(p.apps.len(), 76);
        assert_eq!(p.apps["Internet"].prefab, "App_Internet");
        assert_eq!(p.apps["Jine"].prefab, "App_JINE_2D");
        assert_eq!(p.window_base[0].name, "WindowBase2D");
        let r = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
        let list = window_draw_list(&p, "Internet", "インターネット", r);
        assert!(list.iter().any(|i| i.path.contains("/content/")), "содержимое приложения внутри Nakami");
        let title = list.iter().find(|i| i.path.ends_with("/Header/Title")).expect("заголовок");
        assert!(matches!(&title.kind, Kind::Text { text, .. } if text == "インターネット"), "плейсхолдер заменён именем приложения");
        assert!(list.iter().any(|i| i.path.contains("/Header")), "заголовок окна");
        assert!(matches!(&title.kind, Kind::Text { size, .. } if *size <= title.rect.h * 0.6 + 0.01), "текст заголовка не выше строки");
        assert!(list.iter().any(|i| !i.path.contains("/content/") && matches!(&i.kind, Kind::Image { sprite: Some(_), .. })), "рамка окна рисуется спрайтами");
        for i in list.iter().filter(|i| !i.path.contains("/content/")) {
            
            if let Kind::Image { sprite: None, color, .. } = &i.kind {
                if color[3] <= 0.01 { continue; }
            }
            let (a, b) = (i.rect, r);
            assert!(a.x >= b.x - 1.0 && a.y >= b.y - 1.0 && a.x + a.w <= b.x + b.w + 1.0 && a.y + a.h <= b.y + b.h + 1.0, "{} {:?} вне {:?}", i.path, a, b);
        }
    }

    #[test]
    fn internet_action_at_first_item() {
        
        
        let p = prefabs();
        let r = Rect { x: 421.0, y: 80.0, w: 595.0, h: 622.0 };
        
        for pt in [(560.0, 475.0), (760.0, 490.0), (880.0, 470.0)] {
            assert_eq!(action_at(&p, "Internet", r, pt).as_deref(), Some("InternetPoketter"), "{pt:?}");
        }
        assert!(window_hovers(&p, "Internet", r, &[]).iter().any(|h| h.rect.w > 10.0), "у пункта есть TooltipCaller");
    }

    #[test]
    fn window_buttons_are_bound_to_actions() {
        let p = prefabs();
        let r = Rect { x: 400.0, y: 300.0, w: 700.0, h: 400.0 };
        let want = [
            ("Asobu", vec!["EntameGame", "PlayIchatuku", "PlayMakeLove"]),
            ("Sleep", vec!["SleepToTwilight", "SleepToNight", "SleepToTomorrow"]),
            ("Internet", vec!["InternetPoketter", "InternetPoketterEgosa", "InternetYoutube", "open:Keijiban", "open:Dinder"]),
        ];
        for (app, acts) in want {
            let (_, hits) = window_layout(&p, app, app, r, &|_| None);
            let got: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
            assert_eq!(got, acts, "{app}");
            assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "{app}: {hits:?}");
        }
        let (_, go) = window_layout(&p, "GoOut", "GoOut", r, &|_| None);
        let go: Vec<_> = go.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
        assert_eq!(go.len(), 16, "19 мест, из них 3 скрыты до открытия по сюжету");
        assert!(go.iter().any(|h| h.action == "OdekakeShibuya"));
        for hidden in ["OdekakeGinga", "OdekakeZikka", "OdekakeOdaiba"] {
            assert!(!go.iter().any(|h| h.action == hidden), "{hidden} скрыто");
        }
        
        let open = GoOutView { ginga: true };
        let (_, g2) = window_layout_dyn(&p, "GoOut", "GoOut", r, &|_| None, &Dyn { goout: Some(&open), ..Default::default() });
        let g2: Vec<_> = g2.into_iter().filter(|h| !h.action.starts_with("win:")).collect();
        assert_eq!(g2.len(), 17, "станция `Ginga` включена: {g2:?}");
        assert!(g2.iter().any(|h| h.action == "OdekakeGinga"));
        assert!(!g2.iter().any(|h| h.action == "OdekakeZikka" || h.action == "OdekakeOdaiba"));
    }

    #[test]
    fn time_pass_dialog_has_confirm_and_cancel() {
        let p = prefabs();
        let r = Rect { x: 320.0, y: 300.0, w: 812.0, h: 352.0 };
        let (items, hits) = window_layout(&p, "TimePassDialog", "Подтвердить", r, &|_| None);
        let body = items.iter().find(|i| i.path.ends_with("/Body/Text (TMP)")).and_then(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
        assert_eq!(body.as_deref(), sys_text("System_AlertHaishin").as_deref());
        assert!(hits.iter().any(|h| h.action == "timepass:ok"), "{hits:?}");
        assert!(hits.iter().any(|h| h.action == "timepass:cancel"), "{hits:?}");
        let label = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).and_then(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
        assert_eq!(label("/ConfirmButton/Text (TMP)").as_deref(), sys_text("Dialog_OK").as_deref());
        assert_eq!(label("/CloseButton/Text (TMP)").as_deref(), sys_text("Dialog_Cancell").as_deref());
    }

    #[test]
    fn task_manager_shows_live_stats() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 600.0, h: 400.0 };
        let stat = |t: i32| Some((1000 + t, 2000 + t, format!("L{t}")));
        let (items, _) = window_layout(&p, "TaskManager", "TM", r, &stat);
        let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        for t in ["1002", "1003", "1004", "1005", "/2003", "/2005"] {
            assert!(texts.contains(&t), "{t} нет среди {texts:?}");
        }
        assert!(!texts.contains(&"ストレス（+20）"), "плейсхолдер подписи заменён");
        assert!(texts.contains(&"L3"));
    }

    
    
    
    #[test]
    fn graph_balloon_moves_by_local_position() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 400.0, h: 357.0 };
        let mut h = GraphHistory::new();
        let mut g = GraphValue::new(90, 100, "L".into());
        g.delta = 5;
        g.since = 2.0; 
        h.insert(3, g);
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", r, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let content = Rect { x: r.x + 8.0, y: r.y + 22.0, w: r.w - 20.0, h: r.h - 64.0 };
        let balloon = items.iter().find(|i| i.path.contains("/Stress/balloon") && !i.path.contains("/Topic")).expect("балун Stress");
        
        let slide_w = content.w - 16.0;
        let want_x = content.x + 8.0 + 0.5 * slide_w - 38.0;
        
        let expect_x = want_x.min(content.x + content.w - balloon.rect.w);
        assert!((balloon.rect.x - expect_x).abs() < 0.01, "balloon x {} ≠ {expect_x}", balloon.rect.x);
        
        let topic = sys_text("Status_Stress80").unwrap();
        let t = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &topic)).expect("Topic");
        assert!(t.rect.x >= content.x, "Topic обрезан слева: {:?} < {:?}", t.rect.x, content.x);
        assert!(t.rect.x < balloon.rect.x + balloon.rect.w, "Topic внутри балуна");
    }

    
    #[test]
    fn action_at_finds_button_under_point() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 578.0, h: 321.0 };
        let (_, hits) = window_layout(&p, "Asobu", "Asobu", r, &|_| None);
        let hit = hits.iter().find(|h| h.action == "EntameGame").expect("кнопка «Игры»");
        let point = (hit.rect.x + hit.rect.w / 2.0, hit.rect.y + hit.rect.h / 2.0);
        assert_eq!(action_at(&p, "Asobu", r, point).as_deref(), Some("EntameGame"));
        assert_eq!(action_at(&p, "Asobu", r, (r.x + 1.0, r.y + r.h - 1.0)), None);
    }

    
    
    #[test]
    fn disabled_and_hidden_action_buttons_follow_set_status() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 578.0, h: 321.0 };
        let disabled = ["EntameGame".to_string()];
        let hidden = ["PlayMakeLove".to_string()];
        let (items, hits) = window_layout_dyn(
            &p,
            "Asobu",
            "Asobu",
            r,
            &|_| None,
            &Dyn { disabled: Some(&disabled), hidden: Some(&hidden), ..Default::default() },
        );
        assert!(hits.iter().any(|h| h.action == "EntameGame"), "Yada остаётся кликабельной зоной");
        assert!(!hits.iter().any(|h| h.action == "PlayMakeLove"), "Invisible не ловит клик");
        let icon = |list: &[Item]| {
            list.iter()
                .find(|i| i.path.ends_with("/ShortcutPrefab/Image"))
                .map(|i| match &i.kind {
                    Kind::Image { color, .. } => *color,
                    _ => [1.0; 4],
                })
                .expect("иконка «Игры»")
        };
        let base = window_layout(&p, "Asobu", "Asobu", r, &|_| None).0;
        let dim = icon(&items);
        let normal = icon(&base);
        assert!(dim[0] < normal[0] && dim[3] <= normal[3], "кнопка не погашена: {dim:?} vs {normal:?}");
    }

    #[test]
    fn vertical_group_stacks_children_top_down() {
        let l = Layout { vertical: true, pad: [0.0; 4], spacing: 8.0, align: 0, control_w: true, control_h: true, expand_w: true, expand_h: true };
        let v = layout_slots(&l, Rect { x: 0.0, y: 0.0, w: 100.0, h: 416.0 }, &[[0.0; 2]; 4]);
        assert_eq!(v.len(), 4);
        assert!(v[0].y > v[1].y && v[1].y > v[2].y, "первый сверху");
        assert!((v[0].h - 98.0).abs() < 0.01 && (v[0].y - 318.0).abs() < 0.01);
        assert!((v[3].y - 0.0).abs() < 0.01);
    }

    #[test]
    fn graph_history_samples_on_tick() {
        let mut h = GraphHistory::new();
        let stress = std::cell::Cell::new(50);
        let get = |t: i32| match t {
            2 => (7, 100),
            3 => (stress.get(), 100),
            _ => (10, 100),
        };
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
        let g = &h[&3];
        assert_eq!(g.history.len(), 30, "Initialize: 30 нулей");
        assert!(g.history.iter().all(|x| *x == 0.0));
        assert_eq!(g.delta, 0, "первый кадр — не изменение");
        
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, true);
        let g = &h[&3];
        assert_eq!(*g.history.last().unwrap(), 0.5);
        assert_eq!(g.history.len(), 30);
        
        stress.set(80);
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
        let g = &h[&3];
        assert_eq!(g.delta, 30, "NewValue: +30");
        assert_eq!(*g.history.last().unwrap(), 0.5);
        for _ in 0..40 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, true); }
        let g = &h[&3];
        assert_eq!(g.history.len(), 30, "держим 30 отсчётов");
        assert_eq!(*g.history.last().unwrap(), 0.8);
        
        let f = &h[&2];
        assert!(f.history.iter().all(|x| *x == 0.0));
        assert_eq!(f.delta, 0);
    }

    
    
    #[test]
    fn follower_value_counts_up_without_bars() {
        let mut h = GraphHistory::new();
        let fol = std::cell::Cell::new(100);
        let get = |t: i32| if t == 2 { (fol.get(), 100) } else { (10, 100) };
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
        fol.set(1100);
        update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false);
        let f = &h[&2];
        assert_eq!(f.delta, 1000);
        assert_eq!(f.value, 1100);
        assert!(f.history.iter().all(|x| *x == 0.0), "история подписчиков не пишется");
        assert_eq!(graph_value_text(f), "100", "до 0.2 с — прежнее значение");
        
        for _ in 0..12 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
        assert_ne!(graph_value_text(&h[&2]), "100");
        for _ in 0..48 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
        assert_eq!(graph_value_text(&h[&2]), "1100");
        
        for _ in 0..360 { update_graphs(&mut h, &get, |t| format!("L{t}"), 1.0 / 60.0, false); }
        assert_eq!(h[&2].delta, 0);
    }

    #[test]
    fn graph_bars_use_their_own_history() {
        let p = prefabs();
        let mut h = GraphHistory::new();
        let mut g = GraphValue::new(60, 100, "L".into());
        g.history[28] = 0.3;
        g.history[29] = 0.6;
        h.insert(3, g);
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).unwrap();
        let bar = |n: usize| items.iter().find(|i| i.path.contains(&format!("/Stress/graph/Image ({n})"))).unwrap();
        assert!((bar(30).rect.h - bg.rect.h * 0.6).abs() < 0.01, "своё значение истории");
        assert!((bar(29).rect.h - bg.rect.h * 0.3).abs() < 0.01);
        assert_eq!(bar(1).rect.h, 0.0, "незаполненный отсчёт — 0");
        assert!((bar(1).rect.y - bg.rect.y).abs() < 0.01);
    }

    
    
    #[test]
    fn taskmanager_graph_balloon_fits_window() {
        let p = prefabs();
        let mut h = GraphHistory::new();
        let mut g = GraphValue::new(59, 100, "L".into());
        g.delta = 39;
        g.since = 2.0;
        h.insert(3, g);
        let win = Rect { x: 0.0, y: 0.0, w: 400.0, h: 357.0 };
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", win, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let balloon = items.iter().find(|i| i.path.ends_with("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. })).expect("балун");
        let topic = items.iter().find(|i| i.path.ends_with("/Stress/balloon/Topic") && matches!(&i.kind, Kind::Text { .. })).expect("тема");
        assert!(balloon.rect.x >= -0.01 && balloon.rect.x + balloon.rect.w <= win.w + 0.01, "балун вне окна: {:?} (окно {win:?})", balloon.rect);
        assert!(topic.rect.x >= balloon.rect.x - 0.01 && topic.rect.x + topic.rect.w <= balloon.rect.x + balloon.rect.w + 0.01, "текст вне балуна: {:?} / {:?}", topic.rect, balloon.rect);
    }

    #[test]
    fn graph_balloon_shows_delta_then_topic() {
        let p = prefabs();
        let has_icon = |items: &[Item]| items.iter().any(|i| i.path.ends_with("/Stress/Moji/Image") && i.sprite().is_some_and(|s| s.png == "icon_status_stress.png"));
        let mut h = GraphHistory::new();
        let mut g = GraphValue::new(80, 100, "L".into());
        g.delta = 5;
        g.since = 0.2;
        h.insert(3, g);
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")), "NewValue: diffText");
        assert!(has_icon(&items));
        assert!(items.iter().any(|i| i.path.contains("/Stress/balloon") && matches!(&i.kind, Kind::Image { .. })));
        
        h.get_mut(&3).unwrap().since = 2.0;
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let topic = sys_text("Status_Stress80").unwrap();
        assert!(has_icon(&items));
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.as_str() == topic)), "TopicStress(80)");
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "+5")));
    }

    #[test]
    fn graph_value_typing_shows_old_then_new() {
        let mut g = GraphValue::new(90, 100, "L".into());
        g.delta = 85;
        g.since = 0.1;
        assert_eq!(graph_value_text(&g), "5", "до 0.2 с — прежнее значение");
        g.since = 0.5;
        let mid = graph_value_text(&g);
        assert_eq!(mid.chars().count(), 2, "две цифры нового значения: {mid}");
        g.since = 0.9;
        assert_eq!(graph_value_text(&g), "90", "после 0.8 с — новое значение");
    }

    #[test]
    fn status_icon_matches_status() {
        assert_eq!(status_icon(2), Some("icon_status_follower.png"));
        assert_eq!(status_icon(3), Some("icon_status_stress.png"));
        assert_eq!(status_icon(4), Some("icon_status_love.png"));
        assert_eq!(status_icon(5), Some("icon_status_yami.png"));
        let p = prefabs();
        let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((10, 100, "L".into())));
        for (row, png) in [("Follower", "icon_status_follower.png"), ("Stress", "icon_status_stress.png"), ("Love", "icon_status_love.png"), ("Yami", "icon_status_yami.png")] {
            let icon = items.iter().find(|i| i.path.contains(&format!("/{row}/Moji/Image"))).unwrap();
            match &icon.kind {
                Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, png, "{row}"),
                k => panic!("{row}: {k:?}"),
            }
        }
    }

    #[test]
    fn status_topic_follows_value_thresholds() {
        assert_eq!(status_topic(3, 0).unwrap(), sys_text("Status_Stress00").unwrap());
        assert_eq!(status_topic(3, 19).unwrap(), sys_text("Status_Stress00").unwrap());
        assert_eq!(status_topic(3, 20).unwrap(), sys_text("Status_Stress20").unwrap());
        assert_eq!(status_topic(3, 79).unwrap(), sys_text("Status_Stress60").unwrap());
        assert_eq!(status_topic(3, 80).unwrap(), sys_text("Status_Stress80").unwrap());
        assert_eq!(status_topic(4, 40).unwrap(), sys_text("Status_Affection40").unwrap());
        assert_eq!(status_topic(5, 0).unwrap(), sys_text("Status_Mental00").unwrap());
        assert!(status_topic(2, 0).is_none(), "у Follower темы нет");
    }

    #[test]
    fn graph_bars_fill_by_value_over_max() {
        let p = prefabs();
        let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((50, 100, "L".into())));
        
        let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).expect("фон графика");
        let bars: Vec<&Item> = items.iter().filter(|i| i.path.contains("/Stress/graph/Image (")).collect();
        assert_eq!(bars.len(), 30, "30 полос истории");
        for b in &bars {
            assert!((b.rect.h - bg.rect.h / 2.0).abs() < 0.01, "заливка 50/100: {:?} из {:?}", b.rect, bg.rect);
            assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса растёт от низа");
        }
        
        let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| Some((100, 100, "L".into())));
        let bg = items.iter().find(|i| i.path.contains("/Stress/graph") && i.path.ends_with("/graph")).unwrap();
        let bar = items.iter().find(|i| i.path.contains("/Stress/graph/Image (1)")).unwrap();
        assert!((bar.rect.h - bg.rect.h).abs() < 0.01);
        
        let danger = |v: i32| {
            let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &move |t| Some((if t == 3 { v } else { 10 }, 100, "L".into())));
            let value = items.iter().find(|i| i.path.contains("/Stress/Moji/Value")).unwrap();
            match &value.kind { Kind::Text { color, .. } => *color, _ => panic!() }
        };
        assert!(danger(80)[0] > 0.8 && danger(80)[1] < 0.5, "Stress 80 — красный");
        assert!(danger(79)[2] > 0.7, "Stress 79 — синий");
    }

    #[test]
    fn task_manager_bars_do_not_overlap() {
        let p = prefabs();
        let (items, _) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|t| Some((t, t, format!("L{t}"))));
        let ys: Vec<f32> = ["L2", "L3", "L4", "L5"].iter().map(|l| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == l)).unwrap().rect.y).collect();
        assert!(ys[0] > ys[1] && ys[1] > ys[2] && ys[2] > ys[3], "{ys:?}");
    }

    
    
    
    
    #[test]
    fn task_manager_text_and_graph_rects_match_prefab() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 600.0, h: 400.0 };
        let (items, _) = window_layout(&p, "TaskManager", "TM", r, &|t| Some((t, t, format!("L{t}"))));
        
        let content = Rect { x: r.x + 8.0, y: r.y + 22.0, w: r.w - 20.0, h: r.h - 64.0 };
        let slide = Rect { x: content.x + 8.0, y: content.y + 8.0, w: content.w - 16.0, h: content.h - 16.0 };
        let row_h = (slide.h - 8.0 * 3.0) / 4.0; 
        let row = |i: usize| Rect { x: slide.x, y: slide.y + slide.h - (i as f32 + 1.0) * row_h - i as f32 * 8.0, w: slide.w, h: row_h };
        let moji = |i: usize| { let rw = row(i); Rect { x: rw.x, y: rw.y + (row_h - 40.0) / 2.0, w: rw.w, h: 40.0 } };
        let find = |suffix: &str| items.iter().find(|i| i.path.contains(suffix)).unwrap_or_else(|| panic!("нет {suffix}"));
        for (i, name) in ["Follower", "Stress", "Love", "Yami"].iter().enumerate() {
            let m = moji(i);
            
            let label = find(&format!("/{name}/Moji/Label"));
            assert!((label.rect.x - (m.x + 60.0)).abs() < 0.01, "{name} label x: {:?}", label.rect);
            assert!((label.rect.y - (m.y + m.h + 2.0 - 16.0)).abs() < 0.01, "{name} label y: {:?}", label.rect);
            assert!((label.rect.w - 400.0).abs() < 0.01 && (label.rect.h - 16.0).abs() < 0.01, "{name} label size: {:?}", label.rect);
            match &label.kind {
                Kind::Text { size, text, align, .. } => {
                    assert_eq!(*size, 16.0, "{name} label кегль (160 × localScale 0.1)");
                    assert!(align & TEXT_OVERFLOW != 0, "{name} label: Unity Text не ужимается (overflow)");
                    assert_eq!(text, &format!("L{}", 2 + i), "{name}");
                }
                k => panic!("{k:?}"),
            }
            
            let value = find(&format!("/{name}/Moji/Value"));
            assert!((value.rect.x - (m.x + 60.0)).abs() < 0.01, "{name} value x: {:?}", value.rect);
            assert!((value.rect.y - (m.y + 20.0 + 4.0 - 24.0)).abs() < 0.01, "{name} value y: {:?}", value.rect);
            assert!((value.rect.w - 72.0).abs() < 0.01 && (value.rect.h - 24.0).abs() < 0.01);
            match &value.kind {
                Kind::Text { size, align, .. } => {
                    assert_eq!(*size, if i == 0 { 40.0 } else { 24.0 }, "{name} value кегль");
                    assert!(align & TEXT_OVERFLOW != 0, "{name} value: кегль не подгоняется под 24 px");
                }
                k => panic!("{k:?}"),
            }
            
            if i == 0 {
                assert!(!items.iter().any(|it| it.path.contains("/Follower/Moji/MaxStatus")), "у Follower нет /max");
            } else {
                let max = find(&format!("/{name}/Moji/MaxStatus"));
                assert!((max.rect.x - (m.x + 132.0)).abs() < 0.01, "{name} max x: {:?}", max.rect);
                assert!((max.rect.y - m.y).abs() < 0.01, "{name} max y: {:?}", max.rect);
                assert!((max.rect.w - 96.0).abs() < 0.01 && (max.rect.h - 16.0).abs() < 0.01);
                assert!(matches!(&max.kind, Kind::Text { text, .. } if text == &format!("/{}", 2 + i)));
            }
            
            if i == 0 {
                assert!(!items.iter().any(|it| it.path.contains("/Follower/graph") && it.path.ends_with("/graph")), "у Follower графика нет");
            } else {
                let g = items.iter().find(|it| it.path.ends_with(&format!("/{name}/graph"))).expect("graphBg");
                assert!((g.rect.x - (m.x + 228.0)).abs() < 0.01, "{name} graph x: {:?}", g.rect);
                assert!((g.rect.y - (row(i).y + 4.0)).abs() < 0.01, "{name} graph y: {:?}", g.rect);
                assert!((g.rect.w - (slide.w - 232.0)).abs() < 0.01, "{name} graph width: {:?}", g.rect);
                assert!((g.rect.h - (row_h - 8.0)).abs() < 0.01, "{name} graph height: {:?}", g.rect);
            }
        }
    }

    
    
    #[test]
    fn task_manager_graph_bars_are_a_row_with_distinct_heights() {
        let p = prefabs();
        let mut h = GraphHistory::new();
        let mut g = GraphValue::new(60, 100, "L".into());
        for (i, v) in g.history.iter_mut().enumerate() { *v = (i as f32 + 1.0) / 30.0; }
        h.insert(3, g);
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let bg = items.iter().find(|i| i.path.ends_with("/Stress/graph")).expect("graphBg");
        let bars: Vec<&Item> = (1..=30).map(|n| items.iter().find(|i| i.path.ends_with(&format!("/Stress/graph/Image ({n})"))).unwrap_or_else(|| panic!("нет полосы {n}"))).collect();
        let slot = bg.rect.w / 30.0;
        for (i, b) in bars.iter().enumerate() {
            assert!((b.rect.w - slot).abs() < 0.01, "ширина полосы {}: {:?}", i + 1, b.rect);
            assert!((b.rect.y - bg.rect.y).abs() < 0.01, "полоса {} растёт от низа", i + 1);
            assert!((b.rect.h - bg.rect.h * (i as f32 + 1.0) / 30.0).abs() < 0.01, "высота полосы {}", i + 1);
            if i > 0 {
                let prev = bars[i - 1];
                assert!((b.rect.x - (prev.rect.x + prev.rect.w)).abs() < 0.01, "полосы {} и {} идут в ряд", i, i + 1);
            }
        }
        assert!(bars[0].rect.h < bars[29].rect.h, "высоты разные");
        assert!((bars[29].rect.x + bars[29].rect.w - (bg.rect.x + bg.rect.w)).abs() < 0.01, "последняя полоса у правого края");
    }

    
    
    #[test]
    fn task_manager_follower_has_no_balloon_or_graph() {
        let p = prefabs();
        let mut h = GraphHistory::new();
        let mut f = GraphValue::new(1, 100, "L".into());
        f.delta = 5;
        f.since = 0.2;
        h.insert(2, f);
        let mut s = GraphValue::new(15, 100, "L".into());
        s.delta = 5;
        s.since = 0.2;
        h.insert(3, s);
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        
        assert!(items.iter().any(|i| i.path.contains("/Follower/balloon")), "у Follower балун NewValue");
        assert!(!items.iter().any(|i| i.path.contains("/Follower/graph")), "у Follower графика нет");
        assert!(!items.iter().any(|i| i.path.contains("/Follower/Moji/MaxStatus")), "у Follower нет /max");
        assert!(items.iter().any(|i| i.path.ends_with("/Stress/balloon")), "Stress: балун NewValue");
        assert!(items.iter().any(|i| i.path.ends_with("/Stress/Moji/MaxStatus")), "Stress: /max");
        
        h.get_mut(&3).unwrap().since = 2.0;
        let (items, _) = window_layout_dyn(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None, &Dyn { graph: Some(&h), ..Default::default() });
        let topic = items.iter().find(|i| i.path.ends_with("/Stress/balloon/Topic")).expect("Topic");
        match &topic.kind {
            Kind::Text { text, size, align, .. } => {
                assert_eq!(text, &status_topic(3, 15).unwrap(), "TopicStress(15)");
                assert!(*size <= 20.0 && *size >= 6.0, "Topic ужимается под ширину балуна: {size}");
                assert!(align & TEXT_OVERFLOW != 0);
            }
            k => panic!("{k:?}"),
        }
    }

    #[test]
    fn graph_interval_matches_prefab_serialized_value() {
        
        assert_eq!(GRAPH_INTERVAL, 2.0);
    }

    
    
    #[test]
    fn task_manager_status_labels_come_from_systemtext() {
        for (id, ru) in [("Follower", "Подписчики"), ("Stress", "Напряжение"), ("Love", "Близость"), ("Yami", "Менталочка")] {
            assert_eq!(sys_text_lang(id, crate::stream::Lang::Ru).as_deref(), Some(ru), "{id}");
        }
    }

    #[test]
    fn neta_window_shows_chips_then_start_button() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 600.0 };
        let chips = vec![
            NetaChip { alpha: "Zatudan", level: 1, genre: "ざつだんLevel１".into(), name: "偶像にインターネットをゆだねて".into(), discovered: true, used: false, clickable: true },
            NetaChip { alpha: "Gamejikkyou", level: 0, genre: String::new(), name: "???".into(), discovered: false, used: false, clickable: false },
        ];
        let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView { chips: chips.clone(), chosen: None, page: 0, pages: 2 }), None, None, None, None);
        let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        assert!(texts.contains(&"偶像にインターネットをゆだねて"));
        assert!(texts.contains(&"???"), "неоткрытая плашка без названия");
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
        assert!(acts.contains(&"chip:Zatudan"), "доступная плашка кликабельна: {acts:?}");
        assert!(!acts.iter().any(|a| *a == "chip:Gamejikkyou"), "неоткрытая — нет");
        assert!(!acts.contains(&"haishin_start"), "кнопки старта пока нет");
        assert!(acts.contains(&"neta:page:0") && acts.contains(&"neta:page:1"), "точки страниц: {acts:?}");
        let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView {
            chips,
            chosen: Some(NetaChip { alpha: "Zatudan", level: 1, genre: "ざつだんLevel１".into(), name: "偶像".into(), discovered: true, used: false, clickable: false }),
            page: 0,
            pages: 2,
        }), None, None, None, None);
        assert!(hits.iter().any(|h| h.action == "haishin_start"), "{hits:?}");
        assert!(hits.iter().any(|h| h.action == "neta:reselect"));
        assert!(!hits.iter().any(|h| h.action.starts_with("chip:")));
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "偶像")));
    }

    #[test]
    fn neta_chip_hover_exposes_status_tooltip_hit() {
        let p = prefabs();
        let r = Rect { x: 302.0, y: 20.0, w: 1200.0, h: 680.0 };
        let chips = vec![
            NetaChip { alpha: "Zatudan", level: 1, genre: "g".into(), name: "n".into(), discovered: true, used: false, clickable: true },
            NetaChip { alpha: "Gamejikkyou", level: 0, genre: String::new(), name: "???".into(), discovered: false, used: false, clickable: false },
        ];
        let (_items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", r, &|_| None, Some(&NetaView { chips, chosen: None, page: 0, pages: 2 }), None, None, None, None);
        let hover = hits.iter().position(|h| h.action == "chipstatus:Zatudan:1").expect("подсказка открытой плашки");
        let click = hits.iter().position(|h| h.action == "chip:Zatudan").expect("клик по плашке");
        assert!(hits[hover].rect.w > 0.0 && hits[hover].rect.h > 0.0, "{:?}", hits[hover].rect);
        
        assert!(click > hover);
        assert!(!hits.iter().any(|h| h.action.starts_with("chipstatus:Gamejikkyou")), "неоткрытая — только текстовая подсказка");
    }

    #[test]
    fn chip_get_cover_shows_card_and_next_button() {
        let roots = main_scene();
        let chip = crate::neta::discovered_chip("Imbouron", 1).expect("плашка есть в данных");
        let (items, hits) = chip_get_layout(&roots, &chip, 0.5);
        let text = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).and_then(|i| match &i.kind {
            Kind::Text { text, .. } => Some(text.as_str()),
            _ => None,
        });
        assert_eq!(text("/WindowBase/Header/Title"), sys_text("neta_get").as_deref());
        assert_eq!(text("/WindowBase/Nakami/Text (TMP)"), sys_text("System_NetaGet").as_deref());
        assert_eq!(text("/WindowBase/Nakami/BaseButton/ButtonText"), sys_text("Dialog_OK").as_deref());
        assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Genre"), Some(chip.genre.as_str()));
        assert_eq!(text("/WindowBase/Nakami/ChipAlpha/Name"), Some(chip.name.as_str()));
        assert!(items.iter().any(|i| i.path.ends_with("/ChipAlpha/ChipAlpha") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "netachip_001_0.png")));
        assert!(hits.iter().any(|h| h.action == "chipget:next"), "кнопка Next: {hits:?}");
        
        let root = items.iter().find(|i| i.path == "/ChipGetCover").expect("фон-затемнение");
        assert!((root.alpha - 0.5).abs() < 1e-6);
        assert!(items.iter().all(|i| i.alpha <= 0.5 + 1e-6), "дети не ярче корня");
        assert!(!hits.iter().any(|h| h.action.starts_with("win:")), "у карточки нет кнопок рамки");
    }

    #[test]
    fn compact_and_nointeractive_frames_drop_extra_buttons() {
        let p = prefabs();
        assert!(!p.window_base_compact.is_empty(), "data/prefabs.json: window_base_compact");
        assert!(!p.window_base_nointeractive.is_empty(), "data/prefabs.json: window_base_nointeractive");
        assert_eq!(p.window_base_compact[0].name, "WindowBase_Compact");
        assert_eq!(p.window_base_nointeractive[0].name, "WindowBase_NoInteractive");
        let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
        let (items, hits) = window_layout_dyn(&p, "Asobu", "Досуг", r, &|_| None, &Dyn { win_kind: Some(crate::windows::WinKind::Compact), ..Default::default() });
        assert!(items.iter().any(|i| i.path.starts_with("/WindowBase_Compact/")), "рамка WindowBase_Compact");
        assert!(items.iter().any(|i| i.path.ends_with("/Button_Close")));
        assert!(!items.iter().any(|i| i.path.ends_with("/Button_Minimize")), "у Window_Compact нет minimize");
        assert!(!items.iter().any(|i| i.path.ends_with("/Button_Maximize")), "у Window_Compact нет maximize");
        assert!(hits.iter().any(|h| h.action == "win:close"), "крестик работает");
        assert!(!hits.iter().any(|h| h.action == "win:grab"), "компактное окно не таскается");
        let (items, hits) = window_layout_dyn(&p, "PillPuron_Horror", "P", r, &|_| None, &Dyn { win_kind: Some(crate::windows::WinKind::NoInteractive), ..Default::default() });
        assert!(items.iter().any(|i| i.path.starts_with("/WindowBase_NoInteractive/")), "рамка WindowBase_NoInteractive");
        assert!(!hits.iter().any(|h| h.action.starts_with("win:")), "кнопки нарисованы, но обработчиков нет: {hits:?}");
    }

    #[test]
    fn neta_chips_fill_two_columns_top_down() {
        let p = prefabs();
        let chips: Vec<NetaChip> = (0..10).map(|i| NetaChip {
            alpha: crate::neta::ALPHAS[i], level: 0, genre: String::new(), name: "???".into(),
            discovered: false, used: false, clickable: false,
        }).collect();
        let (items, _) = window_layout_ex(&p, "NetaChoose", "NetaChoose", Rect { x: 0.0, y: 0.0, w: 1000.0, h: 600.0 }, &|_| None,
            Some(&NetaView { chips, chosen: None, page: 0, pages: 2 }), None, None, None, None);
        let names: Vec<Rect> = items.iter().filter(|i| i.path.ends_with("/Name")).map(|i| i.rect).collect();
        assert_eq!(names.len(), 10, "десять плашек: {names:?}");
        assert!(names[0].x < names[5].x, "вторая колонка правее: {:?}", &names[..6]);
        assert!((names[0].x - names[4].x).abs() < 0.5 && (names[5].x - names[9].x).abs() < 0.5, "две колонки");
        assert!(names[0].y > names[1].y && names[1].y > names[2].y && names[4].y < names[0].y, "сверху вниз: {names:?}");
    }

    
    
    #[test]
    fn neta_choose_uses_twelve_prefab_slots_and_keeps_placeholders_off() {
        let p = prefabs();
        let chips: Vec<NetaChip> = (0..12).map(|i| NetaChip {
            alpha: crate::neta::ALPHAS[i], level: 0, genre: String::new(), name: "???".into(),
            discovered: false, used: false, clickable: false,
        }).collect();
        let (items, hits) = window_layout_ex(&p, "NetaChoose", "NetaChoose", Rect { x: 0.0, y: 0.0, w: 1200.0, h: 680.0 }, &|_| None,
            Some(&NetaView { chips, chosen: None, page: 0, pages: 1 }), None, None, None, None);
        let names: Vec<Rect> = items.iter().filter(|i| i.path.ends_with("/Name")).map(|i| i.rect).collect();
        assert_eq!(names.len(), 12, "12 плашек префаба: {names:?}");
        assert!(!hits.iter().any(|h| h.action.starts_with("neta:page")), "Pager не активируется: {hits:?}");
        assert!(!items.iter().any(|i| i.path.contains("/Pager")), "Pager: m_IsActive 0");
        assert!((names[0].x - names[5].x).abs() < 0.5, "левая колонка: {:?}", &names[..6]);
        assert!((names[6].x - names[11].x).abs() < 0.5, "правая колонка: {:?}", &names[6..]);
        assert!(names[0].x < names[6].x, "вторая колонка правее");
        let step = names[0].y - names[1].y;
        assert!((step - (60.0 + 24.0) * 1.2).abs() < 0.5, "шаг строк 60+24 с localScale 1.2: {step}");
        
        assert!((names[0].w - 418.0).abs() < 0.5, "Name 418 внутри ячейки: {}", names[0].w);
        
        assert!(!items.iter().any(|i| i.path.contains("TextNeta_")), "TextNeta_*: m_IsActive 0");
        assert!(!items.iter().any(|i| i.path.ends_with("/Guide")), "Guide: родитель m_IsActive 0");
        assert!(!items.iter().any(|i| i.path.contains("/OnStart")), "OnStart — только после выбора плашки");
    }

    fn tooltip_view() -> StatusTooltipView {
        StatusTooltipView {
            action: "あそぶ".into(),
            command: "Поболтаем?!!".into(),
            description: "Можно обсудить со зрителями любую тему.".into(),
            bonus_line: Some("Бонусы за стрим".into()),
            follower: Some(FollowerDiffView {
                name: "Подписчики".into(),
                arrows: "↑".into(),
                bonuses: vec![("Прилежный стример: бонус".into(), "×2".into())],
            }),
            main_diffs: vec![DiffRowView {
                icon: Some("icon_status_stress.png".into()),
                name: "Напряжение".into(),
                current: "5".into(),
                arrows: "↑↑↑↑".into(),
                new: "25".into(),
                delta: 20,
                positive: true,
            }],
            diffs: vec![DiffRowView {
                icon: None,
                name: "Комментарии".into(),
                current: "2".into(),
                arrows: "↓↓".into(),
                new: "1".into(),
                delta: -1,
                positive: false,
            }],
            time: Some(TimeDiffView {
                arrows: "▶".into(),
                before: "Вечер".into(),
                after: "Ночь".into(),
                pass: "Наступит новый день".into(),
            }),
        }
    }

    
    
    #[test]
    fn status_tooltip_draws_prefab_panel_rows_and_hides_empty() {
        let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
        let items = status_tooltip_layout(&tooltip_view(), screen, false);
        let has_text = |t: &str| items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t));
        let root = items.iter().find(|i| i.path == "/StatusTooltip2D").expect("корень подсказки");
        assert!((root.rect.w - 600.0).abs() < 0.5 && (root.rect.h - 826.35).abs() < 0.5, "{:?}", root.rect);
        assert!(matches!(&root.kind, Kind::Image { sprite: Some(s), .. } if s.png == "tuuti.png"));
        assert!(!has_text("あそぶ"), "ActionName: m_IsActive 0 и код не включает");
        assert!(has_text("Поболтаем?!!") && has_text("Можно обсудить со зрителями любую тему."));
        assert!(has_text("Подписчики") && has_text("↑") && has_text("Прилежный стример: бонус") && has_text("×2"));
        assert!(has_text("Напряжение") && has_text("5") && has_text("↑↑↑↑") && has_text("→") && has_text("25"));
        assert!(has_text("Комментарии") && has_text("2") && has_text("1"));
        assert!(has_text("Бонусы за стрим"));
        assert!(has_text("Вечер") && has_text("Ночь") && has_text("▶") && has_text("Наступит новый день"));
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_status_stress.png")), "иконка главного стата");
        
        let arrow_color = |t: &str| items.iter().find_map(|i| match &i.kind {
            Kind::Text { text, color, .. } if text == t => Some(*color),
            _ => None,
        });
        assert!(arrow_color("↑↑↑↑").is_some_and(|c| c[2] > 0.8 && c[0] < 0.2), "синие стрелки главного стата");
        assert!(arrow_color("↓↓").is_some_and(|c| c[0] > 0.5 && c[2] < 0.3), "красные стрелки счётчика");
        
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
    }

    
    #[test]
    fn status_tooltip_slides_to_opposite_side() {
        let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
        let right = status_tooltip_layout(&tooltip_view(), screen, false);
        let left = status_tooltip_layout(&tooltip_view(), screen, true);
        let rect = |v: &[Item]| v.iter().find(|i| i.path == "/StatusTooltip2D").unwrap().rect;
        assert!(rect(&right).x > 960.0 - 300.0, "{:?}", rect(&right));
        assert!(rect(&left).x < 960.0 - 300.0, "{:?}", rect(&left));
        assert!((rect(&right).x + rect(&right).w / 2.0 - (960.0 + 406.0)).abs() < 0.5);
        assert!((rect(&left).x + rect(&left).w / 2.0 - (960.0 - 406.0)).abs() < 0.5);
        
        let empty = StatusTooltipView::default();
        let items = status_tooltip_layout(&empty, screen, false);
        assert!(items.iter().all(|i| !matches!(&i.kind, Kind::Text { text, .. } if text.is_empty())));
        assert!(!items.iter().any(|i| i.path.contains("/TimeArrows") || i.path.ends_with("/Before") || i.path.ends_with("/After") || i.path.ends_with("/TimePass")));
        assert!(!items.iter().any(|i| i.path.contains("/BonusLine")));
    }

    fn m(s: &str, size: f32) -> f32 {
        crate::ui::text_width(s, size)
    }

    
    fn set_jimaku(v: &mut StreamView, text: &str, shown: usize) {
        let (_, plate) = jimaku_layout(text, &m);
        let visible: String = jimaku_display(text).chars().take(shown).collect();
        v.jimaku = wrap_measure(&visible, JIMAKU_TEXT_W, 24.0, &m).join("\n");
        v.jimaku_plate = Some(plate);
    }

    fn stream_view() -> StreamView {
        let mut v = StreamView {
            anti: None,
            speed_tint: 0.0,
            title: "T".into(),
            detail: "5人が視聴中".into(),
            jimaku: String::new(),
            jimaku_plate: None,
            comments: vec![
                StreamComment { id: 7, text: "かわいい".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false },
                StreamComment { id: 8, text: "草".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
            ],
            read_comments: vec![],
            hover: None,
            deletion_tints: std::collections::HashMap::new(),
            scroll: 0.0,
            ame_frame: Some("stream_ame_idle_normal_000_0.png".into()),
            bg: None,
            no_chair: true,
            speed: 0,
            paused: false,
            start_read: false,
            uncontrollable: false,
            progress: 0.5,
            end_card: false,
        };
        set_jimaku(&mut v, "こんにちは", 5);
        v
    }

    #[test]
    fn stream_window_shows_comments_and_subtitle() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let v = stream_view();
        let ame_items = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None).0;
        assert!(ame_items.iter().any(|i| i.path.ends_with("/tenArea/ame") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_000_0.png"))), "Аме рисуется в tenArea");
        let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let at = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect;
        
        assert!((at("かわいい").y - at("草").y - 30.0).abs() < 0.5, "строки комментариев идут сверху вниз по высоте плашки: {:?} {:?}", at("かわいい"), at("草"));
        at("こんにちは");
        at("5人が視聴中");
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "顔がいい")), "плейсхолдеры скрыты");
        assert_eq!(hits.iter().filter(|h| h.action.starts_with("comment:")).count(), 1);
        assert!(hits.iter().any(|h| h.action == "live:speed"), "{hits:?}");
        assert!(hits.iter().any(|h| h.action == "live:skip"), "{hits:?}");
        
        let fill = items.iter().find(|i| i.path.ends_with("/Slider/Fill Area/Fill")).expect("Fill");
        assert!((fill.rect.w - 318.0).abs() < 0.5, "{:?}", fill.rect);
    }

    #[test]
    fn stream_comments_use_source_heights_and_show_tail() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        
        let comments: Vec<StreamComment> = (0..20)
            .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
            .collect();
        let mut v = stream_view();
        v.comments = comments;
        let (items, _hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        assert!(texts.contains(&"коммент 19"), "последний комментарий виден");
        assert!(!texts.contains(&"коммент 0"), "старые за пределами Viewport не рисуются");
        
        let mut v2 = stream_view();
        v2.comments = vec![StreamComment { id: 1, text: "SUPER".into(), clickable: false, pickable: false, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false }];
        let (items2, hits2) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v2), None, None, None);
        assert!(items2.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SUPER")));
        assert!(!hits2.iter().any(|h| h.action.starts_with("comment:")), "цветной суперчат не кликабелен");
        
        let bar = items2.iter().find(|i| matches!(&i.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 1e-6)).expect("цветная плашка суперчата");
        assert!(matches!(&bar.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid"), "фон суперчата — заливка");
        assert!((bar.rect.h - 10.0).abs() < 0.1);
        
        let mut v3 = stream_view();
        v3.comments = vec![StreamComment { id: 2, text: "с ответом".into(), clickable: true, pickable: true, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false }];
        v3.hover = Some(2);
        let items3 = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v3), None, None, None).0;
        assert!(items3.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), color, .. } if s.png == "__solid" && (color[0] - 250.0 / 255.0).abs() < 1e-6)), "жёлтая подсветка hirou");
        assert_eq!(live::slot_height("", true), 10.0);
        assert_eq!(live::slot_height("abc", false), 30.0);
    }

    #[test]
    fn stream_comments_are_bottom_aligned_and_drop_old_slots() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let comments: Vec<StreamComment> = (0..20)
            .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
            .collect();
        let mut v = stream_view();
        v.comments = comments;
        let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let view = items.iter().find(|i| i.path.ends_with("/Scroll View/Viewport")).expect("Viewport").rect;
        
        let mut seen: Vec<(u32, Rect)> = hits.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok()).map(|id| (id, h.rect))).collect();
        seen.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(seen.first().map(|x| x.0), Some(6), "видны комментарии 6..19: {seen:?}");
        assert_eq!(seen.last().map(|x| x.0), Some(19));
        for (id, rect) in &seen {
            assert!(rect.y >= view.y - 0.01 && rect.y + rect.h <= view.y + view.h + 0.01, "комментарий {id} вне Viewport: {rect:?} vs {view:?}");
        }
        let newest = seen.last().unwrap().1;
        assert!((newest.y - view.y).abs() < 0.01, "новый комментарий прижат к низу: {newest:?} vs {view:?}");
        
        assert!(((seen[seen.len() - 1].1.y - seen[seen.len() - 2].1.y).abs() - 30.0).abs() < 0.01);
    }

    #[test]
    fn stream_comment_scroll_reveals_older_and_keeps_hits_inside_viewport() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let comments: Vec<StreamComment> = (0..20)
            .map(|i| StreamComment { id: i, text: format!("коммент {i}"), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false })
            .collect();
        let limit = stream_scroll_limit(&comments);
        assert!((limit - 160.0).abs() < 0.01, "20*30 - 440 = 160: {limit}");
        let mut v = stream_view();
        v.comments = comments.clone();
        let (_, rest) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let newest_at_rest = rest.iter().find(|h| h.action == "comment:19").expect("новый виден").rect;
        v.scroll = 90.0; 
        let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let view = items.iter().find(|i| i.path.ends_with("/Scroll View/Viewport")).expect("Viewport").rect;
        let ids: Vec<u32> = hits.iter().filter_map(|h| h.action.strip_prefix("comment:").and_then(|i| i.parse().ok())).collect();
        assert!(!ids.contains(&19), "последний комментарий ушёл под нижний край: {ids:?}");
        assert!(!ids.contains(&0) || ids.contains(&1), "старые дорисовываются по мере прокрутки: {ids:?}");
        for h in hits.iter().filter(|h| h.action.starts_with("comment:")) {
            assert!(h.rect.y >= view.y - 0.01 && h.rect.y + h.rect.h <= view.y + view.h + 0.01, "{} вне Viewport: {:?} vs {view:?}", h.action, h.rect);
        }
        
        let moved = hits.iter().find(|h| h.action == "comment:15").expect("15 в кадре").rect;
        let before = rest.iter().find(|h| h.action == "comment:15").unwrap().rect;
        assert!((before.y - moved.y - 90.0).abs() < 0.01, "сдвиг ленты: {before:?} → {moved:?}");
        let _ = (newest_at_rest, items);
        
        v.scroll = limit;
        let (_, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(hits.iter().any(|h| h.action == "comment:0"), "наверху истории первый комментарий");
        assert!(hits.iter().any(|h| h.action == "comment:13"), "новые ещё в кадре");
    }

    #[test]
    fn stream_background_and_chair_follow_live_bg_view() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        v.bg = Some("bg_stream_shield_silver.png");
        v.no_chair = false;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        
        assert!(items.iter().any(|i| i.path.ends_with("/eizo/tenBg") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_shield_silver.png")));
        
        assert!(!items.iter().any(|i| i.path.ends_with("/eizo/nochair")));
        v.no_chair = true;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(items.iter().any(|i| i.path.ends_with("/eizo/nochair") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bg_stream_no_chair.png")));
    }

    #[test]
    fn stream_multiline_comment_lines_do_not_overlap() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        let text = "какая миленькая! СИМПОТЯЖКА";
        let lines = crate::ui::wrap_px(&live::display_text(text), 296.0, 24.0);
        assert!(lines.len() >= 2, "тест должен быть многострочным: {lines:?}");
        
        let height = live::slot_height(text, false);
        assert!((height - 30.0 * lines.len() as f32).abs() < 0.01, "{height} vs {} строк", lines.len());
        v.comments = vec![StreamComment { id: 1, text: text.into(), clickable: true, pickable: false, bg: None, height, deleted: false }];
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let slot = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).unwrap().rect;
        let (trect, size, align) = items.iter().find_map(|i| match &i.kind {
            Kind::Text { size, align, .. } if i.path.ends_with("/CommentParent/HaishinComment (1)/Text") => Some((i.rect, *size, *align)),
            _ => None,
        }).expect("текст комментария");
        
        let row = (align & 15) / 3;
        assert_eq!(row, 0, "многострочный текст прижат к верху слота");
        assert!(trect.h >= lines.len() as f32 * size * 1.25 - 0.01, "рект текста покрывает все строки: {trect:?}, {} строк", lines.len());
        assert!((trect.y - slot.y).abs() < 0.01 && (trect.h - slot.h).abs() < 0.01, "рект текста = слот: {trect:?} {slot:?}");
        
        
        let lh = size * 1.25;
        let block_top = crate::ui::text_block_top(trect.y, trect.h, lh, lines.len(), row);
        let mut prev_bottom = f32::MIN;
        for i in 0..lines.len() {
            let baseline = block_top + size + i as f32 * lh - size * 0.2;
            let cell_top = baseline - size;
            assert!(cell_top >= prev_bottom - 0.01, "строка {i} наезжает на предыдущую: {cell_top} < {prev_bottom}");
            prev_bottom = baseline;
            assert!(baseline <= slot.y + slot.h + 0.01, "строка {i} вылезает из слота: {baseline} > {}", slot.y + slot.h);
        }
        assert!(block_top >= slot.y - 0.01, "блок строк не уезжает выше слота: {block_top} < {}", slot.y);
    }

    #[test]
    fn stream_comment_text_rect_stays_inside_slot() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        
        v.comments = vec![StreamComment {
            id: 1,
            text: "один\nдва\nтри\nчетыре\nпять".into(),
            clickable: true,
            pickable: false,
            bg: None,
            height: 120.0,
            deleted: false,
        }];
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let slot = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).unwrap().rect;
        let text = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Text")).unwrap().rect;
        assert!((text.y - slot.y).abs() < 0.01, "текст начинается от верха слота: {text:?} {slot:?}");
        assert!(text.y >= slot.y - 0.01 && text.y + text.h <= slot.y + slot.h + 0.01, "текст внутри слота: {text:?} {slot:?}");
    }

    #[test]
    fn stream_comment_icon_is_fixed_from_prefab() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        v.comments = vec![StreamComment { id: 1, text: "草".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false }];
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        
        
        let icons: Vec<&Item> = items.iter().filter(|i| i.path.contains("/CommentParent/") && i.path.ends_with("/Icon")).collect();
        assert_eq!(icons.len(), 1, "значок только у видимого слота");
        let icon = icons[0];
        assert!(matches!(&icon.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png"));
        assert_eq!((icon.rect.w, icon.rect.h), (16.0, 16.0));
        let slot_left = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (1)")).expect("слот").rect.x;
        assert!((icon.rect.x - (slot_left + 10.0)).abs() < 0.01, "Icon в 10 px от левого края: {:?}", icon.rect);
    }

    #[test]
    fn stream_comment_click_and_hover_match_livecomment() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        v.comments = vec![
            StreamComment { id: 1, text: "обычный".into(), clickable: true, pickable: false, bg: None, height: 30.0, deleted: false },
            StreamComment { id: 2, text: "с ответом".into(), clickable: true, pickable: true, bg: None, height: 30.0, deleted: false },
            StreamComment { id: 3, text: "SUPER".into(), clickable: false, pickable: false, bg: Some([161.0 / 255.0, 183.0 / 255.0, 240.0 / 255.0, 1.0]), height: 10.0, deleted: false },
        ];
        v.hover = Some(2);
        let (items, hits) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let acts: Vec<&str> = hits.iter().filter(|h| h.action.starts_with("comment:")).map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"comment:1") && acts.contains(&"comment:2"), "клики hirou/sakujo: {acts:?}");
        assert!(!acts.contains(&"comment:3"), "цветной суперчат не кликабелен");
        
        let pick = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (2)")).expect("слот 2");
        assert!(matches!(&pick.kind, Kind::Image { color, .. } if (color[0] - 250.0 / 255.0).abs() < 0.01 && color[3] == 1.0), "{:?}", pick.kind);
        
        assert!(!items.iter().any(|i| i.path.ends_with("/Alert")));
        v.hover = Some(1);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(items.iter().any(|i| i.path.ends_with("/CommentParent/HaishinComment (1)/Alert")), "значок удаления у обычного комментария");
        
        let sup = items.iter().find(|i| i.path.ends_with("/CommentParent/HaishinComment (3)")).expect("слот 3");
        assert!(matches!(&sup.kind, Kind::Image { color, .. } if (color[0] - 161.0 / 255.0).abs() < 0.01), "{:?}", sup.kind);
    }

    #[test]
    fn stream_read_panel_shows_two_picked_comments() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        v.read_comments = vec![
            StreamComment { id: 5, text: "первый".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
            StreamComment { id: 6, text: "второй".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false },
        ];
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let panel = items.iter().find(|i| i.path.ends_with("/YomucommentParent")).expect("панель よむコメント").rect;
        let a = items.iter().find(|i| i.path == "stream/yomu/0/text").expect("первый подобранный");
        let b = items.iter().find(|i| i.path == "stream/yomu/1/text").expect("второй подобранный");
        assert!(matches!(&a.kind, Kind::Text { text, .. } if text == "первый"));
        assert!(matches!(&b.kind, Kind::Text { text, .. } if text == "второй"));
        assert!((b.rect.x - a.rect.x - 380.0).abs() < 0.01, "вторая ячейка через 20 px");
        assert!(a.rect.y >= panel.y && b.rect.y + b.rect.h <= panel.y + panel.h);
        assert!(items.iter().any(|i| i.path == "stream/yomu/0/icon" && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "CommentIcon_0.png")));
        
        v.read_comments.push(StreamComment { id: 7, text: "третий".into(), clickable: false, pickable: false, bg: None, height: 30.0, deleted: false });
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(!items.iter().any(|i| i.path == "stream/yomu/2/text"));
        
        let mut empty = stream_view();
        empty.read_comments.clear();
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&empty), None, None, None);
        assert!(!items.iter().any(|i| i.path.starts_with("stream/yomu/")));
        let mut off = stream_view();
        off.read_comments = v.read_comments.clone();
        off.uncontrollable = true;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&off), None, None, None);
        assert!(!items.iter().any(|i| i.path.ends_with("/YomucommentParent")), "панель скрыта");
        assert!(!items.iter().any(|i| i.path.starts_with("stream/yomu/")));
    }

    #[test]
    fn stream_speed_label_and_end_card_follow_live() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        v.speed = 1;
        v.paused = false;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("HaishinSpeed_2").unwrap())), "подпись скорости 2");
        v.paused = true;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("System_ChoosingComment").unwrap())), "при наведении — «выбираю комментарий»");
        v.paused = false;
        v.end_card = true;
        v.ame_frame = None;
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        assert!(items.iter().any(|i| i.path.ends_with("/EndCard") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_end.png"))), "заставка конца стрима");
        assert!(!items.iter().any(|i| i.path.ends_with("/tenArea/ame")), "Аме скрыта за заставкой");
    }

    #[test]
    fn stream_anti_balloon_uses_script_text() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        let layout = |v: &StreamView| window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(v), None, None, None).0;
        assert!(!layout(&v).iter().any(|i| i.path.contains("/eizo/anti")));
        v.anti = Some("Test anti-comment".into());
        let items = layout(&v);
        let balloon = items.iter().find(|i| i.path.ends_with("/eizo/anti")).unwrap();
        let label = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Test anti-comment")).unwrap();
        assert!(label.rect.x >= balloon.rect.x && label.rect.x + label.rect.w <= balloon.rect.x + balloon.rect.w);
    }

    #[test]
    fn stream_jimaku_is_typed_by_chars() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        set_jimaku(&mut v, "こんにちは", 2);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        assert!(texts.contains(&"こん"), "показаны первые два символа: {texts:?}");
        assert!(!texts.contains(&"こんにちは"));
        
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
        assert!(plate.w > 20.0 && plate.h > 20.0);
    }

    #[test]
    fn stream_jimaku_plate_is_sized_and_placed_by_content() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let mut v = stream_view();
        set_jimaku(&mut v, "короткая\nстрока подлиннее", 1000);
        let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
        let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
        let text = items.iter().find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)")).expect("текст").rect;
        let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).expect("eizo").rect;
        
        let eizo_bottom = eizo.y - 1.5258789;
        let widest = crate::ui::text_width("строка подлиннее", 24.0).max(crate::ui::text_width("короткая", 24.0));
        assert!((plate.w - (widest + 20.0)).abs() < 0.5, "ширина = max(строки)+20: {plate:?} widest={widest}");
        assert!((plate.h - (2.0 * 30.0 + 20.0)).abs() < 0.5, "высота = строки*30+20: {plate:?}");
        
        assert!((plate.y + plate.h / 2.0 - (eizo_bottom + 55.0)).abs() < 0.5, "≤3 строк: центр на 55 от низа eizo: {plate:?} {eizo:?}");
        assert!(plate.y >= eizo_bottom && plate.y + plate.h <= eizo_bottom + eizo.h / 2.0, "плашка в нижней половине кадра: {plate:?} {eizo:?}");
        assert!((plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5, "плашка по центру eizo");
        assert!(text.x >= plate.x + 10.0 - 0.01 && text.x + text.w <= plate.x + plate.w - 10.0 + 0.01, "текст внутри по X: {text:?} {plate:?}");
        assert!(text.y >= plate.y + 10.0 - 0.01 && text.y + text.h <= plate.y + plate.h - 10.0 + 0.01, "текст внутри по Y: {text:?} {plate:?}");
        
        let fill_i = items.iter().position(|i| i.path.ends_with("/Slider/Fill Area/Fill")).expect("fill");
        let jim_i = items.iter().position(|i| i.path.ends_with("/eizo/jimaku")).expect("jimaku");
        assert!(jim_i > fill_i, "субтитр рисуется поверх слайдера");
        let fill = items[fill_i].rect;
        assert!(fill.y >= eizo.y && fill.y + fill.h <= eizo.y + eizo.h * 0.25, "слайдер в нижней части eizo: {fill:?} {eizo:?}");
        assert!(plate.y < fill.y && fill.y < plate.y + plate.h, "плашка перекрывает дорожку снизу: {fill:?} {plate:?}");
    }

    #[test]
    fn stream_jimaku_long_line_wraps_inside_eizo() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        let long = "Я ваша кавайная ангел-гяру... Или по-простому Ан-гяр! Самая милая на свете девушка и настоящий ангел.";
        for text in [long.to_string(), "I am your cute angel-gyaru... Or simply An-gyar! The cutest girl in the world and a real angel.".to_string()] {
            let mut v = stream_view();
            set_jimaku(&mut v, &text, 9999);
            let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
            let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).expect("плашка").rect;
            let text_item = items.iter().find(|i| i.path.ends_with("/eizo/jimaku/Text (TMP)")).expect("текст");
            let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).expect("eizo").rect;
            assert!(plate.w <= JIMAKU_TEXT_W + 20.0 + 0.5, "плашка не шире eizo: {plate:?}");
            assert!(plate.x >= eizo.x - 0.01 && plate.x + plate.w <= eizo.x + eizo.w + 0.01, "плашка внутри eizo: {plate:?} {eizo:?}");
            assert!((plate.x + plate.w / 2.0 - (eizo.x + eizo.w / 2.0)).abs() < 0.5, "центр плашки = центр eizo");
            let shown = match &text_item.kind { Kind::Text { text, .. } => text.clone(), _ => panic!() };
            assert!(shown.contains('\n'), "длинная строка переносится по словам: {shown:?}");
            for line in shown.split('\n') {
                let lw = m(line, 24.0);
                assert!(lw <= plate.w - 20.0 + 0.01, "строка шире плашки: {line:?} {plate:?}");
                
                let lx = text_item.rect.x + (text_item.rect.w - lw) / 2.0;
                assert!(lx >= plate.x + 10.0 - 0.01, "строка левее плашки: {line:?} lx={lx} plate={plate:?}");
            }
            assert!(text_item.rect.x >= plate.x + 10.0 - 0.01 && text_item.rect.x + text_item.rect.w <= plate.x + plate.w - 10.0 + 0.01);
        }
    }

    #[test]
    fn stream_jimaku_y_follows_line_count() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        
        for (lines, y) in [(1usize, 55.0f32), (3, 55.0), (4, 75.0), (5, 95.0), (6, 115.0), (7, 115.0)] {
            let text = (0..lines).map(|i| format!("строка {i}")).collect::<Vec<_>>().join("\n");
            let mut v = stream_view();
            set_jimaku(&mut v, &text, 9999);
            let (items, _) = window_layout_ex(&p, "Broadcast", "B", r, &|_| None, None, Some(&v), None, None, None);
            let plate = items.iter().find(|i| i.path.ends_with("/eizo/jimaku")).unwrap().rect;
            let eizo = items.iter().find(|i| i.path.ends_with("/eizo/tenBg")).unwrap().rect;
            let eizo_bottom = eizo.y - 1.5258789;
            assert!((plate.y + plate.h / 2.0 - (eizo_bottom + y)).abs() < 0.5, "{lines} строк: {plate:?} {eizo:?}");
            assert!((plate.h - (lines as f32 * 30.0 + 20.0)).abs() < 0.5, "{lines} строк: {plate:?}");
            assert!(plate.y >= eizo_bottom - 0.01 && plate.y + plate.h <= eizo_bottom + eizo.h, "{lines} строк выходит за кадр: {plate:?} {eizo:?}");
        }
        let lines = wrap_measure("одна\nдве\nтри", JIMAKU_TEXT_W, 24.0, &m);
        let pl = jimaku_plate_from(&lines, &m);
        assert_eq!(pl.y, 55.0);
        assert_eq!(pl.h, 3.0 * 30.0 + 20.0);
    }

    #[test]
    fn closed_start_menu_is_not_drawn() {
        let list = draw_list(&main_scene(), None);
        assert!(!list.iter().any(|i| i.path.contains("/StartMenu/")), "боковое меню «Button» не должно торчать на рабочем столе");
    }

    #[test]
    fn start_menu_opens_with_items() {
        let roots = main_scene();
        assert!(draw_list_ex(&roots, None, true).iter().any(|i| i.path.contains("/StartMenu/")));
        let closed = shortcuts_ex(&roots, false);
        assert!(closed.iter().any(|h| h.app == "@start"));
        assert!(!closed.iter().any(|h| h.app == "RebootDialog"));
        let open = shortcuts_ex(&roots, true);
        for app in ["@newgame", "LoadData", "MyPicture", "ControlPanel", "RebootDialog", "ShutDownDialog"] {
            assert!(open.iter().any(|h| h.app == app), "{app}");
        }
        assert!(!closed.iter().any(|h| h.app == "@newgame"), "скрытое меню не кликается");
    }

    #[test]
    fn dialog_confirm_and_cancel_buttons_are_bound() {
        let p = prefabs();
        let r = Rect { x: 300.0, y: 300.0, w: 812.0, h: 352.0 };
        for (app, ok, cancel) in [
            ("RebootDialog", "reboot:ok", "reboot:cancel"),
            ("ShutDownDialog", "shutdown:ok", "shutdown:cancel"),
        ] {
            let (_, hits) = window_layout(&p, app, app, r, &|_| None);
            let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
            assert!(acts.contains(&ok), "{app}: {acts:?}");
            assert!(acts.contains(&cancel), "{app}: {acts:?}");
            for a in [ok, cancel] {
                let h = hits.iter().find(|h| h.action == a).unwrap();
                assert!(h.rect.w > 10.0 && h.rect.h > 10.0, "{a}: {:?}", h.rect);
            }
        }
    }

    #[test]
    fn open_start_menu_sits_above_taskbar_with_localized_labels() {
        let list = draw_list_ex(&main_scene(), None, true);
        let texts: Vec<&str> = list.iter().filter(|i| i.path.contains("/StartMenu/")).filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        for t in ["はじめから", "つづきから", "マイピクチャ", "コントロールパネル", "再起動", "シャットダウン"] {
            assert!(texts.contains(&t), "{t} нет среди {texts:?}");
        }
        let btn = |n: &str| list.iter().find(|i| i.path.ends_with(&format!("/{n}"))).unwrap().rect;
        assert!(btn("NewGameButton").y > btn("shutdown").y, "пункты идут сверху вниз");
        assert!(btn("shutdown").y >= 48.0 - 0.5, "низ меню не ниже 48 px от края");
    }

    #[test]
    fn jine_messages_stay_inside_window() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 574.0, h: 630.0 };
        let msgs = (0..40).map(|i| (i % 2 == 0, format!("message number {i} with some text"))).collect();
        let (items, _) = window_layout_ex(&p, "Jine", "JINE", r, &|_| None, None, None, Some(&JineView { msgs, ..Default::default() }), None, None);
        let top = r.y + r.h;
        for i in items.iter().filter(|i| i.path.starts_with("jine/")) {
            assert!(i.rect.y + i.rect.h <= top - 30.0 && i.rect.y >= r.y, "{} {:?} вне окна {:?}", i.path, i.rect, r);
        }
        assert!(items.iter().any(|i| i.path == "jine/balloon"));
    }

    #[test]
    fn jine_height_after_replacing_history_and_resizing() {
        let mut msgs = vec![(true, "а".into()); 40];
        let original = jine_content_height(&msgs, 550.0);
        msgs[4].1 = "Аме 💙 ".repeat(60);
        let changed = jine_content_height(&msgs, 550.0);
        assert!(changed > original);
        assert!(jine_content_height(&msgs, 240.0) > changed);
        msgs.truncate(4);
        msgs.resize(40, (true, "а".into()));
        assert_eq!(jine_content_height(&msgs, 550.0), original);
    }

    #[test]
    fn jine_window_draws_balloons_bottom_up() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 620.0, h: 680.0 };
        let v = JineView { msgs: vec![(true, "first from ame".into()), (false, "my answer".into()), (true, "latest".into())], ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Jine", "JINE", r, &|_| None, None, None, Some(&v), None, None);
        let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
        assert!(y("latest") < y("my answer") && y("my answer") < y("first from ame"), "новые сообщения ниже");
        let ame_x = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "latest")).unwrap().rect.x;
        let me_x = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "my answer")).unwrap().rect.x;
        assert!(me_x > ame_x, "реплики игрока справа");
        assert!(items.iter().filter(|i| i.path == "jine/balloon").count() == 3);
    }

    #[test]
    fn poketter_window_lists_tweets_top_down() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let tw = |text: &str| PokeTweet { text: text.into(), user: "user".into(), ..Default::default() };
        let mut newest = tw("newest tweet");
        newest.replies = vec![crate::poketter::ReplyView { text: "a reply".into(), user: "N/A".into(), ..Default::default() }];
        let v = PokeView { tweets: vec![newest, tw("older tweet")], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
        assert!(y("newest tweet") > y("older tweet"), "новые твиты сверху");
        y("a reply");
        y(&day_text(3, false));
        assert!(items.iter().any(|i| i.path == "poke/icon"));
        assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() == 1);
    }

    #[test]
    fn poke_cell_show_matches_poketter_cell_2d_tween() {
        
        
        assert_eq!(poke_cell_show(0.0), (0.0, 0.0));
        let (a, s) = poke_cell_show(0.1);
        assert!((s - 5.0 / 9.0).abs() < 0.01 && a == 0.0, "0.1 c: scale {s}, alpha {a}");
        let (a, s) = poke_cell_show(0.4);
        assert!((s - 1.0).abs() < 1e-6 && (a - 0.19).abs() < 0.01, "0.4 c: scale {s}, alpha {a}");
        let (a, s) = poke_cell_show(0.8);
        assert!((s - 1.0).abs() < 1e-6 && (a - 0.75).abs() < 0.01, "0.8 c: scale {s}, alpha {a}");
        let (a, s) = poke_cell_show(1.2);
        assert!((s - 1.0).abs() < 1e-6 && (a - 0.99).abs() < 0.01, "1.2 c: scale {s}, alpha {a}");
        let (a, s) = poke_cell_show(2.0);
        assert_eq!((a, s), (1.0, 1.0));
        
        assert!((poke_cell_show_duration(100) - 2.3).abs() < 1e-5);
        let prefab = std::fs::read_to_string("assets_export/ExportedProject/Assets/GameObject/TweetPrefab2D_0.prefab").unwrap();
        let milliseconds: f32 = prefab.lines().find_map(|line| line.trim().strip_prefix("_scrollMillisecond: ")).unwrap().parse().unwrap();
        assert_eq!(POKE_SCROLL_S, milliseconds / 1000.0);
    }

    #[test]
    fn poke_reading_click_preserves_tweens_and_next_fast_delay() {
        let source = std::fs::read_to_string("decomp/ngov3/PoketterCell2D.cs").unwrap();
        let show = source.split("private async UniTask Show()").nth(1).unwrap();
        let growth = show.find("await component.DOScaleY").unwrap();
        let fade = show.find("await fader.DOFade(1f, 1f)").unwrap();
        let reading = show.find("await NgoEvent.DelaySkippable(_bodyText.text.Length * 10)").unwrap();
        assert!(growth < fade && fade < reading);
        assert_eq!(poke_text_len("a💖あ"), 4);
        let duration = poke_cell_show_duration(poke_text_len("💖"));
        assert!((duration - 1.32).abs() < 1e-6);
        let mut queue = PokeQueue::default();
        queue.push(1, 0.0);
        queue.push(2, 0.0);
        let duration = poke_cell_show_duration(100);
        assert_eq!(queue.tick(0.0, true, duration), Some(1));
        assert_eq!(queue.skip_reading(1.29), 0.0);
        assert_eq!(queue.tick(1.29, true, duration), None);
        let skipped = queue.skip_reading(1.31);
        assert!((skipped - 0.99).abs() < 1e-5);
        assert_eq!(queue.tick(1.31, false, duration), None);
        assert_eq!(queue.tick(2.40, false, duration), None);
        assert_eq!(queue.tick(2.42, false, duration), Some(2));
        let ages = poke_reply_ages(1.31 + skipped, 100, 1);
        assert!((ages[0] + POKE_REPLY_DELAY_S).abs() < 1e-5);
        let mut single = PokeQueue::default();
        single.push(1, 0.0);
        assert_eq!(single.tick(0.0, true, duration), Some(1));
        assert!(single.skip_reading(1.31) > 0.0);
        single.clear();
        assert_eq!(single.skip_reading(1.31), 0.0);
    }

    #[test]
    fn poke_spawn_all_waits_fast_click_and_previous_animation() {
        
        let mut q: PokeQueue<&str> = PokeQueue::default();
        q.push("a", 0.0);
        assert!(q.loading(), "`_loading` активен, пока очередь не пуста");
        assert!(q.tick(1.0, false, 2.0).is_none(), "до FAST 1.1 с твит не появляется");
        assert_eq!(q.tick(1.11, false, 2.0), Some("a"));
        assert!(!q.loading(), "последний твит снят — индикатор гаснет (`ShowLoading(false)`)");
        q.push("b", 1.2);
        assert!(q.tick(2.0, false, 2.0).is_none(), "анимация предыдущего твита не прерывается");
        assert!(q.tick(3.0, true, 2.0).is_none(), "клик во время анимации предыдущего теряется");
        assert_eq!(q.tick(4.3, true, 1.0), Some("b"), "клик после анимации пропускает FAST");

        let mut q: PokeQueue<u8> = PokeQueue::default();
        q.push(1, 0.0);
        q.push(2, 0.0);
        assert_eq!(q.tick(0.0, true, 0.5), Some(1), "клик сразу пропускает паузу FAST");
        assert_eq!(q.tick(0.2, true, 0.5), None, "во время анимации клик не действует");
        assert_eq!(q.tick(0.5, false, 0.5), None, "анимация кончилась, но FAST (до 1.6 с) не вышел");
        assert_eq!(q.tick(0.5, true, 0.5), Some(2), "клик после анимации ускоряет FAST");
        assert!(q.is_empty() && !q.loading());

        
        let mut q: PokeQueue<u8> = PokeQueue::default();
        q.push(1, 0.0);
        assert_eq!(q.tick(1.11, false, 1.0), Some(1));
        q.push(2, 5.0);
        q.resume(10.0);
        assert!(q.tick(10.2, false, 1.0).is_none());
        assert_eq!(q.tick(11.11, false, 1.0), Some(2));
    }

    #[test]
    fn poke_buzz_counts_up_one_second_like_favrtmove() {
        
        let start = poke_cell_show_duration(10); 
        assert_eq!(poke_buzz_text(40_000, start, start, true), "0");
        assert_eq!(poke_buzz_text(40_000, start + 0.5, start, true), "20000", "DOCounter пишет целое число");
        assert_eq!(poke_buzz_text(40_000, start + 1.0, start, true), "40K", "по завершении — ConvertGigaNumber");
        assert_eq!(poke_buzz_text(40_000, start + 0.5, start, false), "40K", "ура-аккаунт не считает");
        assert_eq!(poke_buzz_text(40_000, f32::INFINITY, start, true), "40K", "статическая ячейка");
    }

    #[test]
    fn poke_replies_fade_in_after_middle_like_kusorep() {
        
        
        let len = 10;
        let ages = poke_reply_ages(5.0, len, 2);
        assert!((ages[0] - 1.4).abs() < 1e-4, "первый ответ: {:?}", ages);
        assert!((ages[1] - 0.5).abs() < 1e-4, "второй — через 0.9 с: {:?}", ages);
        assert_eq!(poke_reply_alpha(-0.1), 0.0, "до своего `Show` ответ невидим");
        assert_eq!(poke_reply_alpha(0.3), 0.0, "рост minHeight 0.6 с — `fader` = 0");
        assert!((poke_reply_alpha(0.75) - 0.75).abs() < 0.02, "fade 0.3 с (OutQuad)");
        assert_eq!(poke_reply_alpha(0.9), 1.0);
    }

    #[test]
    fn poke_new_tweet_animates_alpha_scale_and_replies_inside_window() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let tw = PokeTweet { text: "new tweet".into(), user: "fan".into(), replies: vec![crate::poketter::ReplyView { text: "re".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() };
        let view = |age: f32| PokeView { tweets: vec![tw.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, anims: vec![CellAnim::at(age, 9, 1)], loading: None };
        
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(0.1)), None);
        let body = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet")).expect("текст твита");
        assert_eq!(body.alpha, 0.0, "во время DOScaleY альфа 0");
        let body_h = body.rect.h;
        let text_size = match &body.kind { Kind::Text { size, .. } => *size, _ => unreachable!() };
        assert!(body_h < POKE_LINE_H && text_size < POKE_BODY_SIZE, "scaleY 5/9 (OutQuad): h {body_h}, size {text_size}");
        assert!(!items.iter().any(|i| i.path == "poke/reply_icon"), "ответы ещё не показаны");
        
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(1.2)), None);
        let body = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "new tweet")).expect("текст");
        assert!((body.alpha - 0.99).abs() < 0.02 && (body.rect.h - POKE_LINE_H).abs() < 0.01, "fade: {}", body.alpha);
        
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(6.0)), None);
        assert!(items.iter().any(|i| i.path == "poke/reply_icon"), "ответ появился");
        let reply = items.iter().find(|i| i.path == "poke/reply").expect("текст ответа");
        assert!((reply.alpha - 1.0).abs() < 1e-4);
    }

    #[test]
    fn poke_loading_indicator_shows_with_pending_queue_and_shifts_cells() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let tw = PokeTweet { text: "tweet".into(), ..Default::default() };
        let view = |loading: Option<&str>| PokeView { tweets: vec![tw.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, anims: vec![CellAnim::default()], loading: loading.map(str::to_string) };
        let (plain, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(None)), None);
        let (shown, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&view(Some("icon_loading_poketter_003.png"))), None);
        let spinner = shown.iter().find(|i| i.path == "poke/loading").expect("индикатор");
        assert!(matches!(&spinner.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_loading_poketter_003.png"));
        let y = |items: &[Item]| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet")).expect("текст").rect.y;
        assert!((y(&plain) - y(&shown) - 58.0).abs() < 0.01, "`_loading` занимает верхний слот (40 + зазор 18)");
    }

    #[test]
    fn ending_static_lists_are_drawn() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 806.0, h: 100000.0 };
        let lang = crate::settings::current_lang();
        let tw = crate::master::tweet();
        let first = crate::stream::body_with(tw.find("Ending_Grand_ChoutenTweet008").unwrap(), "OmoteBody", lang);
        let (items, _) = window_layout_ex(&p, "App_Ending_Grand", "…", r, &|_| None, None, None, None, None, None);
        assert!(!items.is_empty(), "Grand: пусто");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && first.contains(text.as_str()))), "Grand: текст первого твита из `tweet.json`");
        assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 5, "Grand: ответы под твитом");
        let kr = crate::master::krep();
        let rep = crate::stream::body(kr.find("Ending_Setsudan_MobTweet058").unwrap(), lang);
        let (items, _) = window_layout_ex(&p, "App_Ending_Netshut", "…", r, &|_| None, None, None, None, None, None);
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if !text.is_empty() && rep.contains(text.as_str()))), "NetShut: текст из `krep.json`");
        assert!(items.iter().filter(|i| i.path == "poke/reply_icon").count() >= 10, "NetShut: строки статического списка");
    }

    #[test]
    fn poketter_clip_marker_stays_inside_window_and_reserves_button() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 759.0, h: 556.0 };
        let photo = PokeTweet { text: "photo".into(), image: "yakiniku".into(), ..Default::default() };
        let v = PokeView { tweets: vec![photo.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
        assert!(m.rect.x >= r.x - 0.5 && m.rect.x + m.rect.w <= r.x + r.w + 0.5, "клип по X внутри окна: {:?}", m.rect);
        assert!(m.rect.y >= r.y - 0.5 && m.rect.y + m.rect.h <= r.y + r.h + 0.5, "клип по Y внутри окна: {:?}", m.rect);
        for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
            assert!(i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x, "{} пересекает клип", i.path);
            assert!(i.rect.y < m.rect.y + m.rect.h && i.rect.y + i.rect.h > m.rect.y, "{} пересекает клип", i.path);
        }
        let v = PokeView { tweets: vec![photo], day: 3, scroll: 0.0, extra: 0, clip_bottom: 62.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Result", "R", r, &|_| None, None, None, None, Some(&v), None);
        let m = items.iter().find(|i| i.path == "poke").expect("clip marker");
        assert!(m.rect.y >= r.y + 61.5, "низ клипа поднят над кнопкой «Все»: {:?}", m.rect);
    }

    #[test]
    fn poke_cell_height_counts_wrapped_lines_and_image() {
        let short = PokeTweet { text: "short".into(), ..Default::default() };
        let long = PokeTweet { text: "とても長い文章を何度も繰り返して折り返しを発生させる".repeat(8), ..Default::default() };
        let with_img = PokeTweet { text: "short".into(), image: "yakiniku".into(), ..Default::default() };
        assert!(poke_cell_height(&long) > poke_cell_height(&short) + 100.0);
        assert!((poke_cell_height(&with_img) - poke_cell_height(&short) - 360.0).abs() < 0.01, "картинка добавляет 354+6");
        assert!(poke_wrap(&long.text, POKE_BODY_W, POKE_BODY_SIZE, None).len() >= 2, "длинный текст переносится");
    }

    #[test]
    fn poke_body_and_reply_lines_do_not_autoshrink() {
        let p = prefabs();
        let tweet = PokeTweet { text: "Wide WWW text ".repeat(12), replies: vec![crate::poketter::ReplyView { text: "Wide WWW reply ".repeat(12), user: "fan".into(), ..Default::default() }], ..Default::default() };
        let v = PokeView { tweets: vec![tweet], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 1200.0 };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let lines: Vec<_> = items.iter().filter(|i| i.path == "poke/body" || i.path == "poke/reply").collect();
        assert!(lines.len() > 2);
        assert!(lines.iter().all(|i| matches!(&i.kind, Kind::Text { align, .. } if align & TEXT_NO_SHRINK != 0)));
    }

    #[test]
    fn poke_measured_layout_and_scroll_share_line_breaks() {
        fn measure(s: &str, size: f32) -> f32 {
            s.chars().map(|c| if c == 'W' { size } else { size * 0.3 }).sum()
        }
        let p = prefabs();
        let tweet = PokeTweet { text: "WWWWWWWW words ".repeat(12), replies: vec![crate::poketter::ReplyView { text: "WWWWWWWW reply ".repeat(8), user: "fan".into(), ..Default::default() }], ..Default::default() };
        let r = Rect { x: 0.0, y: 0.0, w: 420.0, h: 450.0 };
        let view = |scroll| PokeView { tweets: vec![tweet.clone()], scroll, ..Default::default() };
        let layout = |v: &PokeView| window_layout_dyn(&p, "Poketter", "P", r, &|_| None, &Dyn { poke: Some(v), poke_measure: Some(measure), ..Default::default() }).0;
        let first = layout(&view(0.0));
        let clip = first.iter().find(|i| i.path == "poke").unwrap().rect;
        let height = poke_content_height_measured(std::slice::from_ref(&tweet), 0, clip.w, Some(measure));
        let items = layout(&view((height - clip.h).max(0.0)));
        for item in first.iter().chain(&items).filter(|i| i.path == "poke/body" || i.path == "poke/reply") {
            if let Kind::Text { text, size, .. } = &item.kind {
                assert!(measure(text, *size) <= item.rect.w + 0.01, "{text:?} {:?}", item.rect);
                assert!(item.rect.x + item.rect.w <= clip.x + clip.w + 0.01);
            }
        }
        assert!(items.iter().any(|i| i.path == "poke/sen"), "last cell reachable at scroll limit");
    }

    #[test]
    fn poke_dates_and_reply_picture_follow_the_post_and_clip() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let post = PokeTweet { day: Some(30), text: "post".into(), ..Default::default() };
        let old = PokeTweet { day: Some(7), ..post.clone() };
        let mut v = PokeView { tweets: vec![post, old], day: 31, ..Default::default() };
        let layout = |v: &PokeView| window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(v), None);
        let (items, _) = layout(&v);
        let dates: Vec<_> = items.iter().filter(|i| i.path == "poke/date").filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.clone()), _ => None }).collect();
        assert_eq!(dates, [String::from("????"), day_text(7, false)]);
        v.tweets[0].replies.push(crate::poketter::ReplyView { text: "art".into(), image: "'@_cab8d9_'".into(), ..Default::default() });
        let (items, hits) = layout(&v);
        let clip = items.iter().find(|i| i.path == "poke").unwrap().rect;
        let action = "poke:img:'@_cab8d9_'";
        let hit = hits.iter().find(|h| h.action == action).unwrap();
        let image = items.iter().find(|i| i.path == "poke/reply_image0_0").unwrap();
        assert_eq!(hit.rect, intersect(image.rect, clip));
        v.anims.push(CellAnim::at(0.1, 4, 1));
        assert!(!layout(&v).1.iter().any(|h| h.action == action));
        v.anims.clear();
        v.scroll = 1500.0;
        assert!(!layout(&v).1.iter().any(|h| h.action == action));
    }

    #[test]
    fn poke_tweet_image_is_drawn_and_clickable() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let photo = PokeTweet { text: "photo".into(), image: "yakiniku".into(), ..Default::default() };
        let v = PokeView { tweets: vec![photo], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let img = items.iter().find(|i| i.path == "poke/image0").expect("картинка твита");
        assert!(matches!(&img.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/yakiniku.png"));
        assert!(hits.iter().any(|h| h.action == "poke:img:yakiniku"));
        let mv = PokeTweet { text: "mv".into(), image: "MV_thumbnail".into(), ..Default::default() };
        let v = PokeView { tweets: vec![mv], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, hits) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "pics/MV_thumbnail.png")));
        assert!(hits.iter().any(|h| h.action == "poke:mv"), "MV_thumbnail запускает ролик");
    }

    #[test]
    fn poketter_reply_avatars_are_available_in_scene_assets() {
        let replies = crate::master::krep();
        let explicit = replies.0.iter().map(|r| r.str("IconId")).filter(|id| !id.is_empty() && *id != "N/A");
        for id in SUTEAKA_ICONS.into_iter().chain(explicit) {
            let path = format!("assets/scene/{id}.png");
            let bytes = std::fs::read(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
            image::load_from_memory(&bytes).unwrap_or_else(|err| panic!("{path}: {err}"));
        }
    }

    #[test]
    fn poke_reply_uses_kusorep_2d_metrics_name_and_colors() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 700.0 };
        let long = "ответ на твит ".repeat(16);
        let tweet = PokeTweet { text: "tweet".into(), replies: vec![crate::poketter::ReplyView { text: long.clone(), user: "fan".into(), ..Default::default() }, crate::poketter::ReplyView { text: "short".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() };
        let v = PokeView { tweets: vec![tweet.clone()], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let rep = items.iter().find(|i| i.path == "poke/reply" && matches!(&i.kind, Kind::Text { text, .. } if text.starts_with("ответ на твит"))).expect("текст ответа");
        match &rep.kind {
            Kind::Text { size, color, .. } => {
                assert_eq!(*size, POKE_REPLY_SIZE, "KusoRep2DPrefab.Body2D: 180 → 18 px");
                assert_eq!(*color, POKE_REPLY_BODY_COLOR, "цвет Body2D");
            }
            k => panic!("{k:?}"),
        }
        let from = sys_text("From").unwrap_or_else(|| "from".into());
        let user = items.iter().find(|i| i.path == "poke/reply_user").expect("имя автора ответа");
        match &user.kind {
            Kind::Text { text, size, color, .. } => {
                assert_eq!(text, &format!("{from} fan"), "`SystemTextType.From` на языке игрока");
                assert_eq!(*size, 20.0, "UserName2D 200 → 20");
                assert_eq!(*color, POKE_REPLY_USER_COLOR);
            }
            k => panic!("{k:?}"),
        }
        
        assert!((poke_reply_height(&long, "fan", 566.0, None) - poke_reply_height(&long, "N/A", 566.0, None) - 30.0).abs() < 0.01);
        assert!(poke_cell_height(&tweet) > poke_cell_height(&PokeTweet { text: "tweet".into(), replies: vec![crate::poketter::ReplyView { text: long, user: "N/A".into(), ..Default::default() }, crate::poketter::ReplyView { text: "short".into(), user: "N/A".into(), ..Default::default() }], ..Default::default() }));
        
        let arrow = items.iter().find(|i| i.path == "poke/reply_arrow").expect("стрелка ответа");
        match &arrow.kind {
            Kind::Image { sprite: Some(s), .. } => assert!(std::path::Path::new(&format!("assets/scene/{}", s.png)).exists(), "нет спрайта {}", s.png),
            k => panic!("{k:?}"),
        }
        
        let reply_icon = items.iter().find(|i| i.path == "poke/reply_icon").expect("иконка ответа");
        match &reply_icon.kind {
            Kind::Image { sprite: Some(s), .. } => assert!(s.png.starts_with("icon_kusoripu"), "у фаната чужая аватарка {}", s.png),
            k => panic!("{k:?}"),
        }
    }

    #[test]
    fn poke_buzz_uses_fav_pivot_and_feed_stays_inside_clip() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 100.0, w: 759.0, h: 556.0 };
        let tweet = PokeTweet { text: "short".into(), ..Default::default() };
        let v = PokeView { tweets: vec![tweet], day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let body = items.iter().find(|i| i.path == "poke/body").expect("текст твита").rect;
        let fav = items.iter().find(|i| i.path == "poke/fav_icon").expect("звезда Fav").rect;
        let num = items.iter().find(|i| i.path == "poke/fav").expect("число Fav").rect;
        
        assert!((fav.x - (body.x + 213.0)).abs() < 0.01, "FavIcon x: {:?} / body {:?}", fav, body);
        assert!((num.x - (body.x + 213.0 + 40.83)).abs() < 0.01, "FavNumber x: {:?}", num);
        
        let clip = items.iter().find(|i| i.path == "poke").expect("маска").rect;
        assert!((body.x - (clip.x + 20.0 + POKE_TEXT_X)).abs() < 0.01, "текст Body от левого края `Body` (63), а не от `anchoredPosition` 113: {:?} / {:?}", body, clip);
        for it in items.iter().filter(|i| i.path.starts_with("poke/")) {
            assert!(it.rect.x >= clip.x - 0.01 && it.rect.x + it.rect.w <= clip.x + clip.w + 0.01, "{} вне маски: {:?} / {:?}", it.path, it.rect, clip);
        }
    }

    #[test]
    fn every_action_button_has_a_command_and_ideon_button_is_wired() {
        let p = prefabs();
        let st = crate::status::StatusManager::new();
        fn walk(nodes: &[Node], st: &crate::status::StatusManager) {
            for n in nodes {
                if let Some(ab) = &n.action_button {
                    if ab.action != "-1" && ab.action != "None" {
                        assert!(crate::commands::choose_command(&ab.action, st, false).is_some(), "{}: действие `{}` без команды", n.name, ab.action);
                    }
                }
                walk(&n.children, st);
            }
        }
        for app in p.apps.values() { walk(&app.tree, &st); }
        
        let (_, hits) = window_layout(&p, "Ideon_taiki", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 }, &|_| None);
        assert!(hits.iter().any(|h| h.action == "ideon:start"), "нет клика по кнопке `start` окна Ideon: {:?}", hits);
        assert!(hits.iter().all(|h| h.rect.w > 10.0 && h.rect.h > 10.0), "мелкие хитбоксы: {hits:?}");
    }

    #[test]
    fn poke_paging_is_50_then_10() {
        let tweets: Vec<PokeTweet> = (0..65).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
        assert_eq!(poke_visible(&tweets, 0), 50);
        assert_eq!(poke_visible(&tweets, 1), 60);
        assert_eq!(poke_visible(&tweets, 2), 65);
        assert!(poke_content_height(&tweets, 1) > poke_content_height(&tweets, 0));
        
        assert_eq!(tweets[0].text, "tweet 0");
    }

    #[test]
    fn poketter_scrolls_to_last_tweet_inside_clip() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let tweets: Vec<PokeTweet> = (0..20).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
        let v = PokeView { tweets: tweets.clone(), day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "tweet 19")), "в начале последнего твита не видно");
        let total = poke_content_height(&tweets, 0);
        let v = PokeView { tweets, day: 3, scroll: (total - 300.0).max(0.0), extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        let texts: Vec<&str> = items.iter().filter_map(|i| match &i.kind { Kind::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
        let m = items.iter().find(|i| i.path == "poke").unwrap();
        assert!(texts.contains(&"tweet 19"), "доскроллили до последнего твита: {texts:?} total={total} scroll={} clip={:?}", (total - 300.0).max(0.0), m.rect);
        let m = items.iter().find(|i| i.path == "poke").unwrap();
        for i in items.iter().filter(|i| i.path.starts_with("poke/")) {
            assert!(i.rect.x < m.rect.x + m.rect.w && i.rect.x + i.rect.w > m.rect.x, "{} в клипе", i.path);
        }
    }

    #[test]
    fn poke_paging_renders_first_page_then_loads_ten() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 820.0, h: 100000.0 };
        let tweets: Vec<PokeTweet> = (0..65).map(|i| PokeTweet { text: format!("tweet {i}"), ..Default::default() }).collect();
        let v = PokeView { tweets: tweets.clone(), day: 3, scroll: 0.0, extra: 0, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 50);
        let v = PokeView { tweets, day: 3, scroll: 0.0, extra: 1, clip_bottom: 0.0, ..Default::default() };
        let (items, _) = window_layout_ex(&p, "Poketter", "P", r, &|_| None, None, None, None, Some(&v), None);
        assert_eq!(items.iter().filter(|i| i.path == "poke/user").count(), 60);
    }

    #[test]
    fn side_bars_follow_day_part() {
        assert_eq!(side_bar_sprite(0), "bg_side_bar_noon2.png");
        assert_eq!(side_bar_sprite(1), "bg_side_bar_evening2.png");
        assert_eq!(side_bar_sprite(2), "bg_side_bar_night2.png");
        assert_eq!(side_bar_sprite(3), "bg_side_bar_night2.png");
        for p in 0..4 {
            assert!(std::path::Path::new(&format!("assets/scene/{}", side_bar_sprite(p))).exists());
        }
    }

    #[test]
    fn bios_scene_has_boot_screens() {
        let mut roots = bios_scene();
        for n in ["Login", "Caution", "ChooseUser"] {
            set_active(&mut roots, n, true);
            set_alpha(&mut roots, n, 1.0);
        }
        let login = draw_list(&roots, Some("Login"));
        assert!(login.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data1")), "слоты выбора пользователя");
        assert!(login.iter().any(|i| i.path.ends_with("/OK")), "кнопка OK предупреждения");
        assert!(login.iter().filter(|i| i.path.contains("/Caution")).all(|i| i.alpha > 0.99), "экран входа виден");
        let bios = draw_list(&roots, Some("Bios"));
        assert!(bios.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("Booting"))));
        assert!(!draw_list(&roots, Some("Splash")).is_empty());
    }

    #[test]
    fn egosa_search_then_fade_then_scroll() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
        let lines = vec!["результат".to_owned(); 10];
        let layout = |ms, scroll| window_layout_dyn(&p, "EgosaResult", "E", r, &|_| None, &Dyn { lines: Some(&lines), egosa_ms: Some(ms), scroll, ..Default::default() }).0;
        let search = layout(120, 0.0);
        assert!(search.iter().any(|i| i.path.ends_with("/musimegane2D")));
        assert!(!search.iter().any(|i| i.path == "list/text"));
        let first = |ms, scroll| layout(ms, scroll).into_iter().find(|i| i.path == "list/text").unwrap();
        assert_eq!(first(1700, 0.0).alpha, 0.5);
        assert_eq!(first(2200, 30.0).rect.y - first(2200, 0.0).rect.y, 30.0);
    }

    #[test]
    fn egosa_window_lists_search_results() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 700.0, h: 400.0 };
        let lines = vec!["first result".to_string(), "second result".to_string()];
        let (items, _) = window_layout_ex(&p, "EgosaResult", "E", r, &|_| None, None, None, None, None, Some(&lines));
        let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
        assert!(y("first result") > y("second result"), "результаты идут сверху вниз");
        let search = sys_text("Search_egosa").unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &search)), "строка поиска `Search_egosa` на языке игрока");
        assert_eq!(items.iter().filter(|i| i.path == "list/icon").count(), 2, "у каждой строки иконка `EgosaPrefab2D`");
        assert_eq!(items.iter().filter(|i| i.path == "list/text").count(), 2);
        assert!(!items.iter().any(|i| i.path.contains("musimegane")), "лупа скрыта после анимации");
    }

    #[test]
    fn mail_windows_have_labelled_buttons() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 512.0, h: 363.0 };
        for app in ["CrashMail", "CrashNakami"] {
            let (mut items, _) = window_layout(&p, app, app, r, &|_| None);
            let hit = app_button(&mut items, "開く", "crash").unwrap_or_else(|| panic!("{app}"));
            assert!(hit.rect.w > 10.0 && hit.rect.h > 10.0);
            assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "開く")), "{app}: подпись кнопки");
            assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Button")), "{app}: плейсхолдер скрыт");
        }
    }

    #[test]
    fn dinder_window_shows_card_and_buttons() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 500.0, h: 535.0 };
        let v = DinderView { front: "card_a.png".into(), chosen: false };
        let (items, hits) = window_layout_dyn(&p, "Dinder", "D", r, &|_| None, &Dyn { dinder: Some(&v), ..Default::default() });
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tinder/card_a.png")), "карточка рисуется");
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"dinder:nope") && acts.contains(&"dinder:like"), "{acts:?}");
        let v2 = DinderView { front: "card_a.png".into(), chosen: true };
        let (_, hits2) = window_layout_dyn(&p, "Dinder", "D", r, &|_| None, &Dyn { dinder: Some(&v2), ..Default::default() });
        assert!(!hits2.iter().any(|h| h.action.starts_with("dinder:")), "после лайка кнопок Nope/Like нет");
    }

    #[test]
    fn manual_window_shows_rows_anim_frame_and_panes() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 680.0, h: 720.0 };
        let v = ManualView {
            fields: vec![("hi".into(), "stream_cho_su".into()), (String::new(), String::new())],
            selected: 0,
            subtitle: "hi".into(),
            speed: 1,
            gb: false,
            ended: false,
            pane: ManualPane::Choten,
            categories: vec![("Normal".into(), "../tex/normal.png".into())],
            keys: vec![],
            anim_frame: Some("stream_cho_su_000.png".into()),
        };
        let (items, hits) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v), ..Default::default() });
        assert!(!hits.iter().any(|h| matches!(h.action.as_str(), "win:min" | "win:max" | "win:grab")));
        assert!(hits.iter().any(|h| h.action == "win:close"));
        assert!(!items.iter().any(|i| i.path.split('/').any(|p| matches!(p, "Button_Minimize" | "Button_Maximize"))));
        assert!(items.iter().any(|i| i.path.ends_with("/tenArea") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_cho_su_000.png"))), "кадр анимации в tenArea");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("hi"))), "строка ввода");
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"mh:sel:0") && acts.contains(&"mh:cat:0"), "{acts:?}");
        let mut v2 = v.clone();
        v2.pane = ManualPane::Categories;
        let (items2, hits2) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v2), ..Default::default() });
        assert!(items2.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Normal")), "подпись категории");
        let acts2: Vec<&str> = hits2.iter().map(|h| h.action.as_str()).collect();
        assert!(acts2.contains(&"mh:catid:0") && acts2.contains(&"mh:hist") && acts2.contains(&"mh:ret"), "{acts2:?}");
        let mut v3 = v.clone();
        v3.pane = ManualPane::Keys;
        v3.keys = vec!["stream_cho_su".into()];
        let (_, hits3) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v3), ..Default::default() });
        let acts3: Vec<&str> = hits3.iter().map(|h| h.action.as_str()).collect();
        assert!(acts3.contains(&"mh:key:0") && acts3.contains(&"mh:close"), "{acts3:?}");
        
        let mut v4 = v.clone();
        v4.ended = true;
        let (items4, _) = window_layout_dyn(&p, "ManualHaishin", "M", r, &|_| None, &Dyn { manual: Some(&v4), ..Default::default() });
        assert!(!items4.iter().any(|i| i.path.ends_with("/tenArea")), "аниматор скрыт");
        assert!(items4.iter().any(|i| i.path.ends_with("/EndCard") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "stream_cho_end.png")), "EndCard");
    }

    #[test]
    fn keijiban_window_lists_replies() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
        let v = KeijibanView { title: "Thread title".into(), replies: vec![(1, "anon".into(), "first reply".into()), (2, "anon".into(), "second reply".into())], read_only: false };
        let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
        let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap_or_else(|| panic!("{t}")).rect.y;
        assert!(y("first reply") > y("second reply"), "ответы сверху вниз");
        y("Thread title");
        assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("顔がいい"))), "плейсхолдер треда заменён");
    }

    #[test]
    fn pill_window_shows_card_and_action_buttons() {
        let p = prefabs();
        
        let r = Rect { x: 0.0, y: 0.0, w: 810.0, h: 400.0 };
        let v = PillView { headers: ["H0".into(), "H1".into(), "H2".into(), "H3".into(), "H4".into()], values: ["V0".into(), "V1".into(), "V2".into(), "V3".into(), "V4".into()] };
        let (items, hits) = window_layout_dyn(&p, "PillDypass", "P", r, &|_| None, &Dyn { pill: Some(&v), ..Default::default() });
        for t in ["H0", "V0", "H2", "V2", "H3", "V3", "H4", "V4"] {
            assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t}");
        }
        
        for t in ["H1", "V1"] {
            assert!(!items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t} скрыта префабом");
        }
        let card = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap().rect;
        let (h0, v0) = (card("H0"), card("V0"));
        
        assert!(h0.y > v0.y, "подпись над значением");
        assert!((h0.x - v0.x).abs() < 0.01 && (h0.w - 410.0).abs() < 0.01, "{h0:?}");
        
        for i in items.iter().filter(|i| i.path.contains("/yakjoo/")) {
            assert!(i.rect.x >= h0.x - 0.01 && i.rect.x + i.rect.w <= h0.x + 410.01, "{} {:?}", i.path, i.rect);
        }
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"OkusuriDaypassModerate") && acts.contains(&"OkusuriDaypassOverdose"), "{acts:?}");
    }

    #[test]
    fn keijiban_post_layout_matches_prefab() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
        let long = "очень длинный ответ на пост ".repeat(12);
        let v = KeijibanView { title: "Заголовок треда".into(), replies: vec![(1, "anon".into(), long), (2, "anon".into(), "короткий".into())], read_only: false };
        let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
        let get = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).unwrap_or_else(|| panic!("{suffix}"));
        let title = get("/title/0").rect;
        let no1 = get("/res1/no");
        let handle1 = get("/res1/handle");
        let lines: Vec<&Item> = items.iter().filter(|i| i.path.contains("/res1/line")).collect();
        assert!(lines.len() > 1, "длинный ответ переносится: {}", lines.len());
        
        assert!(title.y > lines[0].rect.y && title.y > no1.rect.y, "заголовок сверху");
        assert!((no1.rect.x - title.x).abs() < 0.01, "номер у левого края: {:?} / {:?}", no1.rect, title);
        assert!((handle1.rect.x - (title.x + 60.0)).abs() < 0.01, "имя на +60 px");
        assert_eq!(match &no1.kind { Kind::Text { text, .. } => text.as_str(), _ => "" }, "1：");
        
        for l in &lines {
            assert!(l.rect.x >= title.x + 60.0 - 0.01 && l.rect.w <= 800.01, "{:?}", l.rect);
            assert!(l.rect.x + l.rect.w <= r.x + r.w, "строка вне окна: {:?}", l.rect);
        }
        
        let no2 = get("/res2/no").rect;
        assert!(lines.iter().all(|l| l.rect.y > no2.y), "второй ответ ниже первого");
    }

    #[test]
    fn keijiban_scroll_moves_content_and_clamps_to_end() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
        let replies: Vec<(i64, String, String)> = (1..=12).map(|n| (n as i64, "anon".into(), format!("ответ {n}"))).collect();
        let v = KeijibanView { title: "Тред".into(), replies, read_only: false };
        let layout = |scroll: f32| window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), scroll, ..Default::default() }).0;
        let base = layout(0.0);
        let title_y = |items: &[Item]| items.iter().find(|i| i.path.ends_with("/title/0")).unwrap().rect.y;
        let y0 = title_y(&base);
        assert!(!base.iter().any(|i| i.path.contains("/res12/")), "низ треда обрезан");
        
        let y1 = title_y(&layout(100.0));
        assert!((y1 - y0 - 100.0).abs() < 0.01, "{y0} → {y1}");
        
        let end = layout(1e6);
        let half = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), thread_progress: Some(0.5), ..Default::default() }).0;
        assert!((title_y(&half) - y0 - (title_y(&end) - y0) * 0.25).abs() < 0.01);
        assert!(end.iter().any(|i| i.path.contains("/res12/")), "последний ответ после прокрутки");
    }

    #[test]
    fn keijiban_title_and_endings_layout() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 880.0 };
        
        let long_title = "Очень длинный заголовок треда, который точно не помещается в одну строку и должен переноситься. ".repeat(3);
        let v = KeijibanView { title: long_title, replies: vec![(1, "anon".into(), "ответ".into())], read_only: true };
        let (items, _) = window_layout_dyn(&p, "Keijiban", "K", r, &|_| None, &Dyn { keijiban: Some(&v), ..Default::default() });
        let title: Vec<&Item> = items.iter().filter(|i| i.path.contains("/title/")).collect();
        assert_eq!(title.len(), 2, "в высоту 60 px влезают две строки");
        for l in &title {
            assert!(l.rect.w <= r.w && l.rect.x + l.rect.w <= r.x + r.w, "{:?}", l.rect);
        }
        
        assert!(!items.iter().any(|i| i.path.contains("/ButtonRoot")), "кнопки скрыты в режиме только для чтения");
    }

    #[test]
    fn inran_and_needy_action_buttons_are_wired() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 578.0, h: 321.0 };
        let label = act_title("PlayMakeLove").unwrap();
        
        let (items, hits) = window_layout(&p, "AsobuLust", "A", r, &|_| None);
        assert_eq!(hits.iter().filter(|h| h.action == "PlayMakeLove").count(), 3);
        assert_eq!(items.iter().filter(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label)).count(), 3, "подпись `CommandTitle(PlayMakeLove)`");
        
        let (items, hits) = window_layout(&p, "AsobuNeedy", "A", r, &|_| None);
        assert_eq!(hits.iter().filter(|h| h.action == "ending:Needy").count(), 3);
        assert!(!hits.iter().any(|h| h.action == "-1" || h.action == "None"), "заглушки без действия не кликаются");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if *text == label)));
    }

    #[test]
    fn window_frame_has_close_and_minimize_buttons() {
        let p = prefabs();
        let (_, hits) = window_layout(&p, "Internet", "I", Rect { x: 0.0, y: 0.0, w: 600.0, h: 500.0 }, &|_| None);
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"win:close") && acts.contains(&"win:min") && acts.contains(&"win:grab"), "{acts:?}");
    }

    #[test]
    fn window_close_button_wins_over_2d_drag_grabber() {
        
        
        let p = prefabs();
        let (_, hits) = window_layout(&p, "Jine", "J", Rect { x: 0.0, y: 0.0, w: 620.0, h: 680.0 }, &|_| None);
        let close = hits.iter().find(|h| h.action == "win:close").expect("крестик Jine");
        let (cx, cy) = (close.rect.x + close.rect.w / 2.0, close.rect.y + close.rect.h / 2.0);
        let picked = hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
        assert_eq!(picked.map(|h| h.action.as_str()), Some("win:close"), "клик по центру крестика закрывает окно");
        assert!(hits.iter().any(|h| h.action == "win:grab"), "шапка всё ещё таскает окно");
        
        let (hx, hy) = (close.rect.x - 120.0, close.rect.y + close.rect.h / 2.0);
        let drag = hits.iter().rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
        assert_eq!(drag.map(|h| h.action.as_str()), Some("win:grab"), "пустая шапка таскает окно");
    }

    #[test]
    fn window_3d_frame_buttons_win_over_header_grab() {
        
        
        
        let p = prefabs();
        let (_, hits) = window_layout(&p, "TaskManager", "TM", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &|_| None);
        let center = |act: &str| {
            let b = hits.iter().find(|h| h.action == act).unwrap_or_else(|| panic!("нет хита {act}"));
            (b.rect.x + b.rect.w / 2.0, b.rect.y + b.rect.h / 2.0)
        };
        for act in ["win:close", "win:min", "win:max"] {
            let (cx, cy) = center(act);
            let picked = hits.iter().rfind(|h| cx >= h.rect.x && cx <= h.rect.x + h.rect.w && cy >= h.rect.y && cy <= h.rect.y + h.rect.h);
            assert_eq!(picked.map(|h| h.action.as_str()), Some(act), "клик по центру {act} достаётся кнопке, а не хвату шапки");
        }
        
        let (hx, hy) = { let c = center("win:close"); (c.0 - 120.0, c.1) };
        let drag = hits.iter().rfind(|h| hx >= h.rect.x && hx <= h.rect.x + h.rect.w && hy >= h.rect.y && hy <= h.rect.y + h.rect.h);
        assert_eq!(drag.map(|h| h.action.as_str()), Some("win:grab"), "пустая шапка таскает окно");
    }

    #[test]
    fn uncontrolled_group_keeps_child_sizes_and_alignment() {
        
        let l = Layout { vertical: true, pad: [0.0; 4], spacing: 10.0, align: 1, control_w: false, control_h: false, expand_w: true, expand_h: true };
        let v = layout_slots(&l, Rect { x: 0.0, y: 0.0, w: 500.0, h: 400.0 }, &[[200.0, 60.0], [200.0, 60.0]]);
        assert_eq!((v[0].w, v[0].h), (200.0, 60.0), "свой размер");
        assert_eq!(v[0].x, 150.0, "по центру горизонтали");
        assert_eq!(v[0].y, 340.0, "стопка прижата кверху");
        assert_eq!(v[1].y, 270.0, "шаг = высота + отступ");
        let mid = Layout { align: 4, ..l };
        let m = layout_slots(&mid, Rect { x: 0.0, y: 0.0, w: 500.0, h: 400.0 }, &[[200.0, 60.0], [200.0, 60.0]]);
        assert_eq!(m[0].y, 400.0 - (400.0 - 130.0) / 2.0 - 60.0, "по центру вертикали");
    }

    #[test]
    fn internet_window_labels_stay_inside() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 595.0, h: 622.0 };
        let (items, _) = window_layout(&p, "Internet", "I", r, &|_| None);
        
        let t = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "SNS")).expect("подпись");
        assert!(t.rect.x >= r.x && t.rect.x + t.rect.w <= r.x + r.w + 1.0, "{:?} вне окна {:?}", t.rect, r);
    }

    #[test]
    fn internet_nested_action_hints_show_on_shortcuts() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 595.0, h: 622.0 };
        for (action, shortcut) in [("Internet2ch", "ShortcutPrefab (3)"), ("InternetDeai", "ShortcutPrefab (4)")] {
            let hinted = [action.to_string()];
            let (items, _) = window_layout_dyn(&p, "Internet", "I", r, &|_| None, &Dyn { hinted: Some(&hinted), ..Default::default() });
            let badges: Vec<_> = items.iter().filter(|i| i.path.contains("/List/") && i.path.ends_with("/Badge")).collect();
            assert_eq!(badges.len(), 1, "{action}");
            assert!(badges[0].path.contains(&format!("/{shortcut}/")), "{}", badges[0].path);
        }
    }

    #[test]
    fn internet_window_is_a_left_aligned_list_with_titles_and_shortcuts() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 595.0, h: 622.0 };
        let (items, hits) = window_layout(&p, "Internet", "I", r, &|_| None);
        let by = |suffix: &str| -> Vec<&Item> { items.iter().filter(|i| i.path.contains("/content/") && i.path.ends_with(suffix)).collect() };
        
        let base = by("/BG/Base");
        assert_eq!(base.len(), 1);
        assert!(base[0].rect.w > r.w - 40.0 && base[0].rect.h > r.h - 100.0, "{:?}", base[0].rect);
        
        let logo = by("/Base/Title")[0].rect;
        let labels: Vec<&Item> = items.iter().filter(|i| i.path.contains("/List/ShortcutPrefab") && i.path.ends_with("/Text (TMP)")).collect();
        assert_eq!(labels.len(), 5);
        
        let ys: Vec<f32> = labels.iter().map(|l| l.rect.y).collect();
        assert!(ys.windows(2).all(|w| (w[0] - w[1] - (61.373505 + 10.0)).abs() < 0.5), "{ys:?}");
        assert!(labels[0].rect.y + labels[0].rect.h <= logo.y + 1.0, "список не залезает на логотип: {:?} / {:?}", labels[0].rect, logo);
        
        for i in items.iter().filter(|i| i.path.contains("/List/")) {
            assert!(i.rect.x >= r.x - 1.0 && i.rect.x + i.rect.w <= r.x + r.w + 1.0 && i.rect.y >= r.y - 1.0 && i.rect.y + i.rect.h <= r.y + r.h + 1.0, "{} {:?} вне окна", i.path, i.rect);
        }
        
        let texts: Vec<String> = labels.iter().map(|l| match &l.kind { Kind::Text { text, .. } => text.clone(), _ => unreachable!() }).collect();
        assert_eq!(texts, vec![act_title("InternetPoketter").unwrap(), act_title("InternetPoketterEgosa").unwrap(), act_title("InternetYoutube").unwrap(), app_title("Keijiban").unwrap(), app_title("Dinder").unwrap()]);
        assert_eq!(texts[3], "けいじばん");
        assert_eq!(app_title("Internet").unwrap(), "いんたーねっと");
        
        assert!(!items.iter().any(|i| i.path.contains("/List/") && i.path.ends_with("/Badge")));
        let hinted = ["InternetPoketterEgosa".to_string()];
        let (hi, _) = window_layout_dyn(&p, "Internet", "I", r, &|_| None, &Dyn { hinted: Some(&hinted), ..Default::default() });
        let badges: Vec<&Item> = hi.iter().filter(|i| i.path.ends_with("/Badge") && i.path.contains("/List/")).collect();
        assert_eq!(badges.len(), 1);
        assert!(badges[0].path.contains("ShortcutPrefab (1)/"), "{}", badges[0].path);
        
        assert!(items.iter().any(|i| i.path.ends_with("/Line") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "__solid")));
        
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).filter(|a| !a.starts_with("win:")).collect();
        assert_eq!(acts, ["InternetPoketter", "InternetPoketterEgosa", "InternetYoutube", "open:Keijiban", "open:Dinder"]);
        let open = hits.iter().find(|h| h.action == "open:Keijiban").unwrap();
        let lab = labels[3];
        assert!(open.rect.y <= lab.rect.y + lab.rect.h && open.rect.y + open.rect.h >= lab.rect.y, "{:?} vs {:?}", open.rect, lab.rect);
    }

    #[test]
    fn chance_effect_layout_follows_clip_frames() {
        let mut roots = main_scene();
        let clips = crate::anim::load();
        let clip = clips.get("ide_invoke").expect("клип");
        assert!(chance_effect(&mut roots, "Ide", Some((clip, 0.2))));
        let list = draw_list(&roots, Some("ChanceEffect_IdeLayout"));
        assert!(!list.is_empty(), "макет Ide виден");
        let frames: Vec<&str> = clip.frames_at(0.2).into_iter().map(|(_, f)| f).collect();
        let used: Vec<&str> = list.iter().filter_map(|i| match &i.kind { Kind::Image { sprite: Some(s), .. } => s.png.strip_prefix("../tex/"), _ => None }).collect();
        for f in frames {
            assert!(used.contains(&f), "{f} не подставлен: {used:?}");
        }
        assert!(!chance_effect(&mut roots, "Nope", None));
    }

    #[test]
    fn webcam_window_shows_ame_frame() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 716.0, h: 508.0 };
        let (items, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_idle_normal_004_2.png"), ..Default::default() });
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_idle_normal_004_2.png")), "кадр Аме в окне");
        assert!(!items.iter().any(|i| i.path.ends_with("/BG_screensaver")), "заставка скрыта");
        
        let (side, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_hair_side_000.png"), ..Default::default() });
        let ame = side.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "../tex/stream_ame_hair_side_000.png")).expect("кадр hair_side").rect;
        assert!(ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h, "hair_side вылезает за окно: {ame:?} / {r:?}");
    }

    #[test]
    fn webcam_ame_and_bg_follow_set_image_scale() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 716.0, h: 508.0 };
        let (items, hits) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some("stream_ame_idle_normal_004_2.png"), ..Default::default() });
        let nakami = nakami_rect(&p, "Webcam", r).unwrap();
        
        
        
        let scale = (nakami.w / 348.0).max(nakami.h / 227.0).ceil().max(1.0);
        let (ew, eh) = (348.0 * scale, 227.0 * scale);
        assert_eq!(scale, 2.0, "для окна 716×508 `ScaleToParent` даёт 2: {nakami:?}");
        let ame = items.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with("stream_ame_idle_normal_004_2.png"))).expect("Аме нарисована").rect;
        let bg = items.iter().find(|i| i.path.ends_with("/BG")).expect("фон комнаты").rect;
        
        for (label, rect) in [("Аме", ame), ("BG", bg)] {
            assert!((rect.w - ew).abs() < 0.5 && (rect.h - eh).abs() < 0.5, "{label} не по `SetImageScale`: {rect:?}, ждём {ew}×{eh}");
            assert!((rect.x + rect.w / 2.0 - (nakami.x + nakami.w / 2.0)).abs() < 0.5, "{label} не по центру `Nakami`: {rect:?} / {nakami:?}");
            assert!((rect.y + rect.h / 2.0 - (nakami.y + nakami.h / 2.0)).abs() < 0.5, "{label} не по центру `Nakami`: {rect:?} / {nakami:?}");
        }
        
        assert!((bg.w - 696.0).abs() < 0.5 && (bg.h - 454.0).abs() < 0.5, "BG растянут: {bg:?}");
        
        assert!(ame.x >= r.x && ame.x + ame.w <= r.x + r.w && ame.y >= r.y && ame.y + ame.h <= r.y + r.h, "Аме вне окна: {ame:?} / {r:?}");
        
        let head = hits.iter().find(|h| h.action == "ame:nade").expect("зона головы Аме");
        let exact = nade_rect(ame);
        assert_eq!(head.rect, nade_hit(ame));
        assert!(head.rect.x <= exact.x && head.rect.y <= exact.y && head.rect.x + head.rect.w >= exact.x + exact.w && head.rect.y + head.rect.h >= exact.y + exact.h, "запас не сужает зону");
        assert!(head.rect.x > ame.x && head.rect.x + head.rect.w < ame.x + ame.w, "зона головы по ширине вне Аме: {head:?} / {ame:?}");
        assert!(head.rect.y > ame.y && head.rect.y + head.rect.h < ame.y + ame.h, "зона головы по высоте вне Аме: {head:?} / {ame:?}");
        
        let hc = (head.rect.x + head.rect.w / 2.0, head.rect.y + head.rect.h / 2.0);
        let hit_at = hits.iter().rfind(|h| hc.0 >= h.rect.x && hc.0 <= h.rect.x + h.rect.w && hc.1 >= h.rect.y && hc.1 <= h.rect.y + h.rect.h);
        assert_eq!(hit_at.map(|h| h.action.as_str()), Some("ame:nade"), "центр зоны не поглаживает: {hit_at:?}");
        for g in hits.iter().filter(|h| h.action == "win:grab") {
            assert!(!(hc.0 >= g.rect.x && hc.0 <= g.rect.x + g.rect.w && hc.1 >= g.rect.y && hc.1 <= g.rect.y + g.rect.h), "зона головы в зоне перетаскивания");
        }
        
        let (_, plain) = window_layout(&p, "Webcam", "W", r, &|_| None);
        assert!(!plain.iter().any(|h| h.action == "ame:nade"));
    }

    #[test]
    fn webcam_scale_is_smooth_and_covers_nakami_on_resize() {
        
        
        let p = prefabs();
        let frame = "stream_ame_idle_normal_004_2.png";
        let at = |w: f32, h: f32| {
            let r = Rect { x: 100.0, y: 50.0, w, h };
            let (items, _) = window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some(frame), ..Default::default() });
            let nk = nakami_rect(&p, "Webcam", r).unwrap();
            let rect = |suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
            (nk, rect("/App_Webcam/BG"), rect("/App_Webcam/stream_ame_handspinner"))
        };
        for (w, h) in [(716.0, 508.0), (717.0, 508.0), (715.0, 460.0), (1000.0, 700.0), (1263.0, 68.0), (120.0, 700.0), (1436.0, 1032.0)] {
            let (nk, bg, ame) = at(w, h);
            for (label, r) in [("BG", bg), ("Аме", ame)] {
                
                assert!(r.x <= nk.x + 0.01 && r.x + r.w >= nk.x + nk.w - 0.01, "{label} {w}×{h}: щель справа {r:?} / {nk:?}");
                assert!(r.y <= nk.y + 0.01 && r.y + r.h >= nk.y + nk.h - 0.01, "{label} {w}×{h}: щель снизу {r:?} / {nk:?}");
                
                assert!((r.w / r.h - 348.0 / 227.0).abs() < 1e-3, "{label} {w}×{h}: пропорции {r:?}");
                assert!((r.x + r.w / 2.0 - (nk.x + nk.w / 2.0)).abs() < 0.01, "{label} {w}×{h}: не по центру X");
                assert!((r.y + r.h / 2.0 - (nk.y + nk.h / 2.0)).abs() < 0.01, "{label} {w}×{h}: не по центру Y");
            }
        }
        
        let base = at(716.0, 508.0).2.w;
        let plus = at(717.0, 508.0).2.w;
        assert!((plus - base).abs() < 5.0, "скачок масштаба при +1 px: {base} → {plus}");
        
        let (mail, _) = window_layout(&p, "Mail", "m", Rect { x: 0.0, y: 0.0, w: 1100.0, h: 700.0 }, &|_| None);
        assert_eq!((mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.w, mail.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect.h), (1500.0, 900.0));
    }

    #[test]
    fn webcam_clip_offset_does_not_change_when_window_is_dragged() {
        
        let p = prefabs();
        let frame = "stream_ame_idle_normal_004_2.png";
        let base = Rect { x: 400.0, y: 300.0, w: 716.0, h: 508.0 };
        let moved = Rect { x: 612.0, y: 244.0, w: 716.0, h: 508.0 };
        let layout_at = |r: Rect| window_layout_dyn(&p, "Webcam", "W", r, &|_| None, &Dyn { webcam: Some(frame), ..Default::default() }).0;
        let (a, b) = (layout_at(base), layout_at(moved));
        let rect = |items: &[Item], suffix: &str| items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.rect).unwrap();
        for suffix in ["/App_Webcam/BG", "/App_Webcam/stream_ame_handspinner"] {
            let (ra, rb) = (rect(&a, suffix), rect(&b, suffix));
            assert!((ra.w - rb.w).abs() < 0.001 && (ra.h - rb.h).abs() < 0.001, "{suffix}: drag меняет размер {ra:?} → {rb:?}");
            assert!(((rb.x - ra.x) - (moved.x - base.x)).abs() < 0.001, "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}");
            assert!(((rb.y - ra.y) - (moved.y - base.y)).abs() < 0.001, "{suffix}: drag сдвигает клип не на дельту окна: {ra:?} → {rb:?}");
        }
        
        let hit = |items: &[Item]| items.iter().find(|i| matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png.ends_with(frame))).unwrap().rect;
        assert!(((hit(&b).x - hit(&a).x) - (moved.x - base.x)).abs() < 0.001, "кадр Аме не переехал с окном");
    }

    #[test]
    fn clip_px_rounds_outward_so_content_edges_are_not_cut() {
        
        let c = Rect { x: 423.0, y: 534.0, w: 696.0, h: 444.0 };
        for k in [0.5f32, 0.625, 2.0 / 3.0, 0.926, 1.0, 1.333] {
            let (x, y, w, h) = clip_px(c, k, 1.0);
            let (l, b) = (c.x * k, (CANVAS_H - c.y - c.h) * k);
            let (r, t) = ((c.x + c.w) * k, (CANVAS_H - c.y) * k);
            assert!(x as f32 <= l && (x + w) as f32 >= r, "scissor срезает край по X при k={k}: {}..{} vs {l}..{r}", x, x + w);
            assert!(y as f32 <= b && (y + h) as f32 >= t, "scissor срезает край по Y при k={k}: {}..{} vs {b}..{t}", y, y + h);
        }
        
        let (_, _, w, h) = clip_px(Rect { x: 0.0, y: 0.0, w: 10.0, h: -4.0 }, 1.0, 1.0);
        assert_eq!((w, h), (10, 0));
    }

    #[test]
    fn clip_px_accounts_for_letterbox_offset_and_dpi() {
        let c = Rect { x: 100.0, y: 200.0, w: 300.0, h: 400.0 };
        let (x, y, w, h) = clip_px(c, 0.5, 1.0);
        let (ox, oy) = (40.0, 15.0);
        let (px, py, pw, ph) = clip_px_at(c, 0.5, 1.0, ox, oy);
        assert!((px - (x + ox as i32)).abs() <= 1, "смещение X не учтено: {px} vs {}", x + 40);
        assert!((py - (y + oy as i32)).abs() <= 1, "смещение Y не учтено: {py} vs {}", y + 15);
        assert_eq!((pw, ph), (w, h), "размер клипа не должен зависеть от смещения");
        
        let (qx, qy, qw, qh) = clip_px_at(c, 0.5, 2.0, ox, oy);
        assert!((qx - (px * 2)).abs() <= 2 && (qy - (py * 2)).abs() <= 2, "dpi не применён к смещению: {qx},{qy}");
        assert!((qw - pw * 2).abs() <= 3 && (qh - ph * 2).abs() <= 3, "dpi не применён к размеру: {qw}x{qh}");
    }

    #[test]
    fn hover_tip_at_prefers_the_last_drawn_caller() {
        let a = tip_of("Амэ", "низ", false, Some(TIP_ICON_AME));
        let mut b = tip_of("ОС", "верх", false, Some(TIP_ICON_OS));
        b.rect = Rect { x: 20.0, y: 20.0, w: 40.0, h: 40.0 };
        let picked = hover_tip_at(vec![a, b.clone()], (25.0, 25.0)).expect("верхний тултип");
        assert_eq!(picked.body, b.body, "побеждает последний в обходе (верхний по отрисовке)");
        assert!(hover_tip_at(vec![b], (200.0, 200.0)).is_none(), "мимо прямоугольника — пусто");
    }

    #[test]
    fn empty_tooltip_callers_are_silent() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 900.0, h: 700.0 };
        
        
        assert!(window_hovers(&p, "Test", r, &[]).is_empty());
        
        assert!(window_hovers(&p, "AsobuLust", r, &[]).is_empty());
    }

    #[test]
    fn pill_sheet_tooltip_switches_at_the_medical_dose() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 500.0, h: 400.0 };
        let sheet = pill_sheet_rect(&p, "PillDypass", r).expect("DaypassSheet_Layout");
        let before = pill_sheet_tip(&p, "PillDypass", r, 0, 2).expect("System_Clickme");
        assert_eq!(before.body, tooltip_by_id("System_Clickme").expect("System_Clickme").body);
        assert_eq!(before.rect, sheet, "тултип привязан к листу таблеток");
        let at = pill_sheet_tip(&p, "PillDypass", r, 2, 2).expect("Tooltip_more");
        assert_eq!(at.body, tooltip_by_id("Tooltip_more").expect("Tooltip_more").body);
        assert!(pill_sheet_tip(&p, "PillHappa", r, 0, 1).is_none(), "у PillHappa нет SheetView");
    }

    #[test]
    fn tooltips_follow_prefab_and_hints() {
        let p = prefabs();
        let r = Rect { x: 100.0, y: 50.0, w: 700.0, h: 500.0 };
        
        let all = window_hovers(&p, "Internet", r, &[]);
        assert!(all.iter().any(|t| t.body == "ダブルクリックしてね"), "{:?}", all.iter().map(|t| &t.body).collect::<Vec<_>>());
        
        let hinted = window_hovers(&p, "Internet", r, &["InternetPoketter".into()]);
        assert!(hinted.iter().any(|t| t.body.contains("идея") || t.body.contains("新しい") || t.body.contains("new idea") || t.body.contains("ネタ")), "{:?}", hinted.iter().map(|t| &t.body).collect::<Vec<_>>());
        
        let tm = window_hovers(&p, "TaskManager", Rect { x: 0.0, y: 0.0, w: 600.0, h: 400.0 }, &[]);
        assert!(tm.len() >= 4 && tm.iter().all(|t| !t.body.is_empty()), "{tm:?}");
        assert!(tm.iter().all(|t| t.tutorial && t.icon.is_none()), "туториал: `PienTorial2D` без иконки/имени");
        
        assert!(window_hovers(&p, "Sleep", r, &[]).is_empty());
    }

    
    #[test]
    fn tutorial_by_id_returns_pien_without_speaker() {
        let t = tutorial_by_id("tooltip_day2").expect("tooltip_day2");
        assert!(t.tutorial && t.speaker.is_empty() && t.icon.is_none());
        assert!(t.body.contains("времени суток") || t.body.contains("stages") || t.body.contains("時間"), "{}", t.body);
        assert!(tutorial_by_id("tutorial_first").is_some());
        assert!(tutorial_by_id("no_such_tooltip").is_none());
    }

    
    fn tip_measure(s: &str, size: f32) -> f32 {
        s.chars().count() as f32 * size * 0.5
    }

    fn tip_of(speaker: &str, body: &str, tutorial: bool, icon: Option<&'static str>) -> HoverTip {
        HoverTip { rect: Rect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 }, speaker: speaker.into(), body: body.into(), icon, tutorial }
    }

    fn tip_item_of<'a>(items: &'a [Item], path: &str) -> &'a Item {
        items.iter().find(|i| i.path == path).unwrap_or_else(|| panic!("нет {path}"))
    }

    fn tip_text(it: &Item) -> (&str, f32, i32) {
        match &it.kind {
            Kind::Text { text, size, align, .. } => (text.as_str(), *size, *align),
            _ => panic!("{} не текст", it.path),
        }
    }

    #[test]
    fn tooltip_balloon_uses_prefab_padding_and_header() {
        
        
        let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
        let items = tooltip_layout(&tip_of("Амэ", "первая строка\nвторая", false, Some(TIP_ICON_AME)), (600.0, 400.0), screen, &tip_measure);
        let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
        
        assert_eq!((bal.w, bal.h), (130.0 + 15.0 + 30.0, 10.0 + 29.0 + 4.0 + 2.0 * 25.0 + 35.0));
        
        assert_eq!((bal.x, bal.y), (600.0, 400.0));
        match &tip_item_of(&items, "/Tooltip2D/Baloon").kind {
            
            Kind::Image { sprite: Some(s), sliced, .. } => {
                assert_eq!(s.png, TIP_BALLOON_L);
                assert_eq!(s.border, [42.0, 28.0, 9.0, 8.0]);
                assert!(*sliced, "9-slice");
            }
            _ => panic!("пузырь не картинка"),
        }
        let icon = tip_item_of(&items, "/Tooltip2D/Header/Icon").rect;
        assert_eq!((icon.x, icon.y, icon.w, icon.h), (615.0 + 12.0, bal.y + bal.h - 10.0 - 29.0, 28.0, 29.0));
        let (name, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Header/Name"));
        assert_eq!((name, size), ("Амэ", TIP_FONT));
        assert_eq!(align & 15, 3, "лево-середина, как `m_VerticalAlignment: 512`");
        let (body, size, align) = tip_text(tip_item_of(&items, "/Tooltip2D/Body"));
        assert_eq!((body, size), ("первая строка\nвторая", TIP_FONT));
        assert!(align & TEXT_NO_SHRINK != 0, "TMP без auto-size");
        
        let os = tooltip_layout(&tip_of("ОС", "текст", false, Some(TIP_ICON_OS)), (600.0, 400.0), screen, &tip_measure);
        match &tip_item_of(&os, "/Tooltip2D/Header/Icon").kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, TIP_ICON_OS),
            _ => unreachable!(),
        }
    }

    #[test]
    fn tooltip_tutorial_is_pientorial() {
        
        
        let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
        let items = tooltip_layout(&tip_of("", "строка один\nстрока два", true, None), (900.0, 500.0), screen, &tip_measure);
        assert!(!items.iter().any(|i| i.path.starts_with("/Tooltip2D/Header")), "у туториала нет имени/иконки");
        let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
        assert_eq!(bal.x + bal.w, 900.0, "правый край пузыря у курсора");
        assert_eq!(bal.w, 11.0 * 10.0 + 30.0 + 20.0);
        assert_eq!(bal.h, 15.0 + 35.0 + 2.0 * 25.0);
        match &tip_item_of(&items, "/Tooltip2D/Baloon").kind {
            Kind::Image { sprite: Some(s), .. } => {
                assert_eq!(s.png, TIP_BALLOON);
                assert_eq!(s.border, [9.0, 28.0, 42.0, 8.0]);
            }
            _ => unreachable!(),
        }
        let pien = tip_item_of(&items, "/PienTorial2D/Pien").rect;
        assert_eq!((pien.x, pien.y, pien.w, pien.h), (900.0 + 40.0 - 56.0, 500.0 + 50.0 - 55.0, 112.0, 110.0));
    }

    #[test]
    fn tooltip_stays_on_screen_and_wraps_long_text() {
        let screen = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };
        
        let long = "очень длинная строка подсказки, которая не влезает в префабную ширину пузыря";
        let items = tooltip_layout(&tip_of("Амэ", long, false, Some(TIP_ICON_AME)), (1900.0, 1060.0), screen, &tip_measure);
        let bal = tip_item_of(&items, "/Tooltip2D/Baloon").rect;
        assert!(bal.x >= 4.0 && bal.x + bal.w <= 1916.0, "{bal:?}");
        assert!(bal.y >= 4.0 && bal.y + bal.h <= 1076.0, "{bal:?}");
        assert_eq!(bal.x + bal.w, 1900.0, "переезд влево с хвостом у курсора");
        assert!(bal.w <= 400.0 + 45.0 + 0.01, "ширина по префабу 445, текст переносится: {}", bal.w);
        let (body, ..) = tip_text(tip_item_of(&items, "/Tooltip2D/Body"));
        assert!(body.lines().count() > 1, "текст перенесён: {body:?}");
        
        let tut = tooltip_layout(&tip_of("", long, true, None), (10.0, 600.0), screen, &tip_measure);
        let b = tip_item_of(&tut, "/Tooltip2D/Baloon").rect;
        assert_eq!(b.x, 4.0);
        match &tip_item_of(&tut, "/Tooltip2D/Baloon").kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, TIP_BALLOON, "`PienTorial2D` без `m_FlipX`"),
            _ => unreachable!(),
        }
    }

    #[test]
    fn grid_group_places_cells_in_rows() {
        let g = Grid { cell: [140.0, 50.0], spacing: [0.0, 0.0], constraint: 1, count: 4, corner: 0, axis: 0, align: 0, pad: [0.0; 4] };
        let v = grid_slots(&g, Rect { x: 0.0, y: 0.0, w: 600.0, h: 300.0 }, 6);
        assert_eq!(v.len(), 6);
        assert_eq!((v[0].x, v[1].x, v[3].x), (0.0, 140.0, 420.0), "4 столбца");
        assert_eq!(v[4].x, 0.0, "пятая ячейка — на новой строке");
        assert!(v[4].y < v[0].y, "вторая строка ниже");
    }

    #[test]
    fn control_panel_language_toggles_do_not_overlap() {
        let p = prefabs();
        let (items, _) = window_layout(&p, "ControlPanel", "C", Rect { x: 0.0, y: 0.0, w: 680.0, h: 700.0 }, &|_| None);
        let pos: Vec<(i32, i32)> = items.iter().filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Background")).map(|i| (i.rect.x as i32, i.rect.y as i32)).collect();
        assert_eq!(pos.len(), 11);
        let uniq: std::collections::HashSet<_> = pos.iter().collect();
        assert_eq!(uniq.len(), 11, "11 переключателей языка в разных местах: {pos:?}");
    }

    #[test]
    fn control_panel_shows_values_and_has_actions() {
        let p = prefabs();
        let v = PanelView { bgm: 70, se: 30, lang: 1, res: 1 };
        let (items, hits) = window_layout_dyn(&p, "ControlPanel", "C", Rect { x: 0.0, y: 0.0, w: 680.0, h: 700.0 }, &|_| None, &Dyn { panel: Some(&v), ..Default::default() });
        for t in ["70", "30"] {
            assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)), "{t}");
        }
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        for a in ["cp:bgm", "cp:se", "cp:lang:0", "cp:lang:10", "cp:ok", "cp:cancel"] {
            assert!(acts.contains(&a), "{a} нет среди {acts:?}");
        }
        let checks = items.iter().filter(|i| i.path.contains("/langRoot/") && i.path.ends_with("/Checkmark")).count();
        assert_eq!(checks, 1, "галочка только у выбранного языка: {checks}");
    }

    #[test]
    fn jine_has_sticker_panel_and_sticker_messages() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 };
        let v = JineView { msgs: vec![(false, "\u{1}stamp:ok_5.png".to_string())], ..Default::default() };
        let (items, hits) = window_layout_dyn(&p, "Jine", "J", r, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
        assert!(hits.iter().any(|h| h.action == "jine:stamp:0"), "стикеры внизу окна кликабельны");
        assert_eq!(items.iter().filter(|i| i.path.starts_with("jine/stamp") && i.path != "jine/stampmsg").count(), 8, "все 8 стикеров сеткой");
        assert!(items.iter().any(|i| i.path == "jine/stampmsg"), "отправленный стикер в ленте");
        assert!(stamp_file(0, crate::stream::Lang::Jp).as_deref() == Some("ok_5.png") && stamp_file(7, crate::stream::Lang::Ru).is_some());
        assert_ne!(stamp_file(0, crate::stream::Lang::Ru), stamp_file(0, crate::stream::Lang::Jp), "русские стикеры отличаются");
    }

    #[test]
    fn jine_waiting_for_stamps_does_not_show_input_actions() {
        let p = prefabs();
        let rect = Rect { x: 100.0, y: 100.0, w: 600.0, h: 700.0 };
        for hidden in [true, false] {
            let view = JineView { stamps_hidden: hidden, ..Default::default() };
            let (_, hits) = window_layout_ex(&p, "Jine", "JINE", rect, &|_| None, None, None, Some(&view), None, None);
            assert_eq!(hits.iter().any(|hit| hit.action.starts_with("jine:stamp:")), !hidden);
        }
    }

    #[test]
    fn jine_options_replace_stickers_and_are_clickable() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 };
        let v = JineView { msgs: vec![(true, "question".into())], options: vec!["yes".into(), "no thanks".into()], ..Default::default() };
        let (items, hits) = window_layout_dyn(&p, "Jine", "J", r, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"jine:opt:0") && acts.contains(&"jine:opt:1"), "{acts:?}");
        assert!(!acts.iter().any(|a| a.starts_with("jine:stamp")), "стикеров нет, пока есть варианты");
        let y = |t: &str| items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t)).unwrap().rect.y;
        assert!(y("yes") > y("no thanks"), "варианты сверху вниз");
    }

    #[test]
    fn draw_order_is_parent_before_children() {
        let list = draw_list(&main_scene(), Some("MainPanel"));
        let p = list.iter().position(|i| i.path.ends_with("MainPanel")).unwrap();
        let t = list.iter().position(|i| i.path.ends_with("MainPanel/Taskbar")).unwrap();
        assert!(p < t);
        assert!(list.len() > 100, "{}", list.len());
    }

    fn has_japanese(s: &str) -> bool {
        s.chars().any(|c| matches!(u32::from(c), 0x3040..=0x30ff | 0x3400..=0x9fff | 0xff66..=0xff9f))
    }

    #[test]
    fn jine_tokens_resolve_by_language() {
        
        use crate::stream::Lang;
        let id = "Jine_BeforeEnding_Needy000";
        let jp = jine_line_text_lang(id, Lang::Jp);
        let ru = jine_line_text_lang(id, Lang::Ru);
        assert!(!jp.is_empty() && !ru.is_empty());
        assert_ne!(jp, ru);
        assert!(!has_japanese(&ru), "{ru}");
        
        assert!(jine_line_text_lang("NoSuchLine", Lang::Ru).is_empty());
    }

    #[test]
    fn text_pages_take_body_from_systemtext_on_language() {
        
        
        for (app, id) in [
            ("YachinMail", "Event_Aim_Rent_Mail001"),
            ("Psyche1", "Event_Psyche_Nikki_1"),
            ("Psyche4", "Event_Psyche_Nikki_4"),
            ("Event_Diary001", "Event_Diary001"),
            ("Event_Diary004", "Event_Diary004"),
            ("HintTextAfterEnding", "NetShutHint"),
            ("TextEditor", "System_secret_Contents"),
        ] {
            assert_eq!(text_page_id(app), Some(id), "{app}");
            let jp = page_text_lang(app, crate::stream::Lang::Jp).expect(app);
            let ru = page_text_lang(app, crate::stream::Lang::Ru).expect(app);
            assert!(!jp.is_empty() && !ru.is_empty(), "{app}");
            assert_ne!(jp, ru, "{app}: текст не переключился");
            assert!(!has_japanese(&ru), "{app}: японский текст на Ru");
        }
    }

    #[test]
    fn key_window_titles_and_menu_labels_follow_language() {
        
        
        use crate::stream::Lang;
        assert_eq!(app_title_lang("TaskManager", Lang::Ru).as_deref(), Some("Диспетчер задач"));
        assert_eq!(app_title_lang("TaskManager", Lang::En).as_deref(), Some("Task Manager"));
        assert_eq!(app_title_lang("YachinMail", Lang::Ru).as_deref(), Some("Электронная почта"));
        assert_eq!(app_title_lang("YachinMail", Lang::En).as_deref(), Some("E-Mail"));
        assert_eq!(sys_text_lang("Start_Menu_Open", Lang::Ru).as_deref(), Some("ПУСК"));
        assert_eq!(sys_text_lang("Start_Menu_Open", Lang::En).as_deref(), Some("START"));
        for app in ["TaskManager", "Jine", "Poketter", "NetaChoose", "ManualHaishin", "ControlPanel", "TextEditor"] {
            let ru = app_title_lang(app, Lang::Ru).unwrap_or_else(|| panic!("{app}"));
            assert!(!has_japanese(&ru), "{app}: заголовок на Ru содержит японский: {ru}");
        }
        
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 716.0, h: 508.0 };
        for lang in [Lang::En, Lang::Ru] {
            let title = app_title_lang("TaskManager", lang).unwrap();
            let list = window_draw_list(&p, "TaskManager", &title, r);
            let drawn = list.iter().find(|i| i.path.ends_with("/Header/Title")).expect("заголовок");
            assert!(matches!(&drawn.kind, Kind::Text { text, .. } if text == &title), "{lang:?}");
        }
    }
}


#[cfg(test)]
mod pic_tests {
    use super::*;

    fn layout(v: &PicView) -> (Vec<Item>, Vec<ActionHit>) {
        let p = prefabs();
        window_layout_dyn(&p, "MyPicture", "t", Rect { x: 0.0, y: 0.0, w: 1000.0, h: 560.0 }, &|_| None, &Dyn { pics: Some(v), ..Default::default() })
    }

    #[test]
    fn folder_list_then_open_folder_with_back_cell() {
        let folders = picture_folders(&[3]);
        assert_eq!(folders.len(), picture_list().iter().filter(|(i, _)| !i.starts_with('@')).count().div_ceil(11) + 30);
        let (items, hits) = layout(&PicView { folders: folders.clone(), ..Default::default() });
        assert!(hits.iter().any(|h| h.action == "pic:folder:0"), "первая папка открыта");
        assert!(items.iter().any(|i| i.path == "pic/icon"));
        let zip_locked = folders.iter().position(|f| f.0 == "1").unwrap();
        assert!(!hits.iter().any(|h| h.action == format!("pic:folder:{zip_locked}")), "закрытый zip не кликается");

        let cells = picture_folder_cells(0, &|id, _| id == picture_list()[1].0);
        assert!(cells.len() <= 11 && cells.iter().filter(|c| c.2).count() <= 2);
        let (items, hits) = layout(&PicView { folders, open: Some(("F".into(), cells)), scroll: 0.0 });
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        assert!(acts.contains(&"pic:back"), "{acts:?}");
        assert!(!acts.iter().any(|a| a.starts_with("pic:folder")), "список папок скрыт");
        assert!(items.iter().filter(|i| i.path.starts_with("pic/") && i.path.as_bytes()[4].is_ascii_digit()).count() >= 2);
    }

    
    
    #[test]
    fn open_folder_pictures_fit_without_stretching() {
        let cells = picture_folder_cells(0, &|id, _| id == picture_list()[1].0);
        let (items, _) = layout(&PicView { folders: picture_folders(&[]), open: Some(("F".into(), cells.clone())), scroll: 0.0 });
        let imgs: Vec<&Item> = items.iter().filter(|i| matches!(i.kind, Kind::ImageFit { .. })).collect();
        assert_eq!(imgs.len(), cells.iter().filter(|c| c.2).count(), "увиденные картинки вписаны");
        assert!(imgs.iter().all(|i| i.rect.w <= 280.01 && i.rect.h <= 155.01), "{:?}", imgs.iter().map(|i| i.rect).collect::<Vec<_>>());
        let overlap = |a: Rect, b: Rect| a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
        for t in items.iter().filter(|i| i.path == "pic/title") {
            assert!(!imgs.iter().any(|i| overlap(i.rect, t.rect)), "подпись {:?} на картинке", t.rect);
        }
    }
}

#[cfg(test)]
mod login_tests {
    use super::*;

    fn layout(text: &str) -> (Vec<Item>, Vec<ActionHit>) {
        let p = prefabs();
        let v = LoginView { text: text.into(), caret: false };
        window_layout_dyn(&p, "Login", "t", Rect { x: 0.0, y: 0.0, w: 660.0, h: 493.0 }, &|_| None, &Dyn { login: Some(&v), ..Default::default() })
    }

    fn texts(items: &[Item]) -> Vec<String> {
        items.iter().filter_map(|i| if let Kind::Text { text, .. } = &i.kind { Some(text.clone()) } else { None }).collect()
    }

    #[test]
    fn password_matches_both_spellings_only() {
        assert!(login_password_ok("angelkawaii2") && login_password_ok("angelikawaii2"));
        assert!(!login_password_ok("") && !login_password_ok("angelkawaii") && !login_password_ok("Angelkawaii2") && !login_password_ok("angelkawaii2 "));
    }

    #[test]
    fn empty_field_shows_single_placeholder_and_disabled_login() {
        let (items, hits) = layout("");
        let t = texts(&items);
        assert_eq!(t.iter().filter(|x| *x == "password").count(), 1, "подсказка одна: {t:?}");
        assert!(!t.iter().any(|x| x.contains("angelkawaii2")), "Pass скрыт: {t:?}");
        assert!(!items.iter().any(|i| i.path.ends_with("/badge")), "badge скрыт");
        assert!(!hits.iter().any(|h| h.action == "login:go"), "кнопка неактивна");
        assert!(hits.iter().any(|h| h.action == "input:focus" && h.rect.w > 0.0 && h.rect.h > 0.0));
    }

    #[test]
    fn typed_text_replaces_placeholder_and_wrong_text_keeps_button_off() {
        let (items, hits) = layout("angelkawaii");
        let t = texts(&items);
        assert!(t.iter().any(|x| x == "angelkawaii") && !t.iter().any(|x| x == "password"), "{t:?}");
        assert!(!hits.iter().any(|h| h.action == "login:go") && !items.iter().any(|i| i.path.ends_with("/badge")));
    }

    #[test]
    fn password_enables_button_and_badge() {
        for pass in ["angelkawaii2", "angelikawaii2"] {
            let (items, hits) = layout(pass);
            assert_eq!(hits.iter().filter(|h| h.action == "login:go").count(), 1, "{pass}");
            assert!(items.iter().any(|i| i.path.ends_with("/badge")), "badge виден");
            assert!(texts(&items).iter().any(|x| x == pass));
        }
    }

    #[test]
    fn login_shortcut_is_hidden_until_night_event_reveals_it() {
        let mut roots = main_scene();
        assert!(!shortcuts(&roots).iter().any(|h| h.app == "Login"), "до события ярлык невидим и не кликается");
        set_alpha(&mut roots, "LoginShortCut", 1.0);
        assert!(shortcuts(&roots).iter().any(|h| h.app == "Login"), "после события ярлык кликается");
        set_alpha(&mut roots, "LoginShortCut", 0.0);
        assert!(!shortcuts(&roots).iter().any(|h| h.app == "Login"), "`AfterLogin` прячет ярлык снова");
    }
}

#[cfg(test)]
mod load_tests {
    use super::*;

    #[test]
    fn load_data_lists_days_and_new_game_buttons() {
        let p = prefabs();
        let v = LoadView { slots: [(vec![5, 1], true), (vec![], false), (vec![], false)] };
        let (items, hits) = window_layout_dyn(&p, "LoadData", "t", Rect { x: 0.0, y: 0.0, w: 900.0, h: 600.0 }, &|_| None, &Dyn { load: Some(&v), ..Default::default() });
        let acts: Vec<&str> = hits.iter().map(|h| h.action.as_str()).collect();
        for a in ["ld:load:1:5", "ld:load:1:1", "ld:new:1", "ld:new:2", "ld:new:3"] { assert!(acts.contains(&a), "{a} нет в {acts:?}"); }
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "Data3")));
        assert!(!acts.iter().any(|a| a.starts_with("ld:load:2")));
    }
}

#[cfg(test)]
mod jine_scroll_tests {
    use super::*;

    fn layout(v: &JineView) -> Vec<Item> {
        let p = prefabs();
        window_layout_dyn(&p, "Jine", "J", Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 }, &|_| None, &Dyn { jine: Some(v), ..Default::default() }).0
    }

    fn has(items: &[Item], t: &str) -> bool {
        items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == t))
    }

    #[test]
    fn jine_ru_nbsp_is_rendered_as_plain_space() {
        
        
        
        let raw = jine_line_text_lang("Day0_JINE004", crate::stream::Lang::Ru);
        assert!(raw.contains('\u{a0}'), "исходник содержит NBSP: {raw:?}");
        let shown = strip_rich(&raw);
        assert!(!shown.chars().any(|c| matches!(c, '\u{a0}' | '\u{2007}' | '\u{2009}' | '\u{200a}' | '\u{202f}')));
        assert!(shown.contains("интернет — отвратительное место"), "{shown:?}");
        
        let tok = "\u{1}line:Day0_JINE004".to_string();
        let cell = jine_cell(true, &tok, 500.0);
        assert!(!cell.lines.is_empty());
        assert!(cell.lines.iter().all(|l| !l.contains('\u{a0}')), "в ячейке остался NBSP: {:?}", cell.lines);
        
        assert_eq!(shown.chars().count(), raw.replace('\u{a0}', " ").chars().count());
    }

    #[test]
    fn jine_text_stays_inside_its_balloon() {
        let long = format!("{}{}", "очень длинная реплика ".repeat(5), "интернет — отвратительное место, полное боли и пороков");
        let v = JineView { msgs: vec![(true, long)], ..Default::default() };
        let items = layout(&v);
        let b = items.iter().find(|i| i.path == "jine/balloon").expect("балун").rect;
        let texts: Vec<&Item> = items.iter().filter(|i| i.path == "jine/text").collect();
        assert!(texts.len() > 1, "длинная реплика переносится на несколько строк");
        for t in texts {
            assert!(t.rect.x >= b.x - 0.01 && t.rect.x + t.rect.w <= b.x + b.w + 0.01, "текст шире балуна: {:?} / {:?}", t.rect, b);
            assert!(t.rect.y >= b.y - 0.01 && t.rect.y + t.rect.h <= b.y + b.h + 0.01, "текст вылез из балуна: {:?} / {:?}", t.rect, b);
        }
    }

    #[test]
    fn jine_message_fade_matches_jine_cell2d() {
        assert_eq!(jine_msg_fade(false, 0.0), 0.0);
        assert_eq!(jine_msg_fade(false, 0.4), 1.0, "JineCell2D.setData: DOFade(0.4f, 1f)");
        assert_eq!(jine_msg_fade(false, 5.0), 1.0);
        assert_eq!(jine_msg_fade(true, 0.0), 0.0);
        assert_eq!(jine_msg_fade(true, 0.2), 1.0, "setDay/setDayPart: DOFade(0.2f, 1f)");
        let mid_msg = jine_msg_fade(false, 0.2);
        let mid_sep = jine_msg_fade(true, 0.1);
        assert!(mid_msg > 0.0 && mid_msg < 1.0, "середина анимации: {mid_msg}");
        assert!(mid_sep > 0.0 && mid_sep < 1.0, "середина анимации сепаратора: {mid_sep}");
        assert_eq!(jine_msg_fade(false, -1.0), 0.0, "до рождения — прозрачно");
    }

    #[test]
    fn jine_new_cell_fades_in_while_old_cells_stay_opaque() {
        let v = JineView { msgs: vec![(true, "old".into()), (true, "new".into())], births: vec![0.0, 0.2], now: 0.4, ..Default::default() };
        let items = layout(&v);
        let alpha_of = |items: &[Item], text: &str| {
            items.iter().find(|i| matches!(&i.kind, Kind::Text { text: t, .. } if t == text)).map(|i| i.alpha).unwrap()
        };
        assert_eq!(alpha_of(&items, "old"), 1.0);
        assert!(alpha_of(&items, "new") > 0.0 && alpha_of(&items, "new") < 1.0, "новая ячейка ещё проявляется");
        let done = JineView { msgs: vec![(true, "new".into())], births: vec![0.0], now: 0.4, ..Default::default() };
        assert_eq!(alpha_of(&layout(&done), "new"), 1.0, "0.4 с прошло — уже непрозрачное");
        let v = JineView { msgs: vec![(true, "new".into())], births: vec![0.2], now: 0.2, ..Default::default() };
        let items = layout(&v);
        assert_eq!(alpha_of(&items, "new"), 0.0, "в кадр рождения ячейка прозрачна");
        
        let plain = JineView { msgs: vec![(true, "no birth".into())], ..Default::default() };
        assert_eq!(layout(&plain).iter().find(|i| i.path == "jine/balloon").unwrap().alpha, 1.0);
    }

    #[test]
    fn jine_separator_fades_faster_than_message() {
        let v = JineView { msgs: vec![(true, "\u{1}day:4".into()), (true, "\u{1}part:1".into())], births: vec![0.0, 0.0], now: 0.05, ..Default::default() };
        let items = layout(&v);
        assert!(items.iter().filter(|i| i.path == "jine/separator").all(|i| i.alpha > 0.0 && i.alpha < 1.0));
        let msg = JineView { msgs: vec![(true, "hi".into())], births: vec![0.0], now: 0.05, ..Default::default() };
        let msg_items = layout(&msg);
        let sep_alpha = items.iter().find(|i| i.path == "jine/separator").unwrap().alpha;
        let msg_alpha = msg_items.iter().find(|i| i.path == "jine/balloon").unwrap().alpha;
        assert!(sep_alpha > msg_alpha, "0.2 с у сепаратора против 0.4 с у сообщения");
    }

    #[test]
    fn scrolling_reveals_old_messages_and_hides_new() {
        let msgs: Vec<(bool, String)> = (0..14).map(|i| (i % 2 == 0, format!("msg{i:02}"))).collect();
        let base = JineView { msgs, ..Default::default() };
        let bottom = layout(&base);
        assert!(has(&bottom, "msg13") && !has(&bottom, "msg00"), "без прокрутки видны новые");
        let up = layout(&JineView { msgs: base.msgs.clone(), scroll: 700.0, ..Default::default() });
        assert!(has(&up, "msg00") && !has(&up, "msg13"), "прокрутка вверх открывает старые");
    }

    
    #[test]
    fn free_form_input_replaces_stickers() {
        let v = JineView { msgs: vec![(true, "q".into())], input: Some("hello".into()), ..Default::default() };
        let items = layout(&v);
        assert!(has(&items, "hello_") && has(&items, "5 / 100  Enter"));
        assert!(!items.iter().any(|i| i.path.starts_with("jine/stamp")));
    }

    #[test]
    fn free_form_panel_has_box_counter_and_send_button() {
        let p = prefabs();
        let v = JineView { input: Some("abc".into()), ..Default::default() };
        let (items, hits) = window_layout_dyn(&p, "Jine", "J", Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 }, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
        assert!(items.iter().any(|i| i.path == "jine/input"), "белая плашка `InputField (TMP)`");
        assert!(has(&items, "abc_") && has(&items, "3 / 100  Enter"));
        let field = hits.iter().find(|h| h.action == "input:focus").unwrap();
        let send = hits.iter().find(|h| h.action == "jine:send").unwrap();
        for hit in [field, send] {
            let r = hit.rect;
            let point = (r.x + r.w * 0.5, r.y + r.h * 0.5);
            assert_eq!(hits.iter().rfind(|h| h.rect.contains(point)).unwrap().action, hit.action);
        }
    }

    #[test]
    fn stickers_are_four_by_two_grid_from_top() {
        let p = prefabs();
        let (items, _) = window_layout_dyn(&p, "Jine", "J", Rect { x: 0.0, y: 0.0, w: 574.0, h: 630.0 }, &|_| None, &Dyn { jine: Some(&JineView::default()), ..Default::default() });
        let cells: Vec<(usize, Rect)> = items.iter().filter_map(|i| i.path.strip_prefix("jine/stamp").and_then(|s| s.parse::<usize>().ok()).map(|n| (n, i.rect))).collect();
        assert_eq!(cells.len(), 8, "все 8 стикеров `userStamplist`");
        let y = |n: usize| cells.iter().find(|(i, _)| *i == n).unwrap().1.y;
        let x = |n: usize| cells.iter().find(|(i, _)| *i == n).unwrap().1.x;
        for n in 0..4 {
            assert!((y(n) - y(0)).abs() < 0.01, "верхний ряд");
        }
        for n in 4..8 {
            assert!((y(n) - y(4)).abs() < 0.01, "нижний ряд");
        }
        assert!(y(0) > y(4), "верхний ряд выше нижнего");
        assert!(x(0) < x(1) && x(1) < x(2) && x(2) < x(3), "четыре столбца слева направо");
        assert!((x(1) - x(0) - 120.0).abs() < 0.01, "ячейка 112 + зазор 8");
    }

    #[test]
    fn separators_follow_jine_cell2d() {
        let v = JineView {
            msgs: vec![
                (true, "hello".into()),
                (true, "\u{1}day:4".into()),
                (true, "\u{1}part:0".into()),
                (true, "\u{1}part:-1".into()),
                (true, "\u{1}sep:---".into()),
                (true, "\u{1}sepline:Jine_Label_Neta".into()),
            ],
            ..Default::default()
        };
        let items = layout(&v);
        use crate::stream::Lang;
        let langs = [Lang::Jp, Lang::En, Lang::Cn, Lang::Ko, Lang::Tw, Lang::Vn, Lang::Fr, Lang::It, Lang::Ge, Lang::Sp, Lang::Ru];
        let sys = crate::master::system_text_cached();
        let day_row = sys.find("Day").expect("systemtext Day");
        let day_variants: Vec<String> = langs.iter().map(|l| {
            let base = strip_rich(crate::stream::body(day_row, *l));
            if matches!(l, Lang::Cn | Lang::Tw) { base.replace('N', "4") } else { format!("{base} 4") }
        }).collect();
        assert!(day_variants.iter().any(|t| has(&items, t)), "разделитель дня `NgoEx.DayText`: {day_variants:?}");
        let any_lang = |id: &str, table: &crate::master::Table| {
            let r = table.find(id).unwrap_or_else(|| panic!("{id}"));
            langs.iter().any(|l| has(&items, crate::stream::body(r, *l)))
        };
        assert!(any_lang("System_Daypart0", sys), "часть дня из `System_Daypart0`");
        assert!(has(&items, "---"), "`---` для DayPart -1");
        assert!(any_lang("Jine_Label_Neta", jine_line_table()), "событийный разделитель из `line`");
        assert_eq!(items.iter().filter(|i| i.path == "jine/separator").count(), 5, "все разделители рисуются плашкой");
    }

    #[test]
    fn short_feed_starts_at_top_of_content() {
        let v = JineView { msgs: vec![(true, "only message".into())], ..Default::default() };
        let items = layout(&v);
        let y = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "only message")).unwrap().rect.y;
        assert!(y > 630.0 / 2.0, "`Content` прижат к верху: {y}");
    }

    #[test]
    fn player_message_gets_kidoku_after_read() {
        let v = JineView { msgs: vec![(false, "mine".into())], read_last: true, ..Default::default() };
        let items = layout(&v);
        assert!(items.iter().any(|i| i.path == "jine/kidoku"), "«既読» под ответом игрока");
        let unread = JineView { msgs: vec![(false, "mine".into())], read_last: false, ..Default::default() };
        assert!(!layout(&unread).iter().any(|i| i.path == "jine/kidoku"), "сразу после отправки ещё не прочитано");
    }

    #[test]
    fn scroll_limit_uses_real_content_height() {
        let msgs: Vec<(bool, String)> = (0..10).map(|i| (i % 2 == 0, format!("message {i}"))).collect();
        let total = jine_content_height(&msgs, 566.0);
        assert!((jine_scroll_limit(&msgs, 566.0, 382.0) - (total - 382.0)).abs() < 0.01);
        let short = vec![(true, "hi".to_string())];
        assert_eq!(jine_scroll_limit(&short, 566.0, 382.0), 0.0, "короткая лента не прокручивается");
    }

    
    fn clip_rect(items: &[Item]) -> Rect {
        items.iter().find(|i| i.path == "jine/clip").expect("маска ленты").rect
    }

    #[test]
    fn two_replies_are_drawn_inside_the_viewport() {
        let v = JineView { msgs: vec![(true, "первая".into()), (false, "вторая".into())], ..Default::default() };
        let items = layout(&v);
        let clip = clip_rect(&items);
        let balloons: Vec<&Item> = items.iter().filter(|i| i.path == "jine/balloon").collect();
        assert_eq!(balloons.len(), 2, "обе реплики в списке отрисовки");
        for b in balloons {
            assert!(b.rect.y >= clip.y - 0.01 && b.rect.y + b.rect.h <= clip.y + clip.h + 0.01, "пузырь {:?} вне Viewport {:?}", b.rect, clip);
        }
        assert!(has(&items, "первая") && has(&items, "вторая"));
    }

    #[test]
    fn tall_reply_does_not_hide_the_next_one() {
        
        let long = "скажи, я умница в последнее время? прямо молодчинка! очень стараюсь! ".repeat(6);
        let v = JineView { msgs: vec![(true, long), (true, "уряяя".into())], ..Default::default() };
        let items = layout(&v);
        let clip = clip_rect(&items);
        assert_eq!(items.iter().filter(|i| i.path == "jine/balloon").count(), 2, "обе реплики в списке отрисовки");
        assert!(has(&items, "уряяя"), "последняя реплика видна");
        let last = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "уряяя")).unwrap();
        assert!(last.rect.y >= clip.y - 0.01 && last.rect.y + last.rect.h <= clip.y + clip.h + 0.01, "новое сообщение внутри Viewport: {:?} vs {:?}", last.rect, clip);
        let old = items.iter().find(|i| matches!(&i.kind, Kind::Text { text, .. } if text.contains("молодчинка"))).unwrap();
        assert!(old.rect.y + old.rect.h > clip.y, "старая длинная реплика не исчезла");
    }

    #[test]
    fn scroll_to_bottom_shows_the_latest_reply() {
        let msgs: Vec<(bool, String)> = (0..12).map(|i| (i % 2 == 0, format!("msg{i:02}"))).collect();
        let bottom = layout(&JineView { msgs: msgs.clone(), scroll: 0.0, ..Default::default() });
        assert!(has(&bottom, "msg11") && !has(&bottom, "msg00"), "внизу видна последняя реплика");
        let top = layout(&JineView { msgs, scroll: 9999.0, ..Default::default() });
        assert!(has(&top, "msg00") && !has(&top, "msg11"), "прокрутка вверх открывает старые");
    }
}


#[cfg(test)]
mod mail_tests {
    use super::*;

    
    fn win() -> Rect {
        let (w, h) = (883.0 * 0.926, 628.0 * 0.926);
        Rect { x: 100.0, y: 200.0, w, h }
    }

    fn text_item(items: &[Item]) -> &Item {
        items.iter().find(|i| i.path.ends_with("/Content/Text (TMP)")).expect("текст письма")
    }

    #[test]
    fn yachin_mail_text_starts_at_top_left_of_scroll_view() {
        let p = prefabs();
        let nk = nakami_rect(&p, "YachinMail", win()).expect("Nakami");
        let (items, _) = window_layout(&p, "YachinMail", "メール", win(), &|_| None);
        let view = items.iter().find(|i| i.path.ends_with("/Scroll View")).expect("Scroll View").rect;
        assert_eq!(view, nk, "Viewport растянут ScrollRect-ом на всю область, Scroll View = Nakami");
        let t = text_item(&items);
        
        assert!((t.rect.y - (nk.y + nk.h - 20.0)).abs() < 0.01, "верх текста {:?} в {:?}", t.rect, nk);
        assert!((t.rect.x - (nk.x + 20.0)).abs() < 0.01);
        assert!(t.rect.y <= nk.y + nk.h && t.rect.y > nk.y, "текст лежит внутри окна, а не под ним");
        match &t.kind {
            Kind::Text { text, size, .. } => {
                assert!(text.starts_with("平素よりお世話になっております"));
                assert_eq!(*size, 20.0, "TMP 200 в 2D-окне → 20");
            }
            _ => panic!("не текст"),
        }
        
        assert!((t.rect.w - (883.0 - 85.0)).abs() < 0.01);
    }

    #[test]
    fn wheel_scroll_moves_content_up_and_is_limited() {
        let p = prefabs();
        let y0 = text_item(&window_layout(&p, "YachinMail", "m", win(), &|_| None).0).rect.y;
        let (items, _) = window_layout_dyn(&p, "YachinMail", "m", win(), &|_| None, &Dyn { scroll: 120.0, ..Default::default() });
        assert!((text_item(&items).rect.y - (y0 + 120.0)).abs() < 0.01, "Content едет вверх на величину прокрутки");
        
        let short = text_page_max_scroll(&window_layout(&p, "YachinMail", "m", win(), &|_| None).0, 0.0, &|_, _, sz| 11.0 * sz * 1.25);
        assert_eq!(short, 0.0);
        let long = text_page_max_scroll(&items, 120.0, &|_, _, sz| 60.0 * sz * 1.25);
        assert!(long > 0.0 && long < 60.0 * 20.0 * 1.25, "{long}");
        
        for app in TEXT_PAGES {
            let (it, _) = window_layout(&p, app, "t", win(), &|_| None);
            let t = it.iter().find(|i| i.path.contains("/Viewport/Content/") && matches!(i.kind, Kind::Text { .. })).unwrap_or_else(|| panic!("{app}: текст"));
            let nk = nakami_rect(&p, app, win()).unwrap();
            assert!(t.rect.y > nk.y && t.rect.y <= nk.y + nk.h, "{app}: {:?}", t.rect);
        }
    }

    #[test]
    fn only_collapsed_viewport_is_stretched() {
        let p = prefabs();
        let tree = &p.apps["Jine"].tree[0];
        let find = |n: &Node, name: &str| find_by_name(n, name).map(|x| is_collapsed_viewport(x));
        
        assert_eq!(find(&tree.clone(), "Viewport"), Some(false));
        let y = &p.apps["YachinMail"].tree[0];
        assert_eq!(find(y, "Viewport"), Some(true));
        assert_eq!(find(y, "Content"), Some(false));
    }

    #[test]
    fn mail_picture_is_500x300_centered_and_scales_by_whole_steps() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 512.0, h: 363.0 };
        for app in ["Mail", "CrashMail"] {
            let (items, _) = window_layout(&p, app, "メール", r, &|_| None);
            let pic: Vec<&Item> = items.iter().filter(|i| i.path.ends_with("/PostPet")).collect();
            assert_eq!(pic.len(), 1, "{app}: одна активная картинка (второй `Image` выключен)");
            let nk = nakami_rect(&p, app, r).unwrap();
            let pr = pic[0].rect;
            assert_eq!((pr.w, pr.h), (500.0, 300.0), "{app}: масштаб 1 при Nakami 490×299 (Cover → ceil)");
            assert!(((pr.x + pr.w / 2.0) - (nk.x + nk.w / 2.0)).abs() < 0.01 && ((pr.y + pr.h / 2.0) - (nk.y + nk.h / 2.0)).abs() < 0.01);
            match &pic[0].kind {
                Kind::Image { sprite, .. } => assert_eq!(sprite.as_ref().map(|s| s.png.as_str()), Some("icon_window_mail.png")),
                _ => panic!("не картинка"),
            }
        }
        
        let big = Rect { x: 0.0, y: 0.0, w: 1100.0, h: 700.0 };
        let (items, _) = window_layout(&p, "Mail", "m", big, &|_| None);
        let pr = items.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect;
        assert_eq!((pr.w, pr.h), (1500.0, 900.0));
    }

    #[test]
    fn crash_mail_has_open_button_below_picture() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 512.0, h: 363.0 };
        let (mut items, _) = window_layout(&p, "CrashMail", "メール", r, &|_| None);
        let pic = items.iter().find(|i| i.path.ends_with("/PostPet")).unwrap().rect;
        let btn = items.iter().find(|i| i.path.ends_with("/ActionButton")).unwrap().rect;
        assert_eq!((btn.w, btn.h), (200.0, 40.0));
        assert!((btn.y + btn.h / 2.0) < pic.y + pic.h / 2.0, "кнопка ниже центра картинки (смещение −104)");
        let hit = app_button(&mut items, "開く", "crash:CrashMail").expect("кнопка");
        assert_eq!(hit.rect, btn);
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "開く")));
        
        let (mail, _) = window_layout(&p, "Mail", "メール", r, &|_| None);
        assert!(!mail.iter().any(|i| i.path.ends_with("/ActionButton")));
    }

    #[test]
    fn bank_window_shows_localized_ad_frame() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 740.0, h: 540.0 };
        
        let (idle, _) = window_layout(&p, "Bank", "へんしん", r, &|_| None);
        let ad = idle.iter().find(|i| i.path.ends_with("/BankAnimation")).expect("кадр рекламы");
        match &ad.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "bank_000.png"),
            _ => panic!("кадр банка — картинка"),
        }
        let (items, _) = window_layout_dyn(&p, "Bank", "へんしん", r, &|_| None, &Dyn { bank_frame: Some("bank_050.png"), ..Default::default() });
        let ad = items.iter().find(|i| i.path.ends_with("/BankAnimation")).unwrap();
        match &ad.kind {
            Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "bank_050.png"),
            _ => panic!("кадр банка — картинка"),
        }
        
        assert!(items.iter().any(|i| i.path.ends_with("/Text (TMP)") && matches!(&i.kind, Kind::Text { .. })));
    }

    #[test]
    fn bank_ad_is_4_by_3_and_clipped_by_nakami_mask() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 740.0, h: 540.0 };
        let (items, _) = window_layout_dyn(&p, "Bank", "へんしん", r, &|_| None, &Dyn { bank_frame: Some("bank_050.png"), ..Default::default() });
        let ad = items.iter().find(|i| i.path.ends_with("/BankAnimation")).expect("кадр рекламы");
        
        assert_eq!((ad.rect.w, ad.rect.h), (720.0, 540.0));
        assert!((ad.rect.w / ad.rect.h - 4.0 / 3.0).abs() < 1e-4);
        
        let nak = nakami_rect(&p, "Bank", r).expect("область Nakami");
        let clip = items.iter().find(|i| i.path.ends_with("/Nakami/winclip")).expect("маска Nakami");
        assert_eq!(clip.rect, nak);
        assert!(nak.w <= r.w && nak.h <= r.h, "область контента внутри окна");
        
        let y0 = ad.rect.y.max(nak.y);
        let y1 = (ad.rect.y + ad.rect.h).min(nak.y + nak.h);
        assert_eq!((ad.rect.x, y0, y1 - y0), (nak.x, nak.y, nak.h));
        assert!(y0 >= r.y && y1 <= r.y + r.h, "кадр не выходит за окно");
    }

    #[test]
    fn window_content_is_clipped_to_nakami_only_for_non_2d_windows() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1346.0, h: 952.0 };
        
        let (items, _) = window_layout(&p, "Broadcast", "はいしん", r, &|_| None);
        let nak = nakami_rect(&p, "Broadcast", r).expect("область Nakami");
        let clip = items.iter().find(|i| i.path.ends_with("/Nakami/winclip")).expect("маска Nakami");
        assert_eq!(clip.rect, nak);
        assert!(nak.w <= r.w && nak.h <= r.h);
        let body = items.iter().find(|i| i.path.ends_with("/Body")).expect("Body");
        assert!(body.rect.w > r.w, "контент префаба шире окна: {:?}", body.rect);
        
        
        let r2 = Rect { x: 0.0, y: 0.0, w: 820.0, h: 600.0 };
        let (pk, _) = window_layout(&p, "Poketter", "ぽけったー", r2, &|_| None);
        let clip = pk.iter().find(|i| i.path.ends_with("/Nakami/winclip")).expect("маска 2D-окна");
        assert_eq!(clip.rect, nakami_rect(&p, "Poketter", r2).expect("Nakami Poketter"));
    }

    #[test]
    fn dynamic_2d_content_is_clipped_to_window_after_resize() {
        let p = prefabs();
        
        let r = Rect { x: 200.0, y: 200.0, w: 320.0 * 0.926, h: 480.0 * 0.926 };
        let win = nakami_rect(&p, "Jine", r).expect("Nakami Jine");
        let v = JineView { msgs: vec![(true, "привет".into()), (false, "ответ".into())], ..Default::default() };
        let (items, _) = window_layout_dyn(&p, "Jine", "JINE", r, &|_| None, &Dyn { jine: Some(&v), ..Default::default() });
        let views = clip_views(&items);
        let inside = |c: Rect| c.x >= win.x - 0.51 && c.y >= win.y - 0.51 && c.x + c.w <= win.x + win.w + 0.51 && c.y + c.h <= win.y + win.h + 0.51;
        
        for path in ["jine/stamp0", "jine/input", "jine/send", "jine/balloon", "jine/text"] {
            let c = clip_for(&views, path).unwrap_or_else(|| panic!("{path}: нет маски"));
            assert!(inside(c), "{path}: маска {c:?} вне окна {win:?}");
        }
        
        let lines = vec!["найдено".to_string()];
        let r = Rect { x: 0.0, y: 0.0, w: 400.0 * 0.926, h: 300.0 * 0.926 };
        let (items, _) = window_layout_dyn(&p, "EgosaResult", "t", r, &|_| None, &Dyn { lines: Some(&lines), ..Default::default() });
        let win = nakami_rect(&p, "EgosaResult", r).expect("Nakami Egosa");
        let c = clip_for(&clip_views(&items), "list/text").expect("маска списка Egosa");
        assert!(c.x >= win.x - 0.51 && c.y >= win.y - 0.51 && c.x + c.w <= win.x + win.w + 0.51 && c.y + c.h <= win.y + win.h + 0.51, "{c:?} вне {win:?}");
        
        let pk = window_layout(&p, "Poketter", "t", Rect { x: 0.0, y: 0.0, w: 300.0 * 0.926, h: 200.0 * 0.926 }, &|_| None).0;
        assert!(clip_for(&clip_views(&pk), "/WindowBase2D/Nakami/content/App_Poketter_2D/Title").is_some());
    }

    #[test]
    fn window2d_content_is_clipped_to_app_bounds() {
        let p = prefabs();
        
        
        for (app, w, h) in [("Poketter", 820.0, 600.0), ("Jine", 620.0, 680.0), ("Result", 820.0, 1028.0), ("EgosaResult", 700.0, 400.0)] {
            let r = Rect { x: 120.0, y: 80.0, w: w * 0.926, h: h * 0.926 };
            let (items, _) = window_layout(&p, app, "t", r, &|_| None);
            let nk = nakami_rect(&p, app, r).unwrap_or_else(|| panic!("{app}: Nakami"));
            let clip = items.iter().find(|i| i.path.ends_with("/Nakami/winclip")).unwrap_or_else(|| panic!("{app}: маска 2D-окна"));
            assert_eq!(clip.rect, nk, "{app}");
            assert!(nk.x >= r.x - 0.01 && nk.y >= r.y - 0.01 && nk.x + nk.w <= r.x + r.w + 0.01 && nk.y + nk.h <= r.y + r.h + 0.01, "{app}: Nakami внутри окна");
            
            for it in items.iter().filter(|i| !i.path.ends_with("/winclip") && i.path.contains("/Nakami/")) {
                assert!(it.path.contains("/Nakami/content/"), "{app}: {} вне клипа", it.path);
            }
        }
        
        let clip_of = |r| window_layout(&p, "Poketter", "t", r, &|_| None).0.into_iter().find(|i| i.path.ends_with("/Nakami/winclip")).unwrap().rect;
        let big = Rect { x: 0.0, y: 0.0, w: 820.0 * 0.926, h: 600.0 * 0.926 };
        let small = Rect { x: 0.0, y: 0.0, w: 300.0 * 0.926, h: 200.0 * 0.926 };
        let (a, b) = (clip_of(big), clip_of(small));
        assert!(b.w < a.w && b.h < a.h, "маска следует за ресайзом: {a:?} -> {b:?}");
        let (items, _) = window_layout(&p, "Poketter", "t", small, &|_| None);
        let title = items.iter().find(|i| i.path.contains("/Nakami/content/") && i.path.ends_with("/Title")).expect("Title префаба");
        assert!(title.rect.w > b.w, "статический `Title` шире суженного окна");
        assert!(title.path.starts_with("/WindowBase2D/Nakami/content/"), "и потому режется маской");
    }

    #[test]
    fn wristcut_window_colors_bar_and_scars() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 400.0, h: 400.0 };
        let v = WristView { bar_y: 50.0, scars: vec![-100.0, 50.0], label: "2".into() };
        let (items, hits) = window_layout_dyn(&p, "Darkness", "だーくねす", r, &|_| None, &Dyn { wrist: Some(&v), ..Default::default() });
        
        for name in ["BackGround", "Wrist", "WristcutBar"] {
            let it = items.iter().find(|i| i.path.ends_with(&format!("/{name}"))).unwrap_or_else(|| panic!("{name}"));
            match &it.kind {
                Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, "__solid", "{name}"),
                _ => panic!("{name} — картинка"),
            }
        }
        
        let bar = items.iter().find(|i| i.path.ends_with("/WristcutBar")).unwrap().rect;
        let scars: Vec<&Item> = items.iter().filter(|i| i.path.ends_with("/Wrist/scar")).collect();
        assert_eq!(scars.len(), 2);
        assert_eq!((scars[0].rect.w, scars[0].rect.h), (140.0, 4.0));
        let wrist = items.iter().find(|i| i.path.ends_with("/Wrist")).unwrap().rect;
        assert!((bar.y - (wrist.y + wrist.h / 2.0 + 50.0 - 2.0)).abs() < 0.01);
        assert!((scars[1].rect.y - bar.y).abs() < 0.01, "разрез на месте полосы");
        let clips = clip_views(&items);
        assert!(scars.iter().all(|scar| clip_for(&clips, &scar.path).is_some()), "разрезы обрезаются границами окна");
        let last_scar = items.iter().rposition(|i| i.path.ends_with("/Wrist/scar")).unwrap();
        assert!(items[last_scar + 1..].iter().any(|i| !i.path.contains("/Nakami/content/")), "рамка рисуется поверх содержимого");
        
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "2")));
        assert!(hits.iter().any(|h| h.action == "wrist:go"));
    }

    #[test]
    fn pill_sheet_hides_tablets_and_switches_buttons() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 810.0, h: 400.0 };
        
        let v = PillSheetView { app: "PillPuron", dose: 0, tekiryou: 1, shake: 0.0 };
        let (items, hits) = window_layout_dyn(&p, "PillPuron", "プロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(items.iter().any(|i| i.path.ends_with("/BronLayout") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "bron_base.png")));
        for n in 1..=4 { assert!(items.iter().any(|i| i.path.contains(&format!("/Tablet{n}"))), "Tablet{n} видна"); }
        assert!(!items.iter().any(|i| i.path.contains("/ActionButton")), "кнопки скрыты до дозы");
        assert!(!items.iter().any(|i| i.path.contains("/Badge")), "значков-подсказок нет");
        assert!(hits.iter().any(|h| h.action == "pill:dose:PillPuron"));
        
        let v = PillSheetView { app: "PillPuron", dose: 1, tekiryou: 1, shake: -10.0 };
        let (items, hits) = window_layout_dyn(&p, "PillPuron", "プロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(!items.iter().any(|i| i.path.contains("/Tablet1")), "Tablet1 скрыта");
        assert!(items.iter().any(|i| i.path.contains("/ActionButton/ButtonText")));
        assert!(!items.iter().any(|i| i.path.contains("/ActionButton (1)/ButtonText")), "GO ещё нет");
        assert!(hits.iter().any(|h| h.action == "OkusuriPuronModerate"));
        
        let v = PillSheetView { app: "PillPuron", dose: 2, tekiryou: 1, shake: 0.0 };
        let (_, hits) = window_layout_dyn(&p, "PillPuron", "プロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(hits.iter().any(|h| h.action == "OkusuriPuronOverdose"));
        
        let v = PillSheetView { app: "PillDypass", dose: 2, tekiryou: 2, shake: 0.0 };
        let (items, _) = window_layout_dyn(&p, "PillDypass", "ディパス", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        let shown = items.iter().filter(|i| i.path.contains("/Tablet")).count();
        assert!(shown > 0 && shown < 6 * 2, "часть капсул скрыта: {shown}");
        assert!(items.iter().any(|i| i.path.ends_with("/DaypassSheet_Layout") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_window_daypass_none.png")));
        
        let v = PillSheetView { app: "PillHipron", dose: 0, tekiryou: 3, shake: 0.0 };
        let (items, hits) = window_layout_dyn(&p, "PillHipron", "ハイポロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(items.iter().any(|i| i.path.ends_with("/HiporonSheet_Layout") && matches!(&i.kind, Kind::Image { sprite: Some(s), .. } if s.png == "icon_window_hiporon_none.png")));
        let capsules = items.iter().filter(|i| i.path.ends_with("/Tablet") && i.path.contains("/HiporonSheet_Layout/")).count();
        assert!(capsules >= 6, "капсулы хайполона: {capsules}");
        assert!(!items.iter().any(|i| i.path.contains("/ActionButton")), "кнопки скрыты до дозы");
        assert!(hits.iter().any(|h| h.action == "pill:dose:PillHipron"));
        let v = PillSheetView { app: "PillHipron", dose: 3, tekiryou: 3, shake: 0.0 };
        let (_, hits) = window_layout_dyn(&p, "PillHipron", "ハイポロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(hits.iter().any(|h| h.action == "OkusuriHipuronModerate"));
        let v = PillSheetView { app: "PillHipron", dose: 4, tekiryou: 3, shake: 0.0 };
        let (_, hits) = window_layout_dyn(&p, "PillHipron", "ハイポロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), ..Default::default() });
        assert!(hits.iter().any(|h| h.action == "OkusuriHiPuronOverdose"));
    }

    
    
    
    #[test]
    fn pill_badges_follow_hints_but_sheet_badge_stays_hidden() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 810.0, h: 400.0 };
        let has = |items: &[Item], suffix: &str| items.iter().any(|i| i.path.ends_with(suffix));
        
        let v = PillSheetView { app: "PillDypass", dose: 3, tekiryou: 2, shake: 0.0 };
        let hint = ["OkusuriDaypassOverdose".to_string()];
        let (items, _) = window_layout_dyn(&p, "PillDypass", "ディパス", r, &|_| None, &Dyn { pill_sheet: Some(&v), hinted: Some(&hint), ..Default::default() });
        assert!(has(&items, "/ActionButton (1)/badge"), "badge подсказанной таблетки: {:?}", items.iter().map(|i| &i.path).collect::<Vec<_>>());
        assert!(!has(&items, "/DaypassSheet_Layout/Badge"), "служебный Badge листа скрыт");
        
        let v = PillSheetView { app: "PillDypass", dose: 2, tekiryou: 2, shake: 0.0 };
        let hint = ["OkusuriDaypassModerate".to_string()];
        let (items, _) = window_layout_dyn(&p, "PillDypass", "ディパス", r, &|_| None, &Dyn { pill_sheet: Some(&v), hinted: Some(&hint), ..Default::default() });
        assert!(has(&items, "/ActionButton/badge"), "badge «適量»");
        assert!(!has(&items, "/ActionButton (1)/badge"), "у неподсказанной GO значка нет");
        
        let (items, _) = window_layout_dyn(&p, "PillDypass", "ディパス", r, &|_| None, &Dyn { pill_sheet: Some(&v), hinted: Some(&[]), ..Default::default() });
        assert!(!items.iter().any(|i| i.path.ends_with("/badge") || i.path.ends_with("/Badge")), "без hints значков нет");
        
        let v = PillSheetView { app: "PillPuron", dose: 2, tekiryou: 1, shake: 0.0 };
        let hint = ["OkusuriPuronOverdose".to_string()];
        let (items, _) = window_layout_dyn(&p, "PillPuron", "プロン", r, &|_| None, &Dyn { pill_sheet: Some(&v), hinted: Some(&hint), ..Default::default() });
        assert!(has(&items, "/ActionButton (1)/badge"));
        assert!(!has(&items, "/BronLayout/Badge"));
    }
}

#[cfg(test)]
mod rich_tests {
    use super::*;

    #[test]
    fn rich_tags_are_stripped_and_day_text_built() {
        assert_eq!(strip_rich("<mspace=mspace=12>DAY</mspace>"), "DAY");
        assert_eq!(strip_rich("a < b"), "a < b");
        assert_eq!(strip_rich("<b>x</b> y"), "x y");
        
        assert_eq!(strip_rich("a<br>b"), "a\nb");
        assert_eq!(strip_rich("a<br/>b"), "a\nb");
        let d = live_detail(5, 3);
        assert!(d.starts_with("5 ") && d.contains('・') && d.ends_with("DAY 3") || d.ends_with("3"), "{d}");
        assert!(!d.contains('<'));
        
        assert!(live_detail_for(500, 3, true).starts_with("0 "));
    }
}



#[cfg(test)]
mod localization_tests {
    use super::*;
    use crate::stream::Lang;

    #[test]
    fn russian_systemtext_labels_come_from_tables() {
        assert_eq!(sys_text_lang("Config_BGM", Lang::Ru).as_deref(), Some("Музыка"));
        assert_eq!(sys_text_lang("Config_SE", Lang::Ru).as_deref(), Some("Звук"));
        assert_eq!(sys_text_lang("Config_Language", Lang::Ru).as_deref(), Some("Язык"));
        assert_eq!(sys_text_lang("Dialog_OK", Lang::Ru).as_deref(), Some("Подтвердить"));
        assert_eq!(sys_text_lang("Dialog_Cancell", Lang::Ru).as_deref(), Some("Отмена"));
        assert_eq!(sys_text_lang("ManualHaishin_Next", Lang::Ru).as_deref(), Some("Продолжить"));
        assert_eq!(sys_text_lang("haisin_start_button", Lang::Ru).as_deref(), Some("Начать"));
        assert_eq!(sys_text_lang("Start_Menu_Open", Lang::Ru).as_deref(), Some("ПУСК"));
        
        assert_eq!(sys_text_lang("Config_BGM", Lang::Jp).as_deref(), Some("おんがく"));
    }

    #[test]
    fn russian_act_and_app_titles_come_from_tables() {
        let ru = act_title_lang("InternetPoketter", Lang::Ru).expect("act TitleRu");
        let jp = act_title_lang("InternetPoketter", Lang::Jp).expect("act TitleJp");
        assert_ne!(ru, jp);
        assert!(!ru.is_empty());
        assert_eq!(app_title_lang("Internet", Lang::Ru).as_deref(), Some("Интернет"));
        assert_eq!(app_title_lang("Internet", Lang::Jp).as_deref(), Some("いんたーねっと"));
        assert_eq!(app_title_lang("MyPicture", Lang::Ru).as_deref(), Some("Галерея"));
        assert_eq!(app_title_lang("ManualHaishin", Lang::Ru).as_deref(), Some("Ручная трансляция"));
    }

    #[test]
    fn control_panel_res_labels_are_localized_and_resroot_stretches() {
        let p = prefabs();
        let root = &p.apps["ControlPanel"].tree[0];
        let ws = find_by_name(root, "WindowSize").expect("WindowSize");
        let ids: Vec<&str> = ["max", "equal", "window"].iter().map(|n| find_by_name(ws, n).and_then(|c| find_by_name(c, "Label")).and_then(|l| l.sys.as_deref()).unwrap_or("")).collect();
        assert_eq!(ids, ["System_ScreenSize1", "System_ScreenSize2", "System_ScreenSize3"]);
        assert_eq!(find_by_name(ws, "LanguageText").and_then(|n| n.sys.as_deref()), Some("System_ScreenSize"));
        assert_eq!(sys_text_lang("System_ScreenSize1", Lang::Ru).as_deref(), Some("Максимум"));
        
        let res = find_by_name(ws, "ResRoot").expect("ResRoot");
        let l = res.layout.as_ref().expect("layout");
        assert!(!l.vertical && !l.control_w && l.expand_w && !l.control_h && !l.expand_h);
        let sizes: Vec<[f32; 2]> = res.children.iter().map(|c| c.xf.size.unwrap_or([0.0, 0.0])).collect();
        let slots = layout_slots(l, Rect { x: 0.0, y: 0.0, w: 500.0, h: 100.0 }, &sizes);
        let total: f32 = slots.iter().map(|r| r.w).sum();
        assert!((total - 500.0).abs() < 0.01, "ячейки растянуты на всю ширину: {total}");
        assert!(slots[0].w > sizes[0][0] && slots[0].h == sizes[0][1], "ширина выросла, высота прежняя: {:?}", slots[0]);
        assert!(slots.windows(2).all(|w| w[0].x + w[0].w <= w[1].x + 0.01), "ячейки не налезают: {slots:?}");
    }

    #[test]
    fn goout_map_points_use_act_titles_on_player_language() {
        let p = prefabs();
        let root = &p.apps["GoOut"].tree[0];
        fn collect(n: &Node, out: &mut Vec<String>) {
            if let Some(ab) = &n.action_button {
                if ab.action.starts_with("Odekake") { out.push(ab.action.clone()); }
            }
            for c in &n.children { collect(c, out); }
        }
        let mut actions = vec![];
        collect(root, &mut actions);
        assert!(actions.len() >= 19, "все точки карты: {actions:?}");
        
        for a in &actions {
            let ru = act_title_lang(a, Lang::Ru).unwrap_or_else(|| panic!("{a}: TitleRu"));
            let jp = act_title_lang(a, Lang::Jp).unwrap_or_else(|| panic!("{a}: TitleJp"));
            assert!(!ru.is_empty() && ru != jp, "{a}: ru={ru:?} jp={jp:?}");
        }
        assert_eq!(act_title_lang("OdekakeShibuya", Lang::Ru).as_deref(), Some("Сибуя"));
        assert_eq!(act_title_lang("OdekakeKichijoji", Lang::Ru).as_deref(), Some("Китидзёдзи"));
        assert_eq!(act_title_lang("OdekakeGinga", Lang::Ru).as_deref(), Some("Звездный путь"));
        
        let shibuya = find_by_name(root, "Shibuya").expect("Shibuya");
        assert!(shibuya.action_button.is_some() && shibuya.children.iter().any(|c| c.tmp.is_some() && c.sys.is_none()));
    }

    #[test]
    fn remaining_windows_localize_action_and_dinder_labels() {
        let p = prefabs();
        
        let cases = [
            ("Asobu", "EntameGame", "Игры"),
            ("AsobuNeedy", "PlayIchatuku", "Общение"),
            ("Sleep", "SleepToTwilight", "Поспать до сумерек"),
            ("Sleep", "SleepToTomorrow", "Поспать до завтра"),
            ("Keijiban", "Internet2ch", "Опубликовать"),
            ("GoOut", "OdekakeShibuya", "Сибуя"),
        ];
        for (app, action, ru) in cases {
            assert_eq!(act_title_lang(action, Lang::Ru).as_deref(), Some(ru), "{app}/{action}");
            fn has_action(n: &Node, action: &str) -> bool {
                n.action_button.as_ref().is_some_and(|a| a.action == action) || n.children.iter().any(|c| has_action(c, action))
            }
            assert!(has_action(&p.apps[app].tree[0], action), "{app}: нет кнопки {action}");
            let node = {
                fn find_action<'a>(n: &'a Node, action: &str) -> Option<&'a Node> {
                    if n.action_button.as_ref().is_some_and(|a| a.action == action) { return Some(n); }
                    n.children.iter().find_map(|c| find_action(c, action))
                }
                find_action(&p.apps[app].tree[0], action).unwrap()
            };
            let label = node.children.iter().find(|c| (c.name == "ButtonText" || c.tmp.is_some()) && c.sys.is_none()).unwrap_or_else(|| panic!("{app}/{action}: подпись"));
            assert!(label.sys.is_none(), "подпись задаёт код, а не LabelLangChanger");
        }
        
        assert_eq!(sys_text_lang("Dinder_Like", Lang::Ru).as_deref(), Some("В моем вкусе"));
        assert_eq!(sys_text_lang("Dinder_Nope", Lang::Ru).as_deref(), Some("Ну такое..."));
        let dinder = &p.apps["Dinder"].tree[0];
        let label_of = |name: &str| -> Option<String> {
            find_by_name(dinder, name).and_then(|n| find_by_name(n, "ButtonText")).map(|t| t.tmp.as_ref().map(|x| x.text.clone()).or_else(|| t.text.as_ref().map(|x| x.text.clone())).unwrap_or_default())
        };
        assert_eq!(label_of("Nope").as_deref(), Some("Nope"));
        assert_eq!(label_of("ActionButton").as_deref(), Some("らいく"));
        
        assert_eq!(act_title_lang("PlayMakeLove", Lang::Ru).as_deref(), Some("Игры для взрослых"));
        fn has_script(n: &Node, name: &str) -> bool {
            n.scripts.iter().any(|s| s == name) || n.children.iter().any(|c| has_script(c, name))
        }
        assert!(has_script(&p.apps["AsobuLust"].tree[0], "ActionButtonInran"));
        assert!(has_script(&p.apps["AsobuNeedy"].tree[0], "ActionButtonNeedy"));
        
        assert_eq!(app_title_lang("AsobuLust", Lang::Ru).as_deref(), Some("Досуг"));
    }

    #[test]
    fn ending_dialog_uses_reason_and_submit_button() {
        let p = prefabs();
        let r = Rect { x: 300.0, y: 300.0, w: 812.0, h: 325.0 };
        let (items, hits) = window_layout_dyn(&p, "EndingDialog", "おしまい", r, &|_| None, &Dyn { ending: Some("Ending_Normal"), ..Default::default() });
        let reason = crate::endings::reason(&crate::master::ending(), "Ending_Normal", crate::settings::current_lang()).unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &reason)), "причина концовки в `Body/Text (TMP)`");
        assert!(hits.iter().any(|h| h.action == "ending:submit"), "ConfirmButton → EndingManager");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &sys_text("Dialog_OK").unwrap_or_default())), "кнопка `Dialog_OK`");
    }

    #[test]
    fn ending_screen_draws_title_and_achievement_strip() {
        let p = prefabs();
        let (items, blocks) = ending_screen_items(&p, "Ending_Normal", &[]);
        
        assert_eq!(blocks.len(), 24);
        let title = crate::endings::title(&crate::master::ending(), "Ending_Normal", crate::settings::current_lang()).unwrap();
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == &title)), "Summary = имя концовки");
        assert!(items.iter().any(|i| matches!(&i.kind, Kind::Text { text, .. } if text == "GAME OVER")));
        
        let color = |id: &str| items.iter().find(|i| i.path == format!("ending/block/{id}")).and_then(|i| match &i.kind { Kind::Image { color, .. } => Some(*color), _ => None }).unwrap();
        assert_eq!(color("Ending_Normal"), [1.0, 1.0, 1.0, 1.0]);
        assert_ne!(color("Ending_Happy"), [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(blocks.iter().map(|b| &b.id).collect::<std::collections::HashSet<_>>().len(), 24);
    }

    #[test]
    fn omake_gallery_shows_30_zips_and_open_folder() {
        let p = prefabs();
        
        let (items, hits) = omake_items(&p, None, 0, false, &[]);
        assert_eq!(hits.iter().filter(|h| h.action.starts_with("omake:zip:")).count(), 30);
        assert!(items.iter().any(|i| i.path == "omake/zip/1"));
        let opened = omake_items(&p, None, 0, false, &[1]);
        assert!(!opened.1.iter().any(|h| h.action == "omake:zip:1"), "открытая папка не кликается");
        let color = |items: &[Item], path: &str| items.iter().find(|i| i.path == path).and_then(|i| match &i.kind { Kind::Image { color, .. } => Some(*color), _ => None }).unwrap();
        assert_eq!(color(&items, "omake/zip/1"), [1.0, 1.0, 1.0, 1.0]);
        assert_ne!(color(&opened.0, "omake/zip/1"), [1.0, 1.0, 1.0, 1.0]);
        
        let pics = omake_pics(1);
        assert_eq!(pics.len(), 420usize.div_ceil(ZIP_COUNT));
        let (open_items, open_hits) = omake_items(&p, Some(1), pics.len(), true, &[1]);
        assert!(open_items.iter().any(|i| i.path == "omake/open_folder"));
        assert!(open_hits.iter().any(|h| h.action == "omake:continue"));
        assert!(open_hits.iter().any(|h| h.action.starts_with("omake:pic:")), "картинки кликаются для просмотра");
    }

    
    
    #[test]
    fn fit_rect_keeps_aspect_and_centers() {
        let frame = Rect { x: 100.0, y: 50.0, w: 280.0, h: 155.0 };
        
        let sq = fit_rect(frame, (1024.0, 1024.0));
        assert!((sq.w - 155.0).abs() < 0.01 && (sq.h - 155.0).abs() < 0.01, "{sq:?}");
        assert!((sq.x - 162.5).abs() < 0.01 && (sq.y - 50.0).abs() < 0.01, "центр: {sq:?}");
        
        let wide = fit_rect(frame, (1024.0, 680.0));
        assert!((wide.w - 233.41).abs() < 0.05 && (wide.h - 155.0).abs() < 0.01, "{wide:?}");
        assert!((wide.y - 50.0).abs() < 0.01 && (wide.x - 123.29).abs() < 0.05, "центр: {wide:?}");
        
        let tall = fit_rect(frame, (633.0, 1024.0));
        assert!((tall.h - 155.0).abs() < 0.01 && tall.w < 155.0, "{tall:?}");
        assert!((tall.w / tall.h - 633.0 / 1024.0).abs() < 0.001, "пропорции источника: {tall:?}");
        
        assert_eq!(fit_rect(frame, (0.0, 0.0)), frame);
    }

    
    
    #[test]
    fn omake_pictures_fit_frame_and_titles_sit_under_them() {
        let p = prefabs();
        let pics = omake_pics(5);
        let (items, hits) = omake_items(&p, Some(5), pics.len(), true, &[]);
        let imgs: Vec<Rect> = items.iter().filter(|i| matches!(i.kind, Kind::ImageFit { .. })).map(|i| i.rect).collect();
        assert!(!imgs.is_empty());
        assert_eq!(imgs.len(), hits.iter().filter(|h| h.action.starts_with("omake:pic:")).count(), "каждый арт кликается");
        assert!(imgs.iter().all(|r| r.w <= 280.01 && r.h <= 155.01), "рамка `Mask`: {imgs:?}");
        let titles: Vec<Rect> = items.iter().filter(|i| i.path == "omake/pic_title").map(|i| i.rect).collect();
        assert_eq!(titles.len(), imgs.len());
        for t in &titles {
            assert!(!imgs.iter().any(|r| t.x < r.x + r.w && t.x + t.w > r.x && t.y < r.y + r.h && t.y + t.h > r.y), "подпись {t:?} наезжает на арт");
            
            let own = imgs.iter().filter(|r| (r.x + r.w / 2.0 - (t.x + t.w / 2.0)).abs() < 1.0 && r.y >= t.y + t.h - 0.1)
                .min_by(|a, b| a.y.partial_cmp(&b.y).unwrap()).expect("картинка над подписью");
            assert!((own.y - (t.y + t.h) - 12.0).abs() < 0.01, "подпись должна быть под картинкой: {t:?} vs {own:?}");
        }
        
        let screen = Rect { x: 0.0, y: 0.0, w: CANVAS_W, h: CANVAS_H };
        let nakami = rect_of(&p.omake_scene, "Nakami", screen).expect("Nakami");
        for i in items.iter().filter(|i| i.path.starts_with("omake/pic") || i.path.starts_with("omake/open_")) {
            assert!(i.rect.y >= nakami.y - 0.01 && i.rect.y + i.rect.h <= nakami.y + nakami.h + 0.01, "{} вне окна: {:?}", i.path, i.rect);
        }
        
        let file0 = &pics[0].1;
        let h = hits.iter().find(|h| h.action == format!("omake:pic:{file0}")).expect("клик арта");
        let center = (h.rect.x + h.rect.w / 2.0, h.rect.y + h.rect.h / 2.0);
        assert_eq!(hits.iter().rev().find(|h| h.rect.contains(center)).map(|h| h.action.clone()), Some(format!("omake:pic:{file0}")));
    }

    #[test]
    fn window_badges_only_for_hinted_actions() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 600.0 };
        
        let (none, _) = window_layout_dyn(&p, "Asobu", "Досуг", r, &|_| None, &Dyn::default());
        assert!(!none.iter().any(|i| i.path.ends_with("/Badge")), "без hints значки `!` не горят");
        let hinted = ["EntameGame".to_string()];
        let (one, _) = window_layout_dyn(&p, "Asobu", "Досуг", r, &|_| None, &Dyn { hinted: Some(&hinted), ..Default::default() });
        let badges: Vec<&Item> = one.iter().filter(|i| i.path.ends_with("/Badge")).collect();
        assert_eq!(badges.len(), 1, "только у `EntameGame`");
        assert!(badges[0].path.contains("ShortcutPrefab/"), "{}", badges[0].path);
        
        let (go_none, _) = window_layout_dyn(&p, "GoOut", "Прогулка", r, &|_| None, &Dyn::default());
        assert!(!go_none.iter().any(|i| i.path.ends_with("/Hint")), "GoOut: без hints нет `!`");
        let go_hint = ["OdekakeNakano".to_string()];
        let (go_one, _) = window_layout_dyn(&p, "GoOut", "Прогулка", r, &|_| None, &Dyn { hinted: Some(&go_hint), ..Default::default() });
        let hints: Vec<&Item> = go_one.iter().filter(|i| i.path.ends_with("/Hint")).collect();
        assert_eq!(hints.len(), 1, "только Накано");
        assert!(hints[0].path.contains("/Nakano/"), "{}", hints[0].path);
    }

    #[test]
    fn uratter_shows_followers_then_tweets_and_blocks() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 740.0, h: 680.0 };
        let text_of = |items: &[Item], suffix: &str| -> Option<String> {
            items.iter().find(|i| i.path.ends_with(suffix)).and_then(|i| match &i.kind {
                Kind::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
        };
        let alpha_of = |items: &[Item], suffix: &str| -> Option<f32> {
            items.iter().find(|i| i.path.ends_with(suffix)).map(|i| i.alpha)
        };
        let mut v = crate::uraura::View::open(0.0);
        let f = v.frame(0.0);
        let (items, hits) = window_layout_dyn(&p, "Uratter", "покеттер", r, &|_| None, &Dyn { uraura: Some(&f), ..Default::default() });
        
        assert_eq!(text_of(&items, "Followers/FolloweText").as_deref(), Some(crate::uraura::Texts::new(&crate::master::system_text(), crate::settings::current_lang()).follower_label.as_str()));
        assert!(text_of(&items, "Followers/UserPrefab (1)/Post/Body/UserText").is_some());
        assert!(hits.iter().any(|h| h.action == "uraura:tweets"), "клик по `_uraUraAccount` (Hint)");
        assert!(!hits.iter().any(|h| h.action == "uraura:follow"), "твиты ещё скрыты");
        assert!(!items.iter().any(|i| i.path.contains("/Tweets/")), "префаб `Tweets` выключен до клика");
        
        assert!(alpha_of(&items, "Followers/Hint").unwrap() < 0.01);
        let f_half = v.frame(0.5);
        let (half_items, _) = window_layout_dyn(&p, "Uratter", "покеттер", r, &|_| None, &Dyn { uraura: Some(&f_half), ..Default::default() });
        let hint = half_items.iter().find(|i| i.path.ends_with("Followers/Hint")).expect("Hint");
        assert!((hint.alpha - 0.5).abs() < 1e-3, "{}", hint.alpha);
        assert!(matches!(&hint.kind, Kind::Image { sprite: Some(s), .. } if s.png == "balloon_0.png"));

        
        v.click_account(0.0);
        let f = v.frame(1.1);
        let (items, hits) = window_layout_dyn(&p, "Uratter", "покеттер", r, &|_| None, &Dyn { uraura: Some(&f), ..Default::default() });
        assert!(!items.iter().any(|i| i.path.contains("/Followers/")), "`_followers.SetActive(false)`");
        let t1 = text_of(&items, "UrauraTweetView (4)/Post/Body/BodyText").expect("первый твит внизу");
        assert!(!t1.is_empty());
        assert!((alpha_of(&items, "UrauraTweetView (4)").unwrap() - 0.75).abs() < 1e-4, "OutQuad на середине");
        assert_eq!(alpha_of(&items, "UrauraTweetView").unwrap(), 0.0, "верхний твит ещё скрыт");
        assert!(hits.iter().any(|h| h.action == "uraura:follow"), "кнопка запроса на подписку");

        
        v.click_follow(1.1);
        let f = v.frame(3.3);
        let (items, hits) = window_layout_dyn(&p, "Uratter", "покеттер", r, &|_| None, &Dyn { uraura: Some(&f), ..Default::default() });
        assert_eq!(alpha_of(&items, "blocked").unwrap(), 1.0);
        assert!(!hits.iter().any(|h| h.action == "uraura:follow"));
        
        assert!(v.osimai_due(5.5));
    }

    #[test]
    fn odekake_train_window_uses_clip_pose() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 524.0, h: 356.0 };
        let items_at = |t: f32| {
            let pose = crate::goout::odekake_pose("Train", t).unwrap();
            let (items, _) = window_layout_dyn(&p, "Train", "Train", r, &|_| None, &Dyn { train: Some(&pose), ..Default::default() });
            items
        };
        let find = |items: &[Item], name: &str| items.iter().find(|i| i.path.ends_with(&format!("/{name}"))).cloned();
        let base = items_at(0.0);
        let g0 = find(&base, "Ground").expect("Ground");
        let clip = clip_for(&clip_views(&base), &g0.path).expect("поезд обрезается по области окна");
        assert!(clip.w <= r.w && clip.h < r.h);
        
        for t in [0.0f32, 0.5, 1.0, 1.5, 2.0] {
            let pose = crate::goout::odekake_pose("Train", t).unwrap();
            let pose0 = crate::goout::odekake_pose("Train", 0.0).unwrap();
            let items = items_at(t);
            let ground = find(&items, "Ground").expect("Ground");
            assert!((ground.rect.x - g0.rect.x - (pose.ground_x - pose0.ground_x)).abs() < 0.01, "t={t}: {:?}", ground.rect);
            let ground1 = find(&items, "Ground (1)").expect("Ground (1)");
            assert!((ground1.rect.x - g0.rect.x - (pose.ground1_x - pose0.ground_x)).abs() < 0.01, "t={t}");
            
            for g in [&ground, &ground1] {
                assert!((g.rect.h - 64.0).abs() < 0.01 && (g.rect.y - g0.rect.y).abs() < 0.01, "t={t}: {:?}", g.rect);
            }
            let train = find(&items, "Train").expect("Train");
            match &train.kind {
                Kind::Image { sprite: Some(s), .. } => assert_eq!(s.png, pose.sprite),
                k => panic!("{k:?}"),
            }
            
            let train0 = find(&base, "Train").expect("Train");
            assert!((train.rect.x - train0.rect.x - (pose.train_x - pose0.train_x)).abs() < 0.01, "t={t}");
        }
        
        let at = |t: f32| find(&items_at(t), "Train").unwrap().rect;
        assert!(at(2.0).x > at(3.2).x, "поезд въезжает справа налево");
        let inside = |w: Rect| w.x < r.w && w.x + w.w > 0.0;
        assert!(inside(at(2.0)) && inside(at(3.2)) && inside(at(5.0)) && inside(at(9.4)), "поезд в окне");
        assert!(!inside(at(0.0)) && !inside(at(11.5)), "до выезда и после — за краем");
        
        let i11 = items_at(11.0);
        assert!(find(&i11, "Fence").is_some() && find(&i11, "Pole").is_some());
        let i12 = items_at(12.0);
        assert!(find(&i12, "Fence").is_none() && find(&i12, "Pole").is_none(), "шкаф и столб скрыты");
        assert!(find(&i12, "Line").is_some());
    }

    #[test]
    fn odekake_galaxy_train_keeps_prefab_sprite_crop() {
        let p = prefabs();
        let r = Rect { x: 0.0, y: 0.0, w: 524.0, h: 356.0 };
        let pose = crate::goout::odekake_pose("Train_Ginga", 3.2).unwrap();
        let (items, _) = window_layout_dyn(&p, "Train_Ginga", "Train_Ginga", r, &|_| None, &Dyn { train: Some(&pose), ..Default::default() });
        let train = items.iter().find(|i| i.path.ends_with("/Train")).expect("Train");
        match &train.kind {
            Kind::Image { sprite: Some(s), .. } => {
                assert_eq!(s.png, "odekake_train_ge_001.png");
                
                let rect = s.rect.expect("вырезка спрайта");
                assert!((rect[2] - 147.847_75).abs() < 0.01, "{rect:?}");
                assert!((s.pivot[0] - 0.493_236_33).abs() < 1e-4, "{:?}", s.pivot);
            }
            k => panic!("{k:?}"),
        }
        
        let p13 = crate::goout::odekake_pose("Train_Ginga", 13.1).unwrap();
        let (items, _) = window_layout_dyn(&p, "Train_Ginga", "Train_Ginga", r, &|_| None, &Dyn { train: Some(&p13), ..Default::default() });
        assert!(items.iter().any(|i| i.path.ends_with("/Line")));
        let p0 = crate::goout::odekake_pose("Train_Ginga", 1.0).unwrap();
        let (items, _) = window_layout_dyn(&p, "Train_Ginga", "Train_Ginga", r, &|_| None, &Dyn { train: Some(&p0), ..Default::default() });
        assert!(!items.iter().any(|i| i.path.ends_with("/Line")));
        assert!(!items.iter().any(|i| i.path.ends_with("/Pole")), "в `_galaxy` `Pole` выключен");
    }
}
