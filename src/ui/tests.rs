//! Headless UI tests driven by egui_kittest.

use std::fs;
use std::path::Path;

use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

use super::SyspadApp;

fn harness(dir: &Path) -> Harness<'static, SyspadApp> {
    let dir = dir.to_path_buf();
    let mut h = Harness::new_eframe(move |_| SyspadApp::new(dir));
    h.run();
    h
}

fn type_text(h: &mut Harness<'_, SyspadApp>, text: &str) {
    h.event(Event::Text(text.into()));
    h.run();
}

fn press(h: &mut Harness<'_, SyspadApp>, mods: Modifiers, key: Key) {
    h.key_press_modifiers(mods, key);
    h.run();
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<_> = fs::read_dir(dir)
        .map(|r| r.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    v.sort();
    v
}

#[test]
fn ctrl_s_saves_typed_text_as_unknown() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let files = names(tmp.path());
    assert_eq!(files.len(), 1);
    assert!(files[0].ends_with("-unknown.md"));
    assert_eq!(fs::read_to_string(tmp.path().join(&files[0])).unwrap(), "df -h");
}

#[test]
fn picker_down_and_enter_picks_match() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261130_090000-infra-backup.md"), "old").unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::L);
    type_text(&mut h, "ba");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().picker.input, "infra-backup");
}

#[test]
fn new_project_name_is_used_on_save() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "uptime");
    press(&mut h, Modifiers::COMMAND, Key::L);
    type_text(&mut h, "New Proj");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(names(tmp.path())[0].ends_with("-new-proj.md"));
}

#[test]
fn ctrl_n_on_dirty_note_asks_and_cancel_keeps_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "keep me");
    press(&mut h, Modifiers::COMMAND, Key::N);
    h.get_by_label("Unsaved changes");
    h.get_by_label("Cancel").click();
    h.run();
    assert_eq!(h.state().session.text, "keep me");
    assert!(h.query_by_label("Unsaved changes").is_none());
}

#[test]
fn unwritable_folder_shows_error_and_keeps_text() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("notes");
    fs::write(&file, "x").unwrap();
    let mut h = harness(&file);
    type_text(&mut h, "important");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with("Can't save to"), "{status}");
    assert!(status.contains(&file.display().to_string()));
    assert_eq!(h.state().session.text, "important");
}
