use serde_json::Value;

mod panels;
pub use panels::PANEL_PROFILES;

const PROFILES: &str = include_str!(concat!(env!("OUT_DIR"), "/data/postfx_profiles.json"));

fn profiles() -> Value {
    serde_json::from_str(PROFILES).expect("data/postfx_profiles.json")
}

pub fn canonical(kind: &str) -> Option<&'static str> {
    Some(match kind.to_ascii_lowercase().as_str() {
        "od" => "OD",
        "od2" => "OD2",
        "od3" => "OD3",
        "psyche" => "Psyche",
        "weed" => "Weed",
        "gocrazy" => "GoCrazy",
        "kyouizon" => "Kyouizon",
        "bleeding" => "Bleeding",
        "satujinnoise" => "SatujinNoise",
        "satujingata" => "SatujinGata",
        "anmaku" => "Anmaku",
        "otona" => "Otona",
        "noisy" => "Noisy",
        "invert" => "Invert",
        "horror" => "horror",
        "yugami" => "Yugami",
        "bloomlight" => "BloomLight",
        "kakusei" => "Kakusei",
        "powapowa" => "Powapowa",

        "netshut" => "NetShut",
        _ => return None,
    })
}

pub fn default_weight(effect: &str) -> f32 {
    if PANEL_PROFILES.contains(&effect) {
        return 1.0;
    }
    let d = profiles();
    d.get(effect)
        .and_then(|e| e.get("weight"))
        .and_then(Value::as_f64)
        .unwrap_or(1.0) as f32
}

pub fn switch_enable(active: &mut Vec<&'static str>, effect: &str) {
    fn add(a: &mut Vec<&'static str>, k: &'static str) {
        a.retain(|&active| active != k);
        a.push(k);
    }
    match effect {
        "Kenjo" => active.clear(),
        "OD" => {
            active.retain(|k| *k != "Psyche" && *k != "Weed");
            add(active, "OD");
        }
        "OD2" => add(active, "OD2"),
        "OD3" => add(active, "OD3"),
        "Invert" => add(active, "Invert"),
        "Psyche" => {
            active.retain(|k| *k != "OD" && *k != "Weed");
            add(active, "Psyche");
        }
        "Weed" => {
            active.retain(|k| *k != "OD" && *k != "Psyche");
            add(active, "Weed");
        }
        "GoCrazy" => {
            active.retain(|k| *k != "OD" && *k != "Psyche" && *k != "Weed");
            add(active, "GoCrazy");
        }

        "SatujinNoise" => {
            active.clear();
            add(active, "SatujinNoise");
        }
        "horror" => {
            active.clear();
            add(active, "horror");
        }
        "Yugami" => {
            active.clear();
            add(active, "Yugami");
        }

        "Anmaku" => add(active, "Anmaku"),
        "Otona" => add(active, "Otona"),
        "Noisy" => add(active, "Noisy"),
        "Kyouizon" => add(active, "Kyouizon"),
        "Bleeding" => add(active, "Bleeding"),
        "BloomLight" => add(active, "BloomLight"),
        "Kakusei" => add(active, "Kakusei"),
        "Powapowa" => add(active, "Powapowa"),

        "NetShut" => add(active, "NetShut"),

        _ => {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    Linear,
    InExpo,
    OutQuad,
    OutExpo,
}

impl Ease {
    pub fn parse(name: &str) -> Ease {
        match name {
            "InExpo" => Ease::InExpo,
            "OutQuad" => Ease::OutQuad,
            "OutExpo" => Ease::OutExpo,
            _ => Ease::Linear,
        }
    }

    pub fn eval(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            Ease::InExpo => {
                if t <= 0.0 {
                    0.0
                } else {
                    2f32.powf(10.0 * (t - 1.0))
                }
            }
            Ease::OutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::OutExpo => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - 2f32.powf(-10.0 * t)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tween {
    pub from: f32,
    pub to: f32,
    pub dur: f32,
    pub t0: f64,
    pub ease: Ease,
}

impl Tween {
    pub fn new(from: f32, to: f32, dur: f32, ease: Ease, now: f64) -> Self {
        Self {
            from,
            to,
            dur: dur.max(0.001),
            t0: now,
            ease,
        }
    }

    pub fn sample(&self, now: f64) -> (f32, bool) {
        let elapsed = (now - self.t0) as f32;
        if elapsed >= self.dur {
            (self.to, true)
        } else {
            let t = elapsed / self.dur;
            (self.from + (self.to - self.from) * self.ease.eval(t), false)
        }
    }
}

fn fnum(x: f32) -> String {
    format!("{x:.6}")
}

fn pf(p: &Value, k: &str, d: f32) -> f32 {
    p.get(k).and_then(Value::as_f64).map(|x| x as f32).unwrap_or(d)
}

fn pv(p: &Value, k: &str, d: &[f32]) -> Vec<f32> {
    match p.get(k).and_then(Value::as_array) {
        Some(a) if !a.is_empty() => a.iter().filter_map(Value::as_f64).map(|x| x as f32).collect(),
        _ => d.to_vec(),
    }
}

fn vec2(p: &Value, k: &str, d: [f32; 2]) -> String {
    let v = pv(p, k, &d);
    let g = |i: usize| fnum(*v.get(i).unwrap_or(&d[i]));
    format!("vec2({}, {})", g(0), g(1))
}

fn vec4(p: &Value, k: &str, d: [f32; 4]) -> (String, String) {
    let v = pv(p, k, &d);
    let g = |i: usize| fnum(*v.get(i).unwrap_or(&d[i]));
    (format!("{},{},{}", g(0), g(1), g(2)), fnum(*v.get(3).unwrap_or(&d[3])))
}

fn renderer_order(name: &str, p: &Value) -> u8 {
    match name {
        "HappyParticle" => 0,
        "EdgeDetect" => 1,
        "Inverse" => 2,
        "Photopsia" => 3,
        "Rainbow" => 4,
        "SinPattern" => 5,
        "PatternDodge" => 6,
        "Boxes" => 7,
        "CrtBlur" => 8,
        "RgbBlockNoise" if p.get("shiftScale").is_none() => 9,
        "HorizontalBlockNoise" => 10,
        "HorizontalNoise" => 11,
        "RgbBlockShift" | "RgbBlockNoise" => 12,
        "HorizontalWarp" => 13,
        "Dizziness" => 14,
        "Warp" => 15,
        "ColorBoost" => 16,
        "RgbHorizontalShift" => 17,
        "HorizontalPixelSort" => 18,
        _ => 19,
    }
}

fn dizziness(p: &Value, strength: &str) -> String {
    let intensity = fnum(pf(p, "intensity", 0.0));
    format!(
        "{{ float a = {intensity} * {strength} * 0.05; \
            u += vec2(sin(u.y*9.0 + time*2.0), cos(u.x*9.0 + time*2.0)) * a; }}"
    )
}

fn component(name: &str, p: &Value) -> String {
    match name {
        "LensDistortion" => {
            let inten = pf(p, "intensity", 0.0);
            let xm = pf(p, "xMultiplier", 1.0);
            let ym = pf(p, "yMultiplier", 1.0);
            let scale = pf(p, "scale", 1.0);
            let c = vec2(p, "center", [0.5, 0.5]);
            format!(
                "{{ vec2 d = u - {c}; float r2 = dot(d,d); float k = 1.0 + {} * r2 * {}; \
                    u = {c} + vec2(d.x/{}, d.y/{}) * k; }}",
                fnum(inten),
                fnum(scale),
                fnum(xm.max(0.001)),
                fnum(ym.max(0.001))
            )
        }
        "Warp" => {
            let inten = pf(p, "intensity", 0.0);
            format!(
                "{{ vec2 d = u - 0.5; u = 0.5 + d * (1.0 + {} * dot(d,d)); }}",
                fnum(inten)
            )
        }
        "HorizontalWarp" => {
            let inten = pf(p, "intensity", 0.0);
            let uv = pf(p, "uvScale", 0.5);
            let speed = pf(p, "speed", 0.02);
            let noise = pf(p, "noiseScale", 0.05);
            format!(
                "{{ u.x += sin(u.y * {} * 6.2831 + time * {} * 6.2831) * {} * {}; }}",
                fnum(uv),
                fnum(speed),
                fnum(noise),
                fnum(inten)
            )
        }
        "Dizziness" => dizziness(p, "1.0"),
        "HorizontalNoise" => {
            let inten = pf(p, "intensity", 0.0);
            format!(
                "{{ float row = floor(u.y * 240.0); u.x += (h1(row + floor(time*30.0)) - 0.5) * {}; }}",
                fnum(inten)
            )
        }
        "HorizontalBlockNoise" => {
            let inten = pf(p, "intensity", 0.0);
            let block = pf(p, "blockSize", 32.0).max(1.0);
            format!(
                "{{ float cells = 800.0 / {}; float row = floor(u.y * cells); \
                    u.x += (h1(row + floor(time*20.0)) - 0.5) * {} / cells; }}",
                fnum(block),
                fnum(inten)
            )
        }

        "RgbBlockNoise" | "RgbBlockShift" => {
            let inten = pf(p, "intensity", 0.0);
            let block = pf(p, "blockSize", 32.0).max(1.0);
            let shift = pf(p, "shiftScale", if name == "RgbBlockShift" { 0.1 } else { 0.0 });
            let sat = pf(p, "saturation", 1.0);
            let light = pf(p, "lightness", 1.0);
            let sample = if shift == 0.0 {
                "vec3 s = col;".to_string()
            } else {
                let shift = fnum(shift);
                format!(
                    "float cells = 800.0 / {}; vec2 cell = floor(u * cells); float n = h2(cell + floor(time*20.0)); \
                        vec2 off = vec2((n-0.5)*{shift}, 0.0); vec3 s; \
                        s.r = texture2D(Texture, u + off + vec2({shift},0.0)).r; s.g = texture2D(Texture, u + off).g; \
                        s.b = texture2D(Texture, u + off - vec2({shift},0.0)).b;",
                    fnum(block)
                )
            };
            format!(
                "{{ {sample} float l = dot(s, vec3(0.299,0.587,0.114)); s = mix(vec3(l), s, {}) * {}; \
                    col = mix(col, s, clamp({},0.0,1.0)); }}",
                fnum(sat),
                fnum(light),
                fnum(inten)
            )
        }
        "ChromaticAberration" => {
            let inten = pf(p, "intensity", 0.0);
            if inten == 0.0 {
                return String::new();
            }
            format!("a += {} * 0.01;", fnum(inten))
        }
        "CrtBlur" => {
            let inten = pf(p, "intensity", 0.0);
            let x = fnum(pf(p, "xResolution", 3.0).max(1.0));
            let y = fnum(pf(p, "yResolution", 3.0).max(1.0));
            format!(
                "{{ vec2 radius = (vec2({x}, {y}) - 1.0) * 0.5 / vec2(1280.0, 720.0);\n\
                 vec3 b = col;\n\
                 b += texture2D(Texture, u + vec2(radius.x, 0.0)).rgb;\n\
                 b += texture2D(Texture, u - vec2(radius.x, 0.0)).rgb;\n\
                 b += texture2D(Texture, u + vec2(0.0, radius.y)).rgb;\n\
                 b += texture2D(Texture, u - vec2(0.0, radius.y)).rgb;\n\
                 col = mix(col, b/5.0, clamp({}*0.5, 0.0, 1.0)); }}",
                fnum(inten)
            )
        }
        "RgbHorizontalShift" => {
            let inten = pf(p, "intensity", 0.0);
            if inten == 0.0 {
                return String::new();
            }
            format!(
                "{{ float n = h1(floor(u.y*300.0) + floor(time*10.0)) - 0.5; a += n * {}; }}",
                fnum(inten)
            )
        }
        "Boxes" => {
            let inten = pf(p, "intensity", 0.0);
            let scale = vec2(p, "scale", [10.0, 10.0]);
            format!(
                "{{ vec2 cell = floor(u * {scale}); float n = h2(cell + floor(time*8.0)); \
                    col = mix(col, col*(0.5+n), clamp({}*0.6, 0.0, 1.0)); }}",
                fnum(inten)
            )
        }
        "PatternDodge" => {
            let inten = pf(p, "intensity", 0.0);
            let scale = pf(p, "scale", 1.0).max(0.001);
            format!(
                "{{ vec2 cell = floor(u * {}); float n = h2(cell); float dodge = 1.0 - (1.0-col.r)*(1.0-n); \
                    col = mix(col, vec3(dodge), clamp({},0.0,1.0)); }}",
                fnum(scale),
                fnum(inten)
            )
        }
        "Photopsia" => {
            let inten = pf(p, "intensity", 0.0);
            let grid = pf(p, "gridResolution", 16.0);
            format!(
                "{{ vec2 cell = floor(u * {}); float n = h2(cell + floor(time*12.0)); float on = step(0.92, n); \
                    col += on * {} * vec3(0.9,0.9,1.0); }}",
                fnum(grid),
                fnum(inten)
            )
        }
        "Rainbow" => {
            let inten = pf(p, "intensity", 0.0);
            let scale = vec2(p, "scale", [1.0, 1.0]);
            format!(
                "{{ vec3 rc = 0.5 + 0.5*cos(6.2831*(vec3(0.0,0.333,0.667) + u.x*{}.x + time*0.1)); \
                    col = mix(col, col*rc*1.5, clamp({},0.0,1.0)); }}",
                scale,
                fnum(inten)
            )
        }
        "HappyParticle" => {
            let inten = pf(p, "intensity", 0.0);
            format!(
                "{{ vec2 cell = floor(u*48.0); float n = h2(cell + floor(time*6.0)); col += step(0.985, n) * {}; }}",
                fnum(inten)
            )
        }
        "MotionBlur" => {
            let inten = pf(p, "intensity", 0.0);
            let clamp = pf(p, "clamp", 0.05);
            format!(
                "{{ float px = {} * 0.25; vec3 b = col; b += texture2D(Texture,u-vec2(px,0.0)).rgb; \
                    b += texture2D(Texture,u-vec2(2.0*px,0.0)).rgb; b += texture2D(Texture,u-vec2(3.0*px,0.0)).rgb; \
                    b += texture2D(Texture,u-vec2(4.0*px,0.0)).rgb; col = mix(col, b/5.0, clamp({},0.0,1.0)); }}",
                fnum(clamp),
                fnum(inten)
            )
        }
        "EdgeDetect" => {
            let inten = pf(p, "intensity", 0.0);
            format!(
                "{{ vec2 px = vec2(1.0/640.0,1.0/360.0); \
                    vec3 dx = texture2D(Texture,u+vec2(px.x,0.0)).rgb - texture2D(Texture,u-vec2(px.x,0.0)).rgb; \
                    vec3 dy = texture2D(Texture,u+vec2(0.0,px.y)).rgb - texture2D(Texture,u-vec2(0.0,px.y)).rgb; \
                    float e = clamp(length(dx)+length(dy), 0.0, 1.0); col = mix(col, vec3(e), clamp({},0.0,1.0)); }}",
                fnum(inten)
            )
        }
        "HorizontalPixelSort" => {
            let inten = pf(p, "intensity", 0.0);
            let width = pf(p, "width", 128.0);
            format!(
                "{{ float stepx = {} / 800.0; float row = floor(u.y*360.0); float n = h1(row + floor(time*8.0)); \
                    vec2 u2 = vec2(floor(u.x/stepx)*stepx + n*stepx, u.y); \
                    col = mix(col, texture2D(Texture,u2).rgb, clamp({},0.0,1.0)); }}",
                fnum(width),
                fnum(inten)
            )
        }

        "Inverse" => {
            let inten = pf(p, "intensity", 0.0);
            format!("col = mix(col, vec3(1.0) - col, clamp({},0.0,1.0));", fnum(inten))
        }
        "ColorBoost" => {
            let hue = pf(p, "hueShift", 0.0);
            let sat = pf(p, "saturationShift", 0.0);
            let bright = pf(p, "brightnessShift", 0.0);
            format!(
                "{{ vec3 hsv = rgb2hsv(col); hsv.x = fract(hsv.x + {}); hsv.y = clamp(hsv.y + {}, 0.0, 1.0); \
                    hsv.z = clamp(hsv.z + {}, 0.0, 8.0); col = hsv2rgb(hsv); }}",
                fnum(hue),
                fnum(sat),
                fnum(bright)
            )
        }
        "ColorAdjustments" => {
            let expo = pf(p, "postExposure", 0.0);
            let contrast = pf(p, "contrast", 0.0);
            let sat = pf(p, "saturation", 0.0);
            let (filter, _) = vec4(p, "colorFilter", [1.0, 1.0, 1.0, 1.0]);
            format!(
                "{{ col *= vec3({filter}); col *= pow(2.0, {}); float l = dot(col, vec3(0.299,0.587,0.114)); \
                    col = mix(vec3(l), col, 1.0 + {}); col = (col - 0.5) * max(1.0 + {}, 0.0) + 0.5; }}",
                fnum(expo),
                fnum(sat),
                fnum(contrast)
            )
        }
        "Vignette" => {
            let inten = pf(p, "intensity", 0.0);
            let smooth = pf(p, "smoothness", 0.2);
            let (color, _) = vec4(p, "color", [0.0, 0.0, 0.0, 1.0]);
            let c = vec2(p, "center", [0.5, 0.5]);
            let aspect = if pf(p, "rounded", 0.0) != 0.0 {
                "1280.0 / 720.0"
            } else {
                "1.0"
            };
            format!(
                "{{ vec2 d = (u - {c}) * vec2({aspect}, 1.0); float dist = clamp(length(d)*1.6, 0.0, 1.0); \
                    float v = smoothstep(1.0 - {}, 1.0, dist) * {}; col = mix(col, vec3({color}), v); }}",
                fnum(smooth),
                fnum(inten)
            )
        }
        "SinPattern" => {
            let inten = pf(p, "intensity", 0.0);
            let scale = vec2(p, "scale", [1.0, 1.0]);
            format!(
                "{{ float s = sin((u.x*{}.x + u.y*{}.y) * 6.2831 + time*2.0) * 0.5 + 0.5; col *= 1.0 + {} * (s - 0.5); \
                    }}",
                scale, scale, fnum(inten)
            )
        }
        "SplitToning" => {
            let (sh, _) = vec4(p, "shadows", [0.5, 0.5, 0.5, 1.0]);
            let (hi, _) = vec4(p, "highlights", [0.5, 0.5, 0.5, 1.0]);
            format!(
                "{{ float l = dot(col, vec3(0.299,0.587,0.114)); vec3 t = mix(vec3({sh}), vec3({hi}), l); \
                    col += (t - 0.5) * 0.25; }}"
            )
        }
        "WhiteBalance" => {
            let temp = pf(p, "temperature", 0.0);
            let tint = pf(p, "tint", 0.0);
            format!(
                "{{ col.r *= 1.0 + {} * 0.1; col.b *= 1.0 - {} * 0.1; col.g *= 1.0 + {} * 0.1; }}",
                fnum(temp),
                fnum(temp),
                fnum(tint)
            )
        }
        "ShadowsMidtonesHighlights" => {
            let (sh, sa) = vec4(p, "shadows", [1.0, 1.0, 1.0, 0.0]);
            let (mid, ma) = vec4(p, "midtones", [1.0, 1.0, 1.0, 0.0]);
            let (hi, ha) = vec4(p, "highlights", [1.0, 1.0, 1.0, 0.0]);
            let ss = pf(p, "shadowsStart", 0.0);
            let se = pf(p, "shadowsEnd", 0.3);
            let hs = pf(p, "highlightsStart", 0.55);
            let he = pf(p, "highlightsEnd", 1.0);
            format!(
                "{{ float l = dot(col, vec3(0.299,0.587,0.114)); float sw = 1.0 - smoothstep({}, {}, l); \
                    float hw = smoothstep({}, {}, l); float mw = max(1.0 - sw - hw, 0.0); \
                    vec3 tint = vec3({sh})*sw + vec3({mid})*mw + vec3({hi})*hw; \
                    float off = {sa}*sw + {ma}*mw + {ha}*hw; col = col * tint + off * 0.1; }}",
                fnum(ss),
                fnum(se.max(ss + 0.001)),
                fnum(hs),
                fnum(he.max(hs + 0.001))
            )
        }
        "ChannelMixer" => {
            let m = |k: &str, d: f32| fnum(pf(p, k, d) / 100.0);
            format!(
                "{{ col = vec3(dot(col, vec3({},{},{})), dot(col, vec3({},{},{})), dot(col, vec3({},{},{}))); }}",
                m("redOutRedIn", 100.0),
                m("redOutGreenIn", 0.0),
                m("redOutBlueIn", 0.0),
                m("greenOutRedIn", 0.0),
                m("greenOutGreenIn", 100.0),
                m("greenOutBlueIn", 0.0),
                m("blueOutRedIn", 0.0),
                m("blueOutGreenIn", 0.0),
                m("blueOutBlueIn", 100.0)
            )
        }
        "ColorCurves" => "{ float l = clamp(dot(col, vec3(0.299,0.587,0.114)), 0.0, 1.0); float l2 = curveMaster(l); \
                col *= l2 / max(l, 0.001); }"
            .to_string(),
        "Bloom" => {
            let threshold = pf(p, "threshold", 0.9);
            let inten = pf(p, "intensity", 0.0);
            let (tint, _) = vec4(p, "tint", [1.0, 1.0, 1.0, 1.0]);
            format!(
                "{{ vec3 g = vec3(0.0); for (int i = 0; i < 8; i++) {{ float a = float(i) * 0.785398; \
                    vec2 o = vec2(cos(a), sin(a)) * 0.01; g += max(texture2D(Texture, u + o).rgb - vec3({}), 0.0); \
                    }} g = g / 8.0; col += g * {} * vec3({}); }}",
                fnum(threshold),
                fnum(inten),
                tint
            )
        }
        _ => String::new(),
    }
}

pub const FX_VERT: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
uniform mat4 Model;
uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; }";

const FRAG_HEADER: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;\n\
uniform float weight;\n\
uniform float time;\n";

const DAY_PASSING_FRAG: &str = r#"void main() {
    vec3 base = texture2D(Texture, uv).rgb;
    vec2 d = (uv - vec2(0.5, 0.4)) * vec2(1280.0 / 720.0, 1.0);
    float w = clamp(weight, 0.0, 1.0);
    float r2 = dot(d, d) * w * w;
    vec2 light = smoothstep(vec2(0.14), vec2(0.85), base.rg);
    vec2 darkFalloff = vec2(0.533, 0.171) + r2 * vec2(0.125, -0.049);
    vec2 brightFalloff = vec2(0.405, 0.071) + r2 * vec2(0.113, 0.028);
    vec2 gain = max(vec2(0.0), 1.0 - r2 * mix(darkFalloff, brightFalloff, light));
    gl_FragColor = vec4(base.rg * gain, base.b, 1.0);
}
"#;

const NETSHUT_FRAG: &str = "void main() {\n\
vec3 base = texture2D(Texture, uv).rgb;\n\
float t = time;\n\
float side = smoothstep(0.30, 0.335, abs(uv.x - 0.5));\n\
float grad = smoothstep(0.0, 0.55, abs(uv.x - 0.5));\n\
vec3 panel = mix(vec3(0.0, 0.0049, 0.151), vec3(0.5, 0.3569, 0.4549), grad * 0.6);\n\
float depth = 1.0 - uv.y;\n\
float gy = abs(fract(depth * 10.0 + t * 2.0) - 0.5);\n\
float gx = abs(fract((uv.x - 0.5) * 26.0 / (0.25 + depth)) - 0.5);\n\
float line = 1.0 - smoothstep(0.43, 0.5, min(gx, gy * 0.7));\n\
panel += vec3(0.0, 0.85, 1.0) * line * (0.35 + 0.15 * sin(t * 3.0));\n\
float wave = sin(uv.y * 30.0 + t * 4.0 + sin(uv.x * 14.0 + t * 2.0));\n\
panel += vec3(0.1, 0.0, 0.4) * 0.2 * wave;\n\
vec2 hp = vec2((uv.x - 0.5) * 1.6, uv.y - 0.72);\n\
float heart = step(abs(hp.x), 0.03) * step(abs(hp.y), 0.03);\n\
panel += vec3(1.0, 0.0, 1.0) * heart * 0.45 * (0.6 + 0.4 * sin(t * 5.0));\n\
vec3 col = mix(base, panel, side);\n\
col *= 1.0 + 0.03 * sin(t * 1.4723927);\n\
gl_FragColor = vec4(mix(base, col, clamp(weight, 0.0, 1.0)), 1.0);\n\
}\n";

pub fn fragment_source(effect: &str) -> Option<String> {
    if effect == "OpaqueCopy" {
        return Some(format!(
            "{FRAG_HEADER}void main() {{ gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0); }}"
        ));
    }
    if effect == "Yugami" {
        return None;
    }
    if effect == "NetShut" {
        return Some(format!("{FRAG_HEADER}{NETSHUT_FRAG}"));
    }
    if effect == "DayPassingNoise" {
        return Some(format!("{FRAG_HEADER}{DAY_PASSING_FRAG}"));
    }
    let mut data = profiles();
    let e = data.get_mut(effect)?;
    let comps = e.get_mut("components")?.as_array_mut()?;
    if PANEL_PROFILES.contains(&effect) {
        return panels::fragment(comps);
    }
    if let [single] = comps.as_slice() {
        if single["name"] == "Dizziness" {
            let warp = dizziness(&single["params"], "clamp(weight, 0.0, 1.0)");
            return Some(format!(
                "{FRAG_HEADER}void main() {{\nvec2 u = uv;\n{warp}\ngl_FragColor = vec4(texture2D(Texture, u).rgb, \
                    1.0);\n}}\n"
            ));
        }
    }

    let mut coordinates = Vec::new();
    let mut channel_offsets = String::new();
    let mut color = String::new();
    comps.sort_by_key(|c| renderer_order(c["name"].as_str().unwrap_or(""), &c["params"]));
    for c in comps {
        match (effect, c["name"].as_str()?) {
            ("Psyche", "HorizontalWarp") => c["params"].as_object_mut()?.remove("uvScale"),
            ("GoCrazy", "SplitToning") => c["params"].as_object_mut()?.remove("highlights"),
            _ => None,
        };
        let name = c["name"].as_str()?;
        let p = &c["params"];
        if matches!(name, "Rainbow" | "Photopsia") && pf(p, "intensity", 0.0) == 0.0 {
            continue;
        }
        let stmt = component(name, p);
        if stmt.is_empty() {
            continue;
        }
        match name {
            "LensDistortion" | "Warp" | "HorizontalWarp" | "Dizziness" | "HorizontalNoise" | "HorizontalBlockNoise" => {
                coordinates.push(stmt)
            }
            "ChromaticAberration" | "RgbHorizontalShift" => channel_offsets.push_str(&stmt),
            _ => color.push_str(&stmt),
        }
    }

    let mut geo: String = coordinates.into_iter().rev().collect();
    if !geo.is_empty() {
        geo.push_str("\ncol = texture2D(Texture, u).rgb;\n");
    }
    if !channel_offsets.is_empty() {
        geo.push_str("{ float a = 0.0; ");
        geo.push_str(&channel_offsets);
        geo.push_str(
            " col.r = texture2D(Texture, u + vec2(a,0.0)).r; col.b = texture2D(Texture, u - vec2(a,0.0)).b; }\n",
        );
    }

    let src = format!(
        "{FRAG_HEADER}\
float h1(float n) {{ return fract(sin(n) * 43758.5453); }}\n\
float h2(vec2 p) {{ return fract(sin(dot(p, vec2(127.1,311.7))) * 43758.5453); }}\n\
vec3 rgb2hsv(vec3 c) {{ float mx = max(c.r, max(c.g, c.b)); float mn = min(c.r, min(c.g, c.b)); float d = mx - mn; \
    float h = 0.0; if (d > 0.0001) {{ if (mx == c.r) h = mod((c.g - c.b) / d, 6.0); \
    else if (mx == c.g) h = (c.b - c.r) / d + 2.0; else h = (c.r - c.g) / d + 4.0; \
    }} float s = mx <= 0.0001 ? 0.0 : d / mx; return vec3(h / 6.0, s, mx); }}\n\
vec3 hsv2rgb(vec3 c) {{ vec3 p = abs(fract(c.xxx + vec3(0.0, 0.666667, 0.333333)) * 6.0 - 3.0); \
    return c.z * mix(vec3(1.0), clamp(p - 1.0, 0.0, 1.0), c.y); }}\n\
float curveSegment(float x, vec3 a, vec3 b) {{\n\
    float width = b.x - a.x;\n\
    float t = (x - a.x) / width;\n\
    float tangent = width * t * (1.0 - t) * mix(a.z, -b.z, t);\n\
    return mix(a.y, b.y, t*t*(3.0 - 2.0*t)) + tangent;\n\
}}\n\
float curveMaster(float x) {{\n\
    vec3 a = vec3(0.0, 0.0, 1.0);\n\
    vec3 b = vec3(0.1021021, 0.9807692, 1.0);\n\
    vec3 c = vec3(0.23723723, 0.0, 0.11918102);\n\
    vec3 d = vec3(1.0, 0.1025641, 1.0);\n\
    if (x < b.x) return curveSegment(x, a, b);\n\
    if (x < c.x) return curveSegment(x, b, c);\n\
    return curveSegment(x, c, d);\n\
}}\n\
void main() {{\n\
vec3 base = texture2D(Texture, uv).rgb;\nvec2 u = uv;\nvec3 col = base;\n{geo}{color}\
col = clamp(col, 0.0, 8.0);\ngl_FragColor = vec4(mix(base, col, clamp(weight, 0.0, 1.0)), 1.0);\n}}\n"
    );
    Some(src)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_overrides_use_renderer_defaults() {
        let psyche = fragment_source("Psyche").unwrap();
        assert!(psyche.contains("sin(u.y * 0.500000 * 6.2831 + time * 1.000000"));
        let crazy = fragment_source("GoCrazy").unwrap();
        assert!(crazy.contains("vec3(0.320755,0.000000,0.000000), vec3(0.500000,0.500000,0.500000)"));
        assert!(!crazy.contains("vec3 rc ="));
        assert!(!crazy.contains("float on ="));
    }

    #[test]
    fn color_operations_follow_renderer_order_and_uvs_trace_back_to_source() {
        fn ordered(effect: &str, steps: &[&str]) {
            let src = fragment_source(effect).unwrap();
            let mut rest = src.as_str();
            for step in steps {
                rest = rest.split_once(step).unwrap_or_else(|| panic!("{effect}: {step}")).1;
            }
        }
        for (effect, block) in [("OD", "20.000000"), ("OD2", "5.000000")] {
            ordered(
                effect,
                &[
                    "vec2 radius",
                    "vec3 s = col;",
                    &format!("800.0 / {block}"),
                    "vec3 hsv =",
                    "float px =",
                ],
            );
        }
        ordered(
            "Psyche",
            &[
                "u = 0.5 + d",
                "u += vec2",
                "u.x += sin",
                "vec3 dx =",
                "vec3(1.0) - col",
                "float on =",
                "float s = sin",
                "vec2 radius",
                "float dist =",
            ],
        );
        ordered("Weed", &["floor(u*48.0)", "vec3 rc =", "float dist ="]);
        ordered("horror", &["vec3 hsv =", "col = vec3(dot(col"]);
    }

    #[test]
    fn invert_master_uses_unweighted_key_tangents() {
        let src = fragment_source("Invert").unwrap();
        assert!(src.contains("vec3(0.23723723, 0.0, 0.11918102)"));
        assert!(src.contains("width * t * (1.0 - t) * mix(a.z, -b.z, t)"));
        assert!(src.contains("mix(a.y, b.y, t*t*(3.0 - 2.0*t)) + tangent"));
        assert_eq!(src.matches("return curveSegment(x,").count(), 3);
    }

    #[test]
    fn ease_curves_match_dotween() {
        assert!((Ease::InExpo.eval(0.0) - 0.0).abs() < 1e-6);
        assert!((Ease::InExpo.eval(1.0) - 1.0).abs() < 1e-6);
        assert!(Ease::InExpo.eval(0.5) < 0.05);
        assert!(Ease::InExpo.eval(0.9) > 0.4);

        assert!((Ease::OutQuad.eval(0.5) - 0.75).abs() < 1e-6);

        assert!((Ease::Linear.eval(0.37) - 0.37).abs() < 1e-6);

        assert!((Ease::OutExpo.eval(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn manager_tweens_stay_active_until_their_duration() {
        for (duration, ease) in [
            (0.8, Ease::OutQuad),
            (1.0, Ease::OutQuad),
            (1.0, Ease::InExpo),
            (16.0, Ease::Linear),
        ] {
            let tween = Tween::new(0.0, 1.0, duration as f32, ease, 100.0);
            assert!(!tween.sample(100.0 + duration * 0.999995).1);
            assert_eq!(tween.sample(100.0 + duration), (1.0, true));
        }
    }

    #[test]
    fn calm_reset_retains_weight_before_sixteen_seconds() {
        let reset = Tween::new(1.0, 0.0, 16.0, Ease::Linear, 0.0);
        let (weight, done) = reset.sample(15.9999);
        assert!(!done);
        assert!((weight - 0.00000625).abs() < 1e-7);
        assert_eq!(reset.sample(16.0), (0.0, true));
    }

    #[test]
    fn tween_samples_from_start_to_target() {
        let tw = Tween::new(0.0, 1.0, 1.2, Ease::InExpo, 100.0);
        let (v0, done0) = tw.sample(100.0);
        assert!((v0 - 0.0).abs() < 1e-6 && !done0);
        let (mid, _) = tw.sample(100.0 + 0.6);
        assert!(mid < 0.05, "InExpo в середине ещё мал: {mid}");
        let (v1, done1) = tw.sample(100.0 + 1.2);
        assert!((v1 - 1.0).abs() < 1e-6 && done1);
    }

    #[test]
    fn day_passing_noise_uses_lcd_volume() {
        let d = profiles();
        let e = &d["DayPassingNoise"];
        assert_eq!(e["profile"].as_str(), Some("LCD"));
        let names: Vec<&str> = e["components"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        for n in ["Vignette", "CrtBlur", "HorizontalNoise"] {
            assert!(names.contains(&n), "нет {n}: {names:?}");
        }
    }

    #[test]
    fn horizontal_shift_preserves_active_chromatic_aberration() {
        for (effect, shift) in [("GoCrazy", "0.090000"), ("SatujinNoise", "0.042000")] {
            let src = fragment_source(effect).unwrap();
            let chromatic = src.find("a += 1.000000 * 0.01;").unwrap();
            let horizontal = src.find(&format!("a += n * {shift};")).unwrap();
            let sample = src.find("col.r = texture2D(Texture, u + vec2(a,0.0)).r").unwrap();
            assert!(chromatic < sample && horizontal < sample, "{effect}");
            assert_eq!(src.matches("col.r = texture2D").count(), 1);
            assert!(src.contains("col.b = texture2D(Texture, u - vec2(a,0.0)).b"));
        }
        assert!(!fragment_source("DayPassingNoise").unwrap().contains("vec2(a,0.0)"));
    }

    #[test]
    fn day_passing_samples_each_pixel_once_without_shift_or_blur() {
        let lcd = fragment_source("DayPassingNoise").unwrap();
        assert_eq!(lcd.matches("texture2D(").count(), 1);
        assert!(lcd.contains("texture2D(Texture, uv).rgb"));
        assert!(lcd.contains("(uv - vec2(0.5, 0.4)) * vec2(1280.0 / 720.0, 1.0)"));
        assert!(lcd.contains("dot(d, d) * w * w"));
        assert!(lcd.contains("vec4(base.rg * gain, base.b, 1.0)"));
        let active = fragment_source("GoCrazy").unwrap();
        assert!(active.contains("col.r = texture2D(Texture, u + vec2(a,0.0)).r"));
    }

    #[test]
    fn only_rounded_vignettes_correct_for_canvas_aspect() {
        for effect in ["Kyouizon", "Otona"] {
            let src = fragment_source(effect).unwrap();
            assert!(src.contains(") * vec2(1280.0 / 720.0, 1.0); float dist"), "{effect}");
        }
        for effect in ["Psyche", "Weed", "SatujinNoise"] {
            let src = fragment_source(effect).unwrap();
            assert!(src.contains(") * vec2(1.0, 1.0); float dist"), "{effect}");
        }
    }

    #[test]
    fn poem_noise_uses_poem_volume() {
        let d = profiles();
        let e = &d["PoemNoise"];
        assert_eq!(e["profile"].as_str(), Some("poem"));
        let names: Vec<&str> = e["components"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["name"].as_str())
            .collect();
        for n in ["Bloom", "CrtBlur", "HorizontalNoise", "Boxes"] {
            assert!(names.contains(&n), "нет {n}: {names:?}");
        }
        let src = fragment_source("PoemNoise").unwrap();
        assert!(src.contains("texture2D(Texture, u + o)"), "Bloom");
        assert!(src.contains("h1("), "HorizontalNoise");
    }

    #[test]
    fn profile_types_map_to_their_volume_profile() {
        let d = profiles();
        for (effect, profile) in [
            ("OD", "02_Overdose Volume"),
            ("OD2", "02_Overdose Pron"),
            ("OD3", "02_Overdose Hyporon"),
            ("Psyche", "01_Psychedelic Volume"),
            ("Weed", "03_Weed Volume"),
            ("Noisy", "04_Colorful Noise"),
            ("GoCrazy", "hakkyou"),
            ("Bleeding", "PostEffectManagerBleeding"),
            ("Otona", "PostEffectOtona"),
            ("horror", "PostEffectManager Profile"),
            ("Yugami", "PostEffectManager Profile 1"),
            ("BloomLight", "BloomLight"),
            ("Kakusei", "kakusei"),
            ("Powapowa", "powapowa"),
        ] {
            let got = d.get(effect).and_then(|e| e.get("profile")).and_then(Value::as_str);
            assert_eq!(got, Some(profile), "{effect}");
        }

        assert_ne!(d["OD"]["profile"], d["OD2"]["profile"]);
        assert_ne!(d["OD2"]["profile"], d["OD3"]["profile"]);
    }

    #[test]
    fn kenjo_clears_stacked_effects_on_each_entry() {
        let mut active = Vec::new();
        for effect in ["OD", "Yugami"] {
            switch_enable(&mut active, effect);
            switch_enable(&mut active, "BloomLight");
            switch_enable(&mut active, "Gatagata");
            assert_eq!(active, [effect, "BloomLight"]);
            switch_enable(&mut active, "Kenjo");
            assert!(active.is_empty());
        }
    }

    #[test]
    fn switch_semantics_stack_and_clear_like_source() {
        let mut a = vec![];
        switch_enable(&mut a, "Otona");
        switch_enable(&mut a, "OD");
        assert_eq!(a, vec!["Otona", "OD"]);

        let mut b = vec![];
        switch_enable(&mut b, "OD");
        switch_enable(&mut b, "OD2");
        switch_enable(&mut b, "OD3");
        assert_eq!(b, vec!["OD", "OD2", "OD3"]);

        let mut c = vec!["Psyche", "Weed"];
        switch_enable(&mut c, "SatujinNoise");
        assert_eq!(c, vec!["SatujinNoise"]);

        let mut d = vec!["Invert"];
        switch_enable(&mut d, "WristCut");
        assert_eq!(d, vec!["Invert"]);

        let mut e = vec!["OD", "Weed", "Otona"];
        switch_enable(&mut e, "Psyche");
        assert_eq!(e, vec!["Otona", "Psyche"]);
    }

    #[test]
    fn reselecting_a_stacked_effect_updates_the_current_tween_owner() {
        let mut active = Vec::new();
        for effect in ["OD2", "Otona", "Noisy", "Otona"] {
            switch_enable(&mut active, effect);
        }
        assert_eq!(active, ["OD2", "Noisy", "Otona"]);
        switch_enable(&mut active, "Noisy");
        assert_eq!(active, ["OD2", "Otona", "Noisy"]);
        assert_eq!(default_weight(active.last().unwrap()), 0.0);
        switch_enable(&mut active, "OD2");
        assert_eq!(active, ["Otona", "Noisy", "OD2"]);
    }

    #[test]
    fn every_switch_case_has_a_profile_or_is_noop() {
        let d = profiles();
        for e in [
            "OD",
            "OD2",
            "OD3",
            "Invert",
            "Psyche",
            "Weed",
            "GoCrazy",
            "SatujinNoise",
            "horror",
            "Yugami",
            "Anmaku",
            "Otona",
            "Noisy",
            "Kyouizon",
            "Bleeding",
            "BloomLight",
            "Kakusei",
            "Powapowa",
        ] {
            assert!(d.get(e).is_some(), "нет профиля для {e}");
        }
        for e in ["WristCut", "Gatagata", "ChoosingComment"] {
            assert!(d.get(e).is_none(), "{e} не должен рисоваться");
        }
    }

    #[test]
    fn all_profiles_generate_glsl() {
        let d = profiles();
        for effect in d.as_object().unwrap().keys().filter(|k| *k != "Yugami") {
            let src = fragment_source(effect).unwrap_or_else(|| panic!("нет GLSL для {effect}"));
            assert!(src.contains("void main()"), "{effect}");
            let weighting = if effect == "DayPassingNoise" {
                "float w = clamp(weight"
            } else {
                "mix(base, col, clamp(weight"
            };
            assert!(src.contains(weighting), "{effect}");
        }
        assert!(fragment_source("Nope").is_none());
    }

    #[test]
    fn netshut_vaporwave_shader_exists() {
        assert_eq!(canonical("netshut"), Some("NetShut"));
        let src = fragment_source("NetShut").expect("NetShut GLSL");
        assert!(src.contains("void main()") && src.contains("clamp(weight"));
        assert!(
            src.contains("side") && src.contains("sin(t"),
            "панели и анимация по time"
        );
        let mut active = vec![];
        switch_enable(&mut active, "NetShut");
        assert_eq!(active, vec!["NetShut"]);
        assert!((default_weight("NetShut") - 1.0).abs() < 1e-6);
    }

    #[test]
    fn yugami_keeps_the_volume_state_without_displacing_the_desktop() {
        let d = profiles();
        let effect = &d["Yugami"];
        assert_eq!(effect["profile"], "PostEffectManager Profile 1");
        let components = effect["components"].as_array().unwrap();
        assert_eq!(components.len(), 1);
        assert_eq!(components[0]["name"], "Dizziness");
        assert_eq!(components[0]["params"]["intensity"].as_f64(), Some(0.126));
        let mut active = vec!["OD", "horror"];
        switch_enable(&mut active, "Yugami");
        assert_eq!(active, ["Yugami"]);
        assert!(fragment_source("Yugami").is_none());
        switch_enable(&mut active, "Invert");
        assert_eq!(active, ["Yugami", "Invert"]);
        let passes: Vec<_> = active.iter().filter_map(|name| fragment_source(name)).collect();
        assert_eq!(passes, [fragment_source("Invert").unwrap()]);
        assert!(fragment_source("Psyche").unwrap().contains("u += vec2"));
    }

    #[test]
    fn displaced_color_feeds_blur_without_extra_fetch_for_plain_profiles() {
        let sample = "col = texture2D(Texture, u).rgb;";
        let src = fragment_source("OD").unwrap();
        assert_eq!(src.matches(sample).count(), 1);
        let fetch = src.find(sample).unwrap();
        assert!(src.rfind("u.x +=").unwrap() < fetch);
        assert!(fetch < src.find("vec3 b = col;").unwrap());
        assert!(!fragment_source("Invert").unwrap().contains(sample));
    }

    #[test]
    fn unshifted_rgb_noise_preserves_previous_pass_color() {
        for effect in ["OD", "OD2", "Noisy", "GoCrazy"] {
            let src = fragment_source(effect).unwrap();
            let (before, after) = src.split_once("vec3 s = col;").unwrap();
            assert!(!before.contains("texture2D(Texture, u + off"), "{effect}");
            if effect != "GoCrazy" {
                assert!(before.contains("col = mix(col, b/5.0"), "{effect}");
            }
            let shifted = matches!(effect, "OD" | "OD2");
            assert_eq!(
                after.matches("texture2D(Texture, u + off").count(),
                if shifted { 3 } else { 0 },
                "{effect}"
            );
        }
    }

    #[test]
    fn pill_crt_blur_uses_both_profile_axes_and_intensity() {
        for (effect, size, intensity) in [
            ("OD", "3.000000, 3.000000", "0.267000"),
            ("OD2", "3.000000, 3.000000", "1.000000"),
            ("Psyche", "14.000000, 3.000000", "1.000000"),
            ("PoemNoise", "16.000000, 26.000000", "0.659000"),
        ] {
            let src = fragment_source(effect).unwrap();
            assert!(src.contains(&format!("radius = (vec2({size})")), "{effect}");
            assert_eq!(src.matches("vec2(radius.x, 0.0)").count(), 2);
            assert_eq!(src.matches("vec2(0.0, radius.y)").count(), 2);
            assert!(src.contains(&format!("b/5.0, clamp({intensity}*0.5")));
        }
        assert!(!fragment_source("OD3").unwrap().contains("vec2 radius"));
    }

    #[test]
    fn od_profiles_carry_different_component_values() {
        let d = profiles();
        let od = &d["OD"]["components"];
        let block = od
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "RgbBlockNoise")
            .unwrap();
        assert!((block["params"]["blockSize"].as_f64().unwrap() - 20.0).abs() < 1e-6);
        let od2 = &d["OD2"]["components"];
        let block2 = od2
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "RgbBlockNoise")
            .unwrap();
        assert!((block2["params"]["blockSize"].as_f64().unwrap() - 5.0).abs() < 1e-6);
    }
}
