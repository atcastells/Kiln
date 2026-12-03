//! The pieces of a modular character (K019): a body with a rig and a face,
//! a rigid hair and a skinned top, each its own asset.
//! Needs Blender and Godot on the PATH: `cargo test -p kiln-cli -- --ignored colonist`.
mod common;

use common::{TempDir, temp_project};
use std::path::{Path, PathBuf};
use std::process::Command;

const COLONIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/rig_colonist.py");

/// The examples project with the test colonist as kit `colonist`.
fn project(extra: &[&str]) -> TempDir {
    let p = temp_project("");
    let kit = p.path().join("godot/kits/colonist");
    std::fs::create_dir_all(&kit).unwrap();
    std::fs::copy(p.path().join("godot/kits/harbor/LICENSE.md"), kit.join("LICENSE.md")).unwrap();
    let out = Command::new("blender")
        .args(["--background", "--factory-startup", "--python", COLONIST, "--"])
        .arg(&kit)
        .args(extra)
        .output()
        .expect("blender");
    assert!(kit.join("top.blend").exists(), "{}", String::from_utf8_lossy(&out.stderr));
    p
}

fn kiln(project: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kiln"))
        .args(args)
        .arg("--project")
        .arg(project)
        .output()
        .expect("kiln")
}

/// The GLB Kiln exported from each piece of the kit, by key.
fn piece_glbs(project: &Path) -> Vec<(String, PathBuf)> {
    let out = kiln(project, &["godot"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = kiln(project, &["index"]);
    let cat: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    cat["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["key"].as_str().unwrap().starts_with("colonist/"))
        .map(|p| (p["key"].as_str().unwrap().to_string(), project.join(p["preview"].as_str().unwrap())))
        .collect()
}

/// The JSON chunk of a GLB.
fn gltf(glb: &Path) -> serde_json::Value {
    let b = std::fs::read(glb).unwrap();
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&b[20..20 + n]).unwrap()
}

#[test]
#[ignore]
fn pieces_keep_rig_and_face() {
    let p = project(&[]);
    let glbs = piece_glbs(p.path());
    let get = |k: &str| glbs.iter().find(|(key, _)| key == k).map(|(_, g)| g.clone()).expect(k);

    let body = kiln_core::glb::structure(&get("colonist/body")).unwrap();
    assert_eq!(body.skins.len(), 1);
    assert_eq!(body.skins[0].joints.len(), 9, "{:?}", body.skins);
    let mut clips: Vec<&str> = body.animations.iter().map(|a| a.name.as_str()).collect();
    clips.sort();
    assert_eq!(clips, ["idle", "walk"]);
    let g = gltf(&get("colonist/body"));
    assert_eq!(g["images"].as_array().map(Vec::len), Some(1), "the face atlas");
    assert_eq!(g["samplers"][0]["magFilter"], 9728, "nearest: {}", g["samplers"]);

    let top = kiln_core::glb::structure(&get("colonist/top")).unwrap();
    assert_eq!(top.skins.len(), 1);
    assert_eq!(top.skins[0].joints.len(), 9);
    assert!(top.animations.is_empty());

    let hair = kiln_core::glb::structure(&get("colonist/hair")).unwrap();
    assert!(hair.skins.is_empty());
}

const FRAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/piece_frame.gd");

/// The three specs of the colonist: the body with a hand anchor, and two pieces on it.
fn specs(project: &Path) {
    let toml = project.join("kiln.toml");
    let cfg = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, format!("{cfg}\n[anchors.hand]\nfits = [\"grip\"]\n[anchors.grip]\n")).unwrap();
    let write = |id: &str, text: &str| std::fs::write(project.join(format!("specs/{id}.toml")), text).unwrap();
    write(
        "colonist_body",
        "[asset]\nid = \"colonist_body\"\nname = \"Cuerpo\"\nasked = \"k019\"\nstatus = \"layout\"\n\
         animations = [\"idle\", \"walk\"]\n\n[[anchors]]\nid = \"hand_l\"\nclass = \"hand\"\n\
         at = [0.305, 0.55, 0]\nbone = \"hand_l\"\n\n[[parts]]\nid = \"body\"\nwhat = \"cuerpo\"\n\
         count = 1\nsize_m = [0.71, 1.5, 0.32]\nsource = { kind = \"reuse\", from = \"colonist/body\" }\nat = [[0, 0, 0]]\n",
    );
    for (id, slot, extra) in [("colonist_hair", "hair", "bone = \"head\"\n"), ("colonist_top", "top", "")] {
        let piece = id.trim_start_matches("colonist_");
        write(
            id,
            &format!(
                "[asset]\nid = \"{id}\"\nname = \"{slot}\"\nasked = \"k019\"\nstatus = \"layout\"\n\n\
                 [piece]\nslot = \"{slot}\"\non = [\"colonist_body\"]\n{extra}\n[[parts]]\nid = \"{piece}\"\n\
                 what = \"{slot}\"\ncount = 1\nsize_m = [0.4, 0.4, 0.4]\n\
                 source = {{ kind = \"reuse\", from = \"colonist/{piece}\" }}\nat = [[0, 0, 0]]\n"
            ),
        );
    }
}

fn build(project: &Path, id: &str) -> PathBuf {
    let out = kiln(project, &["build", "--asset", id]);
    assert!(out.status.success(), "{id}: {}", String::from_utf8_lossy(&out.stderr));
    project.join(format!("kiln/build/{id}/{id}.glb"))
}

/// What `piece_frame.gd` says of a source GLB and its built one.
fn frame(a: &Path, b: &Path) -> serde_json::Value {
    let dir = common::empty_dir();
    let d = dir.path();
    std::fs::write(d.join("project.godot"), "config_version=5\n").unwrap();
    std::fs::copy(a, d.join("a.glb")).unwrap();
    std::fs::copy(b, d.join("b.glb")).unwrap();
    let godot = |args: &[&str]| Command::new("godot").args(["--headless", "--path"]).arg(d).args(args).output().expect("godot");
    godot(&["--import"]);
    let out = godot(&["--script", FRAME, "--", "res://a.glb", "res://b.glb", "out.json"]);
    let text = std::fs::read_to_string(d.join("out.json"))
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
    serde_json::from_str(&text).unwrap()
}

#[test]
#[ignore]
fn pieces_keep_the_body_frame() {
    let p = project(&[]);
    let glbs = piece_glbs(p.path());
    let src = |k: &str| glbs.iter().find(|(key, _)| key == k).map(|(_, g)| g.clone()).expect(k);
    specs(p.path());
    let body = build(p.path(), "colonist_body");
    for (id, key) in [("colonist_hair", "colonist/hair"), ("colonist_top", "colonist/top")] {
        let f = frame(&src(key), &build(p.path(), id));
        assert!(f["delta_m"].as_f64().unwrap() < 0.001, "{id}: {f}");
    }
    let f = frame(&src("colonist/body"), &body);
    let hand = &f["anchors"]["anchor_hand_l"];
    assert_eq!(hand["parent_class"], "BoneAttachment3D", "{f}");
    assert!(hand["follow_m"].as_f64().unwrap() < 0.001, "{f}");
}

/// `verify` of a piece, with its report.
fn verify(project: &Path, id: &str) -> (bool, String) {
    let out = kiln(project, &["verify", "--asset", id]);
    let report = std::fs::read_to_string(project.join(format!("kiln/build/{id}/validation.json"))).unwrap_or_default();
    (out.status.success(), format!("{}\n{report}", String::from_utf8_lossy(&out.stderr)))
}

#[test]
#[ignore]
fn verify_rejects_a_piece_that_does_not_fit() {
    let good = project(&[]);
    piece_glbs(good.path());
    specs(good.path());
    for id in ["colonist_body", "colonist_hair", "colonist_top"] {
        build(good.path(), id);
    }
    for id in ["colonist_body", "colonist_hair", "colonist_top"] {
        let (ok, text) = verify(good.path(), id);
        assert!(ok, "{id}: {text}");
    }

    let bad = project(&["shifted"]);
    piece_glbs(bad.path());
    specs(bad.path());
    build(bad.path(), "colonist_body");
    build(bad.path(), "colonist_top");
    let (ok, text) = verify(bad.path(), "colonist_top");
    assert!(!ok, "{text}");
    assert!(text.contains("piece_fit") && text.contains("torso") && text.contains("colonist_body"), "{text}");
}
