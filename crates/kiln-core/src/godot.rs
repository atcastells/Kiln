//! What Godot measures for Kiln. Pieces saved as Godot resources (`.res`,
//! `.tres`, `.tscn`) only open in Godot: `kiln godot` runs it without a
//! window over them, and it writes their size, triangles and material slots,
//! with a GLB of each, to `<cache>/godot/pieces.json`. The catalog reads that
//! file back, so measuring is done once and not on every read.

use crate::catalog::{Catalog, Finding, Severity, rel, round3};
use crate::config::Config;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const GODOT_EXT: [&str; 4] = ["res", "tres", "tscn", "scn"];

/// One piece for Godot to open: `res://` path in, GLB and numbers out.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Request {
    pub key: String,
    /// The piece as Godot names it (`res://kits/props/barrel.res`).
    pub res: String,
    /// Where Godot writes its GLB, absolute.
    pub glb: String,
}

/// What Godot answered for one piece.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Measure {
    #[serde(default)]
    pub size_m: Option<[f64; 3]>,
    #[serde(default)]
    pub min: Option<[f64; 3]>,
    #[serde(default)]
    pub tris: Option<u64>,
    #[serde(default)]
    pub material_slots: Vec<String>,
    /// The exported GLB, absolute (the catalog makes it relative).
    #[serde(default)]
    pub glb: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

pub fn cache_file(root: &Path, config: &Config) -> PathBuf {
    root.join(&config.tools.cache).join("godot/pieces.json")
}

/// The pieces of the catalog that only Godot can read, under the Godot project.
pub fn requests(root: &Path, config: &Config, cat: &Catalog) -> Vec<Request> {
    let Some(gp) = &config.tools.godot_project else {
        return Vec::new();
    };
    let gp = root.join(gp);
    let out_dir = root.join(&config.tools.cache).join("godot");
    cat.pieces
        .iter()
        .filter(|p| GODOT_EXT.contains(&p.format.as_str()))
        .filter_map(|p| {
            let file = root.join(p.file.as_ref()?);
            let inside = file.strip_prefix(&gp).ok()?;
            Some(Request {
                key: p.key.clone(),
                res: format!("res://{}", inside.to_string_lossy().replace('\\', "/")),
                glb: out_dir
                    .join(format!("{}.glb", p.key))
                    .to_string_lossy()
                    .into(),
            })
        })
        .collect()
}

/// Fills the pieces Godot measured, and says which measures are old.
pub fn apply(root: &Path, config: &Config, cat: &mut Catalog) {
    let path = cache_file(root, config);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(measures) = serde_json::from_str::<BTreeMap<String, Measure>>(&text) else {
        cat.findings.push(Finding {
            severity: Severity::Warn,
            subject: rel(root, &path),
            code: "godot_cache_unreadable".into(),
            message: "las medidas de Godot no se leen; vuelve a medir".into(),
        });
        return;
    };
    let when = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    for p in cat.pieces.iter_mut() {
        let Some(m) = measures.get(&p.key) else {
            continue;
        };
        if let Some(e) = &m.error {
            cat.findings.push(Finding {
                severity: Severity::Warn,
                subject: p.key.clone(),
                code: "godot_failed".into(),
                message: format!("Godot no pudo medirla: {e}"),
            });
            continue;
        }
        p.size_m = m.size_m.map(round3);
        p.min = m.min.map(round3);
        p.tris = m.tris;
        p.material_slots = m.material_slots.clone();
        p.measured_by = Some("godot".into());
        p.preview = m
            .glb
            .as_ref()
            .map(PathBuf::from)
            .filter(|g| g.exists())
            .map(|g| rel(root, &g));
        let newer = p.file.as_ref().and_then(|f| {
            std::fs::metadata(root.join(f))
                .and_then(|m| m.modified())
                .ok()
        });
        if let (Some(src), Some(when)) = (newer, when)
            && src > when
        {
            cat.findings.push(Finding {
                severity: Severity::Info,
                subject: p.key.clone(),
                code: "godot_stale".into(),
                message: "el fichero cambió después de medirlo; vuelve a medir".into(),
            });
        }
    }
}

/// The Godot material path of a palette key, from the `[materials] godot` template.
pub fn material_path(template: &str, key: &str) -> String {
    template.replace("{key}", key)
}

/// Link GLB materials to Godot resources in the text of a `.import` file; a
/// name with no path loses its link and wears what the GLB carries.
pub fn link_materials(import_text: &str, links: &BTreeMap<String, Option<String>>) -> Result<String, String> {
    const KEY: &str = "_subresources=";
    let shape = |why: &str| format!("el .import no tiene la forma esperada: {why}");
    let at = import_text
        .match_indices(KEY)
        .find(|(i, _)| *i == 0 || import_text.as_bytes()[i - 1] == b'\n')
        .map(|(i, _)| i + KEY.len())
        .ok_or_else(|| shape("falta _subresources"))?;
    let rest = &import_text[at..];
    let (mut depth, mut in_str, mut escaped, mut len) = (0usize, false, false, None);
    for (i, c) in rest.char_indices() {
        if in_str {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => in_str = false,
                _ => {}
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '{' {
            depth += 1;
        } else if c == '}' && depth > 0 {
            depth -= 1;
            if depth == 0 {
                len = Some(i + 1);
                break;
            }
        } else if depth == 0 && !c.is_whitespace() {
            break;
        }
    }
    let len = len.ok_or_else(|| shape("_subresources no es un diccionario"))?;
    let mut value: serde_json::Value = serde_json::from_str(&rest[..len])
        .map_err(|e| shape(&format!("_subresources no se puede leer ({e})")))?;
    let root = value.as_object_mut().ok_or_else(|| shape("_subresources no es un diccionario"))?;
    let materials = root
        .entry("materials")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| shape("materials no es un diccionario"))?;
    for (name, path) in links {
        match path {
            Some(path) => materials.insert(
                name.clone(),
                serde_json::json!({ "use_external/enabled": true, "use_external/path": path }),
            ),
            None => materials.remove(name),
        };
    }
    let pretty = serde_json::to_string_pretty(&value).map_err(|e| shape(&e.to_string()))?;
    Ok(format!("{}{}{}", &import_text[..at], pretty, &rest[len..]))
}

/// Farthest (m) a bone anchor may drift from its bone before it is an error.
const ANCHOR_FOLLOW_MAX_M: f64 = 0.001;

/// Findings about the rig Godot saw in the import, against the animations the
/// spec expects. Nothing is required when `expected` is empty.
/// The anchors the spec hangs from a bone, as `(node, bone)`, must reach Godot under that bone.
pub fn bone_anchor_findings(subject: &str, report: &serde_json::Value, expected: &[(String, String)]) -> Vec<Finding> {
    let found = report.get("anchors").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let text = |a: &serde_json::Value, k: &str| a.get(k).and_then(|v| v.as_str()).map(str::to_string);
    expected
        .iter()
        .filter(|(name, bone)| {
            !found
                .iter()
                .any(|a| text(a, "name").as_ref() == Some(name) && text(a, "bone").as_ref() == Some(bone))
        })
        .map(|(name, bone)| Finding {
            severity: Severity::Error,
            subject: subject.into(),
            code: "godot_anchor_bone".into(),
            message: format!("el ancla «{name}» no cuelga del hueso «{bone}» en Godot"),
        })
        .collect()
}

pub fn rig_import_findings(subject: &str, report: &serde_json::Value, expected: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut push = |severity, code: &str, message: String| {
        out.push(Finding { severity, subject: subject.into(), code: code.into(), message });
    };
    let listed = |key: &str| report.get(key).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    // follow_m: largest distance (m) between the anchor and its bone, over the sampled instants.
    for a in listed("anchors") {
        let text = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("?").to_string();
        let follow = a.get("follow_m").and_then(|v| v.as_f64()).unwrap_or(0.0);
        if follow > ANCHOR_FOLLOW_MAX_M {
            push(
                Severity::Error,
                "godot_anchor_static",
                format!(
                    "el ancla «{}» no sigue al hueso «{}» en Godot (se separa {follow:.3} m)",
                    text("name"),
                    text("bone")
                ),
            );
        }
    }
    if expected.is_empty() {
        return out;
    }
    if listed("skeletons").is_empty() {
        push(Severity::Error, "godot_no_skeleton", "Godot no encuentra ningún esqueleto en el asset".into());
    }
    let animations = listed("animations");
    for name in expected {
        let found = animations.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(name));
        match found {
            None => push(
                Severity::Error,
                "godot_animation_missing",
                format!("Godot no encuentra la animación declarada «{name}»"),
            ),
            Some(a) if a.get("moves").and_then(|m| m.as_bool()) == Some(false) => push(
                Severity::Warn,
                "godot_animation_static",
                format!("la animación «{name}» no mueve ningún hueso en Godot"),
            ),
            Some(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn names(expected: &[&str]) -> Vec<String> {
        expected.iter().map(|s| s.to_string()).collect()
    }

    fn codes(f: &[Finding]) -> Vec<&str> {
        f.iter().map(|f| f.code.as_str()).collect()
    }

    #[test]
    fn nothing_expected_gives_no_findings() {
        let report = json!({ "skeletons": [], "animations": [] });
        assert!(rig_import_findings("a.glb", &report, &[]).is_empty());
    }

    #[test]
    fn todays_report_shape_with_nothing_expected_is_clean() {
        let report = json!({ "ok": true, "nodes": ["Root"], "meshes": 1, "size_m": [1.0, 1.0, 1.0] });
        assert!(rig_import_findings("a.glb", &report, &[]).is_empty());
    }

    #[test]
    fn missing_or_empty_skeletons_is_an_error() {
        let expected = names(&["idle"]);
        let anims = json!([{ "name": "idle", "length": 1.0, "moves": true }]);
        let empty = json!({ "skeletons": [], "animations": anims });
        let absent = json!({ "animations": anims });
        for report in [empty, absent] {
            let f = rig_import_findings("a.glb", &report, &expected);
            assert_eq!(codes(&f), ["godot_no_skeleton"]);
            assert_eq!(f[0].severity, Severity::Error);
        }
    }

    #[test]
    fn each_missing_animation_is_an_error_naming_it() {
        let report = json!({
            "skeletons": [{ "bones": 3 }],
            "animations": [{ "name": "idle", "length": 1.0, "moves": true }]
        });
        let f = rig_import_findings("a.glb", &report, &names(&["idle", "walk", "run"]));
        assert_eq!(codes(&f), ["godot_animation_missing", "godot_animation_missing"]);
        assert!(f[0].message.contains("walk"));
        assert!(f[1].message.contains("run"));
        assert!(f.iter().all(|x| x.severity == Severity::Error));
    }

    #[test]
    fn a_static_animation_is_a_warning() {
        let report = json!({
            "skeletons": [{ "bones": 3 }],
            "animations": [{ "name": "idle", "length": 1.0, "moves": false }]
        });
        let f = rig_import_findings("a.glb", &report, &names(&["idle"]));
        assert_eq!(codes(&f), ["godot_animation_static"]);
        assert_eq!(f[0].severity, Severity::Warn);
    }

    #[test]
    fn a_bone_anchor_must_follow_its_bone() {
        let with = |anchors: serde_json::Value| json!({
            "skeletons": [{ "bones": 3 }],
            "animations": [{ "name": "idle", "length": 1.0, "moves": true }],
            "anchors": anchors
        });
        let expected = names(&["idle"]);
        let follows = with(json!([{ "name": "anchor_hand_l", "bone": "hand_l", "follow_m": 0.0 }]));
        assert!(rig_import_findings("a.glb", &follows, &expected).is_empty());
        let still = with(json!([{ "name": "anchor_hand_l", "bone": "hand_l", "follow_m": 0.23 }]));
        let f = rig_import_findings("a.glb", &still, &expected);
        assert_eq!(codes(&f), ["godot_anchor_static"]);
        assert_eq!(f[0].severity, Severity::Error);
        assert!(f[0].message.contains("anchor_hand_l") && f[0].message.contains("hand_l"));
    }

    #[test]
    fn a_declared_bone_anchor_must_hang_from_that_bone() {
        let want = vec![("anchor_hand_l".to_string(), "hand_l".to_string())];
        let report = |anchors: serde_json::Value| json!({ "anchors": anchors });
        let hangs = report(json!([{ "name": "anchor_hand_l", "bone": "hand_l", "follow_m": 0.0 }]));
        assert!(bone_anchor_findings("a.glb", &hangs, &want).is_empty());
        for wrong in [json!([]), json!([{ "name": "anchor_hand_l", "bone": "hand_r", "follow_m": 0.0 }])] {
            let f = bone_anchor_findings("a.glb", &report(wrong), &want);
            assert_eq!(codes(&f), ["godot_anchor_bone"]);
            assert!(f[0].message.contains("anchor_hand_l") && f[0].message.contains("hand_l"), "{f:?}");
        }
        assert!(bone_anchor_findings("a.glb", &json!({}), &[]).is_empty());
    }

    #[test]
    fn a_moving_expected_animation_is_clean() {
        let report = json!({
            "skeletons": [{ "bones": 3 }],
            "animations": [{ "name": "idle", "length": 1.0, "moves": true }]
        });
        assert!(rig_import_findings("a.glb", &report, &names(&["idle"])).is_empty());
    }
}

#[cfg(test)]
mod link_tests {
    use super::*;

    const LINKED: &str = include_str!("../tests/fixtures/godot/linked.glb.import");

    fn one(name: &str, path: &str) -> BTreeMap<String, Option<String>> {
        BTreeMap::from([(name.to_string(), Some(path.to_string()))])
    }

    #[test]
    fn a_name_without_path_loses_its_link() {
        let out = link_materials(LINKED, &BTreeMap::from([("post/wood".to_string(), None)])).unwrap();
        assert!(!out.contains("post/wood"));
        assert!(out.contains("gltf/naming_version=2"));
    }

    #[test]
    fn relink_replaces_path_and_drops_fallback() {
        let out = link_materials(LINKED, &one("post/wood", "res://materials/oak.tres")).unwrap();
        assert!(out.contains("res://materials/oak.tres"));
        assert!(!out.contains("red.tres"));
        assert!(!out.contains("fallback_path"));
        assert!(out.contains("gltf/naming_version=2\n"));
        assert!(out.contains("[deps]\n\nsource_file=\"res://built/t.glb\""));
    }

    #[test]
    fn adding_a_name_keeps_the_others() {
        let out = link_materials(LINKED, &one("post/iron", "res://materials/iron.tres")).unwrap();
        assert!(out.contains("res://materials/iron.tres"));
        assert!(out.contains("\"post/wood\""));
        assert!(out.contains("fallback_path"));
    }

    #[test]
    fn empty_subresources_gets_the_entry() {
        let text = "[params]\n\n_subresources={}\ngltf/naming_version=2\n";
        let out = link_materials(text, &one("a/b", "res://m/x.tres")).unwrap();
        assert!(out.contains("\"use_external/path\": \"res://m/x.tres\""));
        assert!(out.contains("\"use_external/enabled\": true"));
        assert!(out.ends_with("}\ngltf/naming_version=2\n"));
    }

    #[test]
    fn missing_subresources_is_an_error() {
        let err = link_materials("[params]\n\nfoo=1\n", &one("a", "res://x.tres")).unwrap_err();
        assert!(err.starts_with("el .import no tiene la forma esperada"));
    }

    #[test]
    fn material_path_fills_the_key() {
        assert_eq!(material_path("res://materials/{key}.tres", "oak"), "res://materials/oak.tres");
    }
}
