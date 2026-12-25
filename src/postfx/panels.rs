use super::{fnum, Value, FRAG_HEADER};

pub const PANEL_PROFILES: [&str; 6] = [
    "AngelHaisin",
    "AngelHaisin_win",
    "grandend",
    "grandendlv2",
    "grandendlv4",
    "grandendlv5",
];

fn scalar(p: &Value, key: &str) -> Option<String> {
    Some(fnum(p[key].as_f64()? as f32))
}

fn vector(p: &Value, key: &str, size: usize) -> Option<String> {
    let values = p[key].as_array()?.get(..size)?;
    let args = values
        .iter()
        .map(|v| v.as_f64().map(|x| fnum(x as f32)))
        .collect::<Option<Vec<_>>>()?;
    Some(format!("vec{size}({})", args.join(", ")))
}

pub(super) fn fragment(components: &[Value]) -> Option<String> {
    let params = |name: &str| components.iter().find(|c| c["name"] == name)?.get("params");
    let width = scalar(params("SidePanel")?, "width")?;
    let bg = params("SidePanelBackground")?;
    let terrain = params("GridTerrain")?;
    let mut src = format!(
        "{FRAG_HEADER}
uniform float panelScale;
uniform float panelExtra;
void main() {{
    vec3 base = texture2D(Texture, uv).rgb;
    float span = ({width} + panelExtra) * panelScale;
    float edge = min(uv.x, 1.0 - uv.x);
    if (edge >= span) {{ gl_FragColor = vec4(base, 1.0); return; }}
    vec2 p = vec2(edge / span, uv.y);
    vec3 light = mix({low}, {high}, p.y) * {bg_intensity};
    float depth = p.y + {tilt};
    if (depth > 0.0) {{
        vec2 plane = vec2((p.x - 0.5) + depth * {twist}, 1.0) * {scale} / depth;
        plane.y += time * {speed};
        vec2 cell = abs(fract(plane) - 0.5);
        float grid = smoothstep(0.43, 0.5, max(cell.x, cell.y));
        float dots = smoothstep(0.43, 0.5, min(cell.x, cell.y));
        light += {intensity} * depth * (grid * {line} + dots * {sphere});
    }}
",
        low = vector(bg, "color1", 3)?,
        high = vector(bg, "color2", 3)?,
        bg_intensity = scalar(bg, "intensity")?,
        tilt = scalar(terrain, "tilt")?,
        twist = scalar(terrain, "twist")?,
        scale = scalar(terrain, "terrainScale")?,
        speed = scalar(terrain, "speed")?,
        intensity = scalar(terrain, "intensity")?,
        line = vector(terrain, "lineColor", 3)?,
        sphere = vector(terrain, "sphereColor", 3)?,
    );
    if let Some(sun) = params("SidePanelSun") {
        src.push_str(&format!(
            "
    vec2 sun = (p - {}) / {};
    if (length(sun) < 0.5) {{
        float stripe = step(0.5, fract(sun.y * 10.0 + time * {}));
        light += mix({}, {}, sun.y + 0.5) * stripe * {};
    }}
",
            vector(sun, "offset", 2)?,
            scalar(sun, "scale")?,
            scalar(sun, "timeScale")?,
            vector(sun, "color1", 3)?,
            vector(sun, "color2", 3)?,
            scalar(sun, "intensity")?
        ));
    }
    if let Some(stream) = params("SidePanelStream") {
        src.push_str(&format!(
            "
    float stream = fract(p.x * 26.0 + p.y * 10.0 + time * {});
    light += smoothstep(0.92, 1.0, stream) * {} * {};
",
            scalar(stream, "timeScale")?,
            vector(stream, "color", 3)?,
            scalar(stream, "intensity")?
        ));
    }
    if let Some(wave) = params("SidePanelWave") {
        src.push_str(&format!(
            "
    float wave = 0.5 + 0.5 * sin(6.283185 * (p.y + time * {}));
    light += (1.0 - smoothstep(0.0, {}, abs(p.x - wave))) * {} * {};
",
            scalar(wave, "time")?,
            scalar(wave, "width")?,
            vector(wave, "color", 3)?,
            scalar(wave, "intensity")?
        ));
    }
    if let Some(heart) = params("SidePanelHeart") {
        src.push_str(&format!(
            "
    vec2 heart = (vec2(p.x, fract(p.y + time * {})) - 0.5) / {};
    heart.y += sqrt(abs(heart.x));
    light += (1.0 - step(1.0, dot(heart, heart))) * {} * {};
",
            scalar(heart, "time")?,
            scalar(heart, "width")?,
            vector(heart, "color", 3)?,
            scalar(heart, "intensity")?
        ));
    }
    src.push_str(
        "
    vec3 col = max(base, clamp(light, 0.0, 1.0));
    gl_FragColor = vec4(mix(base, col, clamp(weight, 0.0, 1.0)), 1.0);
}",
    );
    Some(src)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_default_weights_match_scene_volumes_between_fades() {
        use crate::postfx::default_weight;
        use crate::scene::{gothic::apply_panel_with_effects, main_scene};

        let mut roots = main_scene();
        for id in ["Angel", "Yachin", "Vaporwave"] {
            for (phase, unkeyed_index) in [("in", 1), ("win", 0), ("in", 1)] {
                let effects = apply_panel_with_effects(&mut roots, id, phase, 0.0).unwrap();
                assert_eq!(effects.volumes.len(), 2);
                if phase == "in" {
                    assert_eq!(effects.volumes[0].weight, 0.0);
                }
                let unkeyed = &effects.volumes[unkeyed_index];
                let profile = unkeyed.profile.unwrap();
                assert_eq!(unkeyed.weight, 1.0, "{profile}");
                assert_eq!(default_weight(profile), unkeyed.weight, "{profile}");
            }
        }
        assert_eq!(default_weight("Noisy"), 0.0);
    }

    #[test]
    fn only_grandendlv5_exports_active_statue_parameters() {
        let data = crate::postfx::profiles();
        for name in PANEL_PROFILES {
            let mut statues = data[name]["components"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|c| c["name"] == "Statue");
            if name != "grandendlv5" {
                assert!(statues.next().is_none(), "{name}");
                continue;
            }
            let params = &statues.next().unwrap()["params"];
            assert!(statues.next().is_none());
            assert_eq!(params["intensity"], 0.759);
            assert_eq!(params["speed"], 0.32);
            assert_eq!(params["voxelSize"], 0.114);
            assert_eq!(params["scale"], 0.87);
            assert_eq!(
                vector(params, "offset", 3).unwrap(),
                "vec3(3.710000, -1.800000, 0.000000)"
            );
            assert_eq!(
                vector(params, "lightColor", 3).unwrap(),
                "vec3(1.000000, 0.901482, 0.759434)"
            );
            assert_eq!(
                vector(params, "shadowColor", 3).unwrap(),
                "vec3(0.292453, 0.056559, 0.056559)"
            );
            let mesh = &params["mesh"];
            assert_eq!(mesh["fileID"], 4300000);
            assert_eq!(mesh["type"], 2);
            let guid = mesh["guid"].as_str().unwrap();
            assert_eq!(guid.len(), 32);
            assert!(guid.bytes().all(|b| b.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn panel_profiles_use_exported_width_and_active_layers() {
        let data = crate::postfx::profiles();
        for name in PANEL_PROFILES {
            let profile = &data[name];
            assert_eq!(
                profile["profile"], name,
                "regenerate panel profiles: {name}"
            );
            let src = crate::postfx::fragment_source(name).unwrap();
            let angel = name.starts_with("Angel");
            let wide = matches!(name, "grandendlv4" | "grandendlv5");
            let width = if angel { "240.000000" } else { "560.000000" };
            assert!(src.contains(&format!("span = ({width} + panelExtra) * panelScale")));
            assert!(src.contains("if (edge >= span)"));
            assert_eq!(src.contains("vec2 heart"), angel);
            assert_eq!(src.contains("float stream"), name != "grandend");
            assert_eq!(src.contains("float wave"), angel || wide);
            assert_eq!(src.contains("vec2 sun"), angel || wide);
            let mut incomplete = profile["components"].as_array().unwrap().clone();
            incomplete.retain(|c| c["name"] != "GridTerrain");
            assert!(fragment(&incomplete).is_none());
        }
    }
}
