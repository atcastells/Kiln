//! A batch builds, verifies and publishes several assets in one run: a piece
//! the others are made of is built once, one that fails does not stop the
//! rest, and the outcome is one line per asset.
//! Needs Blender and Godot on the PATH: `cargo test -p kiln-cli -- --ignored batch`.
mod common;

use common::temp_project;
use std::process::Command;

#[test]
#[ignore]
fn a_batch_keeps_going_past_a_failure_and_builds_a_shared_piece_once() {
    let p = temp_project("");
    let toml = p.read("kiln.toml") + "\n[publish]\ndir = \"godot/assets\"\n";
    std::fs::write(p.path().join("kiln.toml"), toml).unwrap();
    std::fs::write(
        p.path().join("godot/project.godot"),
        "config_version=5\n\n[application]\n\nconfig/name=\"kiln-test\"\n",
    )
    .unwrap();
    // a character combination is checked, never built: it fails on purpose
    std::fs::write(
        p.path().join("specs/broken.toml"),
        "[asset]\nid = \"broken\"\nname = \"roto\"\nlevel = \"character\"\nchildren = [\"hoist\"]\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kiln"))
        .args(["batch", "--assets", "cargo_*,hoist,broken", "--jobs", "2", "--project"])
        .arg(p.path())
        .output()
        .expect("kiln batch");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    let line = |id: &str| stdout.lines().find(|l| l.starts_with(&format!("{id} "))).unwrap_or_default();
    assert!(line("broken").contains("build") && line("broken").contains("falla"), "{stdout}");
    for id in ["cargo_quay", "hoist"] {
        assert!(line(id).contains("publish") && line(id).ends_with("ok"), "{stdout}\n{stderr}");
        assert!(p.exists(&format!("godot/assets/{id}/asset.json")), "{id} published");
    }
    assert_eq!(stderr.matches("Montando en Blender").count(), 2, "hoist once: {stderr}");
    assert_eq!(stderr.matches("Godot importa lo publicado").count(), 1, "{stderr}");
}
