//! Headless UI tests driven by egui_kittest.

use std::fs;
use std::path::Path;

use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;

use super::SyspadApp;

fn harness(dir: &Path) -> Harness<'static, SyspadApp> {
    let dir = dir.to_path_buf();
    // Same size as the real window. Images decode on a background thread, which asks for repaints;
    // on a slow machine that takes more than the default four steps.
    let mut h = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).with_max_steps(20).build_eframe(move |_| SyspadApp::new(dir));
    // Most tests are about every note, whatever today's date is.
    h.state_mut().sidebar.period = crate::query::Period::All;
    // Many tests open days of the tree. The list by day is what a user sees first.
    h.state_mut().sidebar.browse_tree = true;
    h.run();
    h
}

/// Like `harness`, at the Recent period as on 2026-12-15: notes from 2026-11-01 on.
fn harness_recent(dir: &Path) -> Harness<'static, SyspadApp> {
    let mut h = harness(dir);
    h.state_mut().sidebar.period = crate::query::Period::recent(chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
    h.run();
    h
}

/// Shows a view of the left panel through its dropdown.
fn pick_view(h: &mut Harness<'_, SyspadApp>, name: &str) {
    h.get_by_role_and_label(Role::ComboBox, "View").click();
    h.run();
    h.get_by_label(name).click();
    h.run();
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
fn ctrl_w_after_failed_save_asks_and_cancel_keeps_text() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("notes");
    fs::write(&file, "x").unwrap();
    let mut h = harness(&file);
    type_text(&mut h, "keep me");
    press(&mut h, Modifiers::COMMAND, Key::W);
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

fn seed(dir: &Path) {
    fs::write(dir.join("20261201_090000-infra.md"), "Disk full on db01").unwrap();
    fs::write(dir.join("20261201_100000-ops.md"), "Rotate logs").unwrap();
    fs::write(dir.join("20261204_080000-infra.md"), "Kernel update").unwrap();
}

/// Shows the notes of 2026-12-01, newest first.
fn at_dec_2026(h: &mut Harness<'_, SyspadApp>) {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    h.state_mut().sidebar.period = crate::query::Period::Day(day);
    h.run();
}

#[test]
fn calendar_lists_notes_of_selected_day() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Disk full on db01");
    h.get_by_label_contains("Rotate logs");
    assert!(h.query_by_label_contains("Kernel update").is_none());
    h.get_by_label("4").click();
    h.run();
    h.get_by_label_contains("Kernel update");
    assert!(h.query_by_label_contains("Rotate logs").is_none());
}

#[test]
fn calendar_filter_narrows_day_list() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("ops".into());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs");
    assert!(h.query_by_label_contains("Disk full").is_none());
}

#[test]
fn projects_tab_lists_project_notes() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("infra".into());
    h.run();
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    h.get_by_label_contains("Kernel update");
    h.get_by_label_contains("Disk full on db01");
    assert!(h.query_by_label_contains("Rotate logs").is_none());
}

#[test]
fn clicking_a_row_opens_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    assert_eq!(h.state().session.text, "Rotate logs");
    assert_eq!(h.state().picker.input, "ops");
}

#[test]
fn changing_project_of_opened_note_renames_file() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    h.state_mut().picker.input = "infra".into();
    press(&mut h, Modifiers::COMMAND, Key::S);
    let files = names(tmp.path());
    assert!(files.contains(&"20261201_100000-infra.md".to_string()));
    assert!(!files.contains(&"20261201_100000-ops.md".to_string()));
}

#[test]
fn system_theme_follows_omarchy_live() {
    use crate::settings::Theme;
    let tmp = tempfile::tempdir().unwrap();
    let colours = tmp.path().join("colors.toml");
    fs::write(&colours, "background = \"#1a1b26\"\nforeground = \"#a9b1d6\"\n").unwrap();
    let mut h = harness(tmp.path());
    let editor = |h: &Harness<'_, SyspadApp>| h.ctx.global_style().visuals.extreme_bg_color.to_array()[..3].to_vec();
    h.state_mut().desktop.files = vec![colours.clone()];
    let ctx = h.ctx.clone();
    h.state_mut().reload_colours(&ctx);
    h.run();
    assert_eq!(editor(&h), [0x1a, 0x1b, 0x26]);
    // A light theme replaces it while the window is open.
    fs::write(&colours, "mode = \"light\"\nbackground = \"#eff1f5\"\nforeground = \"#4c4f69\"\n").unwrap();
    h.state_mut().reload_colours(&ctx);
    h.run();
    assert_eq!(editor(&h), [0xef, 0xf1, 0xf5]);
    // The moment without a file keeps the look.
    fs::remove_file(&colours).unwrap();
    h.state_mut().reload_colours(&ctx);
    h.run();
    assert_eq!(editor(&h), [0xef, 0xf1, 0xf5]);
    // Dark is syspad's own dark.
    h.state_mut().set_theme(Theme::Dark, &ctx);
    h.run();
    assert_eq!(editor(&h), [0x17, 0x18, 0x1a]);
}

#[test]
fn f5_picks_up_new_files() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    fs::write(tmp.path().join("20261201_110000-ops.md"), "Added outside").unwrap();
    h.run();
    assert!(h.query_by_label_contains("Added outside").is_none());
    press(&mut h, Modifiers::NONE, Key::F5);
    h.get_by_label_contains("Added outside");
}

#[test]
fn preview_check_boxes_tick_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().session.text = "# Patch day\n\n- [ ] drain web01\n- [x] snapshot\n".into();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::P);
    let boxes: Vec<_> = h.get_all_by_role(Role::CheckBox).map(|n| n.rect().center()).collect();
    assert_eq!(boxes.len(), 2);
    h.get_all_by_role(Role::CheckBox).next().unwrap().click();
    h.run();
    assert_eq!(h.state().session.text, "# Patch day\n\n- [x] drain web01\n- [x] snapshot\n");
    assert!(h.state().session.is_dirty());
    h.get_all_by_role(Role::CheckBox).nth(1).unwrap().click();
    h.run();
    assert_eq!(h.state().session.text, "# Patch day\n\n- [x] drain web01\n- [ ] snapshot\n");
    h.get_by_label("1/2 done");
    // Ctrl+S saves the ticks.
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(read(tmp.path(), &names(tmp.path())[0]), "# Patch day\n\n- [x] drain web01\n- [ ] snapshot\n");
}

#[test]
fn code_blocks_have_a_copy_button() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().session.text = "Restart:\n\n```bash\nsystemctl restart nginx\njournalctl -u nginx -n 20\n```\n".into();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert_eq!(h.get_all_by_label("Copy").count(), 1);
    h.get_by_label("Copy").click();
    h.step();
    assert_eq!(copied(&h), ["systemctl restart nginx\njournalctl -u nginx -n 20"]);
}

#[test]
fn console_block_copy_takes_only_the_commands() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().session.text = "```console\n$ uptime\n 22:13 up 1:35\n$ free -m\nMem: 15890\n```\n".into();
    h.run();
    assert!(h.query_by_label_contains("done").is_none());
    press(&mut h, Modifiers::COMMAND, Key::P);
    h.get_all_by_label("Copy").last().unwrap().click();
    h.step();
    assert_eq!(copied(&h), ["uptime\nfree -m"]);
}

#[test]
fn ctrl_p_toggles_preview_and_keeps_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text = "# Disk report\n\n## Sizes\n\n- check `df -h`\n\n```bash\ndu -sh /var\n```";
    h.state_mut().session.text = text.into();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(h.state().preview);
    // The tab title, the outline entry and the heading.
    assert_eq!(h.get_all_by_label("Disk report").count(), 3);
    h.get_by_label("check df -h");
    h.get_by_label_contains("du -sh /var");
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(!h.state().preview);
    // The tab title and the outline entry are left.
    assert_eq!(h.get_all_by_label("Disk report").count(), 2);
    assert_eq!(h.state().session.text, text);
}

#[test]
fn preview_button_toggles_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label(super::editor::PREVIEW).click();
    h.run();
    assert!(h.state().preview);
}

#[test]
fn timestamp_is_set_when_typing_starts() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let old = chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap().and_hms_opt(8, 0, 0).unwrap();
    h.state_mut().session.timestamp = old;
    type_text(&mut h, "late note");
    assert!(h.state().session.timestamp > old);
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(!names(tmp.path())[0].starts_with("20200101"));
}

#[test]
fn ctrl_s_uses_highlighted_project() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261130_090000-infra-backup.md"), "old").unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "note");
    press(&mut h, Modifiers::COMMAND, Key::L);
    type_text(&mut h, "ba");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::COMMAND, Key::S);
    let files = names(tmp.path());
    assert_eq!(files.iter().filter(|f| f.ends_with("-infra-backup.md")).count(), 2, "{files:?}");
}

#[test]
fn empty_note_says_nothing_to_save() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "   ");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(h.state().status.as_deref(), Some("Nothing to save: the note is empty"));
}

fn click_nth(h: &mut Harness<'_, SyspadApp>, label: &str, n: usize) {
    h.get_all_by_label(label).nth(n).unwrap().click();
    h.run();
}

/// Stops looking at the notes folder, so a file can go away while its row still shows.
fn no_watch(h: &mut Harness<'_, SyspadApp>) {
    h.state_mut().next_watch = f64::INFINITY;
}

/// Opens the menu of a note row and clicks one of its actions.
fn row_menu(h: &mut Harness<'_, SyspadApp>, n: usize, action: &str) {
    click_nth(h, "•••", n);
    h.get_by_label(action).click();
    h.run();
}

#[test]
fn new_icon_starts_new_note() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    h.get_by_label("➕").click();
    h.run();
    assert_eq!(h.state().session.meta, None);
    assert_eq!(h.state().session.text, "");
}

#[test]
fn edit_action_opens_note_and_leaves_preview() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().preview = true;
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Edit");
    assert_eq!(h.state().session.text, "Rotate logs");
    assert!(!h.state().preview);
}

#[test]
fn delete_action_moves_to_trash_after_confirm() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label_contains("20261201_100000-ops.md to the trash?");
    assert!(tmp.path().join("20261201_100000-ops.md").exists());
    h.get_by_label("Move to trash").click();
    h.run();
    assert!(!tmp.path().join("20261201_100000-ops.md").exists());
    assert!(tmp.path().join(".trash/20261201_100000-ops.md").exists());
    assert!(h.query_by_label_contains("Rotate logs").is_none());
    assert_eq!(h.state().status.as_deref(), Some("Moved 20261201_100000-ops.md to the trash"));
}

#[test]
fn delete_cancel_keeps_file() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(tmp.path().join("20261201_100000-ops.md").exists());
    assert!(h.query_by_label_contains("to the trash?").is_none());
}

#[test]
fn deleting_open_dirty_note_resets_editor_after_confirm() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    h.state_mut().session.text.push_str(" changed");
    h.run();
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label_contains("Unsaved changes to this note will be lost.");
    assert_eq!(h.state().session.text, "Rotate logs changed");
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(h.state().session.text, "");
    assert_eq!(h.state().session.meta, None);
}

#[test]
fn delete_of_missing_file_shows_error() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    no_watch(&mut h);
    at_dec_2026(&mut h);
    fs::remove_file(tmp.path().join("20261201_100000-ops.md")).unwrap();
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with("Can't move"), "{status}");
    assert!(h.query_by_label_contains("Rotate logs").is_none());
}

#[test]
fn icon_glyphs_are_in_fonts() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let font = eframe::egui::FontId::proportional(14.0);
    use egui_phosphor::regular as ph;
    let views = [ph::LIST, ph::NOTE, ph::BOOKMARK_SIMPLE, ph::STACK, ph::PAPERCLIP, ph::IMAGE];
    let bar = [ph::CARET_RIGHT, ph::CARET_DOWN, ph::FLOPPY_DISK, ph::EYE, ph::MAGNIFYING_GLASS, ph::TERMINAL_WINDOW, ph::TAG, ph::LIST_BULLETS];
    for icon in ["➕", "✏", "🗑", "★", "•", "×"].into_iter().chain(views).chain(bar) {
        assert!(h.ctx.fonts_mut(|f| f.has_glyphs(&font, icon)), "missing glyph {icon}");
    }
}

#[test]
fn edit_action_on_another_note_keeps_the_emptied_one() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Disk full on db01").click();
    h.run();
    // An emptied note is never saved; it stays in its tab while another one opens.
    h.state_mut().session.text.clear();
    h.state_mut().preview = true;
    h.run();
    row_menu(&mut h, 0, "Edit");
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert!(!h.state().preview);
    assert_eq!(h.state().tabs.len(), 2);
    assert!(h.state().unsaved_tabs()[0]);
}

#[test]
fn edit_action_on_open_dirty_note_just_leaves_preview() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    h.state_mut().session.text.push_str(" changed");
    h.state_mut().preview = true;
    h.run();
    row_menu(&mut h, 0, "Edit");
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert!(!h.state().preview);
    assert_eq!(h.state().session.text, "Rotate logs changed");
}

#[test]
fn projects_period_filters_and_steps() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    fs::write(tmp.path().join("20251201_090000-infra.md"), "Last year").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("infra".into());
    h.run();
    // Older days start closed.
    open_day(&mut h, "2025-12-01");
    h.get_by_label_contains("Last year");
    // The pointer leaves the list: over the calendar that appears below, a hovered day makes its grid bounce.
    h.hover_at(eframe::egui::pos2(900.0, 600.0));
    h.state_mut().sidebar.period = crate::query::Period::Month(2026, 12);
    h.run();
    h.get_by_label("December 2026");
    h.get_by_label("2 notes");
    assert!(h.query_by_label_contains("Last year").is_none());
    h.get_by_label(">").click();
    h.run();
    h.get_by_label("January 2027");
    h.get_by_label("No notes");
}

#[test]
fn choosing_week_starts_at_this_week() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.get_all_by_label("Period:").last().unwrap().click();
    h.run();
    h.get_by_label("Week").click();
    h.run();
    let today = chrono::Local::now().date_naive();
    assert_eq!(h.state().sidebar.period, crate::query::Period::week_of(today));
}

#[test]
fn project_without_notes_is_unselected() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("ops".into());
    h.run();
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(h.state().sidebar.project, None);
}

fn search_for(h: &mut Harness<'_, SyspadApp>, q: &str) {
    press(h, Modifiers::COMMAND, Key::F);
    type_text(h, q);
}

#[test]
fn ctrl_f_opens_search_and_finds_note() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "rotate");
    h.get_by_label_contains("Rotate logs");
    h.get_by_label("1 note");
    assert!(h.query_by_label_contains("Disk full").is_none());
}

#[test]
fn search_project_filter_narrows_results() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    fs::write(tmp.path().join("20261202_090000-ops.md"), "Kernel update on proxy").unwrap();
    let mut h = harness(tmp.path());
    search_for(&mut h, "kernel");
    h.get_by_label("2 notes");
    h.state_mut().sidebar.project = Some("ops".into());
    h.run();
    h.get_by_label("1 note");
    h.get_by_label_contains("Kernel update on proxy");
}

#[test]
fn clicking_a_search_result_opens_it() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "db01");
    h.get_by_label_contains("Disk full on db01").click();
    h.run();
    assert_eq!(h.state().session.text, "Disk full on db01");
}

#[test]
fn saved_note_is_found_at_once() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "first line\nsecret token rotation");
    press(&mut h, Modifiers::COMMAND, Key::S);
    search_for(&mut h, "token");
    h.get_by_label_contains("secret token rotation");
}

#[test]
fn stale_search_project_is_cleared() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "rotate");
    h.state_mut().sidebar.project = Some("ops".into());
    h.run();
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(h.state().sidebar.project, None);
}

#[test]
fn ctrl_f_selects_old_query() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "rotate");
    search_for(&mut h, "kernel");
    assert_eq!(h.state().sidebar.query, "kernel");
}

#[test]
fn search_project_filter_has_plain_label() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "rotate");
    assert!(h.query_by_label("search project").is_none());
}

#[test]
fn sidebar_is_at_most_a_third_of_the_window() {
    let tmp = tempfile::tempdir().unwrap();
    let long = "x".repeat(400);
    fs::write(tmp.path().join("20261201_090000-infra.md"), &long).unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("infra".into());
    h.run();
    let width = h.ctx.content_rect().width();
    let row = h.get_by_label_contains("xxxx").rect();
    assert!(row.right() <= width / 3.0 + 1.0, "row ends at {} of {width}", row.right());
    h.state_mut().sidebar.period = crate::query::Period::Week(2026, 53);
    h.run();
    let next = h.get_all_by_label(">").last().unwrap().rect();
    assert!(next.right() <= width / 3.0 + 1.0, "period row ends at {} of {width}", next.right());
    let label = h.get_by_label_contains("Week 53").rect();
    assert!(label.right() <= width / 3.0 + 1.0, "period label ends at {} of {width}", label.right());
}

/// Opens this note in the preview, from a project of one note.
fn note_in_preview(tmp: &Path, md: &str) -> Harness<'static, SyspadApp> {
    fs::write(tmp.join("20261201_090000-infra.md"), md).unwrap();
    let mut h = harness(tmp);
    h.state_mut().sidebar.project = Some("infra".into());
    h.run();
    h.get_by_label_contains("Disk full").click();
    h.run();
    // A note opens in the preview.
    assert!(h.state().preview);
    h
}

/// Drags from the start of the last label that starts with `from` to the end of the last label that ends with `to`.
fn select_in_preview(h: &mut Harness<'_, SyspadApp>, from: &str, to: &str) -> eframe::egui::Pos2 {
    let label = |h: &Harness<'_, SyspadApp>, f: &dyn Fn(&str) -> bool| {
        h.query_all_by_role(eframe::egui::accesskit::Role::Label)
            .filter(|n| n.accesskit_node().value().or(n.accesskit_node().label()).is_some_and(|s| f(&s)))
            .last()
            .unwrap()
            .rect()
    };
    let start = label(h, &|s| s.starts_with(from));
    let end = label(h, &|s| s.ends_with(to));
    let a = start.left_top() + eframe::egui::vec2(1.0, start.height() / 2.0);
    let b = end.right_bottom() - eframe::egui::vec2(1.0, end.height() / 4.0);
    h.drag_at(a);
    h.run();
    h.hover_at(b);
    h.run();
    h.drop_at(b);
    h.run();
    b
}

/// Selects preview text by dragging from one label to another, then copies it.
fn copy_in_preview(h: &mut Harness<'_, SyspadApp>, from: &str, to: &str) -> Vec<String> {
    select_in_preview(h, from, to);
    h.event(Event::Copy);
    h.step();
    copied(h)
}

/// A note with a link, glued markup, a list, code and a table.
const MIXED: &str = "# Disk full\n\nSee [runbook](https://example.org/rb) for **db**01 (`/var`).\n\n- one\n- `two`\n\n```bash\ndf -h\ndu -sh /var\n```\n\n| Host | Disk |\n|---|---|\n| db01 | 90% |\n\nDone.";

/// What a copy of all of `MIXED` gives: the shown text, line by line, with a blank line between blocks.
const MIXED_PLAIN: &str = "Disk full\n\nSee runbook for db01 (/var).\n\n• one\n• two\n\ndf -h\ndu -sh /var\n\nHost Disk\ndb01 90%\n\nDone.";

#[test]
fn copy_in_preview_gives_plain_lines() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = note_in_preview(tmp.path(), MIXED);
    assert_eq!(copy_in_preview(&mut h, "Disk full", "Done."), [MIXED_PLAIN]);
}

#[test]
fn copy_of_words_in_the_preview_is_exact() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = note_in_preview(tmp.path(), "# Disk full\n\nRun df -h on db01.\n\nRun df -h on db02.");
    // Only the words selected, from the second paragraph, not the first that holds the same words.
    let copied = copy_in_preview(&mut h, "Run df -h on db02.", "Run df -h on db02.");
    assert_eq!(copied, ["Run df -h on db02."]);
}

#[test]
fn web_link_in_the_preview_opens_in_the_browser() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = note_in_preview(tmp.path(), MIXED);
    h.get_by_role_and_label(Role::Link, "runbook").click();
    h.step();
    let url = h.output().platform_output.commands.iter().find_map(|c| match c {
        eframe::egui::OutputCommand::OpenUrl(o) => Some(o.url.clone()),
        _ => None,
    });
    assert_eq!(url.as_deref(), Some("https://example.org/rb"));
}

#[test]
fn plain_text_trims_lines_and_ends() {
    use super::preview::plain_text;
    assert_eq!(plain_text("\n\na  \n\nb\t\n\n"), "a\n\nb");
    assert_eq!(plain_text("one\r\ntwo"), "one\ntwo");
    assert_eq!(plain_text(""), "");
}

#[test]
fn about_shows_and_closes() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("About syspad…").click();
    h.run();
    h.get_by_label_contains("editor for system administrators");
    h.get_by_label(&format!("Version {}", env!("CARGO_PKG_VERSION")));
    h.get_by_label("github.com/t00m/syspad");
    h.get_by_label_contains("Tomás Vírseda");
    h.get_by_label_contains("GPL-3.0");
    h.get_by_label("Close").click();
    h.run();
    assert!(h.query_by_label_contains("editor for system administrators").is_none());
}

#[test]
fn copy_from_search_box_is_not_rewritten() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-infra.md"), "See [kernel docs](u)").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("infra".into());
    h.run();
    h.get_by_label_contains("kernel docs").click();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::P);
    search_for(&mut h, "kernel");
    press(&mut h, Modifiers::COMMAND, Key::F);
    h.event(Event::Copy);
    h.step();
    let copied: Vec<_> = h
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            eframe::egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, ["kernel"]);
}

#[test]
fn picker_mouse_click_picks_project() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261130_090000-infra-backup.md"), "old").unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::L);
    type_text(&mut h, "ba");
    let at = h.get_by_label("infra-backup").rect().center();
    h.hover_at(at);
    h.run();
    h.drag_at(at);
    h.run();
    h.drop_at(at);
    h.run();
    assert_eq!(h.state().picker.input, "infra-backup");
}

#[test]
fn view_buttons_are_on_the_right() {
    use super::editor::{METADATA, OUTLINE, TEXT};
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let width = h.ctx.content_rect().width();
    // Preview sits next to Save, on the left.
    for icon in [METADATA, OUTLINE, TEXT] {
        assert!(h.get_by_label(icon).rect().left() > width * 0.7, "{icon}");
    }
    // Help and About are in the ☰ menu.
    assert!(h.query_by_label("?").is_none());
}

fn body_size(h: &Harness<'_, SyspadApp>) -> f32 {
    h.ctx.global_style().text_styles[&eframe::egui::TextStyle::Body].size
}

fn heading_height(h: &Harness<'_, SyspadApp>) -> f32 {
    h.get_all_by_label("Big title").last().unwrap().rect().height()
}

#[test]
fn larger_text_changes_only_the_editor_and_is_restored() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "# Big title");
    press(&mut h, Modifiers::COMMAND, Key::P);
    let (body, heading, help) = (body_size(&h), heading_height(&h), h.get_by_label(super::editor::SAVE).rect().height());
    h.get_by_label(super::editor::TEXT).click();
    h.run();
    for _ in 0..3 {
        h.get_by_label("A+").click();
        h.run();
    }
    assert!(heading_height(&h) > heading);
    assert_eq!(body_size(&h), body);
    assert_eq!(h.get_by_label(super::editor::SAVE).rect().height(), help);
    let conf = fs::read_to_string(crate::settings::path(tmp.path())).unwrap();
    assert!(conf.contains("font_size = 16"), "{conf}");
    let mut h2 = harness(tmp.path());
    type_text(&mut h2, "# Big title");
    press(&mut h2, Modifiers::COMMAND, Key::P);
    assert_eq!(heading_height(&h2), heading_height(&h));
}

#[test]
fn choosing_a_font_family_is_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let hack = eframe::egui::FontDefinitions::default().font_data["Hack"].font.as_ref().as_ref().to_vec();
    h.state_mut().set_system_fonts(crate::fonts::SystemFonts::from_data(vec![hack]));
    h.get_by_label(super::editor::TEXT).click();
    h.run();
    h.get_by_label("Hack").click();
    h.run();
    let conf = fs::read_to_string(crate::settings::path(tmp.path())).unwrap();
    assert!(conf.contains("font_family = Hack"), "{conf}");
    h.get_by_label(super::editor::TEXT).click();
    h.run();
    h.get_by_label("Default font").click();
    h.run();
    let conf = fs::read_to_string(crate::settings::path(tmp.path())).unwrap();
    assert!(conf.contains("font_family = \n"), "{conf}");
}

fn theme(h: &Harness<'_, SyspadApp>) -> eframe::egui::ThemePreference {
    h.ctx.options(|o| o.theme_preference)
}

#[test]
fn theme_from_the_text_menu_is_used_and_saved() {
    use eframe::egui::ThemePreference;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    assert_eq!(theme(&h), ThemePreference::System);
    h.get_by_label(super::editor::TEXT).click();
    h.run();
    h.get_by_label("Dark").click();
    h.run();
    assert_eq!(theme(&h), ThemePreference::Dark);
    assert!(fs::read_to_string(crate::settings::path(tmp.path())).unwrap().contains("theme = dark"));
    h.get_by_label("Light").click();
    h.run();
    assert_eq!(theme(&h), ThemePreference::Light);
}

#[test]
fn saved_theme_is_used_at_start() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(crate::settings::path(tmp.path()), "theme = light\n").unwrap();
    let h = harness(tmp.path());
    assert_eq!(theme(&h), eframe::egui::ThemePreference::Light);
}

/// Text egui was asked to put on the clipboard in the last step.
fn copied(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            eframe::egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

/// Clicks the last widget with this label using the mouse, ending on the release step.
fn click_step(h: &mut Harness<'_, SyspadApp>, label: &str) {
    use eframe::egui::PointerButton;
    let pos = h.get_all_by_label(label).last().unwrap().rect().center();
    h.hover_at(pos);
    h.run();
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    // One step only: egui ignores a click held for too long.
    h.step();
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
}

fn right_click(h: &mut Harness<'_, SyspadApp>, pos: eframe::egui::Pos2) {
    use eframe::egui::PointerButton;
    h.hover_at(pos);
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        h.run();
    }
}

/// Right-clicks the editor, then clicks this item of its menu.
fn editor_menu_step(h: &mut Harness<'_, SyspadApp>, item: &str) {
    let at = h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect().center();
    right_click(h, at);
    click_step(h, item);
}

/// Presses in the editor at height `y`, then holds the button with the pointer at `to`, for `frames` frames.
fn drag_select_to(h: &mut Harness<'_, SyspadApp>, y: f32, to: eframe::egui::Pos2, frames: usize) {
    use eframe::egui::PointerButton;
    let start = eframe::egui::pos2(h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect().left() + 1.0, y);
    h.hover_at(start);
    h.event(Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.hover_at(to);
    for _ in 0..frames {
        h.step();
    }
}

#[test]
fn a_selection_dragged_past_the_editor_scrolls_on() {
    use eframe::egui::PointerButton;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    type_text(&mut h, &text);
    // Ctrl, as a real keyboard sends it: egui wants `ctrl` for the start of the text.
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    h.run();
    // Held still below the editor, over the status bar: the view keeps scrolling and the selection grows.
    let below = eframe::egui::pos2(500.0, h.ctx.content_rect().bottom() - 4.0);
    let top = h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect().top();
    drag_select_to(&mut h, top + 8.0, below, 60);
    assert!(h.ctx.has_requested_repaint(), "frames go on while the button is held");
    h.event(Event::PointerButton { pos: below, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run();
    h.event(Event::Copy);
    h.step();
    let sel = copied(&h).last().cloned().unwrap_or_default();
    assert!(sel.starts_with("line 1") && sel.contains("line 80\n"), "{} lines", sel.lines().count());
    // Released: the view stays where it is.
    let lines = sel.lines().count();
    for _ in 0..30 {
        h.step();
    }
    h.event(Event::Copy);
    h.step();
    assert_eq!(copied(&h).last().map(|c| c.lines().count()), Some(lines));
}

#[test]
fn a_selection_dragged_above_the_editor_scrolls_up() {
    use eframe::egui::PointerButton;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    type_text(&mut h, &text);
    // Ctrl, as a real keyboard sends it: egui wants `ctrl` for the start of the text.
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    // A first drag down to the end of the text.
    let below = eframe::egui::pos2(500.0, h.ctx.content_rect().bottom() - 4.0);
    let top = h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect().top();
    drag_select_to(&mut h, top + 8.0, below, 200);
    h.event(Event::PointerButton { pos: below, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run();
    h.event(Event::Copy);
    h.step();
    assert!(copied(&h).last().is_some_and(|s| s.ends_with("line 300\n")), "the drag stops at the end of the text");
    // Then up from the middle, over the top bar, back to the first line.
    let above = eframe::egui::pos2(500.0, h.ctx.content_rect().top() + 2.0);
    let mid = h.ctx.content_rect().center().y;
    drag_select_to(&mut h, mid, above, 200);
    h.event(Event::PointerButton { pos: above, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run();
    h.event(Event::Copy);
    h.step();
    let sel = copied(&h).last().cloned().unwrap_or_default();
    // The pointer is right of the short first line, so the selection starts at its end.
    assert!(sel.starts_with("\nline 2\n") && sel.lines().count() > 200, "{} lines", sel.lines().count());
}

/// The line the cursor is on, counted from 1, found by typing a mark there and taking it out again.
fn cursor_line(h: &mut Harness<'_, SyspadApp>) -> usize {
    type_text(h, "¤");
    let text = h.state().session.text.clone();
    press(h, Modifiers::NONE, Key::Backspace);
    text[..text.find('¤').unwrap()].matches('\n').count() + 1
}

#[test]
fn page_down_and_page_up_move_the_cursor_one_screen() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    type_text(&mut h, &text);
    // Ctrl, as a real keyboard sends it: egui wants `ctrl` for the start of the text.
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::NONE, Key::PageDown);
    let one = cursor_line(&mut h);
    assert!((15..60).contains(&one), "line {one}");
    // The view moved too: a click in the middle of the window lands more than a screen down.
    let editor = h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect();
    let at = eframe::egui::pos2(editor.left() + 1.0, h.ctx.content_rect().center().y);
    click_at(&mut h, at);
    let clicked = cursor_line(&mut h);
    assert!(clicked > one, "the view still shows the top: line {clicked}");
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    press(&mut h, Modifiers::NONE, Key::PageDown);
    press(&mut h, Modifiers::NONE, Key::PageDown);
    assert_eq!(cursor_line(&mut h), 2 * one - 1, "the same step again");
    press(&mut h, Modifiers::NONE, Key::PageUp);
    assert_eq!(cursor_line(&mut h), one);
    // Past the ends: the first and the last line.
    for _ in 0..3 {
        press(&mut h, Modifiers::NONE, Key::PageUp);
    }
    assert_eq!(cursor_line(&mut h), 1);
    for _ in 0..20 {
        press(&mut h, Modifiers::NONE, Key::PageDown);
    }
    assert_eq!(cursor_line(&mut h), 301);
    assert_eq!(h.state().session.text, text, "nothing typed stays");
}

#[test]
fn shift_page_keys_select_by_screens() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    type_text(&mut h, &text);
    // Ctrl, as a real keyboard sends it: egui wants `ctrl` for the start of the text.
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    // A selection begun with Shift+Down goes on with Shift+Page Down, from the same start.
    press(&mut h, Modifiers::SHIFT, Key::ArrowDown);
    press(&mut h, Modifiers::SHIFT, Key::PageDown);
    press(&mut h, Modifiers::SHIFT, Key::PageDown);
    h.event(Event::Copy);
    h.step();
    let two = copied(&h).last().cloned().unwrap_or_default();
    assert!(two.starts_with("line 1\n") && two.lines().count() > 30, "{} lines", two.lines().count());
    press(&mut h, Modifiers::SHIFT, Key::PageUp);
    h.event(Event::Copy);
    h.step();
    let one = copied(&h).last().cloned().unwrap_or_default();
    assert!(one.starts_with("line 1\n") && one.lines().count() < two.lines().count(), "{} lines", one.lines().count());
    // Page Down without Shift drops the selection.
    press(&mut h, Modifiers::NONE, Key::PageDown);
    h.event(Event::Copy);
    h.step();
    assert!(copied(&h).last().is_none_or(|c| c.len() == text.len()), "no selection: Copy takes the whole note");
}

#[test]
fn copy_without_selection_copies_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "hello world");
    editor_menu_step(&mut h, "Copy");
    assert_eq!(copied(&h), ["hello world"]);
}

#[test]
fn palette_copy_in_preview_copies_markdown_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "See [docs](https://x.org)");
    press(&mut h, Modifiers::COMMAND, Key::P);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
    type_text(&mut h, "Copy");
    h.event(Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.step();
    assert_eq!(copied(&h), ["See [docs](https://x.org)"]);
}

#[test]
fn menu_paste_inserts_clipboard_at_cursor() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "ab");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    editor_menu_step(&mut h, "Paste");
    let asked = h.output().viewport_output.values().any(|v| {
        v.commands.iter().any(|c| matches!(c, eframe::egui::ViewportCommand::RequestPaste))
    });
    assert!(asked);
    // The platform answers a paste request with a Paste event.
    h.event(Event::Paste("X".into()));
    h.run();
    assert_eq!(h.state().session.text, "aXb");
}

#[test]
fn editor_context_menu_copies_selection() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "hello world");
    for _ in 0..5 {
        press(&mut h, Modifiers::SHIFT, Key::ArrowLeft);
    }
    let at = h.get_by_role(eframe::egui::accesskit::Role::MultilineTextInput).rect().center();
    right_click(&mut h, at);
    click_step(&mut h, "Copy");
    assert_eq!(copied(&h), ["world"]);
}

#[test]
fn preview_context_menu_copies_selection_as_plain_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = note_in_preview(tmp.path(), MIXED);
    let b = select_in_preview(&mut h, "Disk full", "Done.");
    right_click(&mut h, b);
    click_step(&mut h, "Copy selection");
    assert_eq!(copied(&h), [MIXED_PLAIN]);
}

#[test]
fn preview_right_click_on_empty_space_keeps_selection() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = note_in_preview(tmp.path(), MIXED);
    let b = select_in_preview(&mut h, "Disk full", "Done.");
    // Well below the text, still inside the preview.
    right_click(&mut h, b + eframe::egui::vec2(0.0, 200.0));
    click_step(&mut h, "Copy selection");
    assert_eq!(copied(&h), [MIXED_PLAIN]);
}

/// Width of the single-line text box in the editor top bar.
fn picker_width(h: &Harness<'_, SyspadApp>) -> f32 {
    // The text box on the row of the Save button.
    let save = h.get_by_label(super::editor::SAVE).rect();
    h.get_all_by_role(eframe::egui::accesskit::Role::TextInput)
        .map(|n| n.rect())
        .find(|r| (r.center().y - save.center().y).abs() < 4.0 && r.right() <= save.left())
        .unwrap()
        .width()
}

#[test]
fn picker_keeps_its_width_while_deleting() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261130_090000-infra-backup.md"), "old").unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::L);
    let mut widths = vec![picker_width(&h)];
    type_text(&mut h, "infra-backup-and-a-very-long-project-name");
    widths.push(picker_width(&h));
    for _ in 0..42 {
        press(&mut h, Modifiers::NONE, Key::Backspace);
        widths.push(picker_width(&h));
    }
    assert!(widths.iter().all(|w| (w - widths[0]).abs() < 0.5), "{widths:?}");
}
#[test]
fn picker_list_rows_share_one_width() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["infra-backup", "ops", "a-really-long-project-name-for-tests"] {
        fs::write(tmp.path().join(format!("20261130_090000-{name}.md")), "old").unwrap();
    }
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::L);
    let rows = |h: &Harness<'_, SyspadApp>| -> Vec<f32> {
        ["infra-backup", "ops", "a-really-long-project-name-for-tests"]
            .iter()
            .filter_map(|n| h.query_by_label(n).map(|x| x.rect().width()))
            .collect()
    };
    let all = rows(&h);
    assert_eq!(all.len(), 3);
    type_text(&mut h, "infra");
    let one = rows(&h);
    assert!(all.iter().chain(&one).all(|w| (w - all[0]).abs() < 0.5), "{all:?} {one:?}");
}

#[test]
fn bookmark_action_adds_note_to_bookmarks_view() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Bookmark");
    assert_eq!(h.get_all_by_label_contains("★").count(), 1);
    pick_view(&mut h, "Bookmarks");
    h.run();
    h.get_by_label_contains("Rotate logs");
    h.get_by_label("1 note");
    assert!(h.query_by_label_contains("Disk full").is_none());
    let mut h2 = harness(tmp.path());
    pick_view(&mut h2, "Bookmarks");
    h2.run();
    h2.get_by_label_contains("Rotate logs");
    row_menu(&mut h2, 0, "Remove bookmark");
    h2.get_by_label("No notes");
}

#[test]
fn bookmark_follows_rename_and_is_dropped_on_delete() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Bookmark");
    h.get_by_label_contains("Rotate logs").click();
    h.run();
    h.state_mut().picker.input = "infra".into();
    press(&mut h, Modifiers::COMMAND, Key::S);
    pick_view(&mut h, "Bookmarks");
    h.run();
    h.get_all_by_label_contains("Rotate logs").next().unwrap();
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    h.get_by_label("No notes");
    let saved = fs::read_to_string(tmp.path().join(crate::bookmarks::FILE_NAME)).unwrap();
    assert!(saved.trim().is_empty(), "{saved}");
}

#[test]
fn clicking_a_calendar_day_moves_the_week() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.period = crate::query::Period::Week(2026, 49);
    h.run();
    h.get_by_label("Week 49, 2026 (Nov 30 to Dec 6)");
    h.get_by_label("9").click();
    h.run();
    assert_eq!(h.state().sidebar.period, crate::query::Period::Week(2026, 50));
}

#[test]
fn day_period_lists_that_day_only() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    h.get_by_label("Tuesday, Dec 1, 2026");
    h.get_by_label("2 notes");
    h.get_by_label(">").click();
    h.run();
    h.get_by_label("Wednesday, Dec 2, 2026");
    h.get_by_label("No notes");
}

#[test]
fn sidebar_labels_sit_left_of_their_widgets() {
    use eframe::egui::accesskit::Role;
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let h = harness(tmp.path());
    let third = h.ctx.content_rect().width() / 3.0;
    let combos: Vec<_> = h.get_all_by_role(Role::ComboBox).map(|n| n.rect()).filter(|r| r.right() < third).collect();
    for label in ["Project:", "Period:"] {
        let l = h.get_all_by_value(label).map(|n| n.rect()).find(|r| r.right() < third).unwrap();
        // The nearest combo on the same row, to the right of the label.
        let combo = combos
            .iter()
            .filter(|c| c.center().y > l.top() && c.center().y < l.bottom() && c.left() >= l.right())
            .min_by(|a, b| a.left().total_cmp(&b.left()));
        assert!(combo.is_some_and(|c| c.left() - l.right() < 20.0), "{label}: {l:?} {combo:?}");
    }
}

#[test]
fn long_lists_draw_only_visible_rows() {
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..2000 {
        let ts = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()
            + chrono::Duration::minutes(i);
        fs::write(tmp.path().join(format!("{}-ops.md", ts.format("%Y%m%d_%H%M%S"))), format!("note {i}")).unwrap();
    }
    let h = harness(tmp.path());
    h.get_by_label("2000 notes");
    let drawn = h.get_all_by_label("•••").count();
    assert!(drawn < 100, "{drawn} rows drawn");
}

/// Answers the unsaved changes dialog. It comes after the toolbar, which has a Save button too.
fn answer(h: &mut Harness<'_, SyspadApp>, choice: &str) {
    h.get_by_label("Unsaved changes");
    h.get_all_by_label(choice).last().unwrap().click();
    h.run();
}

/// Lets time pass, as a user would between two actions.
fn wait(h: &mut Harness<'_, SyspadApp>) {
    for _ in 0..40 {
        h.step();
    }
    let t = h.ctx.input(|i| i.time) + 5.0;
    h.input_mut().time = Some(t);
    h.run();
    h.run();
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap()
}

/// Two notes, `aaa` with ALPHA and `bbb` with BRAVO.
fn two_notes(dir: &Path) {
    fs::write(dir.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    fs::write(dir.join("20261203_100000-bbb.md"), "BRAVO").unwrap();
}

/// Clicks the row of a note. The sidebar comes before the tabs, so the row is the first match.
fn open_note(h: &mut Harness<'_, SyspadApp>, title: &str) {
    h.get_all_by_label_contains(title).next().unwrap().click();
    h.run();
}

/// Opens a note, which shows it in the preview, then switches to the editor to change it.
fn edit_note(h: &mut Harness<'_, SyspadApp>, title: &str) {
    open_note(h, title);
    h.state_mut().preview = false;
    h.run();
}

#[test]
fn typed_text_is_saved_only_on_purpose() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    wait(&mut h);
    assert!(names(tmp.path()).is_empty());
    assert!(h.state().session.is_dirty());
    press(&mut h, Modifiers::COMMAND, Key::S);
    let files = names(tmp.path());
    assert_eq!(files.len(), 1);
    assert_eq!(read(tmp.path(), &files[0]), "df -h");
    // The saved note is listed and found at once, and later text goes to the same file.
    h.get_by_label("1 note");
    type_text(&mut h, " /var");
    wait(&mut h);
    assert_eq!(read(tmp.path(), &files[0]), "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(names(tmp.path()), files);
    assert_eq!(read(tmp.path(), &files[0]).len(), "df -h /var".len());
    search_for(&mut h, "var");
    h.get_by_label("1 note");
}

#[test]
fn blank_note_is_never_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "  ");
    h.state_mut().picker.input = "infra".into();
    wait(&mut h);
    assert!(names(tmp.path()).is_empty());
    assert_eq!(h.state().status, None);
}

#[test]
fn choosing_a_project_renames_the_note_when_saved() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::L);
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "ops");
    press(&mut h, Modifiers::NONE, Key::Enter);
    wait(&mut h);
    assert_eq!(names(tmp.path()), ["20261203_090000-aaa.md", "20261203_100000-bbb.md"]);
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(names(tmp.path()), ["20261203_090000-ops.md", "20261203_100000-bbb.md"]);
}

#[test]
fn half_typed_project_is_not_used() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::L);
    type_text(&mut h, "inf");
    wait(&mut h);
    // Nothing is written, and the picker keeps what was typed.
    assert!(names(tmp.path()).is_empty());
    assert_eq!(h.state().picker.input, "inf");
    type_text(&mut h, "ra");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::S);
    let files = names(tmp.path());
    assert_eq!(files.len(), 1);
    assert!(files[0].ends_with("-infra.md"), "{files:?}");
}

#[test]
fn picker_stays_empty_for_a_note_without_project() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(h.state().picker.input, "");
    assert!(!h.state().session.is_dirty());
}

#[test]
fn opening_another_note_keeps_the_unsaved_one() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    open_note(&mut h, "BRAVO");
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert_eq!(h.state().session.text, "BRAVO");
    assert_eq!(tabs(&h), (vec!["ALPHAx".into(), "BRAVO".into()], 1));
    let unsaved = h.state().unsaved_tabs();
    assert_eq!(unsaved, [true, false]);
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHA");
}

#[test]
fn new_note_and_tab_switch_never_ask() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    template(tmp.path(), "Check.md", "# Check\n");
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    press(&mut h, Modifiers::COMMAND, Key::N);
    // Free style, the first entry of "Choose a template".
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert_eq!(tabs(&h), (vec!["ALPHAx".into(), "New note".into()], 1));
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(h.state().session.text, "ALPHAx");
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert_eq!(tabs(&h).1, 1);
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    pick_view(&mut h, "Templates");
    h.get_by_label("Check").click();
    h.run();
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert!(h.state().session.text.starts_with("# Check"));
    assert!(h.state().unsaved_tabs()[0]);
}

#[test]
fn unsaved_tab_has_a_dot() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    assert!(!h.state().unsaved_tabs()[0]);
    type_text(&mut h, "x");
    assert!(h.state().unsaved_tabs()[0]);
    h.get_by_label("• Not saved");
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "ALPHA");
    assert!(!h.state().unsaved_tabs()[0]);
}

/// True when the tab with this title is drawn with the dot of unsaved text.
fn tab_has_dot(h: &Harness<'_, SyspadApp>, title: &str) -> bool {
    h.output().shapes.iter().any(|c| match &c.shape {
        eframe::egui::Shape::Text(t) => t.galley.job.text == format!("•{title}"),
        _ => false,
    })
}

#[test]
fn an_inactive_unsaved_tab_keeps_its_dot() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    assert!(tab_has_dot(&h, "ALPHAx"), "the active tab");
    open_note(&mut h, "BRAVO");
    assert!(tab_has_dot(&h, "ALPHAx"), "the inactive tab");
    assert!(!tab_has_dot(&h, "BRAVO"));
}

#[test]
fn saved_tab_has_no_dot() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(!h.state().unsaved_tabs()[0]);
    type_text(&mut h, "y");
    press(&mut h, Modifiers::COMMAND, Key::W);
    answer(&mut h, "Discard");
    assert!(h.state().unsaved_tabs().iter().all(|u| !u));
}

#[test]
fn failed_save_keeps_the_tab_red() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("notes");
    fs::write(&file, "x").unwrap();
    let mut h = harness(&file);
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(h.state().status.as_ref().unwrap().contains("Can't save"));
    assert!(h.state().unsaved_tabs()[0]);
}

#[test]
fn unsaved_tab_hover_says_not_saved() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    let tab = h.get_by_role_and_label(Role::Button, "ALPHAx").rect().center();
    h.hover_at(tab);
    h.run();
    h.run();
    h.get_by_label("ALPHAx\n20261203_090000-aaa.md, not saved");
}

#[test]
fn closing_an_unsaved_background_tab_shows_it_and_asks() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    open_note(&mut h, "BRAVO");
    click_nth(&mut h, "×", 0);
    assert_eq!(h.state().active, 0);
    assert_eq!(h.state().session.text, "ALPHAx");
    answer(&mut h, "Discard");
    assert_eq!(tabs(&h), (vec!["BRAVO".into()], 0));
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHA");
}

/// Asks the window to close, as its close button does.
fn quit(h: &mut Harness<'_, SyspadApp>) {
    let id = eframe::egui::ViewportId::ROOT;
    h.input_mut().viewports.entry(id).or_default().events.push(eframe::egui::ViewportEvent::Close);
    h.step();
    h.run();
}

#[test]
fn quitting_asks_for_each_unsaved_tab() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "y");
    press(&mut h, Modifiers::COMMAND, Key::N);
    quit(&mut h);
    assert_eq!(h.state().active, 0);
    answer(&mut h, "Save");
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHAx");
    assert!(!h.state().allow_close);
    assert_eq!(h.state().active, 1);
    answer(&mut h, "Discard");
    assert_eq!(read(tmp.path(), "20261203_100000-bbb.md"), "BRAVO");
    assert!(h.state().allow_close);
    // Cancel stops the quit and leaves both tabs as they are.
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "y");
    quit(&mut h);
    answer(&mut h, "Cancel");
    assert!(!h.state().allow_close);
    assert!(h.query_by_label("Unsaved changes").is_none());
    let unsaved = h.state().unsaved_tabs();
    assert!(unsaved.iter().all(|u| *u));
}

#[test]
fn closing_with_unsaved_text_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    let id = eframe::egui::ViewportId::ROOT;
    h.input_mut().viewports.entry(id).or_default().events.push(eframe::egui::ViewportEvent::Close);
    h.step();
    h.run();
    assert!(names(tmp.path()).is_empty());
    assert_eq!(h.state().session.pending, Some(crate::session::Action::Close));
    h.get_by_label("Unsaved changes");
}

#[test]
fn clicking_the_row_of_the_open_note_keeps_the_text() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    h.state_mut().picker.input = "zzz".into();
    edit_note(&mut h, "ALPHA");
    assert!(!tmp.path().join("20261203_090000-zzz.md").exists());
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHA");
    assert!(h.state().session.text.contains('x'));
    assert!(h.query_by_label("Unsaved changes").is_none());
}

#[test]
fn undo_never_brings_back_another_note() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    wait(&mut h);
    open_note(&mut h, "BRAVO");
    wait(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "BRAVO");
    wait(&mut h);
    assert_eq!(read(tmp.path(), "20261203_100000-bbb.md"), "BRAVO");
}

/// Opens ALPHA, changes it on disk, types and saves.
fn conflict(dir: &Path) -> Harness<'static, SyspadApp> {
    two_notes(dir);
    let mut h = harness(dir);
    open_note(&mut h, "ALPHA");
    fs::write(dir.join("20261203_090000-aaa.md"), "OUTSIDE").unwrap();
    type_text(&mut h, "x");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(read(dir, "20261203_090000-aaa.md"), "OUTSIDE");
    h
}

#[test]
fn outside_change_can_be_overwritten() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = conflict(tmp.path());
    click_nth(&mut h, "Keep my text", 0);
    assert!(read(tmp.path(), "20261203_090000-aaa.md").contains("ALPHA"));
    assert!(h.query_by_label("Keep my text").is_none());
}

#[test]
fn outside_change_can_be_loaded() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = conflict(tmp.path());
    click_nth(&mut h, "Load the file", 0);
    assert_eq!(h.state().session.text, "OUTSIDE");
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "OUTSIDE");
}

#[test]
fn outside_change_can_keep_both() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = conflict(tmp.path());
    click_nth(&mut h, "Keep both", 0);
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "OUTSIDE");
    let files = names(tmp.path());
    assert_eq!(files.len(), 3);
    assert!(files.iter().any(|f| f.ends_with("-aaa.md") && read(tmp.path(), f).contains("ALPHA")));
}

#[test]
fn failed_save_keeps_text_in_its_red_tab() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("notes");
    fs::write(&file, "x").unwrap();
    let mut h = harness(&file);
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(h.state().status.as_ref().unwrap().contains("Can't save"));
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(tabs(&h), (vec!["df -h".into(), "New note".into()], 1));
    assert!(h.state().unsaved_tabs()[0]);
}

#[test]
fn text_is_not_saved_while_typing_goes_on() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    // Each step is a quarter of a second.
    for _ in 0..60 {
        h.event(Event::Text("x".into()));
        h.step();
    }
    assert!(names(tmp.path()).is_empty());
}

/// Titles of the open tabs and the index of the active one.
fn tabs(h: &Harness<'_, SyspadApp>) -> (Vec<String>, usize) {
    (h.state().tab_titles(), h.state().active)
}

#[test]
fn notes_open_in_tabs_and_only_once() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    assert_eq!(tabs(&h).0, ["New note"]);
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    // The empty first tab is reused.
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "BRAVO".into()], 1));
    open_note(&mut h, "ALPHA");
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "BRAVO".into()], 0));
    assert_eq!(h.state().session.text, "ALPHA");
}

#[test]
fn notes_open_in_tabs_are_marked_in_the_list() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    assert!(h.state().open_notes().paths.is_empty());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    let (alpha, bravo) = (tmp.path().join("20261203_090000-aaa.md"), tmp.path().join("20261203_100000-bbb.md"));
    let open = h.state().open_notes();
    assert_eq!(open.paths.into_iter().collect::<Vec<_>>(), [alpha.clone(), bravo.clone()]);
    assert_eq!(open.active, Some(bravo));
    press(&mut h, Modifiers::COMMAND, Key::W);
    let open = h.state().open_notes();
    assert_eq!(open.paths.into_iter().collect::<Vec<_>>(), std::slice::from_ref(&alpha));
    assert_eq!(open.active, Some(alpha));
}

#[test]
fn ctrl_tab_cycles_and_ctrl_w_closes() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "BRAVO".into(), "New note".into()], 2));
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(tabs(&h).1, 0);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::Tab);
    assert_eq!(tabs(&h).1, 2);
    press(&mut h, Modifiers::COMMAND, Key::PageUp);
    assert_eq!(h.state().session.text, "BRAVO");
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "New note".into()], 1));
    press(&mut h, Modifiers::COMMAND, Key::W);
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    type_text(&mut h, "ready");
    assert_eq!(h.state().session.text, "ready");
}

#[test]
fn ctrl_n_does_not_pile_up_empty_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "New note".into()], 1));
}

#[test]
fn tabs_keep_their_own_undo_and_preview() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    wait(&mut h);
    type_text(&mut h, "x");
    wait(&mut h);
    open_note(&mut h, "BRAVO");
    // BRAVO opens in the preview.
    assert!(h.state().preview);
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(!h.state().preview);
    assert_eq!(h.state().session.text, "ALPHAx");
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(h.state().preview);
    assert_eq!(h.state().session.text, "BRAVO");
    wait(&mut h);
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHA");
    assert_eq!(read(tmp.path(), "20261203_100000-bbb.md"), "BRAVO");
}

#[test]
fn switching_tabs_loads_outside_changes() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "OUTSIDE").unwrap();
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(h.state().session.text, "OUTSIDE");
    // A file that is gone keeps its text in the tab.
    fs::remove_file(tmp.path().join("20261203_100000-bbb.md")).unwrap();
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(h.state().session.text, "BRAVO");
    assert!(h.state().status.as_ref().unwrap().contains("is gone"));
}

#[test]
fn opened_note_shows_in_preview() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    assert!(!h.state().preview, "an empty note starts in the editor");
    open_note(&mut h, "ALPHA");
    assert!(h.state().preview);
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(!h.state().preview);
    open_note(&mut h, "BRAVO");
    assert_eq!(h.state().session.text, "BRAVO");
    assert!(h.state().preview, "the new tab took the editor of the last one");
}

#[test]
fn every_way_of_opening_shows_preview() {
    // Quick open.
    let tmp = tempfile::tempdir().unwrap();
    two_changed_notes(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "disk");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "# Disk full\n");
    assert!(h.state().preview, "quick open");
    // A bookmark.
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Bookmark");
    pick_view(&mut h, "Bookmarks");
    open_note(&mut h, "Rotate logs");
    assert_eq!(h.state().session.text, "Rotate logs");
    assert!(h.state().preview, "bookmark");
    // Notes from a later start, as the command line sends them.
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let (mut h, tx) = listening(&notes);
    let out = crate::import::run(&crate::store::NoteStore::new(notes.clone()), super::now(), "", &files);
    let names = out.saved.iter().map(|m| m.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    tx.send(Message::Open { notes: names, reports: vec![] }).unwrap();
    h.run();
    assert_eq!(h.state().tab_titles(), ["a.txt"]);
    assert!(h.state().preview, "later start");
}

#[test]
fn note_without_body_opens_in_editor() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "---\nAuthor: Tomás\n---\n\n  \n").unwrap();
    fs::write(tmp.path().join("20261203_100000-bbb.md"), "").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().preview = true;
    open_note(&mut h, "aaa");
    assert!(h.state().session.text.starts_with("---"));
    assert!(!h.state().preview, "front matter only");
    h.state_mut().preview = true;
    open_note(&mut h, "bbb");
    assert_eq!(h.state().session.text, "");
    assert!(!h.state().preview, "empty file");
}

#[test]
fn new_notes_open_in_editor() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    template(tmp.path(), "Check.md", "# Check {{date}}\n");
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    assert!(h.state().preview);
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.state().session.is_blank());
    assert!(!h.state().preview, "new note");
    open_note(&mut h, "ALPHA");
    pick_view(&mut h, "Templates");
    h.get_by_label("Check").click();
    h.run();
    assert!(h.state().session.text.starts_with("# Check"));
    assert!(!h.state().preview, "template");
    pick_view(&mut h, "Notes");
    open_note(&mut h, "BRAVO");
    assert!(h.state().preview);
    let row = h.state().notes.iter().position(|n| n.path.ends_with("20261203_100000-bbb.md")).unwrap();
    row_menu(&mut h, row, "Duplicate");
    assert!(h.state().status.as_deref().is_some_and(|s| s.starts_with("Duplicated as")));
    assert!(!h.state().preview, "duplicate");
}

#[test]
fn tabs_keep_their_mode() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(!h.state().preview);
    open_note(&mut h, "ALPHA");
    assert_eq!(h.state().session.text, "ALPHA");
    assert!(h.state().preview, "A lost its preview");
    open_note(&mut h, "BRAVO");
    assert!(!h.state().preview, "B lost its editor");
}

#[test]
fn reload_keeps_the_mode() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::P);
    open_note(&mut h, "BRAVO");
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "OUTSIDE").unwrap();
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(h.state().session.text, "OUTSIDE");
    assert!(!h.state().preview, "the reload switched to the preview");
}

#[test]
fn emptied_note_stays_in_its_red_tab_on_switch() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    h.state_mut().session.text.clear();
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(h.query_by_label("Unsaved changes").is_none());
    assert_eq!(tabs(&h).1, 0);
    assert!(h.state().unsaved_tabs()[1]);
    assert_eq!(read(tmp.path(), "20261203_100000-bbb.md"), "BRAVO");
}

#[test]
fn trashing_a_note_closes_its_tab() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    // Rows are newest first, so the second one is ALPHA, in the inactive tab.
    row_menu(&mut h, 1, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(tabs(&h), (vec!["BRAVO".into()], 0));
    assert_eq!(h.state().session.text, "BRAVO");
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    wait(&mut h);
    assert_eq!(names(tmp.path()), [".trash"]);
}

#[test]
fn trash_warns_about_unsaved_background_tab() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    open_note(&mut h, "BRAVO");
    // Rows are newest first, so the second one is ALPHA, in the inactive tab.
    row_menu(&mut h, 1, "Move to trash");
    h.get_by_label("Unsaved changes to this note will be lost.");
    h.get_by_label("Cancel").click();
    h.run();
    // The clean open note gets no warning.
    row_menu(&mut h, 0, "Move to trash");
    assert!(h.query_by_label("Unsaved changes to this note will be lost.").is_none());
}

#[test]
fn closing_an_inactive_tab_with_the_mouse_keeps_the_active_one() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "x");
    click_nth(&mut h, "×", 0);
    assert_eq!(tabs(&h).0.len(), 1);
    assert!(h.state().session.text.contains("BRAVO") && h.state().session.text.contains('x'));
}

#[test]
fn project_filter_starts_with_all_in_uppercase() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    let filter = h.get_by_role_and_label(Role::ComboBox, "Project:");
    assert_eq!(filter.value().as_deref(), Some("All"));
    filter.click();
    h.run();
    h.get_by_label("All");
    assert!(h.query_by_label("all").is_none());
}

/// Two notes; the old one has `needle` far down, twice.
fn long_note(dir: &Path) {
    let filler = "filler line\n".repeat(200);
    let text = format!("LONG\n{filler}the Néedle here\n{filler}needle again\n");
    fs::write(dir.join("20261203_090000-aaa.md"), text).unwrap();
    fs::write(dir.join("20261203_100000-bbb.md"), "SHORT").unwrap();
}

/// Text from the editor cursor on, as far as `n` chars.
fn at_cursor(h: &Harness<'_, SyspadApp>, n: usize) -> String {
    let at = super::editor::cursor(h.state(), &h.ctx);
    h.state().session.text.chars().skip(at).take(n).collect()
}

#[test]
fn search_result_opens_at_the_matching_line() {
    let tmp = tempfile::tempdir().unwrap();
    long_note(tmp.path());
    let mut h = harness(tmp.path());
    search_for(&mut h, "needle");
    // Edit opens the result in the editor, at the match.
    row_menu(&mut h, 0, "Edit");
    assert_eq!(at_cursor(&h, 6), "Néedle");
    // The editor is scrolled down: its top is far above the window.
    let top = h.get_by_role(Role::MultilineTextInput).rect().top();
    assert!((-3500.0..-1500.0).contains(&top), "{top}");
    h.get_by_label("1 of 2");
    // Typing goes to the match and replaces nothing.
    type_text(&mut h, "X");
    assert!(h.state().session.text.contains("the XNéedle here"));
    // Without a search the next note opens at the top, without the bar.
    h.state_mut().sidebar.query.clear();
    h.run();
    open_note(&mut h, "SHORT");
    assert!(!h.state().find.open);
}

#[test]
fn search_result_in_the_open_note_and_in_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    long_note(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "LONG");
    type_text(&mut h, "x");
    search_for(&mut h, "again");
    open_note(&mut h, "needle again");
    assert_eq!(at_cursor(&h, 5), "again");
    open_note(&mut h, "needle again");
    press(&mut h, Modifiers::COMMAND, Key::P);
    open_note(&mut h, "needle again");
    assert!(h.state().preview);
    // The whole note is one paragraph: its end, with the match, is in view.
    let shown = h.get_all_by_label_contains("needle again").any(|n| n.rect().left() > 300.0 && (0.0..700.0).contains(&n.rect().bottom()));
    assert!(shown);
}

#[test]
fn find_bar_steps_through_matches() {
    let tmp = tempfile::tempdir().unwrap();
    long_note(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "LONG");
    press(&mut h, Modifiers::COMMAND, Key::G);
    type_text(&mut h, "needle");
    h.get_by_label("1 of 2");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("2 of 2");
    assert_eq!(at_cursor(&h, 12), "needle again");
    press(&mut h, Modifiers::NONE, Key::F3);
    h.get_by_label("1 of 2");
    press(&mut h, Modifiers::SHIFT, Key::F3);
    h.get_by_label("2 of 2");
    press(&mut h, Modifiers::SHIFT, Key::Enter);
    h.get_by_label("1 of 2");
    type_text(&mut h, "s");
    h.get_by_label("No matches");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!h.state().find.open);
    // The note was never changed by the keys above.
    assert!(!h.state().session.is_dirty());
    type_text(&mut h, "Z");
    assert!(h.state().session.text.contains("Z"));
}

#[test]
fn replace_one_match_then_all() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "TITLE\nweb01 up\nWEB01 down\nweb01 again\n").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::H);
    assert!(h.state().find.replacing);
    type_text(&mut h, "web01");
    h.get_by_label("1 of 3");
    h.state_mut().find.with = "web02".into();
    h.run();
    h.get_by_label("Replace").click();
    h.run();
    // Case does not matter for the match; the new text goes in as typed.
    assert_eq!(h.state().session.text, "TITLE\nweb02 up\nWEB01 down\nweb01 again\n");
    h.get_by_label("1 of 2");
    h.get_by_label("Replace all").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\nweb02 up\nweb02 down\nweb02 again\n");
    assert_eq!(h.state().status.as_deref(), Some("Replaced 2 matches"));
    assert!(h.state().session.is_dirty());
    // Nothing is written until the user saves.
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "TITLE\nweb01 up\nWEB01 down\nweb01 again\n");
}

#[test]
fn replacement_that_holds_the_query_is_not_found_again() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "TITLE\nsid sid\n").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::H);
    type_text(&mut h, "sid");
    h.state_mut().find.with = "sid_old".into();
    h.run();
    h.get_by_label("Replace").click();
    h.run();
    h.get_by_label("Replace").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\nsid_old sid_old\n");
}

#[test]
fn replace_all_runs_of_spaces() {
    let tmp = tempfile::tempdir().unwrap();
    let spaces = " ".repeat(28);
    fs::write(tmp.path().join("20261203_090000-aaa.md"), format!("TITLE\nhost{spaces}db01\nhost db02\n")).unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::H);
    type_text(&mut h, &spaces);
    // Only the run of 28 spaces matches, not the single space.
    h.get_by_label("1 of 1");
    h.state_mut().find.with = ";".into();
    h.run();
    h.get_by_label("Replace all").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\nhost;db01\nhost db02\n");
}

#[test]
fn replace_tabs_and_line_breaks_with_escapes() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "TITLE\na\tb\n\n\n\nc\n").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::H);
    type_text(&mut h, "\\t");
    h.get_by_label("1 of 1");
    h.state_mut().find.with = " | ".into();
    h.run();
    h.get_by_label("Replace all").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\na | b\n\n\n\nc\n");
    // Four line breaks: the first three become two, so three are left.
    h.state_mut().find.query = "\\n\\n\\n".into();
    h.state_mut().find.with = "\\n\\n".into();
    h.run();
    h.get_by_label("Replace all").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\na | b\n\n\nc\n");
}

/// Clicks the regex toggle of the find bar, at the right, or of the notes search, at the left.
fn click_regex(h: &mut Harness<'_, SyspadApp>, in_find: bool) {
    let left = |n: &egui_kittest::Node<'_>| n.rect().left();
    let toggles = h.get_all_by_label(".*");
    let toggle = if in_find { toggles.max_by(|a, b| left(a).total_cmp(&left(b))) } else { toggles.min_by(|a, b| left(a).total_cmp(&left(b))) };
    toggle.unwrap().click();
    h.run();
}

#[test]
fn replace_with_a_regex_and_its_groups() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "TITLE\nroot@db01\nAdmin@web02\nnobody\n").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::H);
    type_text(&mut h, r"^(\w+)@(\w+)$");
    h.get_by_label("No matches");
    click_regex(&mut h, true);
    assert!(h.state().find.regex);
    h.get_by_label("1 of 2");
    h.state_mut().find.with = "$2: $1".into();
    h.run();
    h.get_by_label("Replace all").click();
    h.run();
    assert_eq!(h.state().session.text, "TITLE\ndb01: root\nweb02: Admin\nnobody\n");
}

#[test]
fn find_bar_says_when_a_pattern_is_not_valid() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "TITLE\n(a)\n").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "TITLE");
    press(&mut h, Modifiers::COMMAND, Key::G);
    h.state_mut().find.regex = true;
    type_text(&mut h, "(a");
    h.get_by_label("Invalid pattern");
    // Off again, the same text is plain and found.
    click_regex(&mut h, true);
    h.get_by_label("1 of 1");
}

#[test]
fn notes_search_with_a_regex() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    click_regex(&mut h, false);
    assert!(h.state().sidebar.regex);
    search_for(&mut h, r"db\d+");
    h.get_by_label("1 note");
    h.get_by_label_contains("Disk full on db01");
    type_text(&mut h, "(");
    h.get_by_label("Invalid pattern");
    assert!(h.query_by_label("1 note").is_none());
    press(&mut h, Modifiers::NONE, Key::Backspace);
    // Opening the result goes to the match.
    open_note(&mut h, "Disk full on db01");
    assert!(h.state().find.open);
    assert_eq!(h.state().find.current, Some(13..17));
    assert_eq!(h.state().find.query, "db01");
}

#[test]
fn regex_toggles_are_remembered() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().find.regex = true;
    h.state_mut().sidebar.regex = true;
    h.state_mut().save_layout();
    let dir = tmp.path().to_path_buf();
    let h = Harness::builder().build_eframe(move |_| SyspadApp::new(dir).start(crate::import::Start::Plain));
    assert!(h.state().find.regex && h.state().sidebar.regex);
}

#[test]
fn insert_timestamp_from_the_context_menu() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "é at ");
    wait(&mut h);
    let pos = h.get_by_role(Role::MultilineTextInput).rect().center();
    right_click(&mut h, pos);
    click_step(&mut h, "Insert timestamp");
    h.run();
    let text = h.state().session.text.clone();
    let stamp = text.strip_prefix("é at ").unwrap();
    assert!(chrono::NaiveDateTime::parse_from_str(stamp, "%Y%m%d %H:%M:%S").is_ok(), "{text}");
    assert_eq!(stamp.len(), 17);
    // The cursor is after the stamp, the note can be saved, and undo takes the stamp back.
    type_text(&mut h, "!");
    assert_eq!(h.state().session.text, format!("{text}!"));
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(read(tmp.path(), &names(tmp.path())[0]), format!("{text}!"));
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "é at ");
}

#[test]
fn redact_secrets_from_the_context_menu() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "db password=hunter2 port=5432");
    wait(&mut h);
    let pos = h.get_by_role(Role::MultilineTextInput).rect().center();
    right_click(&mut h, pos);
    click_step(&mut h, "Redact secrets");
    h.run();
    assert_eq!(h.state().session.text, "db password=[REDACTED] port=5432");
    assert_eq!(h.state().status.as_deref(), Some("1 secret hidden. Check the note, then Ctrl+S saves it"));
    // Nothing is written until the user saves, and undo brings the text back.
    assert!(names(tmp.path()).is_empty());
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "db password=hunter2 port=5432");
    right_click(&mut h, pos);
    click_step(&mut h, "Redact secrets");
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(read(tmp.path(), &names(tmp.path())[0]), "db password=[REDACTED] port=5432");
    // A second time finds nothing.
    right_click(&mut h, pos);
    click_step(&mut h, "Redact secrets");
    h.run();
    assert_eq!(h.state().status.as_deref(), Some("No secrets found"));
}

/// Presses Enter in the command dialog. The command's thread asks for repaints while it runs, so the
/// frames may not settle: `wait_command` waits for the end.
#[cfg(unix)]
fn enter_command(h: &mut Harness<'_, SyspadApp>) {
    h.key_press_modifiers(Modifiers::NONE, Key::Enter);
    let _ = h.try_run();
}

/// Runs frames until the command dialog has a result, for at most ten seconds.
#[cfg(unix)]
fn wait_command(h: &mut Harness<'_, SyspadApp>) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.query_by_label("Insert into note").is_none() {
        assert!(std::time::Instant::now() < end, "the command did not end");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.step();
    }
}

#[cfg(unix)]
#[test]
fn run_a_command_and_insert_its_output() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "Disk check:");
    wait(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::R);
    type_text(&mut h, "echo used 83%; echo warn >&2; exit 3");
    enter_command(&mut h);
    wait_command(&mut h);
    h.get_by_label_contains("Ended after");
    h.get_by_label_contains("exit code 3");
    h.get_by_label("Insert into note").click();
    h.run();
    assert!(h.state().command.is_none());
    let text = h.state().session.text.clone();
    let body = text.strip_prefix("Disk check:\nRan on ").unwrap_or_else(|| panic!("{text}"));
    assert!(body.contains(", exit code 3.\n\n```console\n$ echo used 83%; echo warn >&2; exit 3\nused 83%\n```\n"), "{text}");
    assert!(body.ends_with("\nStandard error:\n\n```\nwarn\n```\n"), "{text}");
    assert!(h.state().session.is_dirty());
    // The dialog opens again with the last command.
    press(&mut h, Modifiers::COMMAND, Key::R);
    assert_eq!(h.state().command.as_ref().unwrap().command, "echo used 83%; echo warn >&2; exit 3");
}

#[cfg(unix)]
#[test]
fn a_code_block_runs_from_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let note = "# Check\n\n```console\n$ echo one\none\n```\n\nAfter.\n\n```yaml\nkey: 1\n```\n";
    let mut h = preview_harness(tmp.path(), note, false);
    // One Run button: the console block has one, the yaml block none. The other Run is the top bar.
    let runs: Vec<_> = h.query_all_by_role_and_label(Role::Button, "Run").map(|n| n.rect().top()).collect();
    assert_eq!(runs.len(), 2, "{runs:?}");
    let low = runs.iter().cloned().fold(f32::MIN, f32::max);
    h.query_all_by_role_and_label(Role::Button, "Run").find(|n| n.rect().top() == low).unwrap().click();
    h.run();
    // The dialog has the command without its prompt and output, and nothing runs yet.
    assert_eq!(h.state().command.as_ref().unwrap().command, "echo one");
    assert!(h.query_by_label("Insert into note").is_none());
    enter_command(&mut h);
    wait_command(&mut h);
    h.get_by_label("Insert into note").click();
    h.run();
    let text = h.state().session.text.clone();
    let (before, after) = text.split_once("```\n\nRan on ").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(before, "# Check\n\n```console\n$ echo one\none\n");
    assert!(after.contains("```console\n$ echo one\none\n```\n\nAfter.\n"), "{text}");
    assert!(h.state().preview);
    assert!(h.state().session.is_dirty());
}

#[cfg(unix)]
#[test]
fn a_running_command_can_be_stopped_and_closing_keeps_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label(super::editor::RUN).click();
    h.run();
    type_text(&mut h, "echo hi; sleep 30");
    // The dialog's Run button, not the one of the top bar.
    h.get_all_by_label("Run").last().unwrap().click();
    h.step();
    h.step();
    h.get_by_label("Stop").click();
    wait_command(&mut h);
    h.get_by_label_contains("stopped");
    h.get_by_label("Close").click();
    h.run();
    assert!(h.state().command.is_none());
    assert_eq!(h.state().session.text, "");
}

#[cfg(unix)]
#[test]
fn inserted_output_can_hide_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::R);
    type_text(&mut h, "echo DB_PASSWORD=hunter2");
    enter_command(&mut h);
    wait_command(&mut h);
    h.get_by_label("Hide secrets").click();
    h.run();
    h.get_by_label("Insert into note").click();
    h.run();
    let text = h.state().session.text.clone();
    assert!(text.contains("DB_PASSWORD=[REDACTED]") && !text.contains("hunter2"), "{text}");
}

fn template(dir: &Path, name: &str, text: &str) {
    fs::create_dir_all(dir.join("resources/templates")).unwrap();
    fs::write(dir.join("resources/templates").join(name), text).unwrap();
}

#[test]
fn template_placeholders_are_filled_in_the_new_note() {
    let tmp = tempfile::tempdir().unwrap();
    template(tmp.path(), "Check.md", "# {{hostname}} on {{date}}\n{{ ansible_var }}\n");
    let mut h = harness(tmp.path());
    pick_view(&mut h, "Templates");
    h.run();
    h.get_by_label("Check").click();
    h.run();
    let vars = crate::templates::Vars::here(super::now());
    let want = format!("# {} on {}\n{{{{ ansible_var }}}}\n", vars.host, vars.now.format("%Y-%m-%d"));
    assert_eq!(h.state().session.text, want);
    // The template file keeps its placeholders.
    assert_eq!(read(tmp.path(), "resources/templates/Check.md"), "# {{hostname}} on {{date}}\n{{ ansible_var }}\n");
}

#[test]
fn template_fills_a_new_note_only() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    template(tmp.path(), "Problem.md", "# Incident\n");
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    pick_view(&mut h, "Templates");
    h.run();
    h.get_by_label("Problem").click();
    h.run();
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "Incident".into()], 1));
    // An untouched template is not a note yet, and picking again uses the same tab.
    wait(&mut h);
    h.get_by_label("Problem").click();
    h.run();
    assert_eq!(tabs(&h).0.len(), 2);
    assert_eq!(names(tmp.path()).len(), 3);
    type_text(&mut h, "db01");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let new = names(tmp.path()).into_iter().find(|n| n.ends_with("-unknown.md")).unwrap();
    assert_eq!(read(tmp.path(), &new), "# Incident\ndb01");
    assert_eq!(read(tmp.path(), "20261203_090000-aaa.md"), "ALPHA");
    assert_eq!(read(tmp.path(), "resources/templates/Problem.md"), "# Incident\n");
}

#[test]
fn templates_are_created_edited_and_trashed() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    pick_view(&mut h, "Templates");
    h.run();
    h.get_by_label("New template").click();
    h.run();
    type_text(&mut h, "Change");
    h.state_mut().template.as_mut().unwrap().text = "one".into();
    h.run();
    h.get_by_label("Save template").click();
    h.run();
    assert_eq!(read(tmp.path(), "resources/templates/Change.md"), "one");
    click_nth(&mut h, "✏", 0);
    h.state_mut().template.as_mut().unwrap().name = "Change 2".into();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(names(&tmp.path().join("resources/templates")), ["Change 2.md"]);
    click_nth(&mut h, "🗑", 0);
    h.get_by_label("Move to trash").click();
    h.run();
    assert!(names(&tmp.path().join("resources/templates")).is_empty());
    assert_eq!(names(&tmp.path().join(".trash")), ["Change 2.md"]);
    h.get_by_label_contains("No templates");
}

#[test]
fn closing_with_an_unsaved_template_waits() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    pick_view(&mut h, "Templates");
    h.run();
    h.get_by_label("New template").click();
    h.run();
    type_text(&mut h, "Change");
    let id = eframe::egui::ViewportId::ROOT;
    h.input_mut().viewports.entry(id).or_default().events.push(eframe::egui::ViewportEvent::Close);
    h.step();
    h.run();
    h.get_by_label_contains("before you close");
    assert_eq!(h.state().template.as_ref().unwrap().name, "Change");
}

/// Opens an entry of the ☰ menu and fills in its path.
fn files_dialog(h: &mut Harness<'_, SyspadApp>, entry: &str, path: &Path) {
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label(entry).click();
    h.run();
    h.state_mut().files.as_mut().unwrap().path = path.display().to_string();
    h.run();
}

#[test]
fn backup_holds_the_saved_notes_and_restores_them_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("a"), tmp.path().join("b"));
    fs::create_dir_all(&a).unwrap();
    two_notes(&a);
    let mut h = harness(&a);
    type_text(&mut h, "FRESH");
    press(&mut h, Modifiers::COMMAND, Key::S);
    // Unsaved changes are not in the backup.
    type_text(&mut h, " later");
    // The name gets its extension.
    files_dialog(&mut h, "Back up…", &tmp.path().join("copy"));
    h.get_by_label("Back up").click();
    h.run();
    assert!(h.state().files.is_none(), "{:?}", h.state().status);
    assert!(h.state().status.as_ref().unwrap().contains("Backed up 3 files"));
    let mut h = harness(&b);
    files_dialog(&mut h, "Restore…", &tmp.path().join("copy.zip"));
    h.get_by_label("Restore").click();
    h.run();
    assert_eq!(h.state().status.as_deref(), Some("Restored 3 files"));
    open_note(&mut h, "FRESH");
    assert_eq!(h.state().session.text, "FRESH");
}

#[test]
fn backup_errors_stay_in_the_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    files_dialog(&mut h, "Back up…", Path::new("relative.zip"));
    h.get_by_label("Back up").click();
    h.run();
    h.get_by_label("Give a full path");
    h.get_by_label("Cancel").click();
    h.run();
    files_dialog(&mut h, "Restore…", &tmp.path().join("missing.zip"));
    h.get_by_label("Restore").click();
    h.run();
    h.get_by_label_contains("Can't restore");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.state().files.is_none());
}

#[test]
fn folder_change_asks_for_each_unsaved_tab() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("notes"), tmp.path().join("b"));
    for d in [&a, &b] {
        fs::create_dir_all(d).unwrap();
    }
    two_notes(&a);
    let mut h = harness(&a);
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    open_note(&mut h, "BRAVO");
    assert_eq!(tabs(&h), (vec!["ALPHAx".into(), "BRAVO".into()], 1));
    h.state_mut().folders = Some(crate::folder::FolderConfig::portable(tmp.path().to_path_buf(), None));
    h.run();
    files_dialog(&mut h, "Notes folder…", &b);
    h.get_by_label("Use this folder").click();
    h.run();
    assert_eq!(h.state().active, 0);
    answer(&mut h, "Cancel");
    assert_eq!(h.state().store.dir(), a.as_path());
    assert_eq!(tabs(&h).0, ["ALPHAx", "BRAVO"]);
    assert!(h.state().unsaved_tabs()[0]);
}

#[test]
fn another_notes_folder_is_used_and_remembered() {
    use crate::folder::FolderConfig;
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("notes"), tmp.path().join("b"));
    for d in [&a, &b] {
        fs::create_dir_all(d).unwrap();
    }
    two_notes(&a);
    fs::write(b.join("20261203_110000-ccc.md"), "CHARLIE").unwrap();
    let folders = FolderConfig::portable(tmp.path().to_path_buf(), None);
    let mut h = harness(&a);
    h.state_mut().folders = Some(folders.clone());
    edit_note(&mut h, "ALPHA");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "x");
    files_dialog(&mut h, "Notes folder…", &b);
    h.get_by_label("Use this folder").click();
    h.run();
    answer(&mut h, "Save");
    // Another folder starts at Recent; these notes may be older.
    assert!(matches!(h.state().sidebar.period, crate::query::Period::Recent(_)));
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.run();
    // The open note was saved where it belongs, and nothing of the old folder is left.
    assert!(read(&a, "20261203_100000-bbb.md").contains('x'));
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    assert_eq!(folders.load(), Some(b.clone()));
    edit_note(&mut h, "CHARLIE");
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "CHARLIE");
    type_text(&mut h, "y");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(read(&b, "20261203_110000-ccc.md").contains('y'));
    // The old folder keeps its notes and the layout it was left with.
    assert_eq!(names(&a), [crate::layout::FILE_NAME, "20261203_090000-aaa.md", "20261203_100000-bbb.md"]);
    assert!(read(&a, crate::layout::FILE_NAME).contains("tab = 20261203_100000-bbb.md\n"));
}

#[test]
fn missing_notes_folder_is_reported() {
    use crate::folder::FolderConfig;
    let tmp = tempfile::tempdir().unwrap();
    let folders = FolderConfig::portable(tmp.path().to_path_buf(), None);
    let app = SyspadApp::with_folders(tmp.path().join("usb"), folders.clone());
    assert!(app.status.unwrap().contains("does not exist yet"));
    assert!(!tmp.path().join("usb").exists());
    let app = SyspadApp::with_folders(folders.default_dir(), folders);
    assert_eq!(app.status, None);
    assert_eq!(app.templates.len(), crate::templates::DEFAULTS.len());
}

#[test]
fn another_folder_gets_the_default_templates_once() {
    let tmp = tempfile::tempdir().unwrap();
    let (one, two) = (tmp.path().join("one"), tmp.path().join("two"));
    fs::create_dir_all(&one).unwrap();
    fs::create_dir_all(two.join(crate::templates::DIR_NAME)).unwrap();
    let mut app = SyspadApp::new(tmp.path().to_path_buf());
    assert!(app.templates.is_empty());
    app.use_folder(one.clone());
    assert_eq!(app.templates.first().map(String::as_str), Some("Change"));
    app.use_folder(two);
    assert!(app.templates.is_empty());
}

#[test]
fn missing_folder_gets_the_default_templates_on_first_save() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("usb");
    let mut h = harness(&dir);
    assert!(h.state().templates.is_empty());
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(h.state().templates.len(), crate::templates::DEFAULTS.len());
}

/// Clicks the row of a note with modifier keys held.
fn click_row(h: &mut Harness<'_, SyspadApp>, title: &str, modifiers: Modifiers) {
    h.get_all_by_label_contains(title).next().unwrap().click_modifiers(modifiers);
    h.run();
}

/// File names of the selected notes.
fn selected(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    h.state().sidebar.selection.paths.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
}

const DISK: &str = "20261201_090000-infra.md";
const LOGS: &str = "20261201_100000-ops.md";
const KERNEL: &str = "20261204_080000-infra.md";

#[test]
fn row_menu_holds_all_actions() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    let actions = ["Open", "Edit", "Duplicate", "Bookmark", "Export…", "Move to trash"];
    for a in actions {
        assert!(h.query_by_label(a).is_none(), "{a} is outside the menu");
    }
    click_nth(&mut h, "•••", 1);
    for a in actions {
        h.get_by_label(a);
    }
    h.get_by_label("Open").click();
    h.run();
    assert_eq!(h.state().session.text, "Rotate logs");
    assert!(h.query_by_label("Export…").is_none());
    // A right click on the row opens the same menu.
    let pos = h.get_all_by_label_contains("Kernel update").next().unwrap().rect().center();
    right_click(&mut h, pos);
    for a in actions {
        h.get_by_label(a);
    }
    click_step(&mut h, "Bookmark");
    h.run();
    assert_eq!(read(tmp.path(), ".bookmarks"), format!("{KERNEL}\n"));
}

#[test]
fn open_menu_stays_with_its_note() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    click_nth(&mut h, "•••", 1);
    // A newer note moves all rows down while the menu is open.
    fs::write(tmp.path().join("20261205_080000-new.md"), "Newest").unwrap();
    h.state_mut().rescan();
    h.run();
    h.get_by_label("Move to trash").click();
    h.run();
    h.get_by_label_contains(&format!("{LOGS} to the trash?"));
}

#[test]
fn ctrl_and_shift_click_select_rows() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    click_row(&mut h, "Kernel update", Modifiers::COMMAND);
    click_row(&mut h, "Disk full", Modifiers::COMMAND);
    assert_eq!(selected(&h), [DISK, KERNEL]);
    h.get_by_label("2 selected");
    // Selecting opens nothing.
    assert_eq!(h.state().session.meta, None);
    click_row(&mut h, "Disk full", Modifiers::COMMAND);
    assert_eq!(selected(&h), [KERNEL]);
    click_row(&mut h, "Kernel update", Modifiers::NONE);
    assert!(selected(&h).is_empty());
    assert_eq!(h.state().session.text, "Kernel update");
    // The range starts at the last row clicked.
    click_row(&mut h, "Disk full", Modifiers::SHIFT);
    assert_eq!(selected(&h), [DISK, LOGS, KERNEL]);
    click_row(&mut h, "Rotate logs", Modifiers::SHIFT);
    assert_eq!(selected(&h), [LOGS, KERNEL]);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(selected(&h).is_empty());
    assert!(h.query_by_label_contains(" selected").is_none());
}

#[test]
fn hidden_notes_leave_the_selection() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    for t in ["Kernel update", "Rotate logs"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    h.state_mut().sidebar.project = Some("ops".into());
    h.run();
    assert_eq!(selected(&h), [LOGS]);
    pick_view(&mut h, "Templates");
    h.run();
    assert!(selected(&h).is_empty());
}

#[test]
fn selection_is_bookmarked_and_trashed_together() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 0, "Bookmark");
    open_note(&mut h, "Rotate logs");
    h.state_mut().sidebar.selection.paths.clear();
    for t in ["Kernel update", "Rotate logs"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    // One is marked already: the button marks the rest.
    h.get_by_label("Bookmark").click();
    h.run();
    assert_eq!(read(tmp.path(), ".bookmarks"), format!("{LOGS}\n{KERNEL}\n"));
    h.get_by_label("Remove bookmark").click();
    h.run();
    assert!(read(tmp.path(), ".bookmarks").trim().is_empty());
    h.get_by_label("Move to trash").click();
    h.run();
    h.get_by_label_contains("Move 2 notes to the trash?");
    h.get_by_label(LOGS);
    h.get_by_label(KERNEL);
    h.get_all_by_label("Move to trash").last().unwrap().click();
    h.run();
    assert_eq!(names(&tmp.path().join(".trash")), [LOGS, KERNEL]);
    assert!(tmp.path().join(DISK).exists());
    assert_eq!(h.state().status.as_deref(), Some("Moved 2 notes to the trash"));
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    assert!(selected(&h).is_empty());
}

#[test]
fn trash_goes_on_after_a_missing_file() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    for t in ["Kernel update", "Rotate logs"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    no_watch(&mut h);
    fs::remove_file(tmp.path().join(LOGS)).unwrap();
    h.get_by_label("Move to trash").click();
    h.run();
    h.get_all_by_label("Move to trash").last().unwrap().click();
    h.run();
    assert_eq!(names(&tmp.path().join(".trash")), [KERNEL]);
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with(&format!("Moved 1 note to the trash. Can't move {LOGS}")), "{status}");
}

fn export_to(h: &mut Harness<'_, SyspadApp>, path: &Path) {
    h.state_mut().files.as_mut().unwrap().path = path.display().to_string();
    h.run();
    h.get_by_label("Export").click();
    h.run();
}

#[test]
fn one_note_is_exported_as_markdown() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, out) = (tmp.path().join("notes"), tmp.path().join("copy"));
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    let mut h = harness(&dir);
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 1, "Export…");
    assert_eq!(h.state().files.as_ref().unwrap().path, tmp.path().join(LOGS).display().to_string());
    export_to(&mut h, &out);
    assert!(h.state().files.is_none());
    assert_eq!(read(tmp.path(), "copy.md"), "Rotate logs");
    // A file that exists is replaced only after asking.
    fs::write(tmp.path().join("copy.md"), "mine").unwrap();
    row_menu(&mut h, 1, "Export…");
    export_to(&mut h, &out);
    h.get_by_label(&format!("{} already exists. Replace it?", tmp.path().join("copy.md").display()));
    assert_eq!(read(tmp.path(), "copy.md"), "mine");
    h.get_by_label("Replace").click();
    h.run();
    assert!(h.state().files.is_none());
    assert_eq!(read(tmp.path(), "copy.md"), "Rotate logs");
}

#[test]
fn a_changed_path_is_asked_about_again() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, out) = (tmp.path().join("notes"), tmp.path().join("copy"));
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    fs::write(tmp.path().join("copy.md"), "mine").unwrap();
    fs::write(tmp.path().join("other.md"), "theirs").unwrap();
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 1, "Export…");
    export_to(&mut h, &out);
    h.get_by_label("Replace");
    // Another path: the question was about the first file only.
    h.state_mut().files.as_mut().unwrap().path = tmp.path().join("other").display().to_string();
    h.run();
    assert!(h.query_by_label("Replace").is_none());
    h.get_by_label("Export").click();
    h.run();
    h.get_by_label_contains("other.md already exists");
    assert_eq!((read(tmp.path(), "copy.md"), read(tmp.path(), "other.md")), ("mine".into(), "theirs".into()));
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().files.is_none());
}

#[test]
fn selection_is_exported_as_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, out) = (tmp.path().join("notes"), tmp.path().join("out.mdz"));
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    let mut h = harness(&dir);
    // Notes of 2026-12-01 sit under a day that starts closed.
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Rotate logs");
    for t in ["Rotate logs", "Kernel update"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    h.get_by_label("Export as MDZip…").click();
    h.run();
    // Unsaved changes are not exported, and the files keep their names.
    h.state_mut().session.text.push_str(" now");
    h.state_mut().picker.input = "web".into();
    export_to(&mut h, &out);
    let status = format!("Exported 2 notes and 0 images and attachments to {}", out.display());
    assert_eq!(h.state().status.as_deref(), Some(status.as_str()));
    let rotate = "20261201_100000-ops.md";
    assert_eq!(selected(&h), [rotate, KERNEL]);
    let entries = crate::mdzip::export::tests::entries(&out);
    let text = |name: &str| entries.iter().find(|(n, _)| n == name).map(|(_, b)| String::from_utf8(b.clone()).unwrap());
    assert_eq!(text(rotate).as_deref(), Some("Rotate logs"));
    assert_eq!(text(KERNEL).as_deref(), Some("Kernel update"));
    assert!(text("manifest.json").is_some() && text("index.md").is_some());
}

#[test]
fn selection_offers_mdzip_export() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Rotate logs");
    for t in ["Rotate logs", "Disk full"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    assert_eq!(selected(&h).len(), 2);
    h.get_by_label("Export as MDZip…");
    assert!(h.query_by_label("Export…").is_none(), "the zip export is gone");
    click_nth(&mut h, "•••", 1);
    h.get_by_label("Export…");
    // The menu item, next to the one of the selection bar.
    assert_eq!(h.query_all_by_label("Export as MDZip…").count(), 2);
}

#[test]
fn mdzip_export_adds_the_extension_and_takes_the_title() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Rotate logs");
    for t in ["Rotate logs", "Kernel update"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    h.get_by_label("Export as MDZip…").click();
    h.run();
    let d = h.state().files.as_ref().unwrap();
    assert_eq!(d.title, "syspad notes, 2026-12-01 to 2026-12-04");
    assert!(d.path.ends_with(".mdz") && d.path.contains("syspad-export-"), "{}", d.path);
    h.get_by_label("Title");
    h.state_mut().files.as_mut().unwrap().title = "Ops week".into();
    export_to(&mut h, &tmp.path().join("notes-out"));
    let out = tmp.path().join("notes-out.mdz");
    let manifest = crate::mdzip::archive::open(&out).unwrap().manifest.unwrap();
    assert_eq!(manifest["title"], "Ops week");
    // One note: its title.
    h.state_mut().sidebar.selection.paths.clear();
    h.run();
    row_menu(&mut h, 1, "Export as MDZip…");
    assert_eq!(h.state().files.as_ref().unwrap().title, "Rotate logs");
}

#[test]
fn mdzip_export_reports_links_out_and_missing_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    fs::write(dir.join(LOGS), format!("Rotate logs\n[k]({KERNEL})\n![g](resources/images/gone.png)\n")).unwrap();
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 1, "Export as MDZip…");
    let out = tmp.path().join("one.mdz");
    export_to(&mut h, &out);
    let status = h.state().status.clone().unwrap();
    assert!(status.starts_with(&format!("Exported 1 note and 0 images and attachments to {}", out.display())), "{status}");
    assert!(status.contains("Links to notes that are not in the export: 1."), "{status}");
    assert!(status.contains("Not found, left out: resources/images/gone.png."), "{status}");
}

#[test]
fn mdzip_export_hides_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    fs::write(dir.join(LOGS), "Rotate logs\npassword: hunter22secret\n").unwrap();
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 1, "Export as MDZip…");
    let out = tmp.path().join("one.mdz");
    export_to(&mut h, &out);
    h.get_by_label_contains("Found secrets: 1, in 1 note.");
    assert!(!out.exists(), "nothing is written before the answer");
    h.get_by_label("Export with secrets hidden").click();
    h.run();
    assert!(h.state().files.is_none());
    let entries = crate::mdzip::export::tests::entries(&out);
    let note = String::from_utf8(entries.iter().find(|(n, _)| n == LOGS).unwrap().1.clone()).unwrap();
    assert!(note.contains("[REDACTED]") && !note.contains("hunter22secret"), "{note}");
    assert!(read(&dir, LOGS).contains("hunter22secret"), "the note itself keeps it");
}

#[test]
fn mdzip_export_secrets_cancel() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    fs::write(dir.join(LOGS), "Rotate logs\npassword: hunter22secret\n").unwrap();
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    row_menu(&mut h, 1, "Export as MDZip…");
    let out = tmp.path().join("one.mdz");
    export_to(&mut h, &out);
    h.get_by_label("Export as is");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().files.is_none());
    assert!(!out.exists());
    // As is, the secret goes in.
    row_menu(&mut h, 1, "Export as MDZip…");
    export_to(&mut h, &out);
    h.get_by_label("Export as is").click();
    h.run();
    let entries = crate::mdzip::export::tests::entries(&out);
    assert!(String::from_utf8_lossy(&entries.iter().find(|(n, _)| n == LOGS).unwrap().1).contains("hunter22secret"));
}

/// Imports the files like the command line does, then opens the window with the result.
fn imported(dir: &Path, files: &[std::path::PathBuf]) -> Harness<'static, SyspadApp> {
    use crate::import::{run, Start};
    let out = run(&crate::store::NoteStore::new(dir.to_path_buf()), super::now(), "", files);
    let dir = dir.to_path_buf();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 700.0))
        .build_eframe(move |_| SyspadApp::new(dir).start(Start::Imported(out)));
    h.run();
    h
}

/// A folder with source files, next to an empty notes folder.
fn sources(tmp: &Path, files: &[(&str, &[u8])]) -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
    let (src, notes) = (tmp.join("src"), tmp.join("notes"));
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&notes).unwrap();
    let paths = files
        .iter()
        .map(|(name, bytes)| {
            let path = src.join(name);
            if !name.starts_with("gone") {
                fs::write(&path, bytes).unwrap();
            }
            path
        })
        .collect();
    (notes, paths)
}

#[test]
fn window_opens_when_no_file_imported() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("gone.txt", b"")]);
    let mut h = imported(&notes, &files);
    h.get_by_label("Import");
    h.get_by_label_contains("gone.txt: file not found");
    assert_eq!(h.state().tab_titles(), ["New note"]);
    h.get_by_label("OK").click();
    h.run();
    assert!(h.query_by_label_contains("file not found").is_none());
    assert!(h.state().import_reports.is_empty());
}

#[test]
fn imported_notes_open_as_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one"), ("b.md", b"two")]);
    let h = imported(&notes, &files);
    assert_eq!(h.state().tab_titles(), ["a.txt", "b.md"]);
    assert!(h.query_by_label("Import").is_none());
    assert_eq!(h.state().notes.len(), 2);
}

#[test]
fn last_imported_tab_is_active() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one"), ("b.md", b"two")]);
    let h = imported(&notes, &files);
    assert_eq!(h.state().active, 1);
    assert!(h.state().session.text.ends_with("\n\ntwo"));
    assert!(!h.state().session.is_dirty());
}

#[test]
fn import_dialog_lists_every_report() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"fine"), ("bin.dat", b"\0\x01"), ("gone.txt", b"")]);
    let h = imported(&notes, &files);
    h.get_by_label_contains("bin.dat: binary file, not imported");
    h.get_by_label_contains("gone.txt: file not found");
    assert_eq!(h.state().import_reports.len(), 2);
    assert_eq!(h.state().tab_titles(), ["a.txt"]);
}

/// How many times the fake picker was opened, shared with the test.
type Calls = std::sync::Arc<std::sync::atomic::AtomicUsize>;

fn count(calls: &Calls) -> usize {
    calls.load(std::sync::atomic::Ordering::SeqCst)
}

/// A picker that answers at once with `answer` and counts its calls.
fn fake_picker(app: &mut SyspadApp, answer: Option<Vec<std::path::PathBuf>>) -> Calls {
    let calls = Calls::default();
    let seen = calls.clone();
    app.pick_files = Box::new(move |_| {
        seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(answer.clone()).unwrap();
        rx
    });
    calls
}

/// The window, started the way `syspad -p PROJECT --import` starts it.
fn pick_start(dir: &Path, project: &str, answer: Option<Vec<std::path::PathBuf>>) -> (Harness<'static, SyspadApp>, Calls) {
    let (dir, project) = (dir.to_path_buf(), project.to_string());
    let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
    let shared = slot.clone();
    let mut h = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).build_eframe(move |_| {
        let mut app = SyspadApp::new(dir);
        *shared.lock().unwrap() = Some(fake_picker(&mut app, answer));
        app.start(crate::import::Start::Pick(project))
    });
    h.run();
    let calls = slot.lock().unwrap().take().unwrap();
    (h, calls)
}

fn menu_import(h: &mut Harness<'_, SyspadApp>) {
    h.get_by_label("Menu").click();
    h.run();
    h.get_all_by_label("Import files…").last().unwrap().click();
    h.run();
}

#[test]
fn menu_has_import_files() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label("Menu").click();
    h.run();
    // Also in the empty folder behind the menu.
    assert_eq!(h.get_all_by_label("Import files…").count(), 2);
}

#[test]
fn pick_start_calls_launcher() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, calls) = pick_start(tmp.path(), "infra", None);
    h.run();
    assert_eq!(count(&calls), 1);
    assert!(h.state().import_pick.is_none());
}

#[test]
fn picked_files_are_imported() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one"), ("b.txt", b"two")]);
    let mut h = harness(&notes);
    let calls = fake_picker(h.state_mut(), Some(files));
    menu_import(&mut h);
    assert_eq!(count(&calls), 1);
    let saved = names(&notes);
    assert_eq!(saved.len(), 2);
    assert!(saved.iter().all(|n| n.ends_with("-unknown.md")), "{saved:?}");
    assert_eq!(h.state().tab_titles(), ["a.txt", "b.txt"]);
    assert_eq!(h.state().active, 1);
    assert_eq!(h.state().notes.len(), 2);
}

#[test]
fn picked_files_use_project() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let (h, _) = pick_start(&notes, "infra", Some(files));
    let saved = names(&notes);
    assert_eq!(saved.len(), 1);
    assert!(saved[0].ends_with("-infra.md"), "{saved:?}");
    assert_eq!(h.state().tab_titles(), ["a.txt"]);
}

#[test]
fn picked_import_with_an_unsaved_note_opens_the_imports_beside_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let mut h = harness(&notes);
    type_text(&mut h, "draft");
    fake_picker(h.state_mut(), Some(files));
    menu_import(&mut h);
    assert_eq!(names(&notes).len(), 1);
    assert_eq!(h.state().notes.len(), 1);
    assert_eq!(h.state().tab_titles(), ["draft", "a.txt"]);
    assert!(h.state().unsaved_tabs()[0]);
    assert!(h.state().import_reports.iter().all(|r| !r.contains("not open")));
}

#[test]
fn picked_import_keeps_unsaved_tab() {
    let tmp = tempfile::tempdir().unwrap();
    let (_, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let blocked = tmp.path().join("notes-file");
    fs::write(&blocked, "not a folder").unwrap();
    let mut h = harness(&blocked);
    type_text(&mut h, "draft");
    fake_picker(h.state_mut(), Some(files));
    menu_import(&mut h);
    assert_eq!(h.state().tab_titles(), ["draft"]);
    assert!(h.state().session.is_dirty());
    assert!(h.state().import_reports.iter().all(|r| !r.contains("not open")));
}

#[test]
fn cancelled_picker_creates_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, _) = sources(tmp.path(), &[]);
    let mut h = harness(&notes);
    let calls = fake_picker(h.state_mut(), None);
    menu_import(&mut h);
    assert_eq!(count(&calls), 1);
    assert!(names(&notes).is_empty());
    assert!(h.state().import_pick.is_none());
    assert!(h.state().import_reports.is_empty());
    assert!(!h.state().allow_close);
    assert_eq!(h.state().tab_titles(), ["New note"]);
}

/// Registry state for the file types item, shared with the test.
fn fake_file_types(app: &mut SyspadApp, registered: bool) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    use std::sync::atomic::{AtomicBool, Ordering};
    let state = std::sync::Arc::new(AtomicBool::new(registered));
    let (read, write) = (state.clone(), state.clone());
    app.file_types = Some(super::import::FileTypes {
        registered: Box::new(move || read.load(Ordering::SeqCst)),
        toggle: Box::new(move |add| {
            write.store(add, Ordering::SeqCst);
            Ok(if add { r"registered C:\tools\syspad.exe".into() } else { "unregistered".into() })
        }),
    });
    state
}

#[test]
fn menu_offers_register() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    fake_file_types(h.state_mut(), false);
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("Register file types");
    assert!(h.query_by_label("Unregister file types").is_none());
}

#[test]
fn menu_offers_unregister() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    fake_file_types(h.state_mut(), true);
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("Unregister file types");
    assert!(h.query_by_label("Register file types").is_none());
}

#[test]
fn register_item_shows_result() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let state = fake_file_types(h.state_mut(), false);
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("Register file types").click();
    h.run();
    assert!(state.load(std::sync::atomic::Ordering::SeqCst));
    h.get_by_label("File types");
    h.get_by_label(r"registered C:\tools\syspad.exe");
    h.get_by_label("OK").click();
    h.run();
    assert!(h.state().file_types_result.is_none());
}

#[cfg(not(windows))]
#[test]
fn menu_has_no_register_off_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    assert!(h.state().file_types.is_none());
    h.get_by_label("Menu").click();
    h.run();
    // Also in the empty folder behind the menu.
    assert_eq!(h.get_all_by_label("Import files…").count(), 2);
    assert!(h.query_by_label_contains("file types").is_none());
}

#[test]
fn close_icon_sits_inside_its_tab() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    edit_note(&mut h, "BRAVO");
    for (i, title) in ["ALPHA", "BRAVO"].into_iter().enumerate() {
        let tab = h.get_all_by_label(title).last().unwrap().rect();
        let close = h.get_all_by_label("×").nth(i).unwrap().rect();
        assert!(tab.contains_rect(close), "{title}: tab {tab:?}, close {close:?}");
        assert_eq!(tab.width(), 150.0, "{title}");
    }
}

#[test]
fn preview_shows_a_table_as_a_grid() {
    let tmp = tempfile::tempdir().unwrap();
    let md = "Disks\n\n| Host | Use |\n|---|---|\n| db01 | 90% |\n| web01 | 40% |";
    fs::write(tmp.path().join("20261201_090000-infra.md"), md).unwrap();
    let mut h = harness(tmp.path());
    open_note(&mut h, "Disks");
    // A note opens in the preview.
    assert!(h.state().preview);
    let cell = |h: &Harness<'_, SyspadApp>, text: &str| h.get_by_label(text).rect();
    let (host, use_, db, web) = (cell(&h, "Host"), cell(&h, "Use"), cell(&h, "db01"), cell(&h, "web01"));
    // Cells of a row share a line; rows of a column share a left edge.
    assert_eq!(host.top(), use_.top());
    assert!(use_.left() > host.right());
    assert_eq!(host.left(), db.left());
    assert!(db.top() > host.bottom() && web.top() > db.bottom());
    assert!(h.query_by_label_contains("|").is_none());
}

/// Files of the notes folder with their text.
fn files_and_text(dir: &Path) -> Vec<(String, String)> {
    names(dir).into_iter().filter(|n| n.ends_with(".md")).map(|n| (n.clone(), fs::read_to_string(dir.join(&n)).unwrap())).collect()
}

#[test]
fn duplicate_saves_a_copy_and_opens_it() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    row_menu(&mut h, 0, "Duplicate");
    let files = files_and_text(tmp.path());
    assert_eq!(files.len(), 2);
    let copy = files.iter().find(|(n, _)| n != "20261203_090000-aaa.md").unwrap();
    assert!(copy.0.ends_with("-aaa.md"), "{}", copy.0);
    assert_eq!(copy.1, "ALPHA");
    let open = h.state().session.meta.clone().unwrap();
    assert_eq!(open.path, tmp.path().join(&copy.0));
    assert_eq!(h.state().status.as_deref(), Some(format!("Duplicated as {}", copy.0).as_str()));
    assert_eq!(h.state().notes.len(), 2);
}

#[test]
fn duplicate_of_an_unsaved_note_asks_first() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::End);
    type_text(&mut h, " more");
    row_menu(&mut h, 0, "Duplicate");
    assert_eq!(files_and_text(tmp.path()).len(), 1);
    answer(&mut h, "Save");
    let files = files_and_text(tmp.path());
    assert_eq!(files.len(), 2);
    assert!(files.iter().all(|(_, t)| t == "ALPHA more"), "{files:?}");
    assert_eq!(tabs(&h).0, ["ALPHA more", "ALPHA more"]);
}

#[test]
fn duplicate_of_a_gone_file_reports_it() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("20261203_090000-aaa.md");
    fs::write(&file, "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    no_watch(&mut h);
    fs::remove_file(&file).unwrap();
    row_menu(&mut h, 0, "Duplicate");
    assert!(files_and_text(tmp.path()).is_empty());
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with("Can't duplicate 20261203_090000-aaa.md:"), "{status}");
}

/// Runs frames for a little more than the time between two looks at the notes folder.
fn watch_wait(h: &mut Harness<'_, SyspadApp>) {
    let t = h.ctx.input(|i| i.time) + super::WATCH_EVERY + 0.5;
    h.input_mut().time = Some(t);
    h.run();
    h.run();
}

#[test]
fn a_note_written_by_another_program_shows_up() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    assert_eq!(h.state().notes.len(), 1);
    fs::write(tmp.path().join("20261203_100000-bbb.md"), "BRAVO").unwrap();
    watch_wait(&mut h);
    assert_eq!(h.state().notes.len(), 2);
    h.get_by_label_contains("BRAVO");
    fs::remove_file(tmp.path().join("20261203_090000-aaa.md")).unwrap();
    watch_wait(&mut h);
    assert_eq!(h.state().notes.len(), 1);
    assert!(h.query_by_label_contains("ALPHA").is_none());
}

#[test]
fn the_folder_is_not_read_again_when_nothing_changed() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    let before = h.state().index_gen;
    watch_wait(&mut h);
    watch_wait(&mut h);
    assert_eq!(h.state().index_gen, before);
}

/// Each save changes the folder, so a look at it must not open every note again.
#[cfg(unix)]
#[test]
fn a_new_look_at_the_folder_reads_only_changed_notes() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let old = tmp.path().join("20261203_090000-aaa.md");
    fs::write(&old, "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    // Opening this note now fails, so its title only stays if it is not read again.
    fs::set_permissions(&old, fs::Permissions::from_mode(0o000)).unwrap();
    fs::write(tmp.path().join("20261203_100000-bbb.md"), "BRAVO").unwrap();
    watch_wait(&mut h);
    fs::set_permissions(&old, fs::Permissions::from_mode(0o644)).unwrap();
    let titles: Vec<_> = h.state().notes.iter().map(|n| n.title.clone()).collect();
    assert_eq!(titles, ["ALPHA", "BRAVO"]);
    h.get_by_label_contains("ALPHA");
}

#[test]
fn a_note_changed_by_another_program_gets_its_new_title() {
    let tmp = tempfile::tempdir().unwrap();
    let note = tmp.path().join("20261203_090000-aaa.md");
    fs::write(&note, "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    fs::write(&note, "CHARLIE changed").unwrap();
    // The folder changes too, so it is looked at again.
    fs::write(tmp.path().join("20261203_100000-bbb.md"), "BRAVO").unwrap();
    watch_wait(&mut h);
    let titles: Vec<_> = h.state().notes.iter().map(|n| n.title.clone()).collect();
    assert_eq!(titles, ["CHARLIE changed", "BRAVO"]);
}

/// A window that gets messages from later starts through the returned sender.
fn listening(dir: &Path) -> (Harness<'static, SyspadApp>, std::sync::mpsc::Sender<crate::instance::Message>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let dir = dir.to_path_buf();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 700.0))
        .build_eframe(move |_| SyspadApp::new(dir).listen_to(rx));
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.state_mut().sidebar.browse_tree = true;
    h.run();
    (h, tx)
}

#[test]
fn notes_from_a_later_start_open_as_tabs() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one"), ("b.md", b"two")]);
    let (mut h, tx) = listening(&notes);
    let out = crate::import::run(&crate::store::NoteStore::new(notes.clone()), super::now(), "", &files);
    let names = out.saved.iter().map(|m| m.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    tx.send(Message::Open { notes: names, reports: vec!["/x/gone.txt: file not found".into()] }).unwrap();
    h.run();
    assert_eq!(h.state().tab_titles(), ["a.txt", "b.md"]);
    assert_eq!(h.state().active, 1);
    assert_eq!(h.state().import_reports, ["/x/gone.txt: file not found"]);
}

#[test]
fn notes_from_a_later_start_open_beside_an_unsaved_note() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let (mut h, tx) = listening(&notes);
    let out = crate::import::run(&crate::store::NoteStore::new(notes.clone()), super::now(), "", &files);
    type_text(&mut h, "draft");
    let names = out.saved.iter().map(|m| m.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    tx.send(Message::Open { notes: names, reports: vec![] }).unwrap();
    h.run();
    assert_eq!(h.state().tab_titles(), ["draft", "a.txt"]);
    assert!(h.state().session.text.contains("one"));
    assert!(h.state().import_reports.is_empty());
}

#[test]
fn pick_from_a_later_start_opens_the_picker() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let (notes, files) = sources(tmp.path(), &[("a.txt", b"one")]);
    let (mut h, tx) = listening(&notes);
    let calls = fake_picker(h.state_mut(), Some(files));
    tx.send(Message::Pick("infra".into())).unwrap();
    h.run();
    h.run();
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(names(&notes).iter().any(|n| n.ends_with("-infra.md")), "{:?}", names(&notes));
}

#[test]
fn show_from_a_later_start_changes_nothing() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let (mut h, tx) = listening(tmp.path());
    open_note(&mut h, "ALPHA");
    tx.send(Message::Show).unwrap();
    h.run();
    assert_eq!(tabs(&h), (vec!["ALPHA".into()], 0));
}

#[test]
fn another_notes_folder_takes_the_lock_along() {
    use crate::instance::{claim, Claim, Message};
    let tmp = tempfile::tempdir().unwrap();
    let (locks, one, two) = (tmp.path().join("locks"), tmp.path().join("one"), tmp.path().join("two"));
    fs::create_dir_all(&one).unwrap();
    fs::create_dir_all(&two).unwrap();
    let Claim::First(server) = claim(&locks, &one, &Message::Show) else { panic!("no window yet") };
    let dir = one.clone();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 700.0))
        .build_eframe(move |cc| SyspadApp::new(dir).listen(server, &cc.egui_ctx));
    h.run();
    h.state_mut().use_folder(two.clone());
    h.run();
    assert!(matches!(claim(&locks, &two, &Message::Show), Claim::Sent));
    assert!(matches!(claim(&locks, &one, &Message::Show), Claim::First(_)));
}

#[test]
fn project_and_period_filters_share_one_row() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let h = harness(tmp.path());
    let third = h.ctx.content_rect().width() / 3.0;
    let label = |text: &str| h.get_all_by_value(text).map(|n| n.rect()).find(|r| r.right() < third).unwrap();
    let (project, period) = (label("Project:"), label("Period:"));
    assert!((project.center().y - period.center().y).abs() < 2.0, "{project:?} {period:?}");
    let combo = h.get_by_role_and_label(Role::ComboBox, "Project:").rect();
    // A gap with a separator keeps the two filters apart.
    assert!(period.left() - combo.right() > 8.0, "{combo:?} {period:?}");
}

#[test]
fn period_dropdown_stays_next_to_its_label_at_recent() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let h = harness_recent(tmp.path());
    let project = h.get_by_role_and_label(Role::ComboBox, "Project:").rect();
    let period = h.get_by_role_and_label(Role::ComboBox, "Period:").rect();
    assert!((project.center().y - period.center().y).abs() < 2.0, "{project:?} {period:?}");
    assert!(period.right() <= h.ctx.content_rect().width() / 3.0, "{period:?}");
}

#[test]
fn menu_icon_comes_first_in_the_sidebar() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let menu = h.get_by_label("Menu").rect();
    let notes = h.get_by_role_and_label(Role::ComboBox, "View").rect();
    assert!(menu.right() <= notes.left(), "{menu:?} {notes:?}");
    // The dropdown fills the row but stays inside the panel, a third of the window at most.
    assert!(notes.right() <= h.ctx.content_rect().width() / 3.0, "{notes:?}");
    assert!((menu.center().y - notes.center().y).abs() < 2.0);
}

#[test]
fn new_note_icon_sits_left_of_the_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let third = h.ctx.content_rect().width() / 3.0;
    let new = h.get_by_label("➕").rect();
    let tab = h.get_all_by_label("New note").next().unwrap().rect();
    assert!(new.left() > third.min(300.0) - 1.0, "{new:?}");
    assert!(new.right() <= tab.left(), "{new:?} {tab:?}");
    assert!((new.center().y - tab.center().y).abs() < 3.0, "{new:?} {tab:?}");
}

fn with_headings(h: &mut Harness<'_, SyspadApp>) -> String {
    let filler = "line\n".repeat(80);
    let text = format!("# Alpha\n\n{filler}\n## Beta\n\nend\n");
    h.state_mut().session.text = text.clone();
    h.run();
    text
}

#[test]
fn outline_click_puts_cursor_on_the_heading() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let text = with_headings(&mut h);
    h.get_by_label("Beta").click();
    h.run();
    h.run();
    let want = text[..text.find("## Beta").unwrap()].chars().count();
    let ctx = h.ctx.clone();
    assert_eq!(super::editor::cursor(h.state(), &ctx), want);
    assert_eq!(h.state().goto, None);
}

#[test]
fn outline_works_in_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    with_headings(&mut h);
    h.state_mut().preview = true;
    h.run();
    h.get_all_by_label("Beta").next().unwrap().click();
    h.run();
    h.run();
    assert_eq!(h.state().goto, None);
    assert!(h.state().preview);
}

#[test]
fn outline_toggle_hides_and_shows_the_panel() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    with_headings(&mut h);
    assert!(h.query_by_label("Beta").is_some());
    h.get_by_label(super::editor::OUTLINE).click();
    h.run();
    assert!(h.query_by_label("Beta").is_none());
    assert!(!h.state().settings.outline);
    h.get_by_label(super::editor::OUTLINE).click();
    h.run();
    assert!(h.query_by_label("Beta").is_some());
}

#[test]
fn editor_toolbar_fits_one_line() {
    use super::editor::{FIND, METADATA, OUTLINE, PREVIEW, RUN, SAVE, TEXT};
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let row = h.get_by_label(SAVE).rect().center().y;
    for icon in [PREVIEW, FIND, RUN, OUTLINE, TEXT, METADATA] {
        let y = h.get_by_label(icon).rect().center().y;
        assert!((y - row).abs() < 2.0, "{icon} at {y}, row at {row}");
    }
}

// Git sync.

use crate::git::tests::{repo, with_upstream, TestRepo};

/// A window on the notes of a test repository, with git isolated from the user's config.
fn git_harness(r: &TestRepo) -> Harness<'static, SyspadApp> {
    git_harness_with(r.notes.clone(), r.options())
}

fn git_harness_with(dir: std::path::PathBuf, options: crate::git::Options) -> Harness<'static, SyspadApp> {
    // The git thread asks for repaints while a frame runs; on a slow machine that takes more steps.
    let builder = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).with_max_steps(100);
    let mut h = builder.build_eframe(move |_| {
        let mut app = SyspadApp::new(dir);
        app.git_options = options;
        app
    });
    h.run();
    h
}

/// Runs frames until `done` holds, at most 30 seconds.
fn settle(h: &mut Harness<'_, SyspadApp>, done: impl Fn(&SyspadApp) -> bool) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !done(h.state()) {
        assert!(std::time::Instant::now() < end, "status: {:?}", h.state().status);
        std::thread::sleep(std::time::Duration::from_millis(10));
        // Repaints from the git thread may go on while it works; the loop runs more frames anyway.
        let _ = h.try_run();
    }
}

fn menu_sync(h: &mut Harness<'_, SyspadApp>) {
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("Sync with git…").click();
    // The sync window shows a spinner while git runs.
    let _ = h.try_run();
}

fn status(h: &Harness<'_, SyspadApp>) -> String {
    h.state().status.clone().unwrap_or_default()
}

fn conf(dir: &Path) -> String {
    fs::read_to_string(crate::settings::path(dir)).unwrap_or_default()
}

/// Opens the sync window and waits for its check.
fn sync_window(h: &mut Harness<'_, SyspadApp>) {
    menu_sync(h);
    settle(h, |a| a.sync.window.check.is_some());
    h.run();
}

#[test]
fn spanish_sync_window() {
    let r = repo();
    with_upstream(&r);
    r.git().run(&["remote", "set-url", "origin", "git@example.org:me/notes.git"]).unwrap();
    let mut h = git_harness(&r);
    set_language(&mut h, crate::i18n::Lang::Es);
    let ctx = h.ctx.clone();
    h.state_mut().open_sync_window(&ctx);
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    for text in ["Sincronizar con git", "Servidor: git@example.org:me/notes.git, rama main", "La sincronización está desactivada", "Activar sincronización", "Cerrar"] {
        h.get_by_label(text);
    }
}

fn close_sync_window(h: &mut Harness<'_, SyspadApp>) {
    h.get_by_label("Close").click();
    h.run();
    assert!(!h.state().sync.window.open);
}

#[test]
fn sync_window_shows_server_before_turning_on() {
    let r = repo();
    with_upstream(&r);
    r.git().run(&["remote", "set-url", "origin", "git@example.org:me/notes.git"]).unwrap();
    let mut h = git_harness(&r);
    sync_window(&mut h);
    h.get_by_label_contains("git version");
    h.get_by_label("Server: git@example.org:me/notes.git, branch main");
    h.get_by_label("Sync is off");
    h.get_by_label(super::sync::PRIVATE);
    h.get_by_label("Turn on sync");
    assert!(!h.state().settings.git_sync);
}

#[test]
fn sync_window_close_keeps_it_off() {
    let r = repo();
    with_upstream(&r);
    let mut h = git_harness(&r);
    sync_window(&mut h);
    close_sync_window(&mut h);
    assert!(!h.state().settings.git_sync);
    assert!(!conf(&r.notes).contains("git_sync = true"));
    assert_eq!(commits(&r), "first\n");
}

#[test]
fn sync_on_from_the_window() {
    let r = repo();
    with_upstream(&r);
    let mut h = git_harness(&r);
    sync_window(&mut h);
    h.get_by_label("Turn on sync").click();
    // A spinner turns while git works, so the window has no still frame until it ends.
    settle(&mut h, |a| a.settings.git_sync && !a.sync.starting);
    assert!(conf(&r.notes).contains("git_sync = true"));
    h.get_by_label("Sync is on");
    h.get_by_label("Turn off sync");
    // Setup wrote and committed the repository files.
    settle(&mut h, |_| r.git().run(&["log", "--format=%s"]).unwrap().stdout.contains("syspad: set up sync"));
}

#[test]
fn sync_off_from_the_window() {
    let r = repo();
    with_upstream(&r);
    fs::write(crate::settings::path(&r.notes), "git_sync = true\n").unwrap();
    let mut h = git_harness(&r);
    settle(&mut h, |a| !a.sync.starting);
    assert!(h.state().sync.worker.is_some());
    sync_window(&mut h);
    h.get_by_label("Turn off sync").click();
    h.run();
    assert!(!h.state().settings.git_sync);
    assert!(!h.state().sync_on());
    assert!(conf(&r.notes).contains("git_sync = false"));
    h.get_by_label("Turn on sync");
}

#[test]
fn missing_git_is_explained() {
    let r = repo();
    let options = crate::git::Options { program: "syspad-no-such-git".into(), env: r.options().env };
    let mut h = git_harness_with(r.notes.clone(), options);
    sync_window(&mut h);
    h.get_by_label("git is not installed");
    h.get_by_label("https://git-scm.com/downloads");
    h.get_by_label("Check again").click();
    h.run();
    settle(&mut h, |a| a.sync.window.check.is_some());
    assert!(!h.state().settings.git_sync);
}

#[test]
fn folder_inside_a_repo_is_refused() {
    let r = repo();
    let inner = r.notes.join("journal");
    fs::create_dir(&inner).unwrap();
    let mut h = git_harness_with(inner.clone(), r.options());
    sync_window(&mut h);
    h.get_by_label_contains("is inside the git repository");
    h.get_by_label(super::sync::INSIDE_REPO);
    assert!(h.query_by_label("Connect").is_none());
    h.get_by_label("Check again");
    assert!(!inner.join(".git").exists());
}

#[test]
fn missing_git_at_start() {
    let r = repo();
    fs::write(crate::settings::path(&r.notes), "git_sync = true\n").unwrap();
    let options = crate::git::Options { program: "syspad-no-such-git".into(), env: r.options().env };
    let mut h = git_harness_with(r.notes.clone(), options);
    settle(&mut h, |a| !a.sync.starting);
    assert_eq!(status(&h), "git not found: install git to sync notes");
    assert!(h.state().sync.worker.is_none());
    // The status bar leads to the window that says what to do.
    h.run();
    h.get_by_label("⚠ Not synced").click();
    let _ = h.try_run();
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    h.get_by_label("git is not installed");
}

/// A window on a folder with one note and no repository, and its sync window open.
fn plain_harness(r: &TestRepo) -> (Harness<'static, SyspadApp>, std::path::PathBuf) {
    let dir = crate::git::tests::plain(r);
    let mut h = git_harness_with(dir.clone(), r.options());
    sync_window(&mut h);
    h.get_by_label("The notes folder is not connected to a server yet");
    (h, dir)
}

fn connect(h: &mut Harness<'_, SyspadApp>, url: &str) {
    let w = &mut h.state_mut().sync.window;
    w.url = url.into();
    w.name = "Test".into();
    w.email = "test@example.org".into();
    h.run();
    h.get_by_label("Connect").click();
    let _ = h.try_run();
    settle(h, |a| !a.sync.window.connecting && a.sync.window.check.is_some());
    let _ = h.try_run();
}

#[test]
fn plain_folder_is_connected_from_the_window() {
    let r = repo();
    let server = crate::git::tests::server(&r, "empty.git");
    let (mut h, dir) = plain_harness(&r);
    connect(&mut h, server.to_str().unwrap());
    assert!(h.state().settings.git_sync);
    assert!(conf(&dir).contains("git_sync = true"));
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    h.get_by_label(&format!("Server: {}, branch main", server.display()));
    h.get_by_label("Sync is on");
    let files = r.git_in(&server).run(&["ls-tree", "-r", "--name-only", "main"]).unwrap().stdout;
    assert!(files.contains("20261205_090000-db.md"), "{files}");
}

#[test]
fn connect_from_the_window_brings_the_server_notes() {
    let r = repo();
    let server = with_upstream(&r);
    let (mut h, dir) = plain_harness(&r);
    connect(&mut h, server.to_str().unwrap());
    assert!(dir.join("20261201_090000-infra.md").exists());
    assert!(h.state().notes.iter().any(|n| n.path.ends_with("20261201_090000-infra.md")));
}

#[test]
fn failed_connect_gives_a_hint() {
    let r = repo();
    let (mut h, _) = plain_harness(&r);
    connect(&mut h, r.tmp.path().join("missing.git").to_str().unwrap());
    assert!(!h.state().settings.git_sync);
    assert!(h.state().sync.window.failed.is_some());
    h.get_by_label("Check the address, that the repository exists and that your account can reach it.");
}

#[test]
fn login_errors_get_the_login_hint() {
    let hint = super::sync::hint;
    assert_eq!(hint("git@github.com: Permission denied (publickey).").as_deref(), Some(super::sync::LOGIN));
    assert_eq!(hint("fatal: could not read Username for 'https://github.com': terminal prompts disabled").as_deref(), Some(super::sync::LOGIN));
    assert_eq!(hint("git pull timed out"), None);
}

#[test]
fn connect_holds_back_notes_with_secrets() {
    let r = repo();
    let server = crate::git::tests::server(&r, "empty.git");
    let dir = crate::git::tests::plain(&r);
    fs::write(dir.join("20261205_100000-db.md"), "password=hunter2\n").unwrap();
    let mut h = git_harness_with(dir.clone(), r.options());
    sync_window(&mut h);
    connect(&mut h, server.to_str().unwrap());
    let files = r.git_in(&server).run(&["ls-tree", "-r", "--name-only", "main"]).unwrap().stdout;
    assert!(!files.contains("20261205_100000-db.md"), "{files}");
    // The question comes over the sync window.
    h.get_by_label("Possible secret in 20261205_100000-db.md: not committed");
    h.get_by_label("Keep local").click();
    h.run();
    close_sync_window(&mut h);
}

#[test]
fn new_folder_does_not_take_over_sync() {
    let r = repo();
    with_upstream(&r);
    fs::write(crate::settings::path(&r.notes), "git_sync = true\n").unwrap();
    let mut h = git_harness(&r);
    let other = r.tmp.path().join("elsewhere");
    h.state_mut().use_folder(other.clone());
    h.run();
    assert!(!h.state().settings.git_sync);
    assert!(h.state().sync.worker.is_none());
}

/// A window with sync on, after its start-up check.
fn sync_harness(r: &TestRepo) -> Harness<'static, SyspadApp> {
    fs::write(crate::settings::path(&r.notes), "git_sync = true\n").unwrap();
    let mut h = git_harness(r);
    settle(&mut h, |a| !a.sync.starting && a.sync.worker.is_some());
    h
}

fn commits(r: &TestRepo) -> String {
    r.git().output(&["log", "--format=%s"]).unwrap().stdout
}

/// Runs frames until the last commit has this subject.
fn settle_commit(h: &mut Harness<'_, SyspadApp>, r: &TestRepo, expected: &str) {
    settle(h, |_| commits(r).lines().next() == Some(expected));
}

fn saved_name(h: &Harness<'_, SyspadApp>) -> String {
    h.state().session.meta.as_ref().unwrap().path.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn sync_off_runs_no_git() {
    let r = repo();
    let mut h = git_harness(&r);
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.run();
    assert!(h.state().sync.worker.is_none());
    assert_eq!(commits(&r), "");
}

#[test]
fn git_folder_without_sync_gets_the_default_templates() {
    let r = repo();
    fs::remove_dir(r.notes.join(crate::templates::DIR_NAME)).unwrap();
    let folders = crate::folder::FolderConfig::portable(r.tmp.path().to_path_buf(), None);
    let app = SyspadApp::with_folders(r.notes.clone(), folders);
    assert_eq!(app.templates.len(), crate::templates::DEFAULTS.len());
    assert_eq!(commits(&r), "");
}

#[test]
fn synced_folder_commits_the_default_templates_after_the_first_pull() {
    let r = repo();
    let server = with_upstream(&r);
    fs::remove_dir(r.notes.join(crate::templates::DIR_NAME)).unwrap();
    let mut h = synced_harness(&r);
    settle_commit(&mut h, &r, &crate::git::templates_message());
    assert_eq!(h.state().templates.len(), crate::templates::DEFAULTS.len());
    assert_eq!(crate::git::tests::last_commit(&r.git()).1.len(), crate::templates::DEFAULTS.len());
    sync_now(&mut h);
    settle(&mut h, |a| !a.sync.running && a.sync.syncs == 2);
    let pushed = r.git_in(&server).run(&["ls-tree", "-r", "--name-only", "main"]).unwrap().stdout;
    assert!(pushed.contains("resources/templates/Change.md"), "{pushed}");
}

#[test]
fn synced_folder_moves_old_folders_after_the_first_pull() {
    let r = repo();
    let server = with_upstream(&r);
    push_from_other(&r, &server, ".attachments/a.png", "png");
    push_from_other(&r, &server, "20261213_101010-ops.md", "# Ops\n![a.png](.attachments/a.png)\n");
    let mut h = synced_harness(&r);
    settle_commit(&mut h, &r, &crate::git::resources_message());
    let files = crate::git::tests::last_commit(&r.git()).1;
    assert_eq!(files, [".attachments/a.png", "20261213_101010-ops.md", "resources/images/a.png"]);
    assert_eq!(fs::read_to_string(r.notes.join("20261213_101010-ops.md")).unwrap(), "# Ops\n![a.png](resources/images/a.png)\n");
    assert_eq!(image_names(&h), ["a.png"]);
}

#[test]
fn svg_image_is_checked_for_secrets() {
    let r = repo();
    with_upstream(&r);
    let svg = source_file(r.tmp.path(), "a.svg", "<svg><!-- password=hunter2 --></svg>\n");
    let mut h = synced_harness(&r);
    h.run();
    fake_attachment_picker(h.state_mut(), vec![svg]);
    images_view(&mut h);
    h.get_by_label("+ Add image").click();
    h.run();
    h.get_by_label("Possible secret in a.svg: not committed");
}

#[test]
fn synced_folder_takes_the_templates_of_the_server() {
    let r = repo();
    let server = with_upstream(&r);
    fs::remove_dir(r.notes.join(crate::templates::DIR_NAME)).unwrap();
    push_from_other(&r, &server, "resources/templates/Mine.md", "# Mine\n");
    let mut h = synced_harness(&r);
    h.run();
    assert_eq!(h.state().templates, ["Mine"]);
    assert_eq!(commits(&r).lines().next(), Some("other"));
}

#[test]
fn clean_note_is_checked_and_committed() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let name = saved_name(&h);
    settle_commit(&mut h, &r, &format!("syspad: save {name}"));
    assert_eq!(crate::git::tests::last_commit(&r.git()).1, vec![name]);
}

#[test]
fn project_change_in_the_window_commits_rename() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    h.get_by_label_contains("first").click();
    h.run();
    h.state_mut().picker.input = "web".into();
    press(&mut h, Modifiers::COMMAND, Key::S);
    settle_commit(&mut h, &r, "syspad: rename 20261201_090000-infra.md to 20261201_090000-web.md");
}

#[test]
fn trash_in_the_window_commits_removal() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label("Move to trash").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: delete 20261201_090000-infra.md");
    assert_eq!(r.git().run(&["ls-files"]).unwrap().stdout, ".gitignore\n");
}

#[test]
fn failed_commit_is_shown() {
    let r = repo();
    let git = r.git();
    git.run(&["config", "--unset", "user.name"]).unwrap();
    git.run(&["config", "--unset", "user.email"]).unwrap();
    git.run(&["config", "user.useConfigOnly", "true"]).unwrap();
    let mut h = sync_harness(&r);
    type_text(&mut h, "df -h");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let name = saved_name(&h);
    settle(&mut h, |a| a.status.as_deref().is_some_and(|s| s.starts_with("Not committed")));
    let line = status(&h);
    assert!(line.starts_with(&format!("Not committed {name}: ")), "{line}");
    assert!(line.len() > format!("Not committed {name}: ").len());
    assert_eq!(fs::read_to_string(r.notes.join(&name)).unwrap(), "df -h");
}

#[test]
fn duplicate_is_committed() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Duplicate");
    let copy = saved_name(&h);
    assert_ne!(copy, "20261201_090000-infra.md");
    settle_commit(&mut h, &r, &format!("syspad: save {copy}"));
}

#[test]
fn bookmark_in_the_window_commits_bookmarks() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    row_menu(&mut h, 0, "Bookmark");
    settle_commit(&mut h, &r, "syspad: update .bookmarks");
}

#[test]
fn template_changes_are_committed() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    pick_view(&mut h, "Templates");
    h.run();
    h.get_by_label("New template").click();
    h.run();
    type_text(&mut h, "Change");
    h.state_mut().template.as_mut().unwrap().text = "one".into();
    h.run();
    h.get_by_label("Save template").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: update Change.md");
    assert_eq!(crate::git::tests::last_commit(&r.git()).1, vec!["resources/templates/Change.md".to_string()]);
    click_nth(&mut h, "🗑", 0);
    h.get_by_label("Move to trash").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: delete Change.md");
}

#[test]
fn import_is_committed() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    let file = r.tmp.path().join("report.txt");
    fs::write(&file, "load average").unwrap();
    fake_picker(h.state_mut(), Some(vec![file]));
    h.get_by_label("Menu").click();
    h.run();
    h.get_all_by_label("Import files…").last().unwrap().click();
    h.run();
    settle(&mut h, |_| commits(&r).lines().next().is_some_and(|s| s.starts_with("syspad: save ") && s.ends_with("-unknown.md")));
}

/// Saves a new note with a secret and waits for the prompt. Returns its file name.
fn save_secret(h: &mut Harness<'_, SyspadApp>) -> String {
    type_text(h, "password=hunter2");
    press(h, Modifiers::COMMAND, Key::S);
    let name = saved_name(h);
    h.run();
    h.get_by_label(&format!("Possible secret in {name}: not committed"));
    name
}

fn committed_text(r: &TestRepo, name: &str) -> String {
    r.git().run(&["show", &format!("HEAD:{name}")]).unwrap().stdout
}

#[test]
fn secret_blocks_the_commit() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    save_secret(&mut h);
    for label in ["Redact and commit", "Commit anyway", "Keep local"] {
        h.get_by_label(label);
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.run();
    assert_eq!(commits(&r).lines().next(), Some("first"));
}

#[test]
fn redact_and_commit() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    let name = save_secret(&mut h);
    h.get_by_label("Redact and commit").click();
    h.run();
    settle_commit(&mut h, &r, &format!("syspad: save {name}"));
    assert_eq!(committed_text(&r, &name), "password=[REDACTED]");
    assert_eq!(h.state().session.text, "password=[REDACTED]");
    assert!(!h.state().session.is_dirty());
}

#[test]
fn commit_anyway() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    let name = save_secret(&mut h);
    h.get_by_label("Commit anyway").click();
    h.run();
    settle_commit(&mut h, &r, &format!("syspad: save {name}"));
    assert_eq!(committed_text(&r, &name), "password=hunter2");
}

#[test]
fn keep_local_asks_again() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    let name = save_secret(&mut h);
    h.get_by_label("Keep local").click();
    h.run();
    assert!(h.query_by_label_contains("Possible secret").is_none());
    type_text(&mut h, " more");
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.run();
    h.get_by_label(&format!("Possible secret in {name}: not committed"));
    assert_eq!(commits(&r).lines().next(), Some("first"));
}

/// A second clone of the test server that adds or changes a note and pushes it.
fn push_from_other(r: &TestRepo, server: &Path, file: &str, text: &str) {
    let other = r.tmp.path().join("other");
    if !other.exists() {
        crate::git::tests::clone(r, server, "other");
    }
    let git = r.git_in(&other);
    git.run(&["pull", "-q"]).unwrap();
    fs::create_dir_all(other.join(file).parent().unwrap()).unwrap();
    fs::write(other.join(file), text).unwrap();
    git.run(&["add", "-A"]).unwrap();
    git.run(&["commit", "-q", "-m", "other"]).unwrap();
    git.run(&["push", "-q"]).unwrap();
}

/// A window with sync on, after its first sync.
fn synced_harness(r: &TestRepo) -> Harness<'static, SyspadApp> {
    let mut h = sync_harness(r);
    settle(&mut h, |a| a.sync.last.is_some() && !a.sync.running);
    h
}

/// Clicks Sync now in the sync window and closes it.
fn sync_now(h: &mut Harness<'_, SyspadApp>) {
    sync_window(h);
    h.get_by_label("Sync now").click();
    h.step();
    close_sync_window(h);
}

#[test]
fn sync_triggers() {
    let r = repo();
    let server = with_upstream(&r);
    // At start.
    let mut h = synced_harness(&r);
    assert_eq!(h.state().sync.syncs, 1);
    // The button of the sync window.
    push_from_other(&r, &server, "20261202_090000-web.md", "one");
    sync_now(&mut h);
    settle(&mut h, |a| !a.sync.running && a.sync.syncs == 2);
    assert!(r.notes.join("20261202_090000-web.md").exists());
    assert!(h.state().notes.iter().any(|n| n.path.ends_with("20261202_090000-web.md")));
    // The timer.
    push_from_other(&r, &server, "20261203_090000-web.md", "two");
    h.state_mut().sync.next_sync = 0.0;
    h.run();
    settle(&mut h, |a| !a.sync.running && a.sync.syncs == 3);
    assert!(r.notes.join("20261203_090000-web.md").exists());
    assert!(h.state().sync.next_sync > 4.0 * 60.0);
}

#[test]
fn one_sync_at_a_time_in_the_window() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    sync_window(&mut h);
    h.get_by_label("Sync now").click();
    h.step();
    assert!(h.state().sync.running);
    h.state_mut().start_sync(1e9);
    close_sync_window(&mut h);
    settle(&mut h, |a| !a.sync.running);
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.run();
    assert_eq!(h.state().sync.syncs, 2);
}

#[test]
fn pull_under_unsaved_text_asks() {
    let r = repo();
    let server = with_upstream(&r);
    let mut h = synced_harness(&r);
    at_dec_2026(&mut h);
    h.get_by_label_contains("first").click();
    h.run();
    h.state_mut().session.text = "first\nmine".into();
    h.run();
    push_from_other(&r, &server, "20261201_090000-infra.md", "theirs\n");
    // The question comes over the sync window, which stays open.
    sync_window(&mut h);
    h.get_by_label("Sync now").click();
    h.step();
    settle(&mut h, |a| !a.sync.running && a.sync.syncs == 2);
    h.run();
    h.get_by_label("The file was changed outside syspad");
    assert_eq!(h.state().session.text, "first\nmine");
}

#[test]
fn pull_reloads_the_open_note() {
    let r = repo();
    let server = with_upstream(&r);
    let mut h = synced_harness(&r);
    at_dec_2026(&mut h);
    h.get_by_label_contains("first").click();
    h.run();
    push_from_other(&r, &server, "20261201_090000-infra.md", "theirs\n");
    sync_now(&mut h);
    settle(&mut h, |a| !a.sync.running && a.sync.syncs == 2);
    assert_eq!(h.state().session.text, "theirs\n");
    assert!(!h.state().conflict);
}

#[test]
fn status_shows_last_sync() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap().and_hms_opt(10, 42, 0).unwrap();
    h.state_mut().on_sync_event(crate::git::Event::Synced { at, synced: Default::default() });
    h.run();
    h.get_by_label("✔ Synced 10:42");
    h.state_mut().on_sync_event(crate::git::Event::NotSynced(crate::git::GitError::TimedOut("pull".into())));
    h.run();
    h.get_by_label("⚠ Not synced").click();
    let _ = h.try_run();
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    h.get_by_label("Not synced: git pull timed out");
    close_sync_window(&mut h);
    let conflict = crate::git::Synced { conflicts: vec![("a.md".into(), "b.md".into())], ..Default::default() };
    h.state_mut().on_sync_event(crate::git::Event::Synced { at, synced: conflict });
    h.run();
    assert_eq!(status(&h), "Sync conflict: your version of a.md saved as b.md");
}

#[test]
fn sync_state_hides_with_sync_off() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    h.run();
    h.get_by_label_contains("✔ Synced");
    sync_window(&mut h);
    h.get_by_label("Turn off sync").click();
    h.run();
    close_sync_window(&mut h);
    assert!(h.query_by_label_contains("Synced").is_none());
}

#[test]
fn keep_local_rename_is_committed_later() {
    let r = repo();
    with_upstream(&r);
    fs::write(r.notes.join("20261201_090000-infra.md"), "password=hunter2").unwrap();
    r.git().run(&["commit", "-q", "-am", "secret"]).unwrap();
    r.git().run(&["push", "-q"]).unwrap();
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    h.get_by_label_contains("password").click();
    h.run();
    h.state_mut().picker.input = "web".into();
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.run();
    h.get_by_label("Possible secret in 20261201_090000-web.md: not committed");
    h.get_by_label("Keep local").click();
    h.run();
    type_text(&mut h, " ");
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.run();
    h.get_by_label("Commit anyway").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: rename 20261201_090000-infra.md to 20261201_090000-web.md");
    assert_eq!(r.git().run(&["ls-files"]).unwrap().stdout, ".gitignore\n20261201_090000-web.md\n");
    assert_eq!(r.git().run(&["status", "--porcelain", "--", "*.md"]).unwrap().stdout, "");
}

// Settings window.

fn open_settings(h: &mut Harness<'_, SyspadApp>) {
    // In the language in use, so tests in other languages can open it too.
    let (menu, settings) = (h.state().texts.loader().get("menu-name"), h.state().texts.loader().get("menu-settings"));
    h.get_by_label(&menu).click();
    h.run();
    h.get_by_label(&settings).click();
    h.run();
}

#[test]
fn settings_window_saves_a_change_at_once() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_label("This notes folder");
    h.get_by_label("Show the headings of the note at the right").click();
    h.run();
    assert!(!h.state().settings.outline);
    assert!(conf(tmp.path()).contains("outline = false"));
    h.get_by_label("Close").click();
    h.run();
    assert!(!h.state().show_settings);
}

#[test]
fn settings_restore_defaults_keeps_sync_on() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(crate::settings::path(tmp.path()), "font_size = 20\ngit_sync_interval = 30\ngit_sync = true\noutline = false\n").unwrap();
    let mut h = harness(tmp.path());
    // The sync check of the folder wakes the window at any time until it ends.
    settle(&mut h, |a| !a.sync.starting && !a.sync.running);
    open_settings(&mut h);
    h.get_by_label("Restore defaults").click();
    h.run();
    let s = &h.state().settings;
    assert_eq!((s.font_size, s.git_sync_interval, s.outline, s.git_sync), (13.0, 5, true, true));
    assert!(conf(tmp.path()).contains("git_sync_interval = 5"));
}

#[test]
fn settings_window_changes_the_theme() {
    use eframe::egui::ThemePreference;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_label("Dark").click();
    h.run();
    assert_eq!(theme(&h), ThemePreference::Dark);
    assert!(conf(tmp.path()).contains("theme = dark"));
    h.get_by_label("Light").click();
    h.run();
    assert_eq!(theme(&h), ThemePreference::Light);
    h.get_by_label("Restore defaults").click();
    h.run();
    assert_eq!(theme(&h), ThemePreference::System);
    assert!(conf(tmp.path()).contains("theme = system"));
}

#[test]
fn settings_lead_to_the_sync_window() {
    let r = repo();
    with_upstream(&r);
    let mut h = git_harness(&r);
    open_settings(&mut h);
    h.get_by_label("Off");
    h.get_by_label("Sync with git…").click();
    let _ = h.try_run();
    assert!(!h.state().show_settings);
    assert!(h.state().sync.window.open);
}

// Interface language.

fn pick_language(h: &mut Harness<'_, SyspadApp>, combo: &str, name: &str) {
    h.get_by_role_and_label(Role::ComboBox, combo).click();
    h.run();
    h.get_by_label(name).click();
    h.run();
}

fn set_language(h: &mut Harness<'_, SyspadApp>, lang: crate::i18n::Lang) {
    h.state_mut().settings.language = crate::settings::Language::Fixed(lang);
    h.run();
}

#[test]
fn language_dropdown_lists_languages() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_role_and_label(Role::ComboBox, "Language").click();
    h.run();
    let names = ["System default", "English", "Español", "Deutsch (beta)", "Français (beta)", "Português (Brasil) (beta)", "Italiano (beta)"];
    let tops: Vec<f32> = names.iter().map(|n| h.get_all_by_label(n).last().unwrap().rect().top()).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
}

#[test]
fn language_names_stay_in_their_own_language() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_settings(&mut h);
    h.get_by_role_and_label(Role::ComboBox, "Idioma (Language)").click();
    h.run();
    for name in ["English", "Deutsch (beta)", "Italiano (beta)"] {
        h.get_by_label(name);
    }
}

#[test]
fn picking_spanish_switches_at_once() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_label("Settings");
    pick_language(&mut h, "Language", "Español");
    h.get_by_label("Ajustes");
    assert_eq!(h.state().texts.lang(), crate::i18n::Lang::Es);
    assert!(conf(tmp.path()).contains("language = es\n"));
}

#[test]
fn picking_english_switches_back() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_settings(&mut h);
    h.get_by_label("Ajustes");
    pick_language(&mut h, "Idioma (Language)", "English");
    h.get_by_label("Settings");
    assert!(conf(tmp.path()).contains("language = en\n"));
}

#[test]
fn tests_run_in_english() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    assert_eq!(h.state().settings.language, crate::settings::Language::System);
    assert_eq!(h.state().texts.lang(), crate::i18n::Lang::En);
    open_settings(&mut h);
    h.get_by_label("Settings");
}

#[test]
fn language_label_keeps_the_english_word() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_label("Language");
    assert!(h.query_by_label("Language (Language)").is_none());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_label("Idioma (Language)");
}

#[test]
fn restore_defaults_resets_the_language() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(crate::settings::path(tmp.path()), "language = es\n").unwrap();
    let mut h = harness(tmp.path());
    assert_eq!(h.state().texts.lang(), crate::i18n::Lang::Es);
    open_settings(&mut h);
    h.get_by_label("Restaurar valores predeterminados").click();
    h.run();
    assert_eq!(h.state().settings.language, crate::settings::Language::System);
    assert_eq!(h.state().texts.lang(), crate::i18n::Lang::En);
    assert!(conf(tmp.path()).contains("language = system\n"));
}

/// The English texts whose ids start with `prefix` and that read differently in `lang`.
fn translated(prefix: &str, lang: crate::i18n::Lang) -> Vec<String> {
    let (en, other) = (crate::i18n::Texts::english(), crate::i18n::Texts::new(lang).unwrap());
    crate::i18n::message_ids(crate::i18n::Lang::En)
        .into_iter()
        .filter(|id| id.starts_with(prefix) && !id.ends_with("-unit"))
        .map(|id| (en.loader().get(&id), other.loader().get(&id)))
        .filter(|(e, o)| e != o)
        .map(|(e, _)| e)
        .collect()
}

#[test]
fn spanish_settings_have_no_english() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_settings(&mut h);
    for text in ["Ajustes", "Este equipo", "Esta carpeta de notas", "Tamaño del texto", "Tema", "Oscuro", "Números de línea", "Sincronizar con git…", "Cerrar", "Restaurar valores predeterminados"] {
        h.get_by_label(text);
    }
    let english = translated("settings-", crate::i18n::Lang::Es);
    assert!(english.len() > 20, "{english:?}");
    for text in english {
        assert!(h.query_by_label(&text).is_none(), "{text}");
    }
}

#[test]
fn spanish_text_keeps_its_value() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_settings(&mut h);
    let file = crate::settings::path(tmp.path());
    // Without a syspad.conf both lines name the notes folder's file.
    assert_eq!(h.get_all_by_label(&format!("Guardado en {}", file.display())).count(), 2);
}

#[test]
fn picking_spanish_translates_the_menu() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    pick_language(&mut h, "Language", "Español");
    h.get_by_label("Cerrar").click();
    h.run();
    h.get_by_label("Menú").click();
    h.run();
    h.get_by_label("Ajustes…");
}

#[test]
fn spanish_menu_has_no_english() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    fake_file_types(h.state_mut(), false);
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_label("Menú").click();
    h.run();
    for text in ["Copia de seguridad…", "Restaurar…", "Carpeta de notas…", "Importar archivos…", "Registrar tipos de archivo", "Sincronizar con git…", "Ajustes…", "Ayuda…", "Acerca de syspad…"] {
        assert!(h.query_all_by_label(text).next().is_some(), "{text}");
    }
    let english = translated("menu-", crate::i18n::Lang::Es);
    assert!(english.len() > 10, "{english:?}");
    for text in english {
        assert!(h.query_by_label(&text).is_none(), "{text}");
    }
}

#[test]
fn spanish_palette() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    palette(&mut h, "ajustes");
    h.get_by_label("Paleta de órdenes");
    h.get_by_label("Ajustes…");
    press(&mut h, Modifiers::NONE, Key::Escape);
    palette(&mut h, "guardar");
    // The top bar has its own Guardar button; the palette row is the second.
    assert_eq!(h.get_all_by_label("Guardar").count(), 2);
    assert!(h.query_by_label("Save").is_none());
    press(&mut h, Modifiers::NONE, Key::Escape);
    palette(&mut h, "ordenar");
    h.get_by_label("Líneas: Ordenar");
}

#[test]
fn beta_languages_translate_settings() {
    use crate::i18n::Lang;
    for (lang, title, menu) in [(Lang::De, "Einstellungen", "Menü"), (Lang::Fr, "Paramètres", "Menu"), (Lang::PtBr, "Configurações", "Menu"), (Lang::It, "Impostazioni", "Menu")] {
        let tmp = tempfile::tempdir().unwrap();
        let mut h = harness(tmp.path());
        set_language(&mut h, lang);
        assert_eq!(h.state().texts.lang(), lang);
        h.get_by_label(menu);
        open_settings(&mut h);
        h.get_by_label(title);
        h.get_by_label(&format!("{} (Language)", h.state().texts.loader().get("settings-language")));
    }
}

#[test]
fn spanish_top_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    for word in ["Guardar", "Vista previa", "Buscar", "Ejecutar", "Esquema", "Metadatos"] {
        h.get_by_role_and_label(Role::Button, word);
    }
    for word in ["Save", "Preview", "Find", "Run", "Outline", "Metadata"] {
        assert!(h.query_by_label(word).is_none(), "{word}");
    }
}

#[test]
fn spanish_editor_menu() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    type_text(&mut h, "web02\nweb01");
    let at = h.get_by_role(Role::MultilineTextInput).rect().center();
    right_click(&mut h, at);
    h.get_by_label("Líneas").hover();
    h.run();
    for text in ["Copiar", "Pegar", "Insertar marca de tiempo", "Ordenar"] {
        h.get_by_label(text);
    }
    // Buttons with a key read their key too.
    h.get_by_label_contains("Duplicar");
    let english = translated("editor-", crate::i18n::Lang::Es);
    assert!(english.len() > 30, "{english:?}");
    for text in &english {
        assert!(h.query_by_label(text).is_none(), "{text}");
    }
    h.key_press(Key::Escape);
    h.run();
    super::editor::open_go_to_line(h.state_mut());
    h.run();
    h.get_by_label("Ir a la línea");
}

#[test]
fn spanish_status_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_label_contains("Nota nueva");
    type_text(&mut h, "a b\nc");
    h.run();
    for text in ["Nota sin clasificar", "2 líneas", "• Sin guardar"] {
        h.get_by_label(text);
    }
    h.get_by_label_contains("Lín ");
    h.get_by_role_and_label(Role::Button, "Negrita");
}

#[test]
fn spanish_save_status() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    type_text(&mut h, "hola");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with("Guardado "), "{status}");
}

#[test]
fn spanish_find_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    type_text(&mut h, "hola");
    press(&mut h, Modifiers::COMMAND, Key::G);
    type_text(&mut h, "zzz");
    h.run();
    h.get_by_label("Sin coincidencias");
    h.get_by_label("Reemplazar…");
}

#[test]
fn spanish_run_window() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.state_mut().open_command();
    h.run();
    h.get_by_label("Ejecutar una orden");
    h.get_by_label("Cerrar");
}

#[test]
fn spanish_notes_list() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    set_language(&mut h, crate::i18n::Lang::Es);
    for text in ["Proyecto:", "Periodo:"] {
        h.get_by_label(text);
    }
    h.get_by_role_and_label(Role::ComboBox, "Vista");
    click_nth(&mut h, "•••", 1);
    for text in ["Abrir", "Editar", "Duplicar", "Cambiar marca de tiempo…", "Añadir marcador", "Exportar…", "Exportar como HTML…", "Mover a la papelera"] {
        h.get_by_label(text);
    }
    for text in translated("note-", crate::i18n::Lang::Es) {
        assert!(h.query_by_label(&text).is_none(), "{text}");
    }
}

#[test]
fn spanish_tasks_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.state_mut().sidebar.tab = super::sidebar::Tab::Tasks;
    h.run();
    h.get_by_label_contains("Registros abiertos");
    h.get_by_label_contains("Casillas abiertas");
    h.get_by_role_and_label(Role::ComboBox, "Vista");
}

#[test]
fn spanish_repositories_window() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    super::repos::open(h.state_mut());
    h.run();
    h.get_by_label("Repositorios");
    h.get_by_label("Cerrar");
}

#[test]
fn spanish_trash_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    set_language(&mut h, crate::i18n::Lang::Es);
    click_nth(&mut h, "•••", 1);
    h.get_by_label("Mover a la papelera").click();
    h.run();
    h.get_by_label_contains("a la papelera? Puedes recuperarla");
    h.get_by_label("Cancelar");
}

#[test]
fn spanish_retime_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    set_language(&mut h, crate::i18n::Lang::Es);
    click_nth(&mut h, "•••", 1);
    h.get_by_label("Cambiar marca de tiempo…").click();
    h.run();
    for text in ["Marca de tiempo:", "Cambiar", "Cancelar"] {
        h.get_by_label(text);
    }
    h.get_by_label_contains("El archivo cambia de nombre");
}

#[test]
fn spanish_about_and_templates() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.state_mut().show_about = true;
    h.run();
    for text in ["Sitio web", "Autor", "Licencia", "Cerrar"] {
        h.get_by_label(text);
    }
    h.state_mut().show_about = false;
    h.run();
    h.get_by_label("➕").click();
    h.run();
    h.get_by_label("Elegir una plantilla");
    h.get_by_label("Estilo libre");
}

#[test]
fn spanish_files_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.state_mut().open_files(super::files::Kind::Backup);
    h.run();
    for text in ["Copia de seguridad de las notas", "Hacer copia", "Examinar…", "Cancelar"] {
        h.get_by_label(text);
    }
}

#[test]
fn spanish_attachments_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    h.state_mut().sidebar.tab = super::sidebar::Tab::Images;
    h.run();
    h.get_by_label("+ Añadir imagen");
    h.get_by_label("No hay imágenes");
    h.state_mut().sidebar.tab = super::sidebar::Tab::Attachments;
    h.run();
    h.get_by_label("+ Añadir adjunto");
}

#[test]
fn spanish_metadata_panel() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    press(&mut h, Modifiers::COMMAND, Key::M);
    for text in ["Metadatos de la nota", "Esta nota no tiene metadatos.", "Tipo de nota:", "Añadir metadatos"] {
        h.get_by_label(text);
    }
    h.get_by_label("Añadir metadatos").click();
    h.run();
    h.get_by_label("Añadir propiedad:");
    h.get_by_label_contains("Comprobaciones:");
}

#[test]
fn spanish_metadata_checks() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nStatus: Done\nWorkType: Knowledge\n---\n\n# Disk full\n");
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_label("Status: Done no es un valor conocido. Completed se acerca");
    h.get_by_label("Poner Status: Completed");
    h.get_by_label("Falta Product");
    h.get_by_label("Corregir todo");
}

#[test]
fn spanish_dates() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_label_contains("12 diciembre (");
    h.get_by_label_contains("01 mar (");
    h.state_mut().sidebar.period = crate::query::Period::Month(2026, 12);
    h.run();
    h.get_by_label("diciembre de 2026");
    for text in ["lu", "ma", "mi", "ju", "vi", "sá", "do"] {
        h.get_by_label(text);
    }
    h.state_mut().sidebar.period = crate::query::Period::Day(chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
    h.run();
    h.get_by_label("martes, 1 dic 2026");
    h.state_mut().sidebar.period = crate::query::Period::Week(2026, 49);
    h.run();
    h.get_by_label("Semana 49, 2026 (30 nov a 6 dic)");
}

/// Every label and button text the window shows now.
fn shown_texts(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    use egui_kittest::kittest::NodeT;
    [Role::Label, Role::Button, Role::ComboBox, Role::CheckBox, Role::TextInput]
        .into_iter()
        .flat_map(|role| h.query_all_by_role(role).collect::<Vec<_>>())
        .filter_map(|n| n.accesskit_node().label().or(n.accesskit_node().value()).map(|s| s.to_string()))
        .collect()
}

#[test]
fn spanish_main_window_has_no_english() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    // A note with a backlink, task boxes, an image and an attachment.
    fs::write(tmp.path().join("20261201_110000-infra.md"), "# Patch db01\n\n- [ ] stop the database\n- [x] take a snapshot\n\n![disk](resources/images/disk.png)\n\n[runbook](resources/attachments/runbook.txt)\n").unwrap();
    fs::write(tmp.path().join("20261201_120000-ops.md"), "# Follow up\n\nSee [the patch](20261201_110000-infra.md).\n").unwrap();
    attach(tmp.path(), "disk.png", b"not a picture");
    attach(tmp.path(), "runbook.txt", b"steps");
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Patch db01");
    set_language(&mut h, crate::i18n::Lang::Es);
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("Enlazada desde");
    let english = translated("", crate::i18n::Lang::Es);
    let left = |h: &Harness<'_, SyspadApp>| {
        let shown = shown_texts(h);
        assert!(shown.len() > 20, "{shown:?}");
        shown.into_iter().filter(|s| english.contains(s)).collect::<Vec<_>>()
    };
    assert!(left(&h).is_empty(), "English texts in Spanish: {:?}", left(&h));
    for view in ["Tareas", "Adjuntos", "Imágenes"] {
        h.get_by_role_and_label(Role::ComboBox, "Vista").click();
        h.run();
        h.get_by_label(view).click();
        h.run();
        assert!(left(&h).is_empty(), "English texts in Spanish, {view}: {:?}", left(&h));
    }
    // The same check finds the English texts once the window is English again.
    set_language(&mut h, crate::i18n::Lang::En);
    assert!(left(&h).len() > 10, "{:?}", shown_texts(&h));
}

#[test]
fn failed_language_load_shows_in_status() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().load_texts = |_| Err("es/syspad.ftl is missing".into());
    set_language(&mut h, crate::i18n::Lang::Es);
    assert_eq!(h.state().texts.lang(), crate::i18n::Lang::En);
    assert_eq!(h.state().status.as_deref(), Some("Can't load the Español texts: es/syspad.ftl is missing"));
}

#[test]
fn shorter_interval_brings_the_next_sync_closer() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let before = h.state().settings.clone();
    h.state_mut().sync.next_sync = 1e9;
    h.state_mut().settings.git_sync_interval = 1;
    let ctx = h.ctx.clone();
    h.state_mut().apply_settings(&before, None, &ctx);
    let now = ctx.input(|i| i.time);
    assert!(h.state().sync.next_sync <= now + 60.0);
    assert!(conf(&r.notes).contains("git_sync_interval = 1"));
}

// Help.

#[test]
fn f1_opens_the_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::NONE, Key::F1);
    assert!(h.state().help.open);
    h.get_by_label_contains("Type in the editor. The note is new until you save it.");
    // The section list jumps to a section.
    h.get_by_role_and_label(Role::Button, "Quick start");
    h.get_by_role_and_label(Role::Button, "Sync with git").click();
    h.run();
    assert!(h.state().help.open);
}

#[test]
fn help_from_the_menu_and_f1() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label("Menu").click();
    h.run();
    h.get_by_label("Help…").click();
    h.run();
    assert!(h.state().help.open);
    h.state_mut().help.open = false;
    h.run();
    press(&mut h, Modifiers::NONE, Key::F1);
    h.run();
    assert!(h.state().help.open);
}

#[test]
fn help_names_what_the_window_shows() {
    let help = super::help::HELP;
    for text in [
        "☰ > Sync with git…",
        "Check again",
        "Connect",
        "Turn on sync",
        "Turn off sync",
        "Sync now",
        "✔ Synced",
        "🔄 Syncing…",
        "⚠ Not synced",
        "Redact and commit",
        "Commit anyway",
        "Keep local",
        "☰ > Settings…",
        "Restore defaults",
        "## Theme",
        "**Light** or **Dark**",
        "☰ > Back up…",
        "☰ > Restore…",
        "☰ > Notes folder…",
        "☰ > Import files…",
        "## Note's metadata",
        "**Add metadata**",
        "**Fix all**",
        "Ctrl+M",
        ".syspad-metadata.json",
        "gets the KB4IT templates",
    ] {
        assert!(help.contains(text), "help lacks {text}");
    }
    assert!(!help.contains('\u{2014}'), "help has an em dash");
}

// Note's metadata editor.

const META_NOTE: &str = "---\nAuthor: Tomás Vírseda\nCategory: Procedure\nDate: 2026-12-01\nDocType: How-to guide\nPriority: Normal\n\
Product: RHEL\nScope: Unix Administration\nStatus: Released\n\
Tag: patching\nTopic: Upgrade\nWorkType: Knowledge\n---\n\n# Update the kernel\n";

/// A notes folder with one note with metadata, the editor open, and a second note open in it.
fn metadata_harness(tmp: &Path, second: &str) -> Harness<'static, SyspadApp> {
    fs::write(tmp.join("20261201_090000-infra.md"), META_NOTE).unwrap();
    fs::write(tmp.join("20261212_150000-infra.md"), second).unwrap();
    fs::write(crate::settings::path(tmp), "metadata = true\noutline = false\n").unwrap();
    let mut h = harness(tmp);
    edit_note(&mut h, "Disk full");
    h
}

#[test]
fn panels_show_only_with_metadata_or_headings() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_080000-empty.md"), "").unwrap();
    fs::write(tmp.path().join("20261201_090000-plain.md"), "just text\n").unwrap();
    fs::write(tmp.path().join("20261201_100000-heads.md"), "# Runbook\n\n## Steps\n").unwrap();
    fs::write(tmp.path().join("20261201_110000-meta.md"), "---\nAuthor:\nTag:\n---\n\nno headings here\n").unwrap();
    fs::write(crate::settings::path(tmp.path()), "metadata = true\noutline = true\n").unwrap();
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    // The metadata pane by its heading; the outline by a heading in it, and by the room it takes from the editor.
    let open = |h: &mut Harness<'_, SyspadApp>, title: &str| {
        edit_note(h, title);
        h.run();
        let width = h.get_by_role(Role::MultilineTextInput).rect().width();
        (h.query_by_label("Note's metadata").is_some(), h.query_by_label("Steps").is_some(), width)
    };
    // No front matter and no headings: neither pane shows, so the editor takes the whole width.
    let (meta, outline, full) = open(&mut h, "just text");
    assert_eq!((meta, outline), (false, false));
    let (meta, outline, _) = open(&mut h, "Runbook");
    assert_eq!((meta, outline), (false, true), "headings: the outline");
    // Front matter with properties shows the metadata pane, even with no values yet; no empty outline beside it.
    let (meta, _, with_meta) = open(&mut h, "no headings here");
    assert!(meta, "properties: the metadata");
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert!(h.query_by_label("Note's metadata").is_none(), "a new note");
    assert_eq!(h.get_by_role(Role::MultilineTextInput).rect().width(), full, "a new note: no empty outline");
    // The settings stay on.
    assert!(h.state().settings.metadata && h.state().settings.outline);
    // The outline off changes nothing for the note without headings: it was not there.
    h.state_mut().settings.outline = false;
    assert_eq!(open(&mut h, "no headings here"), (true, false, with_meta));
    // Both off, nothing shows.
    h.state_mut().settings.metadata = false;
    assert_eq!(open(&mut h, "no headings here"), (false, false, full));
    assert_eq!(open(&mut h, "Runbook"), (false, false, full));
}

#[test]
fn metadata_button_shows_the_form_for_a_note_without_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-plain.md"), "just text\n").unwrap();
    fs::write(tmp.path().join("20261201_100000-heads.md"), "# Runbook\n").unwrap();
    fs::write(crate::settings::path(tmp.path()), "metadata = true\noutline = false\n").unwrap();
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    edit_note(&mut h, "just text");
    assert!(h.query_by_label("Note's metadata").is_none());
    // The button shows the panel for this note, with the form to add metadata.
    h.get_by_label("Metadata").click();
    h.run();
    h.get_by_label("Note's metadata");
    h.get_by_role_and_label(Role::Button, "Add metadata");
    assert!(h.state().settings.metadata, "still on");
    // Another note: hidden again.
    edit_note(&mut h, "Runbook");
    assert!(h.query_by_label("Note's metadata").is_none());
    // Ctrl+M shows it there, and closes it, which turns the setting off.
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("Note's metadata");
    press(&mut h, Modifiers::COMMAND, Key::M);
    assert!(h.query_by_label("Note's metadata").is_none());
    assert!(!h.state().settings.metadata);
    // Off, the button turns it on and shows it for this note.
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("Note's metadata");
    assert!(h.state().settings.metadata);
}

fn field<'a>(h: &'a Harness<'_, SyspadApp>, name: &'a str) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(eframe::egui::accesskit::Role::TextInput, name)
}

fn click_popup_item(h: &mut Harness<'_, SyspadApp>, label: &str) {
    let at = h.get_by_label(label).rect().center();
    h.hover_at(at);
    h.run();
    h.drag_at(at);
    h.run();
    h.drop_at(at);
    h.run();
}

#[test]
fn metadata_suggestion_is_picked_with_the_mouse() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nProduct:\n---\n\n# Disk full\n");
    field(&h, "Product").click();
    h.run();
    type_text(&mut h, "rh");
    click_popup_item(&mut h, "RHEL");
    assert!(h.state().session.text.contains("\nProduct: RHEL\n"), "{}", h.state().session.text);
}

/// The text after `key: ` in the note being edited.
fn meta_value(h: &Harness<'_, SyspadApp>, key: &str) -> String {
    let text = &h.state().session.text;
    text.lines().find_map(|l| l.strip_prefix(&format!("{key}:"))).map(|v| v.trim().to_string()).unwrap_or_default()
}

fn focused(h: &Harness<'_, SyspadApp>, role: Role, name: &str) -> bool {
    h.get_by_role_and_label(role, name).is_focused()
}

#[test]
fn escape_closes_a_metadata_list_and_keeps_its_field() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261202_090000-infra.md"), "---\nProduct: Rocky\nServer: web01\n---\n\n# Other\n").unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nStatus: Draft\nProduct:\n---\n\n# Disk full\n");
    let first = h.state().dictionary.suggest("Product", "R", &[])[0].clone();
    // The suggestions of a free field: Escape closes them, the cursor stays at the end of the field.
    field(&h, "Product").click();
    h.run();
    type_text(&mut h, "R");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    h.get_by_role_and_label(Role::Button, &first);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::Button, &first).is_none(), "the list is closed");
    assert!(field(&h, "Product").is_focused(), "the field keeps the cursor");
    type_text(&mut h, "o");
    assert_eq!(meta_value(&h, "Product"), "Ro");
    // A fixed-choice dropdown opened with the keys: Escape closes it and it keeps the focus. Status comes after Scope.
    field(&h, "Scope").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert!(focused(&h, Role::ComboBox, "Status"));
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    h.get_by_role_and_label(Role::Button, "Draft");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::Button, "Draft").is_none(), "the list is closed");
    assert!(focused(&h, Role::ComboBox, "Status"), "the dropdown keeps the focus");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    h.get_by_role_and_label(Role::Button, "Draft");
    press(&mut h, Modifiers::NONE, Key::Escape);
    // Opened with the mouse, the same.
    h.get_by_role_and_label(Role::ComboBox, "Status").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Draft");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::Button, "Draft").is_none(), "the list is closed");
    assert!(focused(&h, Role::ComboBox, "Status"), "the dropdown keeps the focus");
    assert_eq!(meta_value(&h, "Status"), "Draft");
    // The new property field too.
    field(&h, "Add property:").click();
    h.run();
    type_text(&mut h, "Se");
    h.get_by_role_and_label(Role::Button, "Server");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::Button, "Server").is_none(), "the list is closed");
    assert!(field(&h, "Add property:").is_focused(), "the field keeps the cursor");
    type_text(&mut h, "c");
    assert_eq!(field(&h, "Add property:").value().as_deref(), Some("Sec"));
}

#[test]
fn metadata_value_suggestion_by_keys() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261202_090000-infra.md"), "---\nProduct: Rocky\n---\n\n# Other\n").unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nProduct:\nTag:\n---\n\n# Disk full\n");
    let first = h.state().dictionary.suggest("Product", "R", &[])[0].clone();
    field(&h, "Product").click();
    h.run();
    type_text(&mut h, "R");
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowUp] {
        press(&mut h, Modifiers::NONE, key);
    }
    assert!(h.get_by_role_and_label(Role::Button, &first).accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True), "{first} is not highlighted");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(meta_value(&h, "Product"), first);
    // A second value after a comma.
    let tag = h.state().dictionary.suggest("Tag", "", &["backup".to_string()])[0].clone();
    field(&h, "Tag").click();
    h.run();
    type_text(&mut h, "backup, ");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(meta_value(&h, "Tag"), format!("backup, {tag}"));
}

#[test]
fn a_chosen_value_keeps_the_cursor_in_its_field() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nProduct:\nStatus: Draft\n---\n\n# Disk full\n");
    let first = h.state().dictionary.suggest("Product", "r", &[])[0].clone();
    field(&h, "Product").click();
    h.run();
    type_text(&mut h, "r");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(focused(&h, Role::TextInput, "Product"), "Enter took the cursor out of Product");
    // The cursor is at the end, and the list is closed.
    assert!(h.query_by_role_and_label(Role::Button, &first).is_none(), "the list is still open");
    type_text(&mut h, "x");
    assert_eq!(meta_value(&h, "Product"), format!("{first}x"));
    // Enter with nothing highlighted keeps the cursor too.
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(focused(&h, Role::TextInput, "Product"), "Enter took the cursor out of Product");
    // A click on a suggestion as well.
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "r");
    click_popup_item(&mut h, &first);
    assert!(focused(&h, Role::TextInput, "Product"), "a click took the cursor out of Product");
    // A closed list: Space sets the highlighted value, and Tab goes on from there.
    field(&h, "Scope").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Tab);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Space);
    assert_ne!(meta_value(&h, "Status"), "Draft", "Space did not set the value");
    assert!(focused(&h, Role::ComboBox, "Status"), "the focus left Status");
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert!(focused(&h, Role::TextInput, "Tag"), "Tab did not go on from Status");
}

#[test]
fn typing_clears_the_metadata_highlight() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nProduct:\n---\n\n# Disk full\n");
    field(&h, "Product").click();
    h.run();
    type_text(&mut h, "R");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    type_text(&mut h, "h");
    let lit = h.query_all_by_role(Role::Button).filter(|o| o.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True)).filter_map(|o| o.accesskit_node().label()).collect::<Vec<_>>();
    assert!(lit.iter().all(|l| !l.starts_with('R')), "a suggestion stays highlighted: {lit:?}");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(meta_value(&h, "Product"), "Rh");
}

#[test]
fn new_property_suggestion_by_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\n---\n\n# Disk full\n");
    let taken: Vec<String> = ["Category"].iter().chain(crate::metadata::MANDATORY).map(|k| k.to_string()).collect();
    let first = h.state().dictionary.suggest_keys("Ser", &taken)[0].clone();
    field(&h, "Add property:").click();
    h.run();
    type_text(&mut h, "Ser");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.state().session.text.contains(&format!("\n{first}:\n")), "{}", h.state().session.text);
    assert!(focused(&h, Role::TextInput, &first), "{first} has no cursor");
}

#[test]
fn closed_field_by_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nStatus: Draft\n---\n\n# Disk full\n");
    let list = crate::metadata::closed("Status").unwrap();
    let at = list.iter().position(|v| *v == "Draft").unwrap();
    // Tab from Scope reaches Status, the next field.
    field(&h, "Scope").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert!(focused(&h, Role::ComboBox, "Status"));
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    h.get_by_role_and_label(Role::Button, "Draft");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(meta_value(&h, "Status"), list[at + 2]);
    assert!(h.query_by_role_and_label(Role::Button, "Draft").is_none(), "the list stays open");
    // Escape closes without a change.
    press(&mut h, Modifiers::NONE, Key::Space);
    h.get_by_role_and_label(Role::Button, "Draft");
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(meta_value(&h, "Status"), list[at + 2]);
}

#[test]
fn closed_field_opened_with_the_mouse_takes_the_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nStatus: Draft\n---\n\n# Disk full\n");
    let list = crate::metadata::closed("Status").unwrap();
    let at = list.iter().position(|v| *v == "Draft").unwrap();
    h.get_by_role_and_label(Role::ComboBox, "Status").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(meta_value(&h, "Status"), list[at + 1]);
}

#[test]
fn tab_moves_between_metadata_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\n---\n\n# Disk full\n");
    field(&h, "Author").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert!(focused(&h, Role::ComboBox, "Category"), "Tab does not reach Category");
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    assert!(focused(&h, Role::TextInput, "Author"), "Shift+Tab does not come back");
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    assert!(focused(&h, Role::TextInput, "Add property:"), "Shift+Tab does not go round");
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    assert!(focused(&h, Role::ComboBox, "WorkType"), "WorkType is not before Add property");
    press(&mut h, Modifiers::NONE, Key::Tab);
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert!(focused(&h, Role::TextInput, "Author"), "Tab does not go round");
}

#[test]
fn ctrl_m_opens_the_metadata_editor_and_remembers_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    assert!(h.query_by_label(super::metadata::TITLE).is_none());
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label(super::metadata::TITLE);
    h.get_by_label("This note has no metadata.");
    assert!(conf(tmp.path()).contains("metadata = true"));
    h.get_by_label(super::editor::METADATA).click();
    h.run();
    assert!(!h.state().settings.metadata);
}

const PANE_NOTE: &str = "---\nAuthor: Tomás\nStatus: Completed\n---\n\n# Disk full\n\nClean the logs.\n";

/// A note with front matter, open in the preview, with the Metadata setting as given.
fn preview_harness(tmp: &Path, note: &str, metadata: bool) -> Harness<'static, SyspadApp> {
    fs::write(tmp.join("20261201_090000-infra.md"), note).unwrap();
    fs::write(crate::settings::path(tmp), format!("metadata = {metadata}\noutline = false\n")).unwrap();
    let mut h = harness(tmp);
    open_note(&mut h, "infra");
    h.state_mut().preview = true;
    h.run();
    h
}

#[test]
fn preview_paints_its_background() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), "# Disk full\n\nClean the logs.\n\n```\ndf -h\n```\n", false);
    for dark in [false, true] {
        h.ctx.set_visuals(super::theme::visuals(dark));
        h.run();
        let text = h.get_by_label("Clean the logs.").rect();
        let bg = super::theme::preview(dark).0;
        let page = h.output().shapes.iter().find_map(|c| match &c.shape {
            eframe::egui::Shape::Rect(r) if r.fill == bg && r.rect.contains_rect(text) && r.rect.width() > 500.0 => Some(r.rect),
            _ => None,
        });
        assert!(page.is_some(), "no page fill behind the text, dark {dark}");
        let code = super::theme::preview(dark).1;
        assert!(h.output().shapes.iter().any(|c| matches!(&c.shape, eframe::egui::Shape::Rect(r) if r.fill == code)), "no code tint, dark {dark}");
    }
}

#[test]
fn preview_shows_metadata_pane() {
    let tmp = tempfile::tempdir().unwrap();
    let h = preview_harness(tmp.path(), PANE_NOTE, true);
    h.get_by_label(super::metadata::TITLE);
    let y = |t: &str| h.get_by_label(t).rect().top();
    assert!(y("Author") < y("Status"), "rows out of order");
    assert_eq!(y("Author"), y("Tomás"));
    assert_eq!(y("Status"), y("Completed"));
    assert!(h.query_by_role_and_label(Role::TextInput, "Author").is_none(), "the pane can edit");
}

#[test]
fn ctrl_m_toggles_preview_metadata_pane() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), PANE_NOTE, false);
    assert!(h.query_by_label("Completed").is_none());
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label(super::metadata::TITLE);
    h.get_by_label("Completed");
    press(&mut h, Modifiers::COMMAND, Key::M);
    assert!(h.query_by_label("Completed").is_none());
}

#[test]
fn preview_pane_without_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), "# Disk full\n\nClean the logs.\n", true);
    assert!(h.query_by_label("This note has no metadata.").is_none(), "hidden until asked for");
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("This note has no metadata.");
    h.get_by_label("Click Edit to add it.");
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), "---\nAuthor: Tomás\n\n# Disk full\n", true);
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("This note has no metadata.");
    assert!(h.query_all_by_role(Role::Label).any(|n| n.value().is_some_and(|v| v.contains("Author: Tomás"))), "the unclosed block is not in the body");
}

#[test]
fn metadata_is_edited_in_the_preview_with_the_edit_button() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), PANE_NOTE, true);
    assert!(h.query_by_role_and_label(Role::TextInput, "Author").is_none());
    h.get_by_role_and_label(Role::Button, &format!("{} Edit", egui_phosphor::regular::PENCIL_SIMPLE)).click();
    h.run();
    // The pane edits, and the note stays in the preview.
    field(&h, "Topic").click();
    h.run();
    type_text(&mut h, "Housekeeping");
    assert!(h.state().preview);
    assert!(h.state().session.text.contains("\nTopic: Housekeeping\n"), "{}", h.state().session.text);
    assert!(h.state().session.is_dirty());
    h.get_by_role_and_label(Role::Button, &format!("{} Done", egui_phosphor::regular::CHECK)).click();
    h.run();
    assert!(h.query_by_role_and_label(Role::TextInput, "Author").is_none());
    h.get_by_label("Housekeeping");
    // The editor of the edit mode has no such button, and the preview starts to read again.
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(h.query_by_role_and_label(Role::Button, &format!("{} Edit", egui_phosphor::regular::PENCIL_SIMPLE)).is_none());
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(h.query_by_role_and_label(Role::TextInput, "Author").is_none());
}

#[test]
fn metadata_editing_ends_on_tab_switch() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261130_090000-web.md"), PANE_NOTE.replace("Disk full", "Web restart")).unwrap();
    let mut h = preview_harness(tmp.path(), PANE_NOTE, true);
    let web = h.state().notes.iter().find(|n| n.project == "web").unwrap().clone();
    h.state_mut().open_note(web);
    h.state_mut().preview = true;
    h.run();
    assert_eq!(h.state().tabs.len(), 2);
    let edit = format!("{} Edit", egui_phosphor::regular::PENCIL_SIMPLE);
    let done = format!("{} Done", egui_phosphor::regular::CHECK);
    h.get_by_role_and_label(Role::Button, &edit).click();
    h.run();
    h.get_by_role_and_label(Role::Button, &done);
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(h.state().preview);
    assert!(h.query_by_role_and_label(Role::Button, &done).is_none(), "the other note still edits");
    h.get_by_role_and_label(Role::Button, &edit);
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert!(h.query_by_role_and_label(Role::Button, &done).is_none(), "the first note still edits");
    h.get_by_role_and_label(Role::Button, &edit);
}

#[test]
fn metadata_is_added_in_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), "# Disk full\n\nClean the logs.\n", true);
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_role_and_label(Role::Button, &format!("{} Edit", egui_phosphor::regular::PENCIL_SIMPLE)).click();
    h.run();
    h.get_by_label("Add metadata").click();
    h.run();
    assert!(h.state().preview);
    assert!(h.state().session.text.starts_with("---\n"), "{}", h.state().session.text);
}

#[test]
fn metadata_setting_is_shared_by_both_modes() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), PANE_NOTE, true);
    h.get_by_label("Completed");
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(!h.state().preview);
    field(&h, "Author");
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(h.state().preview);
    h.get_by_label("Completed");
    assert!(h.query_by_role_and_label(Role::TextInput, "Author").is_none(), "the pane can edit");
}

#[test]
fn find_match_in_front_matter_opens_pane() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), PANE_NOTE, false);
    press(&mut h, Modifiers::COMMAND, Key::G);
    type_text(&mut h, "Completed");
    let row = h.get_by_label("Completed").rect();
    let mark = h.ctx.global_style().visuals.warn_fg_color.gamma_multiply(0.5);
    let tint = h.output().shapes.iter().any(|c| match &c.shape {
        eframe::egui::Shape::Rect(r) => r.fill == mark && r.rect.contains_rect(row),
        _ => false,
    });
    assert!(tint, "the row is not tinted");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Completed").is_none(), "the pane stays after the find closed");
    assert!(!h.state().settings.metadata);
    assert!(!conf(tmp.path()).contains("metadata = true"));
}

#[test]
fn add_metadata_uses_the_author_of_other_notes() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-infra.md"), META_NOTE).unwrap();
    fs::write(crate::settings::path(tmp.path()), "metadata = true\n").unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "# Restart the web servers\n");
    // Without front matter the pane shows when asked for.
    press(&mut h, Modifiers::COMMAND, Key::M);
    h.get_by_label("Kind of note:");
    h.get_by_label("Add metadata").click();
    h.run();
    let text = h.state().session.text.clone();
    assert!(text.starts_with("---\nAuthor: Tomás Vírseda\nCategory: Procedure\n"), "{text}");
    assert!(text.ends_with("---\n\n# Restart the web servers\n"), "{text}");
    // The fields show, and the checks say what is left.
    field(&h, "Author");
    h.get_by_label("Product is empty");
}

#[test]
fn fix_all_and_single_fixes_change_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nVersion: 2\nCategory: Note\nWorkType: Knowledge\n---\n\n# Disk full\n");
    // The cross of the field and the fix of the check both remove it.
    h.get_all_by_label("Remove Version").last().unwrap().click();
    h.run();
    assert!(!h.state().session.text.contains("Version"));
    assert!(h.state().session.is_dirty());
    h.get_by_label("Fix all").click();
    h.run();
    let text = h.state().session.text.clone();
    assert!(text.contains("\nDocType: Explanation\n") && text.contains("\nStatus: Draft\n"), "{text}");
    // Saving puts the new values in the dictionary.
    press(&mut h, Modifiers::COMMAND, Key::S);
    let dict = crate::dictionary::Dictionary::load(tmp.path());
    assert_eq!(dict.notes, 2);
    assert_eq!(dict.properties["DocType"].values["Explanation"], 1);
}

#[test]
fn a_changed_field_writes_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nCategory: Note\nWorkType: Knowledge\n---\n\n# Disk full\n");
    field(&h, "Topic").click();
    h.run();
    type_text(&mut h, "Backup: disks");
    assert!(h.state().session.text.contains("\nTopic: \"Backup: disks\"\n"), "{}", h.state().session.text);
    field(&h, "Add property:").click();
    h.run();
    type_text(&mut h, "SID");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.state().session.text.contains("\nSID:\n"), "{}", h.state().session.text);
    h.get_by_label("Remove SID").click();
    h.run();
    assert!(!h.state().session.text.contains("SID"));
}

#[test]
fn notes_are_filtered_by_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nProduct: SAP S/4HANA\n---\n\n# Disk full\n");
    h.get_by_label("2 notes");
    h.get_by_role_and_label(Role::ComboBox, "Metadata:").click();
    h.run();
    h.get_by_label("Product (2)").click();
    h.run();
    assert_eq!(h.state().sidebar.meta_key.as_deref(), Some("Product"));
    h.get_by_role_and_label(Role::ComboBox, "is").click();
    h.run();
    h.get_by_label("RHEL (1)").click();
    h.run();
    h.get_by_label("1 note");
    assert_eq!(h.state().sidebar.meta_filters, [("Product".to_string(), "RHEL".to_string())]);
    // The dropdowns are free again for the next filter, and the chip removes this one.
    assert!(h.state().sidebar.meta_key.is_none());
    h.get_by_label(&format!("Product: RHEL {}", egui_phosphor::regular::X)).click();
    h.run();
    h.get_by_label("2 notes");
    assert!(h.state().sidebar.meta_filters.is_empty());
}

#[test]
fn a_search_is_saved_and_applied_again() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = metadata_harness(tmp.path(), "---\nProduct: SAP S/4HANA\n---\n\n# Disk full\n");
    // Nothing to save while the list is not narrowed down.
    h.state_mut().sidebar.query.clear();
    h.run();
    assert!(h.query_by_label_contains("Save search").is_none());
    h.state_mut().sidebar.add_filter("Product", "RHEL");
    h.state_mut().sidebar.query = "kernel".into();
    h.run();
    h.get_by_label(&format!("{} Save search", egui_phosphor::regular::FLOPPY_DISK)).click();
    h.run();
    type_text(&mut h, "RHEL kernel");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label_contains("Saved search");
    let saved = crate::searches::Searches::load(tmp.path());
    assert_eq!(saved.list.len(), 1);
    assert_eq!((saved.list[0].name.as_str(), saved.list[0].query.as_str()), ("RHEL kernel", "kernel"));
    // Clear everything, then the Searches view puts it back.
    let s = &mut h.state_mut().sidebar;
    s.query.clear();
    s.meta_filters.clear();
    press(&mut h, Modifiers::COMMAND, Key::Num7);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Searches);
    h.get_by_label("RHEL kernel").click();
    h.run();
    let s = &h.state().sidebar;
    assert_eq!((s.tab, s.query.as_str()), (super::sidebar::Tab::Notes, "kernel"));
    assert_eq!(s.meta_filters, [("Product".to_string(), "RHEL".to_string())]);
    // The bin removes it.
    press(&mut h, Modifiers::COMMAND, Key::Num7);
    h.get_by_label(egui_phosphor::regular::TRASH).click();
    h.run();
    assert!(crate::searches::Searches::load(tmp.path()).list.is_empty());
    h.get_by_label_contains("No saved searches yet");
}

const FILTER_NOTE: &str = "---\nProduct: RHEL, SAP\nStatus: Draft\nSummary: Free text.\n---\n\n# Disk full\n\nClean the logs.\n";

#[test]
fn metadata_values_in_the_preview_filter_the_notes() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20250101_090000-web.md"), "---\nProduct: RHEL\nStatus: Released\n---\n\n# Old\n").unwrap();
    fs::write(tmp.path().join("20250102_090000-web.md"), "---\nProduct: rhel\nStatus: Draft\n---\n\n# Other\n").unwrap();
    let mut h = preview_harness(tmp.path(), FILTER_NOTE, true);
    h.state_mut().sidebar.tab = super::sidebar::Tab::Bookmarks;
    h.run();
    // Each value of a list is a link of its own; free text is not.
    assert!(h.query_by_role_and_label(Role::Link, "Free text.").is_none());
    h.get_by_role_and_label(Role::Link, "SAP");
    h.get_by_role_and_label(Role::Link, "RHEL").click();
    h.run();
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Notes);
    // Recent does not hide the older notes a filter finds, and the value ignores case.
    h.get_by_label("3 notes");
    h.get_by_role_and_label(Role::Link, "Draft").click();
    h.run();
    h.get_by_label("2 notes");
    // A second click on the same value adds nothing.
    h.get_by_role_and_label(Role::Link, "Draft").click();
    h.run();
    let f = |k: &str, v: &str| (k.to_string(), v.to_string());
    assert_eq!(h.state().sidebar.meta_filters, [f("Product", "RHEL"), f("Status", "Draft")]);
    h.get_by_label("Clear filters").click();
    h.run();
    assert!(h.state().sidebar.meta_filters.is_empty());
}

#[test]
fn show_in_notes_drops_only_the_filters_that_hide_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = preview_harness(tmp.path(), FILTER_NOTE, true);
    let f = |k: &str, v: &str| (k.to_string(), v.to_string());
    h.state_mut().sidebar.meta_filters = vec![f("Product", "SAP"), f("Status", "Released")];
    let meta = h.state().notes[0].clone();
    let ctx = h.ctx.clone();
    super::sidebar::show_in_notes(h.state_mut(), meta, &ctx);
    h.run();
    assert_eq!(h.state().sidebar.meta_filters, [f("Product", "SAP")]);
}

// Status bar.

#[test]
fn status_bar_sums_up_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label("Note not classified yet");
    type_text(&mut h, "---\nCategory: Record\nWorkType: Incident\n---\n\n# Disk full");
    h.get_by_label("Incident");
    h.get_by_label("6 lines");
    h.get_by_label("6 lines").hover();
    h.run();
    h.get_by_label(&format!("9 words\n{} characters", h.state().session.text.chars().count()));
}

#[test]
fn summary_names_the_kind_or_says_it_has_none() {
    assert_eq!(super::kind_name(""), "Note not classified yet");
    assert_eq!(super::kind_name("---\nCategory: Procedure\nWorkType: Knowledge\n---\n"), "Procedure");
    assert_eq!(super::kind_name("---\nCategory: Runbook\n---\n"), "Runbook");
    assert_eq!(super::kind_name("---\nAuthor: ana\n---\n"), "Note not classified yet");
}

/// Puts a file into the attachments folder.
fn attach(dir: &Path, name: &str, bytes: &[u8]) {
    let folder = crate::attachments::folder(dir, crate::attachments::Kind::of(name));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(name), bytes).unwrap();
}

fn attachments_view(h: &mut Harness<'_, SyspadApp>) {
    pick_view(h, "Attachments");
    h.run();
}

fn clipboard(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            eframe::egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn attachments_view_lists_files() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "b.pdf", &[0; 2048]);
    attach(tmp.path(), "A.txt", b"1");
    attach(tmp.path(), "c.png", b"1");
    attach(tmp.path(), ".hidden", b"x");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    let names: Vec<_> = h.state().attachments.iter().map(|a| a.name.clone()).collect();
    assert_eq!(names, ["A.txt", "b.pdf"]);
    h.get_by_label("A.txt");
    assert!(h.query_by_label("c.png").is_none());
    h.get_by_label("1 B");
    h.get_by_label("2 KB");
    assert!(h.query_by_label(".hidden").is_none());
}

#[test]
fn attachment_search_filters_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "nginx.conf", b"x");
    attach(tmp.path(), "app.log", b"x");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    type_text(&mut h, "NGI");
    h.get_by_label("nginx.conf");
    assert!(h.query_by_label("app.log").is_none());
}

#[test]
fn attachments_view_empty_states() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    h.get_by_label("No attachments");
    attach(tmp.path(), "a.txt", b"x");
    pick_view(&mut h, "Attachments");
    h.run();
    type_text(&mut h, "zzz");
    h.get_by_label("No attachment matches");
}

#[test]
fn click_copies_the_link() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "nginx.conf", b"x");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    h.get_by_label("nginx.conf").click();
    h.step();
    assert_eq!(clipboard(&h), ["[nginx.conf](resources/attachments/nginx.conf)"]);
    h.run();
    assert_eq!(status(&h), "Copied [nginx.conf](resources/attachments/nginx.conf)");
}

type Opened = std::sync::Arc<std::sync::Mutex<Vec<std::path::PathBuf>>>;

/// Replaces the system opener: records the paths and answers with `result`.
fn fake_opener(app: &mut SyspadApp, result: Result<(), String>) -> Opened {
    let opened = Opened::default();
    let seen = opened.clone();
    app.open_file = Box::new(move |path| {
        seen.lock().unwrap().push(path.to_path_buf());
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(result.clone()).unwrap();
        rx
    });
    opened
}

#[test]
fn open_button_opens_the_file() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "nginx.conf", b"x");
    let mut h = harness(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    attachments_view(&mut h);
    h.get_by_label("↗").click();
    h.run();
    assert_eq!(*opened.lock().unwrap(), [tmp.path().join("resources/attachments/nginx.conf")]);
    assert_eq!(status(&h), "");
}

#[test]
fn failed_open_is_shown() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "nginx.conf", b"x");
    let mut h = harness(tmp.path());
    fake_opener(h.state_mut(), Err("no application".into()));
    attachments_view(&mut h);
    h.get_by_label("↗").click();
    h.run();
    assert_eq!(status(&h), "Can't open nginx.conf: no application");
}

/// Clicks ✏ on the first row and types a new name in place of the old one.
fn rename_first(h: &mut Harness<'_, SyspadApp>, name: &str) {
    h.get_all_by_label("✏").next().unwrap().click();
    h.run();
    press(h, Modifiers::COMMAND, Key::A);
    type_text(h, name);
    h.get_by_label("Rename").click();
    h.run();
}

#[test]
fn rename_attachment_errors_are_shown() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "a.txt", b"a");
    attach(tmp.path(), "b.txt", b"b");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    rename_first(&mut h, "b.txt");
    h.get_by_label("There is already an attachment called b.txt");
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "c.txt");
    h.get_by_label("Rename").click();
    h.run();
    assert!(h.state().attachment_dialog.is_none());
    let names: Vec<_> = h.state().attachments.iter().map(|a| a.name.clone()).collect();
    assert_eq!(names, ["b.txt", "c.txt"]);
    assert_eq!(status(&h), "Renamed a.txt to c.txt");
}

#[test]
fn delete_attachment_moves_it_to_trash() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "a.txt", b"new");
    fs::create_dir_all(tmp.path().join(".trash")).unwrap();
    fs::write(tmp.path().join(".trash/a.txt"), "old").unwrap();
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    h.get_by_label("🗑").click();
    h.run();
    h.get_by_label("Move to trash").click();
    h.run();
    assert!(h.state().attachments.is_empty());
    assert_eq!(read(tmp.path(), ".trash/a (2).txt"), "new");
    assert_eq!(status(&h), "Moved attachment a.txt to the trash");
}

/// Replaces the picker of "+ Add attachment" with one that returns these files.
fn fake_attachment_picker(app: &mut SyspadApp, answer: Vec<std::path::PathBuf>) {
    app.pick_attachments = Box::new(move |_| {
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(Some(answer.clone())).unwrap();
        rx
    });
}

fn attachment_names(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    h.state().attachments.iter().map(|a| a.name.clone()).collect()
}

fn image_names(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    h.state().images.iter().map(|a| a.name.clone()).collect()
}

fn images_view(h: &mut Harness<'_, SyspadApp>) {
    pick_view(h, "Images");
    h.run();
}

#[test]
fn add_attachments_from_the_picker() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, src) = (tmp.path().join("notes"), tmp.path().join("src"));
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&notes).unwrap();
    fs::write(src.join("x.pdf"), "pdf").unwrap();
    fs::write(src.join("y.png"), "png").unwrap();
    let mut h = harness(&notes);
    fake_attachment_picker(h.state_mut(), vec![src.join("x.pdf"), src.join("y.png")]);
    attachments_view(&mut h);
    h.get_by_label("+ Add attachment").click();
    h.run();
    assert_eq!(attachment_names(&h), ["x.pdf"]);
    assert_eq!(image_names(&h), ["y.png"]);
    assert_eq!(status(&h), "Added 2 files");
    assert!(notes.join("resources/images/y.png").is_file() && notes.join("resources/attachments/x.pdf").is_file());
    assert_eq!(fs::read_to_string(src.join("x.pdf")).unwrap(), "pdf");
}

#[test]
fn large_file_is_not_attached() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, src) = (tmp.path().join("notes"), tmp.path().join("src"));
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&notes).unwrap();
    fs::File::create(src.join("big.iso")).unwrap().set_len(crate::attachments::LIMIT + 1).unwrap();
    fs::write(src.join("ok.txt"), "ok").unwrap();
    let mut h = harness(&notes);
    fake_attachment_picker(h.state_mut(), vec![src.join("big.iso"), src.join("ok.txt")]);
    attachments_view(&mut h);
    h.get_by_label("+ Add attachment").click();
    h.run();
    assert_eq!(attachment_names(&h), ["ok.txt"]);
    assert_eq!(status(&h), "Added ok.txt");
    assert_eq!(h.state().import_reports, ["Can't add big.iso: larger than 10 MB"]);
}

/// A file the test drops on the window.
#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl eframe::egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Drops files on the window, as a file manager does.
fn drop_files(h: &mut Harness<'_, SyspadApp>, paths: &[std::path::PathBuf]) {
    for path in paths {
        h.input_mut().dropped_files.push(std::sync::Arc::new(Dropped(path.clone())));
    }
    h.run();
}

fn source_file(tmp: &Path, name: &str, text: &str) -> std::path::PathBuf {
    let src = tmp.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join(name), text).unwrap();
    src.join(name)
}

#[test]
fn dropped_files_are_attached() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    let file = source_file(tmp.path(), "z.log", "log");
    let mut h = harness(&notes);
    attachments_view(&mut h);
    drop_files(&mut h, &[file]);
    assert_eq!(attachment_names(&h), ["z.log"]);
    assert_eq!(status(&h), "Added z.log");
}

#[test]
fn dropped_folder_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    let file = source_file(tmp.path(), "a.txt", "a");
    let etc = tmp.path().join("etc");
    fs::create_dir_all(&etc).unwrap();
    let mut h = harness(&notes);
    attachments_view(&mut h);
    drop_files(&mut h, &[etc, file]);
    assert_eq!(attachment_names(&h), ["a.txt"]);
    assert_eq!(h.state().import_reports, ["Can't add etc: it is a folder"]);
}

#[test]
fn drop_elsewhere_asks_attachment_or_note() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    let file = source_file(tmp.path(), "z.log", "log line");
    let mut h = harness(&notes);
    drop_files(&mut h, std::slice::from_ref(&file));
    h.get_by_label("Add z.log as");
    assert!(h.state().attachments.is_empty() && names(&notes).is_empty());
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label("Add z.log as").is_none());
    assert!(h.state().attachments.is_empty() && names(&notes).is_empty());
    drop_files(&mut h, std::slice::from_ref(&file));
    h.get_by_label("As notes").click();
    h.run();
    let saved = names(&notes);
    assert_eq!(saved.len(), 1);
    assert!(saved[0].ends_with("-unknown.md"), "{saved:?}");
    drop_files(&mut h, &[file]);
    h.get_by_label("As attachments").click();
    h.run();
    assert_eq!(attachment_names(&h), ["z.log"]);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Attachments);
}

/// Types a note with these links and shows its preview.
fn preview_of(h: &mut Harness<'_, SyspadApp>, text: &str) {
    type_text(h, text);
    press(h, Modifiers::COMMAND, Key::P);
}

#[test]
fn preview_link_opens_attachment() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "nginx.conf", b"x");
    let mut h = harness(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    preview_of(&mut h, "see [cfg](resources/attachments/nginx.conf)");
    h.get_by_label("cfg").click();
    h.run();
    assert_eq!(*opened.lock().unwrap(), [tmp.path().join("resources/attachments/nginx.conf")]);
}

#[test]
fn preview_link_to_missing_attachment() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    preview_of(&mut h, "see [cfg](resources/attachments/nginx.conf) and [up](resources/attachments/../secret.md)");
    h.get_by_label("cfg").click();
    h.run();
    assert_eq!(status(&h), "Attachment not found: nginx.conf");
    h.get_by_label("up").click();
    h.run();
    assert_eq!(status(&h), "Attachment not found: ../secret.md");
    assert!(opened.lock().unwrap().is_empty());
}

#[test]
fn attachment_changes_are_committed() {
    let r = repo();
    with_upstream(&r);
    let file = source_file(r.tmp.path(), "a.txt", "plain text\n");
    let mut h = synced_harness(&r);
    fake_attachment_picker(h.state_mut(), vec![file]);
    attachments_view(&mut h);
    h.get_by_label("+ Add attachment").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: add a.txt");
    assert_eq!(crate::git::tests::last_commit(&r.git()).1, ["resources/attachments/a.txt"]);
    rename_first(&mut h, "b.txt");
    settle_commit(&mut h, &r, "syspad: rename a.txt to b.txt");
    assert_eq!(crate::git::tests::last_commit(&r.git()).1, ["resources/attachments/a.txt", "resources/attachments/b.txt"]);
    h.get_by_label("🗑").click();
    h.run();
    h.get_by_label("Move to trash").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: delete b.txt");
    assert_eq!(crate::git::tests::last_commit(&r.git()).1, ["resources/attachments/b.txt"]);
}

#[test]
fn text_attachment_is_checked_for_secrets() {
    let r = repo();
    with_upstream(&r);
    let conf = source_file(r.tmp.path(), "app.conf", "password=hunter2\n");
    let png = r.tmp.path().join("src/a.png");
    fs::write(&png, b"\x89PNG\x00password=hunter2").unwrap();
    let mut h = synced_harness(&r);
    fake_attachment_picker(h.state_mut(), vec![png, conf]);
    attachments_view(&mut h);
    h.get_by_label("+ Add attachment").click();
    h.run();
    settle_commit(&mut h, &r, "syspad: add a.png");
    h.get_by_label("Possible secret in app.conf: not committed");
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.run();
    assert_eq!(commits(&r).lines().next(), Some("syspad: add a.png"));
}

#[test]
fn preview_image_link_opens_attachment() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "error.png", b"png");
    let mut h = harness(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    preview_of(&mut h, "see ![error.png](resources/images/error.png)");
    h.get_by_label("error.png").click();
    h.run();
    assert_eq!(*opened.lock().unwrap(), [tmp.path().join("resources/images/error.png")]);
}

#[test]
fn view_dropdown_shows_the_current_view() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let view = h.get_by_role_and_label(Role::ComboBox, "View");
    assert!(view.value().is_some_and(|v| v.contains("Notes")), "{:?}", view.value());
}

#[test]
fn view_dropdown_lists_views_with_their_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_role_and_label(Role::ComboBox, "View").click();
    h.run();
    for (n, name) in ["Notes", "Bookmarks", "Templates", "Attachments", "Images"].into_iter().enumerate() {
        h.get_by_label(name);
        h.get_by_label(&format!("Ctrl+{}", n + 1));
    }
}

#[test]
fn view_dropdown_switches_the_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    pick_view(&mut h, "Templates");
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Templates);
    let view = h.get_by_role_and_label(Role::ComboBox, "View");
    assert!(view.value().is_some_and(|v| v.contains("Templates")), "{:?}", view.value());
}

/// Presses and releases the pointer at one spot.
fn click_at(h: &mut Harness<'_, SyspadApp>, pos: eframe::egui::Pos2) {
    h.drag_at(pos);
    h.run();
    h.drop_at(pos);
    h.run();
}

#[test]
fn view_row_hovers_over_its_width() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_role_and_label(Role::ComboBox, "View").click();
    h.run();
    let row = h.get_by_role_and_label(Role::Button, "Bookmarks").rect();
    let key = h.get_by_label("Ctrl+2").rect();
    assert!(row.right() >= key.right() && row.left() < key.left(), "row {row:?} does not cover its key {key:?}");
}

#[test]
fn view_row_click_at_the_right_end_switches() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_role_and_label(Role::ComboBox, "View").click();
    h.run();
    let at = h.get_by_label("Ctrl+3").rect().center();
    click_at(&mut h, at);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Templates);
    assert!(h.query_by_label("Ctrl+3").is_none(), "the dropdown is still open");
}

#[test]
fn images_view_lists_images_and_copies_their_link() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    images_view(&mut h);
    h.get_by_label("No images");
    attach(tmp.path(), "error.png", b"png");
    attach(tmp.path(), "nginx.conf", b"conf");
    pick_view(&mut h, "Images");
    h.run();
    assert_eq!(image_names(&h), ["error.png"]);
    assert!(h.query_by_label("nginx.conf").is_none());
    type_text(&mut h, "zzz");
    h.get_by_label("No image matches");
}

#[test]
fn image_click_copies_an_image_link() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "error.png", b"png");
    let mut h = harness(tmp.path());
    images_view(&mut h);
    h.get_by_label("error.png").click();
    h.step();
    assert_eq!(clipboard(&h), ["![error.png](resources/images/error.png)"]);
}

#[test]
fn image_actions_say_image() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "a.png", b"png");
    let mut h = harness(tmp.path());
    images_view(&mut h);
    h.get_by_label("+ Add image");
    h.get_by_label("🗑").click();
    h.run();
    h.get_by_label("Move to trash").click();
    h.run();
    assert_eq!(status(&h), "Moved image a.png to the trash");
    assert!(image_names(&h).is_empty());
    assert!(tmp.path().join(".trash/a.png").is_file());
}

#[test]
fn file_dropped_on_images_view_goes_by_extension() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    let file = source_file(tmp.path(), "notes.txt", "text");
    let mut h = harness(&notes);
    images_view(&mut h);
    drop_files(&mut h, &[file]);
    assert_eq!(attachment_names(&h), ["notes.txt"]);
    assert!(image_names(&h).is_empty());
}

#[test]
fn dropped_images_open_the_images_view() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    let file = source_file(tmp.path(), "shot.png", "png");
    let mut h = harness(&notes);
    drop_files(&mut h, &[file]);
    h.get_by_label("As attachments").click();
    h.run();
    assert_eq!(image_names(&h), ["shot.png"]);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Images);
}

#[test]
fn preview_link_to_missing_image() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    preview_of(&mut h, "see [shot](resources/images/x.png)");
    h.get_by_label("shot").click();
    h.run();
    assert_eq!(status(&h), "Image not found: x.png");
    assert!(opened.lock().unwrap().is_empty());
}

#[test]
fn old_folders_move_to_resources_on_open() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(notes.join(".template")).unwrap();
    fs::create_dir_all(notes.join(".attachments")).unwrap();
    fs::write(notes.join(".template/Change.md"), "# Change\n").unwrap();
    fs::write(notes.join(".attachments/a.png"), "png").unwrap();
    fs::write(notes.join(".attachments/b.pdf"), "pdf").unwrap();
    fs::write(notes.join("20261213_101010-ops.md"), "# Ops\n![a.png](.attachments/a.png) [b.pdf](.attachments/b.pdf)\n").unwrap();
    let folders = crate::folder::FolderConfig::portable(tmp.path().to_path_buf(), None);
    let app = SyspadApp::with_folders(notes.clone(), folders);
    assert_eq!(app.templates, ["Change"]);
    assert_eq!(app.images.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["a.png"]);
    assert_eq!(app.attachments.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["b.pdf"]);
    assert!(!notes.join(".template").exists() && !notes.join(".attachments").exists());
    let note = fs::read_to_string(notes.join("20261213_101010-ops.md")).unwrap();
    assert_eq!(note, "# Ops\n![a.png](resources/images/a.png) [b.pdf](resources/attachments/b.pdf)\n");
    assert_eq!(app.status, None);
}

#[test]
fn failed_move_to_resources_is_shown() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(notes.join(".attachments")).unwrap();
    fs::write(notes.join(".attachments/a.png"), "png").unwrap();
    fs::write(notes.join("resources"), "a file").unwrap();
    let folders = crate::folder::FolderConfig::portable(tmp.path().to_path_buf(), None);
    let app = SyspadApp::with_folders(notes.clone(), folders);
    let status = app.status.clone().unwrap_or_default();
    assert!(status.starts_with("Can't "), "{status}");
    assert!(notes.join(".attachments/a.png").is_file());
}

#[test]
fn attachment_names_line_up_after_the_icons() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "a.txt", b"a");
    attach(tmp.path(), "a much longer name.txt", b"b");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    let left = |label: &str| h.get_by_label(label).rect().left();
    assert_eq!(left("a.txt"), left("a much longer name.txt"));
    assert!(left("a.txt") - h.get_all_by_label("🗑").next().unwrap().rect().right() < 16.0);
}

#[test]
fn enter_continues_list_in_editor() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "- a");
    press(&mut h, Modifiers::NONE, Key::Enter);
    type_text(&mut h, "b");
    assert_eq!(h.state().session.text, "- a\n- b");
}

#[test]
fn enter_on_plain_line_adds_newline() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a");
    press(&mut h, Modifiers::NONE, Key::Enter);
    type_text(&mut h, "b");
    assert_eq!(h.state().session.text, "a\nb");
}

#[test]
fn tab_indents_list_item() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "- item");
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert_eq!(h.state().session.text, "  - item");
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    assert_eq!(h.state().session.text, "- item");
}

#[test]
fn tab_indents_selected_lines_and_keeps_them() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a\nb");
    press(&mut h, Modifiers::SHIFT, Key::ArrowUp);
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert_eq!(h.state().session.text, "  a\n  b");
    press(&mut h, Modifiers::NONE, Key::Tab);
    assert_eq!(h.state().session.text, "    a\n    b");
}

#[test]
fn ctrl_t_inserts_timeline_line() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "alert");
    press(&mut h, Modifiers::COMMAND, Key::T);
    type_text(&mut h, "paged");
    let text = h.state().session.text.clone();
    let (first, entry) = text.split_once('\n').unwrap();
    assert_eq!(first, "alert");
    let b = entry.as_bytes();
    assert!(entry.starts_with("- ") && entry.ends_with(" paged") && entry.len() == 13, "{entry}");
    assert!(b[2].is_ascii_digit() && b[3].is_ascii_digit() && b[4] == b':' && b[5].is_ascii_digit() && b[6].is_ascii_digit());
}

#[test]
fn ctrl_t_does_nothing_in_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "alert");
    press(&mut h, Modifiers::COMMAND, Key::P);
    press(&mut h, Modifiers::COMMAND, Key::T);
    assert_eq!(h.state().session.text, "alert");
}

#[test]
fn ctrl_shift_v_pastes_code_block() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "ab");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::V);
    // The paste button test covers the paste request itself.
    assert!(h.state().paste_code);
    h.event(Event::Paste("\u{1b}[1mx\u{1b}[0m\n".into()));
    h.run();
    assert_eq!(h.state().session.text, "a\n```\nx\n```\nb");
}

#[test]
fn typing_after_code_paste_request_keeps_plain_paste() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::V);
    type_text(&mut h, "a");
    h.event(Event::Paste("x".into()));
    h.run();
    assert_eq!(h.state().session.text, "ax");
}

#[test]
fn alt_down_moves_line() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a\nb");
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    press(&mut h, Modifiers::ALT, Key::ArrowDown);
    assert_eq!(h.state().session.text, "b\na");
    press(&mut h, Modifiers::ALT, Key::ArrowUp);
    assert_eq!(h.state().session.text, "a\nb");
}

#[test]
fn line_keys_duplicate_and_delete() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a\nb");
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
    assert_eq!(h.state().session.text, "a\nb\nb");
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::K);
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::K);
    assert_eq!(h.state().session.text, "a");
}

#[test]
fn lines_menu_sorts_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "web02\nweb01");
    let at = h.get_by_role(Role::MultilineTextInput).rect().center();
    right_click(&mut h, at);
    h.get_by_label("Lines").hover();
    h.run();
    click_step(&mut h, "Sort");
    assert_eq!(h.state().session.text, "web01\nweb02");
}

fn draft_texts(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    let dir = h.state().drafts_dir.clone().unwrap();
    crate::drafts::list(&dir).into_iter().map(|(_, d)| d.text).collect()
}

/// Writes the draft now, whatever the clock of the frames says.
fn write_draft(h: &mut Harness<'_, SyspadApp>) {
    h.state_mut().draft_tick(1000.0);
    h.state_mut().draft_tick(2000.0);
    assert!(!draft_texts(h).is_empty());
}

fn with_drafts(notes: &Path, root: &Path) -> Harness<'static, SyspadApp> {
    let mut h = harness(notes);
    h.state_mut().use_drafts(root.to_path_buf());
    h
}

#[test]
fn unsaved_text_gets_a_draft_outside_the_notes_folder() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut h = with_drafts(notes.path(), root.path());
    type_text(&mut h, "disk full");
    write_draft(&mut h);
    assert_eq!(draft_texts(&h), ["disk full"]);
    assert!(names(notes.path()).is_empty());
}

#[test]
fn saving_deletes_the_draft() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut h = with_drafts(notes.path(), root.path());
    type_text(&mut h, "x");
    write_draft(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(draft_texts(&h).is_empty());
}

#[test]
fn discarding_deletes_the_draft() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut h = with_drafts(notes.path(), root.path());
    type_text(&mut h, "x");
    write_draft(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::W);
    h.get_by_label("Discard").click();
    h.run();
    assert!(draft_texts(&h).is_empty());
    assert!(names(notes.path()).is_empty());
}

#[test]
fn every_unsaved_tab_has_a_draft() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    two_notes(notes.path());
    let mut h = with_drafts(notes.path(), root.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "x");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "y");
    write_draft(&mut h);
    let mut texts = draft_texts(&h);
    texts.sort();
    assert_eq!(texts, ["ALPHAx", "BRAVOy"]);
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.state_mut().draft_tick(3000.0);
    assert_eq!(draft_texts(&h), ["ALPHAx"]);
    // A closed tab leaves no draft.
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    press(&mut h, Modifiers::COMMAND, Key::W);
    answer(&mut h, "Discard");
    h.state_mut().draft_tick(4000.0);
    assert!(draft_texts(&h).is_empty());
}

#[test]
fn restoring_a_draft_keeps_the_others_offered() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    leave_draft(notes.path(), root.path(), None, "infra", "a", 1);
    leave_draft(notes.path(), root.path(), None, "db", "b", 2);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_all_by_label("Restore").next().unwrap().click();
    h.run();
    h.get_by_label("Unsaved text found");
    h.get_by_label("Restore").click();
    h.run();
    assert!(h.query_by_label("Unsaved text found").is_none());
    let mut texts = h.state().tab_titles();
    texts.sort();
    assert_eq!(texts, ["a", "b"]);
}

/// Leaves a draft in `root` as a crashed run of syspad on `notes` would.
fn leave_draft(notes: &Path, root: &Path, note: Option<&str>, project: &str, text: &str, minute: u32) {
    let dir = root.join(crate::drafts::folder_id(notes));
    fs::create_dir_all(&dir).unwrap();
    let time = chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap().and_hms_opt(10, minute, 0).unwrap();
    let draft = crate::drafts::Draft { note: note.map(String::from), project: project.into(), time, text: text.into() };
    fs::write(dir.join(format!("{minute}-1.draft")), draft.to_text()).unwrap();
}

fn left_drafts(notes: &Path, root: &Path) -> Vec<String> {
    crate::drafts::list(&root.join(crate::drafts::folder_id(notes))).into_iter().map(|(_, d)| d.text).collect()
}

#[test]
fn start_lists_drafts_left_by_a_crash() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    leave_draft(notes.path(), root.path(), None, "infra", "a", 1);
    leave_draft(notes.path(), root.path(), Some("20261215_090000-db.md"), "db", "b", 2);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Unsaved text found");
    h.get_by_label_contains("New note · infra · 2026-12-15 10:01");
    h.get_by_label_contains("20261215_090000-db.md · db · 2026-12-15 10:02");
}

#[test]
fn restore_puts_the_draft_in_its_note() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let name = "20261215_090000-infra.md";
    fs::write(notes.path().join(name), "old").unwrap();
    leave_draft(notes.path(), root.path(), Some(name), "infra", "old and new", 1);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Restore").click();
    h.run();
    assert_eq!(h.state().session.text, "old and new");
    assert!(h.state().session.is_dirty());
    assert!(left_drafts(notes.path(), root.path()).is_empty());
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(fs::read_to_string(notes.path().join(name)).unwrap(), "old and new");
}

#[test]
fn restore_of_a_gone_note_makes_a_new_note() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    leave_draft(notes.path(), root.path(), Some("20261215_090000-infra.md"), "infra", "text", 1);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Restore").click();
    h.run();
    assert_eq!(h.state().session.text, "text");
    assert!(h.state().session.meta.is_none());
    assert_eq!(h.state().picker.input, "infra");
}

#[test]
fn discard_deletes_a_left_draft() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    leave_draft(notes.path(), root.path(), None, "infra", "a", 1);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Discard").click();
    h.run();
    assert!(left_drafts(notes.path(), root.path()).is_empty());
    assert_eq!(h.state().session.text, "");
    assert!(h.query_by_label("Unsaved text found").is_none());
}

#[test]
fn discard_all_and_later() {
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    leave_draft(notes.path(), root.path(), None, "infra", "a", 1);
    leave_draft(notes.path(), root.path(), None, "db", "b", 2);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Later").click();
    h.run();
    assert!(h.query_by_label("Unsaved text found").is_none());
    assert_eq!(left_drafts(notes.path(), root.path()).len(), 2);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Discard all").click();
    h.run();
    assert!(left_drafts(notes.path(), root.path()).is_empty());
}

fn look(dark: bool) -> super::editor::Look {
    let mut style = eframe::egui::Style { visuals: super::theme::visuals(dark), ..Default::default() };
    crate::fonts::editor_style(&mut style, 12.0);
    super::editor::Look::of(&style)
}

#[test]
fn highlight_job_keeps_the_text() {
    let text = "---\nCategory: Note\n---\n# T\nrun `ls` see https://x.org **b** [REDACTED]\n```\ncode\n```\n";
    let job = super::editor::highlight_job(text, &look(true));
    assert_eq!(job.text, text);
    let mut at = 0;
    for s in &job.sections {
        assert_eq!(s.byte_range.start.0, at);
        at = s.byte_range.end.0;
    }
    assert_eq!(at, text.len());
}

#[test]
fn strong_uses_the_bold_face() {
    let look = look(true);
    let job = super::editor::highlight_job("a **b** c\n# T\n", &look);
    let family = |text: &str| {
        let s = job.sections.iter().find(|s| job.text[s.byte_range.start.0..s.byte_range.end.0].starts_with(text)).expect(text);
        s.format.font_id.family.clone()
    };
    assert_eq!(family("**b**"), crate::fonts::bold_family(true));
    assert_eq!(family("# T"), crate::fonts::bold_family(true));
    assert_eq!(family("a "), crate::fonts::editor_family(true));
    // Only the family changes: the same size, so lines keep their height.
    assert!(job.sections.iter().all(|s| s.format.font_id.size == look.font.size));
}

#[test]
fn highlight_colours_follow_the_theme() {
    let (dark, light) = (look(true), look(false));
    assert_ne!(dark.code_bg, light.code_bg);
    assert_ne!(dark.link, light.link);
    let job = super::editor::highlight_job("# T\nx", &dark);
    assert_eq!(job.sections[0].format.color, dark.strong);
    assert_eq!(job.sections[1].format.color, dark.text);
}

#[test]
fn typing_in_highlighted_text_keeps_the_cursor() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "# a `b` c");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    type_text(&mut h, "X");
    assert_eq!(h.state().session.text, "# a `bX` c");
}

#[test]
fn status_bar_shows_the_cursor_position() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "ab\ncd");
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    h.get_by_label("Ln 2, Col 2");
}

#[test]
fn line_numbers_check_box_moves_the_text_and_is_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a\nb");
    let left = h.get_by_role(Role::MultilineTextInput).rect().left();
    h.get_by_label(super::editor::TEXT).click();
    h.run();
    h.get_by_label("Line numbers").click();
    h.run();
    assert!(h.state().settings.line_numbers);
    let saved = fs::read_to_string(crate::settings::path(tmp.path())).unwrap();
    assert!(saved.contains("line_numbers = true"));
    assert!(h.get_by_role(Role::MultilineTextInput).rect().left() > left);
}

fn numbered_note(h: &mut Harness<'_, SyspadApp>, lines: usize) {
    let text: Vec<String> = (1..=lines).map(|n| format!("line {n}")).collect();
    type_text(h, &text.join("\n"));
}

#[test]
fn ctrl_j_goes_to_a_line() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    numbered_note(&mut h, 500);
    press(&mut h, Modifiers::COMMAND, Key::J);
    type_text(&mut h, "412");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Go to line").is_none());
    h.get_by_label("Ln 412, Col 1");
    assert_eq!(h.state().session.text.lines().count(), 500);
}

#[test]
fn bad_line_keeps_the_box_open() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    numbered_note(&mut h, 10);
    press(&mut h, Modifiers::COMMAND, Key::J);
    type_text(&mut h, "11");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Go to line");
    h.get_by_label("Line 1 to 10");
}

#[test]
fn esc_closes_go_to_line_without_moving() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    numbered_note(&mut h, 10);
    press(&mut h, Modifiers::COMMAND, Key::J);
    type_text(&mut h, "3");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Go to line").is_none());
    h.get_by_label("Ln 10, Col 8");
}

#[test]
fn ctrl_j_in_preview_goes_back_to_the_editor() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    numbered_note(&mut h, 5);
    press(&mut h, Modifiers::COMMAND, Key::P);
    press(&mut h, Modifiers::COMMAND, Key::J);
    assert!(!h.state().preview);
    type_text(&mut h, "2:3");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Ln 2, Col 3");
}

fn palette(h: &mut Harness<'_, SyspadApp>, query: &str) {
    press(h, Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
    type_text(h, query);
}

#[test]
fn palette_lists_actions_with_their_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    palette(&mut h, "");
    h.get_by_label("Command palette");
    h.get_by_label("Redact secrets");
    h.get_by_label("Ctrl+S");
}

#[test]
fn ctrl_p_still_toggles_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::P);
    assert!(h.state().preview);
    assert!(h.query_by_label("Command palette").is_none());
}

#[test]
fn palette_runs_the_best_match() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "user=bob password=hunter2");
    palette(&mut h, "rdsc");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.state().session.text.contains("[REDACTED]"));
    assert!(h.query_by_label("Command palette").is_none());
}

#[test]
fn palette_save_saves() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "df -h");
    palette(&mut h, "save");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(names(tmp.path()).iter().filter(|n| n.ends_with(".md")).count(), 1);
}

#[test]
fn palette_esc_does_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a");
    palette(&mut h, "save");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Command palette").is_none());
    assert_eq!(h.state().session.text, "a");
    assert!(names(tmp.path()).iter().all(|n| !n.ends_with(".md")));
}

#[test]
fn palette_says_when_nothing_matches() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    palette(&mut h, "zzzz");
    h.get_by_label("No matching action");
}

#[test]
fn palette_keeps_actions_that_cannot_run() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::P);
    palette(&mut h, "paste as code");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Command palette");
    assert!(!h.state().paste_code);
}

#[test]
fn palette_has_every_editor_menu_item() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a");
    let buttons = |h: &Harness<'_, SyspadApp>| -> Vec<String> {
        use egui_kittest::kittest::NodeT;
        h.get_all_by_role(Role::Button).filter_map(|n| n.accesskit_node().label()).collect()
    };
    let before = buttons(&h);
    let at = h.get_by_role(Role::MultilineTextInput).rect().center();
    right_click(&mut h, at);
    h.get_by_label("Lines").hover();
    h.run();
    let names: Vec<String> = super::palette::Command::ALL.iter().map(|c| c.name()).collect();
    let menu: Vec<String> = buttons(&h).into_iter().filter(|l| !before.contains(l) && l != "Lines").collect();
    // Copy, Paste and the rest of the editor menu, and the eight Lines commands.
    assert!(menu.len() >= 15, "{menu:?}");
    for label in menu {
        // A button with a shortcut has it in its label.
        let label = label.split(" Ctrl+").next().unwrap_or(&label).split(" Alt+").next().unwrap_or(&label).to_string();
        let lines = format!("Lines: {label}");
        assert!(names.contains(&label) || names.contains(&lines), "{label} is not in the palette");
    }
}

/// Two notes; "Disk full" changed last.
fn two_changed_notes(dir: &Path) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let backup = dir.join("20261201_090000-db.md");
    fs::write(&backup, "# Backup plan\n").unwrap();
    fs::File::options().write(true).open(&backup).unwrap().set_modified(old).unwrap();
    fs::write(dir.join("20261130_090000-infra.md"), "# Disk full\n").unwrap();
}

#[test]
fn quick_open_finds_notes_by_title() {
    let tmp = tempfile::tempdir().unwrap();
    two_changed_notes(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    h.get_by_label("Quick open");
    type_text(&mut h, "disk");
    // Titles show as the sidebar shows them.
    h.get_by_label("# Disk full · infra");
    assert!(h.query_by_label("# Backup plan · db").is_none());
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "# Disk full\n");
    assert!(h.query_by_label("Quick open").is_none());
}

#[test]
fn quick_open_lists_the_last_changed_note_first() {
    let tmp = tempfile::tempdir().unwrap();
    two_changed_notes(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "# Disk full\n");
}

#[test]
fn quick_open_goes_to_the_open_tab() {
    let tmp = tempfile::tempdir().unwrap();
    two_changed_notes(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "disk");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "backup");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().tabs.len(), 2);
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "disk");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().tabs.len(), 2);
    assert_eq!(h.state().active, 0);
}

#[test]
fn quick_open_says_when_nothing_matches() {
    let tmp = tempfile::tempdir().unwrap();
    two_changed_notes(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "zzzz");
    h.get_by_label("No matching note");
}

#[test]
fn ctrl_number_switches_the_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::Num3);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Templates);
    press(&mut h, Modifiers::COMMAND, Key::Num5);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Images);
    press(&mut h, Modifiers::COMMAND, Key::Num1);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Notes);
}

#[test]
fn ctrl_number_waits_while_a_dialog_is_open() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().show_about = true;
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::Num2);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Notes);
}

#[test]
fn palette_switches_the_view() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
    type_text(&mut h, "view book");
    h.get_by_label("Ctrl+2");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Bookmarks);
}

/// Two notes in the Recent period of 2026-12-15, three older ones; only one old note holds "nginx".
fn recent_and_older(dir: &Path) {
    fs::write(dir.join("20261201_090000-infra.md"), "Disk full").unwrap();
    fs::write(dir.join("20261104_090000-infra.md"), "Kernel update").unwrap();
    fs::write(dir.join("20261031_090000-web.md"), "Reload nginx").unwrap();
    fs::write(dir.join("20260915_090000-db.md"), "Backup plan").unwrap();
    fs::write(dir.join("20250101_090000-db.md"), "Old year").unwrap();
}

#[test]
fn recent_is_the_default_period() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let dir = tmp.path().to_path_buf();
    let mut h = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).build_eframe(move |_| SyspadApp::new(dir));
    h.run();
    let today = chrono::Local::now().date_naive();
    assert_eq!(h.state().sidebar.period, crate::query::Period::recent(today));
    let period = h.get_by_role_and_label(Role::ComboBox, "Period:");
    assert!(period.value().is_some_and(|v| v == "Recent"), "{:?}", period.value());
    assert!(h.query_by_label("<").is_none());
}

#[test]
fn recent_hides_older_notes_behind_show_all() {
    let tmp = tempfile::tempdir().unwrap();
    recent_and_older(tmp.path());
    let mut h = harness_recent(tmp.path());
    h.get_by_label("2 notes");
    h.get_by_label_contains("3 older notes");
    assert!(h.query_by_label_contains("Backup plan").is_none());
    h.get_by_label("Show all").click();
    h.run();
    assert_eq!(h.state().sidebar.period, crate::query::Period::All);
    h.get_by_label("5 notes");
    assert!(h.query_by_label_contains("older note").is_none());
}

#[test]
fn recent_counts_one_older_note() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-infra.md"), "Disk full").unwrap();
    fs::write(tmp.path().join("20261031_090000-web.md"), "Reload nginx").unwrap();
    let h = harness_recent(tmp.path());
    h.get_by_label_contains("1 older note ");
}

#[test]
fn recent_with_nothing_hidden_has_no_older_row() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-infra.md"), "Disk full").unwrap();
    let h = harness_recent(tmp.path());
    h.get_by_label("1 note");
    assert!(h.query_by_label_contains("older note").is_none());
}

#[test]
fn recent_counts_only_notes_the_other_filters_show() {
    let tmp = tempfile::tempdir().unwrap();
    recent_and_older(tmp.path());
    let mut h = harness_recent(tmp.path());
    h.state_mut().sidebar.project = Some("db".into());
    h.run();
    h.get_by_label_contains("2 older notes");
}

#[test]
fn search_looks_past_the_recent_period() {
    let tmp = tempfile::tempdir().unwrap();
    recent_and_older(tmp.path());
    let mut h = harness_recent(tmp.path());
    h.state_mut().sidebar.query = "nginx".into();
    h.run();
    h.get_by_label_contains("Reload nginx");
    assert!(h.query_by_label_contains("older note").is_none());
}

#[test]
fn search_keeps_a_month_period() {
    let tmp = tempfile::tempdir().unwrap();
    recent_and_older(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.period = crate::query::Period::Month(2026, 12);
    h.state_mut().sidebar.query = "nginx".into();
    h.run();
    assert!(h.query_by_label_contains("Reload nginx").is_none());
}

#[test]
fn older_row_stays_in_sight_under_a_long_list() {
    let tmp = tempfile::tempdir().unwrap();
    for n in 0..60 {
        fs::write(tmp.path().join(format!("202612{:02}_{:02}0000-infra.md", n % 28 + 1, n % 24)), format!("Note {n}")).unwrap();
    }
    fs::write(tmp.path().join("20261031_090000-web.md"), "Reload nginx").unwrap();
    let h = harness_recent(tmp.path());
    let show_all = h.get_by_label("Show all").rect();
    assert!(show_all.bottom() <= h.ctx.content_rect().bottom(), "{show_all:?}");
}

#[test]
fn top_bar_buttons_show_icon_and_word_in_order() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    use super::editor::{FIND, METADATA, OUTLINE, PREVIEW, RUN, SAVE};
    let at = |name: &str| h.get_by_label(name).rect();
    let (save, preview, find, run) = (at(SAVE), at(PREVIEW), at(FIND), at(RUN));
    assert!(save.right() < preview.left() && preview.right() < find.left() && find.right() < run.left());
    let (metadata, outline, text) = (at(METADATA), at(OUTLINE), at(super::editor::TEXT));
    assert!(run.right() < metadata.left() && metadata.right() < outline.left() && outline.right() < text.left());
    // A word next to the icon makes a button clearly wider than high.
    for (name, rect) in [(SAVE, save), (PREVIEW, preview), (FIND, find), (RUN, run), (METADATA, metadata), (OUTLINE, outline)] {
        assert!(rect.width() > 2.0 * rect.height(), "{name} {rect:?}");
        assert!((rect.center().y - save.center().y).abs() < 2.0, "{name} not on the row");
    }
}

#[test]
fn preview_button_shows_its_state() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    use egui_kittest::kittest::NodeT;
    use eframe::egui::accesskit::Toggled;
    let toggled = |h: &Harness<'_, SyspadApp>| h.get_by_label(super::editor::PREVIEW).accesskit_node().toggled();
    assert_eq!(toggled(&h), Some(Toggled::False));
    h.get_by_label(super::editor::PREVIEW).click();
    h.run();
    assert!(h.state().preview);
    assert_eq!(toggled(&h), Some(Toggled::True));
}

#[test]
fn top_bar_has_no_copy_paste_or_project_label() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let h = harness(tmp.path());
    assert!(h.query_by_label("Copy").is_none());
    assert!(h.query_by_label("Paste").is_none());
    // The Project filter of the left panel keeps its label; the top bar has none.
    assert_eq!(h.query_all_by_label("Project:").count(), 1);
}



#[test]
fn task_count_is_in_the_status_bar_and_the_top_bar_keeps_its_row() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "- [x] one\n- [ ] two\n");
    let count = h.get_by_label("1/2 done").rect();
    let status = h.get_by_label_contains("Ln ").rect();
    assert!((count.center().y - status.center().y).abs() < 2.0, "{count:?} {status:?}");
    let (save, run) = (h.get_by_label(super::editor::SAVE).rect(), h.get_by_label(super::editor::RUN).rect());
    assert!((run.center().y - save.center().y).abs() < 2.0, "Run wrapped: {run:?}");
}

#[test]
fn narrow_window_hides_the_top_bar_words() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    use super::editor::{FIND, METADATA, OUTLINE, PREVIEW, RUN, SAVE};
    let names = [SAVE, PREVIEW, FIND, RUN, METADATA, OUTLINE];
    // Too narrow for the words, wide enough for the icons.
    h.set_size(eframe::egui::vec2(800.0, 700.0));
    h.run();
    let save = h.get_by_label(SAVE).rect();
    for name in names {
        let rect = h.get_by_label(name).rect();
        assert!((rect.center().y - save.center().y).abs() < 2.0, "{name} wrapped: {rect:?}");
        // Only the icon is left.
        assert!(rect.width() < 1.5 * rect.height(), "{name} still has its word: {rect:?}");
    }
    h.set_size(eframe::egui::vec2(1000.0, 700.0));
    h.run();
    for name in names {
        let rect = h.get_by_label(name).rect();
        assert!(rect.width() > 2.0 * rect.height(), "{name} has no word again: {rect:?}");
    }
}

#[test]
fn both_themes_use_syspad_colours() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let panel = |h: &Harness<'_, SyspadApp>| h.ctx.global_style().visuals.panel_fill;
    h.ctx.set_theme(eframe::egui::Theme::Light);
    h.run();
    assert_eq!(panel(&h), eframe::egui::Color32::from_rgb(0xf3, 0xf3, 0xf3));
    h.ctx.set_theme(eframe::egui::Theme::Dark);
    h.run();
    assert_eq!(panel(&h), eframe::egui::Color32::from_rgb(0x20, 0x21, 0x24));
}

#[test]
fn settings_window_turns_line_numbers_on() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    open_settings(&mut h);
    h.get_by_label("Number the lines at the left of the editor").click();
    h.run();
    assert!(h.state().settings.line_numbers);
    assert!(conf(tmp.path()).contains("line_numbers = true"));
}

/// syspad with the folder choice and the look in `bin/syspad.conf`, as the real program.
fn harness_machine(tmp: &Path) -> (Harness<'static, SyspadApp>, crate::folder::FolderConfig) {
    let folders = crate::folder::FolderConfig::portable(tmp.join("bin"), None);
    let (notes, f) = (tmp.join("notes"), folders.clone());
    fs::create_dir_all(&notes).unwrap();
    let mut h = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).build_eframe(move |_| SyspadApp::with_folders(notes, f));
    h.run();
    (h, folders)
}

#[test]
fn look_is_kept_for_this_computer() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders) = harness_machine(tmp.path());
    open_settings(&mut h);
    h.get_by_label("This computer");
    h.get_by_label("This notes folder");
    h.get_by_label_contains("bin/syspad.conf");
    h.get_by_label("Dark").click();
    h.get_by_label("Number the lines at the left of the editor").click();
    h.run();
    let machine = folders.text().unwrap();
    assert!(machine.contains("theme = dark\n") && machine.contains("line_numbers = true\n"));
    let folder = conf(&tmp.path().join("notes"));
    assert!(!folder.contains("theme") && !folder.contains("line_numbers"));
    assert!(folder.contains("git_sync_interval = 5"));
}

#[test]
fn look_of_the_folder_moves_to_this_computer_once() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(&notes).unwrap();
    fs::write(crate::settings::path(&notes), "theme = dark\nfont_size = 17\ngit_sync_interval = 15\n").unwrap();
    fs::create_dir_all(tmp.path().join("bin")).unwrap();
    fs::write(tmp.path().join("bin/syspad.conf"), format!("notes = {}\n", notes.display())).unwrap();
    let (h, folders) = harness_machine(tmp.path());
    let s = &h.state().settings;
    assert_eq!((s.theme, s.font_size, s.git_sync_interval), (crate::settings::Theme::Dark, 17.0, 15));
    let machine = folders.text().unwrap();
    assert!(machine.contains("theme = dark\n") && machine.contains("font_size = 17\n"));
    assert_eq!(folders.load(), Some(notes.clone()));
    let folder = conf(&notes);
    assert!(!folder.contains("theme") && !folder.contains("font_size"));
    assert!(folder.contains("git_sync_interval = 15"));
    // From now on the machine wins over an old line in a folder.
    fs::write(crate::settings::path(&notes), "theme = light\n").unwrap();
    drop(h);
    let (h, _) = harness_machine(tmp.path());
    assert_eq!(h.state().settings.theme, crate::settings::Theme::Dark);
}

#[test]
fn another_folder_keeps_the_look_and_brings_its_sync_timing() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders) = harness_machine(tmp.path());
    h.state_mut().change_font_size(4.0);
    let other = tmp.path().join("other");
    fs::create_dir_all(&other).unwrap();
    fs::write(crate::settings::path(&other), "font_size = 30\ngit_sync_interval = 15\n").unwrap();
    h.state_mut().use_folder(other.clone());
    h.run();
    let s = &h.state().settings;
    assert_eq!((s.font_size, s.git_sync_interval), (crate::settings::DEFAULT_SIZE + 4.0, 15));
    assert_eq!(folders.load(), Some(other));
    assert!(folders.text().unwrap().contains(&format!("font_size = {}\n", crate::settings::DEFAULT_SIZE + 4.0)));
}

#[test]
fn the_folder_in_use_starts_the_repository_list() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders) = harness_machine(tmp.path());
    let notes = tmp.path().join("notes");
    assert_eq!(folders.repos(), vec![crate::repos::Repo { name: "notes".into(), dir: notes.clone(), url: None }]);
    assert!(folders.text().unwrap().contains(&format!("repository = notes | {}\n", notes.display())));
    // Another folder is added once, with a name of its own.
    let other = tmp.path().join("more/notes");
    fs::create_dir_all(&other).unwrap();
    h.state_mut().use_folder(other.clone());
    h.state_mut().use_folder(notes.clone());
    h.state_mut().use_folder(other.clone());
    let names: Vec<String> = folders.repos().into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["notes", "notes 2"]);
    assert_eq!(h.state().repos.len(), 2);
    assert_eq!(folders.load(), Some(other));
}

#[test]
fn a_git_folder_keeps_its_upstream_but_not_a_password() {
    let r = repo();
    let server = with_upstream(&r);
    let (mut h, folders) = harness_machine(&r.tmp.path().join("machine"));
    h.state_mut().git_options = r.options();
    h.state_mut().use_folder(r.notes.clone());
    let added = folders.repos().pop().unwrap();
    assert_eq!(added.url.as_deref(), server.to_str());
    assert!(folders.text().unwrap().contains(&format!(" | {}\n", server.display())));
    // A token in the address stays out of syspad.conf.
    let infra = r.init("infra");
    let git = r.git_in(&infra);
    git.run(&["remote", "add", "origin", "https://user:secret@example.com/infra.git"]).unwrap();
    git.run(&["commit", "-q", "--allow-empty", "-m", "first"]).unwrap();
    git.run(&["config", "branch.main.remote", "origin"]).unwrap();
    git.run(&["config", "branch.main.merge", "refs/heads/main"]).unwrap();
    h.state_mut().use_folder(infra.clone());
    let added = folders.repos().pop().unwrap();
    assert_eq!((added.dir, added.url), (infra, None));
    assert!(!folders.text().unwrap().contains("secret"));
    assert_eq!(h.state().status.as_deref(), Some("The remote address of infra holds a user name or password, so it is not kept"));
}

/// syspad on `notes` with `Work` and a missing `Gone` in the list. Returns the Work folder.
fn harness_repos(tmp: &Path) -> (Harness<'static, SyspadApp>, crate::folder::FolderConfig, std::path::PathBuf) {
    let (notes, work) = (tmp.join("notes"), tmp.join("work"));
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_110000-ccc.md"), "CHARLIE").unwrap();
    fs::create_dir_all(tmp.join("bin")).unwrap();
    let list = format!(
        "notes = {}\nrepository = notes | {}\nrepository = Work | {}\nrepository = Gone | {}\n",
        notes.display(),
        notes.display(),
        work.display(),
        tmp.join("gone").display()
    );
    fs::write(tmp.join("bin/syspad.conf"), list).unwrap();
    let (mut h, folders) = harness_machine(tmp);
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.run();
    (h, folders, work)
}

fn open_repos(h: &mut Harness<'_, SyspadApp>) {
    h.get_by_role_and_label(Role::ComboBox, "Repository").click();
    h.run();
}

#[test]
fn repository_dropdown_switches_after_asking_about_unsaved_text() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders, work) = harness_repos(tmp.path());
    type_text(&mut h, "df -h");
    open_repos(&mut h);
    h.get_by_label("not found");
    h.get_by_label("Add folder…");
    h.get_by_label("Work").click();
    h.run();
    answer(&mut h, "Save");
    assert_eq!(h.state().store.dir(), work.as_path());
    assert_eq!(folders.load(), Some(work));
    let saved: Vec<String> = names(&tmp.path().join("notes")).into_iter().filter(|n| n.ends_with(".md")).collect();
    assert_eq!(saved.len(), 1);
    assert!(read(&tmp.path().join("notes"), &saved[0]).contains("df -h"));
    assert_eq!(h.state().notes.len(), 1);
}

/// The Work folder of `harness_repos` as a git checkout on branch `ops`.
fn work_on_branch(work: &Path) {
    fs::create_dir_all(work.join(".git")).unwrap();
    fs::write(work.join(".git/HEAD"), "ref: refs/heads/ops\n").unwrap();
}

#[test]
fn repository_row_hovers_over_its_width() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, work) = harness_repos(tmp.path());
    work_on_branch(&work);
    open_repos(&mut h);
    let row = h.get_by_role_and_label(Role::Button, "Work").rect();
    let branch = h.get_by_label("ops").rect();
    assert!(row.right() >= branch.right() && row.left() < branch.left(), "row {row:?} does not cover its branch {branch:?}");
}

#[test]
fn repository_row_click_on_the_branch_switches() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, work) = harness_repos(tmp.path());
    work_on_branch(&work);
    open_repos(&mut h);
    let gone = h.get_by_label("not found").rect().center();
    click_at(&mut h, gone);
    assert_eq!(h.state().store.dir(), tmp.path().join("notes"));
    open_repos(&mut h);
    let at = h.get_by_label("ops").rect().center();
    click_at(&mut h, at);
    assert_eq!(h.state().store.dir(), work.as_path());
}

#[test]
fn a_missing_repository_cant_be_picked() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, _) = harness_repos(tmp.path());
    open_repos(&mut h);
    h.get_by_label("Gone").click();
    h.run();
    assert_eq!(h.state().store.dir(), tmp.path().join("notes"));
}

#[test]
fn ctrl_shift_o_opens_the_repository_dropdown() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, _) = harness_repos(tmp.path());
    assert!(h.query_by_label("Work").is_none());
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::O);
    h.run();
    h.get_by_label("Work");
    // Not quick open.
    assert!(h.query_by_label("Quick open").is_none());
}

#[test]
fn palette_switches_repository() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, work) = harness_repos(tmp.path());
    palette(&mut h, "repository");
    h.get_by_label("Repository: Gone");
    h.get_by_label("Repository: notes");
    type_text(&mut h, " work");
    assert!(h.query_by_label("Repository: Gone").is_none());
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.run();
    assert_eq!(h.state().store.dir(), work.as_path());
}

#[test]
fn add_folder_opens_the_folder_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, _) = harness_repos(tmp.path());
    open_repos(&mut h);
    h.get_by_label("Add folder…").click();
    h.run();
    h.get_by_label("Use this folder");
}

#[test]
fn repository_dropdown_sits_in_the_status_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let (h, _, _) = harness_repos(tmp.path());
    let repo = h.get_by_role_and_label(Role::ComboBox, "Repository").rect();
    let view = h.get_by_role_and_label(Role::ComboBox, "View").rect();
    // The status bar is the bottom row of the 700 points high window, and the dropdown starts it.
    assert!(repo.bottom() > 680.0 && repo.left() < 20.0, "repository dropdown at {repo:?}");
    let lines = h.get_by_label_contains("lines").rect();
    assert!(repo.right() < lines.left(), "dropdown {repo:?} is not left of {lines:?}");
    assert!(view.bottom() < 100.0);
}

#[test]
fn menu_and_view_share_a_row_with_repositories() {
    let tmp = tempfile::tempdir().unwrap();
    let (h, _, _) = harness_repos(tmp.path());
    let menu = h.get_by_label("Menu").rect();
    let view = h.get_by_role_and_label(Role::ComboBox, "View").rect();
    assert!((menu.center().y - view.center().y).abs() < 4.0, "menu {menu:?} and view {view:?} are on different rows");
    assert!(view.left() > menu.right());
}

#[test]
fn a_long_repository_name_is_cut() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir_all(tmp.path().join("bin")).unwrap();
    let name = "A very long repository name that goes on and on and on, really";
    fs::write(tmp.path().join("bin/syspad.conf"), format!("notes = {0}\nrepository = {name} | {0}\n", notes.display())).unwrap();
    let (h, _) = harness_machine(tmp.path());
    let repo = h.get_by_role_and_label(Role::ComboBox, "Repository").rect();
    assert!(repo.width() <= 200.0, "dropdown {repo:?} is too wide");
}

#[test]
fn repository_dropdown_opens_upward() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, _, _) = harness_repos(tmp.path());
    open_repos(&mut h);
    let repo = h.get_by_role_and_label(Role::ComboBox, "Repository").rect();
    let add = h.get_by_label("Add folder…").rect();
    assert!(add.bottom() <= repo.top(), "list item {add:?} is not above {repo:?}");
    assert!(h.get_by_role_and_label(Role::Button, "Work").rect().width() >= 250.0);
}

#[test]
fn no_repository_dropdown_without_syspad_conf() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    assert!(h.query_by_role_and_label(Role::ComboBox, "Repository").is_none());
}


fn manage_repos(h: &mut Harness<'_, SyspadApp>) {
    open_repos(h);
    h.get_by_label("Manage repositories…").click();
    h.run();
    h.get_by_label("Repositories");
}

/// Puts a new name in the name field of a folder.
fn rename_repo(h: &mut Harness<'_, SyspadApp>, dir: &Path, name: &str) {
    h.get_by_label(&format!("Name of {}", dir.display())).click();
    h.run();
    press(h, Modifiers::COMMAND, Key::A);
    type_text(h, name);
}

fn repo_names(folders: &crate::folder::FolderConfig) -> Vec<String> {
    folders.repos().into_iter().map(|r| r.name).collect()
}

#[test]
fn manage_window_renames_moves_and_removes() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders, work) = harness_repos(tmp.path());
    manage_repos(&mut h);
    rename_repo(&mut h, &work, "Infra docs");
    assert_eq!(repo_names(&folders), ["notes", "Infra docs", "Gone"]);
    h.get_all_by_label("Move down").next().unwrap().click();
    h.run();
    assert_eq!(repo_names(&folders), ["Infra docs", "notes", "Gone"]);
    h.get_all_by_label("Move up").nth(2).unwrap().click();
    h.run();
    assert_eq!(repo_names(&folders), ["Infra docs", "Gone", "notes"]);
    h.get_all_by_label("Remove").next().unwrap().click();
    h.run();
    assert_eq!(repo_names(&folders), ["Gone", "notes"]);
    // Its files stay.
    assert!(work.join("20261203_110000-ccc.md").exists());
    // The folder in use stays in the list.
    h.get_all_by_label("Remove").nth(1).unwrap().click();
    h.run();
    assert_eq!(repo_names(&folders), ["Gone", "notes"]);
    h.get_by_label("Close").click();
    h.run();
    assert!(h.query_by_label("Repositories").is_none());
    assert_eq!(h.state().store.dir(), tmp.path().join("notes"));
}

#[test]
fn manage_window_opens_a_repository_folder() {
    use egui_kittest::kittest::NodeT;
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders, work) = harness_repos(tmp.path());
    let opened = fake_opener(h.state_mut(), Ok(()));
    manage_repos(&mut h);
    h.get_all_by_label("Open folder").nth(1).unwrap().click();
    h.run();
    assert_eq!(*opened.lock().unwrap(), [work]);
    // A missing folder can't be opened.
    let gone = h.get_all_by_label("Open folder").nth(2).unwrap();
    assert!(gone.accesskit_node().is_disabled());
    // Opening changes nothing in the list.
    assert_eq!(repo_names(&folders), ["notes", "Work", "Gone"]);
}

#[test]
fn a_name_that_cant_be_kept_is_not_saved() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders, work) = harness_repos(tmp.path());
    manage_repos(&mut h);
    rename_repo(&mut h, &work, "a|b");
    h.get_by_label("A name can't be empty or hold |");
    assert_eq!(repo_names(&folders), ["notes", "Work", "Gone"]);
    rename_repo(&mut h, &work, " ");
    h.get_by_label("A name can't be empty or hold |");
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(h.state().repos[1].name, "Work");
    assert_eq!(repo_names(&folders), ["notes", "Work", "Gone"]);
}

/// A failed pull with its report, as the git thread sends them.
fn inject_problem(h: &mut Harness<'_, SyspadApp>, stderr: &str) -> crate::problem::Report {
    use crate::problem::{Ran, State};
    let error = crate::git::GitError::Failed(stderr.lines().next().unwrap_or("").to_string());
    let ran = Ran { args: ["pull", "-q", "--rebase", "--autostash", "origin", "main"].map(String::from).to_vec(), code: Some(1), stdout: String::new(), stderr: stderr.into() };
    let upstream = crate::git::Upstream { remote: "origin".into(), branch: "main".into(), url: "https://jdoe:secret@gitlab.example.com/notes.git".into() };
    let state = State { on_branch: true, branch: "main".into(), upstream: Some(upstream), git_version: "git version 2.47.1".into(), ..Default::default() };
    // The worker builds the report on its own thread, which has no language set.
    let report = {
        let error = error.clone();
        std::thread::spawn(move || crate::problem::classify(&error, &[ran], &state, false)).join().unwrap()
    };
    h.state_mut().on_sync_event(crate::git::Event::NotSynced(error));
    h.state_mut().on_sync_event(crate::git::Event::Problem(Box::new(report.clone())));
    h.run();
    report
}

#[test]
fn spanish_problem_report() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    set_language(&mut h, crate::i18n::Lang::Es);
    let report = inject_problem(&mut h, OFFLINE);
    assert_eq!(report.title, "Can't reach gitlab.example.com");
    let ctx = h.ctx.clone();
    h.state_mut().open_sync_window(&ctx);
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    h.get_by_label("No se puede llegar a gitlab.example.com");
    h.get_by_label_contains("Por qué: git no pudo conectar con gitlab.example.com");
    h.get_by_label("Copiar detalles").click();
    h.step();
    let text = copied(&h).join("\n");
    assert!(text.contains("Can't reach gitlab.example.com") && text.contains("Why: git could not connect"), "{text}");
}

const OFFLINE: &str = "fatal: unable to access 'https://jdoe:secret@gitlab.example.com/notes.git/': Could not resolve host: gitlab.example.com";

#[test]
fn sync_window_shows_report() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let report = inject_problem(&mut h, OFFLINE);
    sync_window(&mut h);
    h.get_by_label("Can't reach gitlab.example.com");
    h.get_by_label(&format!("Why: {}", report.why));
    h.get_by_label(&format!("1. {}", report.steps[0]));
    h.get_by_label("Git output");
    // The output stays folded until the user opens it.
    assert!(h.query_by_label_contains("Could not resolve host").is_none());
    h.get_by_label("Retry sync");
}

#[test]
fn copy_details_from_the_window() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_problem(&mut h, OFFLINE);
    sync_window(&mut h);
    h.get_by_label("Copy details").click();
    h.step();
    let text = copied(&h).join("\n");
    assert!(text.contains("https://***:***@gitlab.example.com/notes.git"), "{text}");
    assert!(!text.contains("secret") && text.contains("Problem: network"), "{text}");
}

#[test]
fn status_opens_report() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_problem(&mut h, OFFLINE);
    assert_eq!(h.state().sync.error.as_deref(), Some("Can't reach gitlab.example.com"));
    h.get_by_label("⚠ Not synced").click();
    let _ = h.try_run();
    settle(&mut h, |a| a.sync.window.check.is_some());
    h.run();
    h.get_by_label("Can't reach gitlab.example.com");
}

#[test]
fn success_clears_report() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_problem(&mut h, OFFLINE);
    assert!(h.state().sync.report.is_some());
    let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap().and_hms_opt(9, 30, 0).unwrap();
    h.state_mut().on_sync_event(crate::git::Event::Synced { at, synced: Default::default() });
    h.run();
    assert!(h.state().sync.report.is_none());
    h.get_by_label("✔ Synced 09:30");
}

#[test]
fn retry_starts_sync() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_problem(&mut h, OFFLINE);
    sync_window(&mut h);
    let before = h.state().sync.syncs;
    h.get_by_label("Retry sync").click();
    let _ = h.try_run();
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running);
}

/// A leftover rebase report, as the git thread sends it.
fn inject_leftover(h: &mut Harness<'_, SyspadApp>) {
    let error = crate::git::GitError::Busy("rebase");
    let state = crate::problem::State { busy: Some("rebase"), on_branch: true, branch: "main".into(), ..Default::default() };
    let report = crate::problem::classify(&error, &[], &state, false);
    h.state_mut().on_sync_event(crate::git::Event::NotSynced(error));
    h.state_mut().on_sync_event(crate::git::Event::Problem(Box::new(report)));
    h.run();
}

#[test]
fn user_fix_pauses_timer() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_leftover(&mut h);
    let before = h.state().sync.syncs;
    h.state_mut().sync.next_sync = 0.0;
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let _ = h.try_run();
    }
    assert_eq!(h.state().sync.syncs, before);
    assert!(!h.state().sync.running);
    sync_now(&mut h);
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running);
}

#[test]
fn network_keeps_timer() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    inject_problem(&mut h, OFFLINE);
    let before = h.state().sync.syncs;
    h.state_mut().sync.next_sync = 0.0;
    h.run();
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running);
}

#[test]
fn problem_goes_to_sync_log() {
    let r = repo();
    let program = r.tmp.path().join("program");
    fs::create_dir_all(&program).unwrap();
    let folders = crate::folder::FolderConfig::portable(program.clone(), None);
    let mut app = SyspadApp::with_folders(r.notes.clone(), folders);
    let error = crate::git::GitError::Failed("x".into());
    let ran = crate::problem::Ran { args: vec!["pull".into()], code: Some(1), stdout: String::new(), stderr: OFFLINE.into() };
    let report = crate::problem::classify(&error, &[ran], &Default::default(), false);
    app.on_sync_event(crate::git::Event::Problem(Box::new(report)));
    let log = fs::read_to_string(program.join("sync.log")).unwrap();
    assert!(log.contains("Problem: network") && log.contains("***:***@gitlab.example.com") && !log.contains("secret"), "{log}");
    assert!(!r.notes.join("sync.log").exists());
}

/// A report built from this state and git output, after a failed sync.
fn inject_report(h: &mut Harness<'_, SyspadApp>, error: crate::git::GitError, stderr: &str, state: crate::problem::State) {
    let runs: Vec<crate::problem::Ran> = if stderr.is_empty() {
        Vec::new()
    } else {
        vec![crate::problem::Ran { args: vec!["commit".into()], code: Some(128), stdout: String::new(), stderr: stderr.into() }]
    };
    let report = crate::problem::classify(&error, &runs, &state, false);
    h.state_mut().on_sync_event(crate::git::Event::NotSynced(error));
    h.state_mut().on_sync_event(crate::git::Event::Problem(Box::new(report)));
    h.run();
}

/// An unfinished rebase in the notes folder, with its report shown in the sync window.
fn leftover_in_window(r: &TestRepo, on_branch: bool) -> (Harness<'static, SyspadApp>, std::path::PathBuf) {
    let mut h = synced_harness(r);
    let dir = r.notes.join(".git/rebase-merge");
    fs::create_dir_all(&dir).unwrap();
    let state = crate::problem::State { busy: Some("rebase"), on_branch, branch: "main".into(), ..Default::default() };
    inject_report(&mut h, crate::git::GitError::Busy("rebase"), "", state);
    sync_window(&mut h);
    (h, dir)
}

#[test]
fn fix_cancel_runs_nothing() {
    let r = repo();
    with_upstream(&r);
    let (mut h, dir) = leftover_in_window(&r, true);
    h.get_by_label("Quit the unfinished rebase").click();
    h.run();
    h.get_by_label("git rebase --quit");
    h.get_by_label("Cancel").click();
    h.run();
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let _ = h.try_run();
    }
    assert!(dir.exists());
    assert!(h.state().sync.fix.is_none());
}

#[test]
fn fix_quit_runs_and_syncs() {
    let r = repo();
    with_upstream(&r);
    let (mut h, dir) = leftover_in_window(&r, true);
    let before = h.state().sync.syncs;
    h.get_by_label("Quit the unfinished rebase").click();
    h.run();
    h.get_by_label("Run fix").click();
    let _ = h.try_run();
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running && a.sync.last.is_some());
    assert!(!dir.exists());
    assert!(h.state().sync.report.is_none());
}

#[test]
fn no_quit_when_detached() {
    let r = repo();
    with_upstream(&r);
    let (h, _) = leftover_in_window(&r, false);
    assert!(h.query_by_label("Quit the unfinished rebase").is_none());
}

#[test]
fn recent_lock_not_removable() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let lock = r.notes.join(".git/index.lock");
    fs::write(&lock, "").unwrap();
    let stderr = format!("fatal: Unable to create '{}': File exists.", lock.display());
    inject_report(&mut h, crate::git::GitError::Failed(stderr.clone()), &stderr, Default::default());
    sync_window(&mut h);
    assert!(h.query_by_label("Remove lock file").is_none());
    h.get_by_label_contains("is recent");
    close_sync_window(&mut h);
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    fs::File::options().write(true).open(&lock).unwrap().set_modified(old).unwrap();
    sync_window(&mut h);
    h.get_by_label("Remove lock file").click();
    h.run();
    h.get_by_label("Run fix").click();
    let _ = h.try_run();
    settle(&mut h, |_| !lock.exists());
}

#[test]
fn identity_refuses_bad_email() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let git = r.git();
    git.run(&["config", "--unset", "user.name"]).unwrap();
    git.run(&["config", "--unset", "user.email"]).unwrap();
    inject_report(&mut h, crate::git::GitError::Failed("x".into()), "*** Please tell me who you are.", Default::default());
    sync_window(&mut h);
    h.get_by_label("Set name and email").click();
    h.run();
    h.state_mut().sync.window.name = "Ana".into();
    h.state_mut().sync.window.email = "ana".into();
    h.run();
    h.get_by_label("Run fix").click();
    h.run();
    assert!(h.state().sync.fix.is_some(), "a bad email closes nothing");
    assert_eq!(git.output(&["config", "--local", "user.email"]).unwrap().stdout, "");
    h.state_mut().sync.window.email = "ana@example.com".into();
    h.run();
    h.get_by_label("Run fix").click();
    let _ = h.try_run();
    settle(&mut h, |_| git.output(&["config", "--local", "user.email"]).unwrap().stdout.trim() == "ana@example.com");
}

const TRACKER_OPEN: &str = "Tracker.xlsx is open in another program";

/// A synced window over `notes` with a tracked `Tracker.xlsx` open in Excel, which the server changed.
fn tracker_open_harness(r: &TestRepo) -> Harness<'static, SyspadApp> {
    let server = with_upstream(r);
    let git = r.git();
    fs::write(r.notes.join("Tracker.xlsx"), "v1").unwrap();
    git.run(&["add", "Tracker.xlsx"]).unwrap();
    git.run(&["commit", "-q", "-m", "tracker"]).unwrap();
    git.run(&["push", "-q"]).unwrap();
    let mut h = synced_harness(r);
    let other = crate::git::tests::clone(r, &server, "other");
    fs::write(other.join("Tracker.xlsx"), "v2").unwrap();
    let og = r.git_in(&other);
    og.run(&["commit", "-q", "-am", "other tracker"]).unwrap();
    og.run(&["push", "-q"]).unwrap();
    fs::write(r.notes.join("~$Tracker.xlsx"), "owner").unwrap();
    let before = h.state().sync.syncs;
    sync_now(&mut h);
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running && a.sync.report.is_some());
    h.run();
    h
}

#[test]
fn file_open_in_status() {
    let r = repo();
    let h = tracker_open_harness(&r);
    let report = h.state().sync.report.clone().unwrap();
    assert_eq!((report.kind, report.title.as_str()), (crate::problem::Kind::FileOpen, TRACKER_OPEN));
    assert_eq!(h.state().sync.error.as_deref(), Some(TRACKER_OPEN));
    h.get_by_label("⚠ Not synced");
    assert_eq!(fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "v1");
}

#[test]
fn file_open_timer() {
    let r = repo();
    let mut h = tracker_open_harness(&r);
    let before = h.state().sync.syncs;
    h.state_mut().sync.next_sync = 0.0;
    h.run();
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running);
    assert_eq!(h.state().sync.error.as_deref(), Some(TRACKER_OPEN));
}

#[test]
fn file_open_clears() {
    let r = repo();
    let mut h = tracker_open_harness(&r);
    // Excel closed: its owner file is gone.
    fs::remove_file(r.notes.join("~$Tracker.xlsx")).unwrap();
    let before = h.state().sync.syncs;
    sync_now(&mut h);
    settle(&mut h, |a| a.sync.syncs > before && !a.sync.running);
    h.run();
    assert!(h.state().sync.report.is_none());
    assert!(h.state().sync.error.is_none());
    h.get_by_label_contains("✔ Synced");
    assert_eq!(fs::read_to_string(r.notes.join("Tracker.xlsx")).unwrap(), "v2");
}

#[test]
fn file_open_is_logged() {
    let r = repo();
    let program = r.tmp.path().join("program");
    fs::create_dir_all(&program).unwrap();
    let folders = crate::folder::FolderConfig::portable(program.clone(), None);
    let mut app = SyspadApp::with_folders(r.notes.clone(), folders);
    let error = crate::git::GitError::Open(vec![("Tracker.xlsx".into(), "~$Tracker.xlsx".into())]);
    let report = crate::problem::classify(&error, &[], &Default::default(), false);
    app.on_sync_event(crate::git::Event::Problem(Box::new(report)));
    let log = fs::read_to_string(program.join("sync.log")).unwrap();
    assert!(log.contains("Problem: file-open") && log.contains(TRACKER_OPEN) && log.contains("~$Tracker.xlsx"), "{log}");
}

#[test]
fn check_in_git_output() {
    let r = repo();
    with_upstream(&r);
    let mut h = synced_harness(&r);
    let state = crate::problem::State { check: Some("Before the pull: rewrites a.xlsx; locked: none".into()), ..Default::default() };
    inject_report(&mut h, crate::git::GitError::Failed("x".into()), "error: unable to unlink old 'a.xlsx': Invalid argument", state);
    sync_window(&mut h);
    h.get_by_label("Git output").click();
    h.run();
    h.get_by_label("Before the pull: rewrites a.xlsx; locked: none");
}

/// Notes on two days: Alpha (web, 09:05) and Bravo (db, 10:00) on 2026-12-17, Delta (db, 08:00) on 2026-12-15.
fn notes_on_two_days(dir: &Path) {
    fs::write(dir.join("20261217_090500-web.md"), "Alpha").unwrap();
    fs::write(dir.join("20261217_100000-db.md"), "Bravo").unwrap();
    fs::write(dir.join("20261215_080000-db.md"), "Delta").unwrap();
}

/// Label of a year, month or day row, open or closed: `2026`, `12 December` or `17 Thu`, then the count.
fn group_label(text: &str, count: usize, open: bool) -> String {
    use egui_phosphor::regular as ph;
    format!("{} {text} ({count})", if open { ph::CARET_DOWN } else { ph::CARET_RIGHT })
}

/// Label of the day row of a `YYYY-MM-DD` date, open or closed.
fn day_label(day: &str, count: usize, open: bool) -> String {
    let date = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
    group_label(&date.format("%d %a").to_string(), count, open)
}

/// Opens the year, month and day of a `YYYY-MM-DD` date in the notes list, each one that is closed.
fn open_day(h: &mut Harness<'_, SyspadApp>, day: &str) {
    use egui_phosphor::regular as ph;
    let date = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").unwrap();
    let mut top = f32::MIN;
    for text in [date.format("%Y "), date.format("%m %B "), date.format("%d %a ")].map(|f| f.to_string()) {
        // The first row with this label below its parent: a month or day label can repeat in another year.
        let row = |caret: &str| {
            h.query_all_by_label_contains(&format!("{caret} {text}(")).map(|n| n.rect().top()).filter(|t| *t > top).reduce(f32::min)
        };
        let (open, closed) = (row(ph::CARET_DOWN), row(ph::CARET_RIGHT));
        match (open, closed) {
            (Some(o), Some(c)) if o < c => top = o,
            (_, Some(c)) => {
                top = c;
                h.query_all_by_label_contains(&format!("{} {text}(", ph::CARET_RIGHT)).find(|n| n.rect().top() == c).unwrap().click();
                h.run();
            }
            (Some(o), None) => top = o,
            (None, None) => panic!("no row {text}"),
        }
    }
}

#[test]
fn notes_list_has_a_row_per_day() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let h = harness(tmp.path());
    let newest = h.get_by_label(&day_label("2026-12-17", 2, true)).rect();
    let alpha = h.get_by_label_contains("Alpha").rect();
    let older = h.get_by_label(&day_label("2026-12-15", 1, false)).rect();
    assert!(newest.top() < alpha.top() && alpha.top() < older.top());
    assert!(h.query_by_label_contains("Delta").is_none(), "the older day starts closed");
}

#[test]
fn days_without_listed_notes_have_no_row() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("web".into());
    h.run();
    h.get_by_label(&day_label("2026-12-17", 1, true));
    assert!(h.query_by_label_contains("2026-12-15").is_none());
}

#[test]
fn day_row_click_expands_and_collapses() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    h.get_by_label(&day_label("2026-12-15", 1, false)).click();
    h.run();
    h.get_by_label(&day_label("2026-12-15", 1, true));
    h.get_by_label_contains("Delta");
    h.get_by_label(&day_label("2026-12-15", 1, true)).click();
    h.run();
    assert!(h.query_by_label_contains("Delta").is_none());
    h.get_by_label(&day_label("2026-12-17", 2, true)).click();
    h.run();
    assert!(h.query_by_label_contains("Alpha").is_none());
}

#[test]
fn rows_follow_each_other_without_holes() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let h = harness(tmp.path());
    let rects = [&day_label("2026-12-17", 2, true), "Bravo", "Alpha"].map(|t| h.get_by_label_contains(t).rect());
    assert_eq!(rects[1].height(), rects[2].height());
    for pair in rects.windows(2) {
        let gap = pair[1].top() - pair[0].bottom();
        assert!((0.0..=6.0).contains(&gap), "{gap} between {pair:?}");
    }
}

#[test]
fn note_row_shows_the_time_only() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let h = harness(tmp.path());
    let row = h.get_by_label_contains("09:05");
    assert!(h.query_by_label_contains("2026-12-17 09:05").is_none(), "the date is on the day row only");
    let day = h.get_by_label(&day_label("2026-12-17", 2, true)).rect();
    assert!(row.rect().left() > day.left() + 4.0, "the note row is indented under its day");
}

#[test]
fn open_note_row_is_marked_under_its_day() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "Alpha");
    let row = h.get_all_by_label_contains("Alpha").next().unwrap().rect();
    let stroke = h.ctx.global_style().visuals.selection.stroke;
    let marked = h.output().shapes.iter().any(|c| match &c.shape {
        eframe::egui::Shape::Rect(r) => r.stroke == stroke && r.rect.expand(1.0).contains_rect(row.shrink(2.0)),
        _ => false,
    });
    assert!(marked, "the active note has no outline");
}

#[test]
fn bookmarks_stay_a_flat_list() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    row_menu(&mut h, 0, "Bookmark");
    row_menu(&mut h, 1, "Bookmark");
    pick_view(&mut h, "Bookmarks");
    h.get_by_label_contains("2026-12-17 10:00");
    h.get_by_label_contains("2026-12-17 09:05");
    assert!(h.query_by_label_contains("17 Thu (").is_none());
    assert!(h.query_by_label_contains("2026 (").is_none());
}

#[test]
fn note_count_ignores_collapsed_days() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let h = harness(tmp.path());
    h.get_by_label("3 notes");
}

#[test]
fn expanded_days_reset_at_start() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-15");
    h.get_by_label_contains("Delta");
    let h = harness(tmp.path());
    h.get_by_label(&day_label("2026-12-15", 1, false));
    assert!(!conf(tmp.path()).contains("2026-12-15"));
}

#[test]
fn shift_range_skips_collapsed_days() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    fs::write(tmp.path().join("20261216_120000-web.md"), "Charlie").unwrap();
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-15");
    click_row(&mut h, "Bravo", Modifiers::NONE);
    h.state_mut().sidebar.selection.paths.clear();
    click_row(&mut h, "Bravo", Modifiers::COMMAND);
    click_row(&mut h, "Delta", Modifiers::SHIFT);
    assert_eq!(selected(&h), ["20261215_080000-db.md", "20261217_090500-web.md", "20261217_100000-db.md"]);
}

#[test]
fn collapsing_a_day_drops_its_selection() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-15");
    click_row(&mut h, "Alpha", Modifiers::COMMAND);
    click_row(&mut h, "Bravo", Modifiers::COMMAND);
    h.get_by_label("2 selected");
    h.get_by_label(&day_label("2026-12-17", 2, true)).click();
    h.run();
    h.run();
    assert!(selected(&h).is_empty());
    // An action on a row now reaches that row only.
    row_menu(&mut h, 0, "Move to trash");
    h.get_by_label_contains("20261215_080000-db.md to the trash?");
}

#[test]
fn newest_day_follows_the_filter() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    fs::write(tmp.path().join("20261215_090000-ops.md"), "Echo").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("ops".into());
    h.run();
    h.get_by_label(&day_label("2026-12-15", 1, true));
    h.state_mut().sidebar.project = None;
    h.run();
    h.get_by_label(&day_label("2026-12-17", 2, true));
    h.get_by_label(&day_label("2026-12-15", 2, false));
}

#[test]
fn collapsed_newest_day_stays_collapsed() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    h.get_by_label(&day_label("2026-12-17", 2, true)).click();
    h.run();
    h.state_mut().sidebar.project = Some("db".into());
    h.run();
    h.state_mut().sidebar.project = None;
    h.run();
    h.get_by_label(&day_label("2026-12-17", 2, false));
}

/// Types a search into the Notes view.
fn search_notes(h: &mut Harness<'_, SyspadApp>, text: &str) {
    h.state_mut().sidebar.query = text.into();
    h.run();
}

/// Clicks a button of the note count line, by its name.
fn list_button(h: &mut Harness<'_, SyspadApp>, name: &str) {
    h.get_by_role_and_label(Role::Button, name).click();
    h.run();
}

#[test]
fn search_expands_every_day() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    search_notes(&mut h, "a");
    list_button(&mut h, "Show as tree");
    h.get_by_label(&day_label("2026-12-15", 1, true));
    h.get_by_label_contains("Delta");
}

#[test]
fn clearing_the_search_brings_back_the_days() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    search_notes(&mut h, "a");
    list_button(&mut h, "Show as tree");
    h.get_by_label(&day_label("2026-12-15", 1, true)).click();
    h.run();
    assert!(h.query_by_label_contains("Delta").is_none());
    search_notes(&mut h, "");
    h.get_by_label(&day_label("2026-12-17", 2, true));
    h.get_by_label(&day_label("2026-12-15", 1, false));
}

#[test]
fn opening_from_quick_open_expands_its_day() {
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "Delta");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "Delta");
    h.get_by_label(&day_label("2026-12-15", 1, true));
    h.get_by_label("08:00 db Delta");
}

#[test]
fn every_outside_open_expands_its_day() {
    use crate::instance::Message;
    // A later start that names the note.
    let tmp = tempfile::tempdir().unwrap();
    notes_on_two_days(tmp.path());
    let (mut h, tx) = listening(tmp.path());
    tx.send(Message::Open { notes: vec!["20261215_080000-db.md".into()], reports: vec![] }).unwrap();
    h.run();
    assert_eq!(h.state().session.text, "Delta");
    h.get_by_label(&day_label("2026-12-15", 1, true));
    // A restored draft of the note.
    let (notes, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    notes_on_two_days(notes.path());
    leave_draft(notes.path(), root.path(), Some("20261215_080000-db.md"), "db", "Delta and more", 1);
    let mut h = with_drafts(notes.path(), root.path());
    h.run();
    h.get_by_label("Restore").click();
    h.run();
    h.get_by_label(&day_label("2026-12-15", 1, true));
}

/// Notes over two years: 2026-12-17 (two), 2026-12-15, 2026-11-30 and 2025-06-01.
fn notes_tree(dir: &Path) {
    notes_on_two_days(dir);
    fs::write(dir.join("20261130_120000-ops.md"), "Echo").unwrap();
    fs::write(dir.join("20250601_070000-web.md"), "Foxtrot").unwrap();
}

/// Top of the row with this exact label.
fn top_of(h: &Harness<'_, SyspadApp>, label: &str) -> f32 {
    h.get_by_label(label).rect().top()
}

#[test]
fn tree_lists_year_month_day_then_notes() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let h = harness(tmp.path());
    let tops = [
        top_of(&h, &group_label("2026", 4, true)),
        top_of(&h, &group_label("12 December", 3, true)),
        top_of(&h, &group_label("17 Thu", 2, true)),
        h.get_by_label_contains("Bravo").rect().top(),
        h.get_by_label_contains("Alpha").rect().top(),
        top_of(&h, &group_label("15 Tue", 1, false)),
        top_of(&h, &group_label("11 November", 1, false)),
        top_of(&h, &group_label("2025", 1, false)),
    ];
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
    assert!(h.query_by_label_contains("June").is_none());
    assert!(h.query_by_label_contains("Delta").is_none());
}

#[test]
fn each_level_sits_one_step_in() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let h = harness(tmp.path());
    let left = |label: &str| h.get_by_label(label).rect().left();
    let lefts = [
        left(&group_label("2026", 4, true)),
        left(&group_label("12 December", 3, true)),
        left(&group_label("17 Thu", 2, true)),
        h.get_by_label("09:05 web Alpha").rect().left(),
    ];
    assert!(lefts.windows(2).all(|w| w[0] < w[1]), "{lefts:?}");
    let height = |label: &str| h.get_by_label(label).rect().height();
    assert_eq!(height(&group_label("2026", 4, true)), height(&group_label("12 December", 3, true)));
}

#[test]
fn a_month_filtered_empty_has_no_row() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("db".into());
    h.run();
    h.get_by_label(&group_label("2026", 2, true));
    assert!(h.query_by_label_contains("November").is_none());
    assert!(h.query_by_label_contains("2025 (").is_none());
}

#[test]
fn year_row_click_opens_and_closes() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    h.get_by_label(&group_label("2025", 1, false)).click();
    h.run();
    h.get_by_label(&group_label("06 June", 1, false));
    h.get_by_label(&group_label("2025", 1, true)).click();
    h.run();
    assert!(h.query_by_label_contains("June").is_none());
}

#[test]
fn closing_a_year_keeps_what_is_open_under_it() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-15");
    h.get_by_label(&group_label("2026", 4, true)).click();
    h.run();
    assert!(h.query_by_label_contains("December").is_none());
    h.get_by_label(&group_label("2026", 4, false)).click();
    h.run();
    h.get_by_label(&group_label("17 Thu", 2, true));
    h.get_by_label(&group_label("15 Tue", 1, true));
    h.get_by_label(&group_label("11 November", 1, false));
}

#[test]
fn shift_range_skips_closed_months() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2025-06-01");
    click_row(&mut h, "Bravo", Modifiers::COMMAND);
    click_row(&mut h, "Foxtrot", Modifiers::SHIFT);
    assert_eq!(selected(&h), ["20250601_070000-web.md", "20261217_090500-web.md", "20261217_100000-db.md"]);
}

#[test]
fn closing_a_year_drops_its_selection() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    click_row(&mut h, "Alpha", Modifiers::COMMAND);
    click_row(&mut h, "Bravo", Modifiers::COMMAND);
    h.get_by_label("2 selected");
    h.get_by_label(&group_label("2026", 4, true)).click();
    h.run();
    h.run();
    assert!(selected(&h).is_empty());
}

#[test]
fn quick_open_opens_the_whole_path() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::O);
    type_text(&mut h, "Foxtrot");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "Foxtrot");
    h.get_by_label(&group_label("2025", 1, true));
    h.get_by_label(&group_label("06 June", 1, true));
    h.get_by_label(&group_label("01 Sun", 1, true));
    h.get_by_label("07:00 web Foxtrot");
}

#[test]
fn search_opens_every_level() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    search_notes(&mut h, "t");
    list_button(&mut h, "Show as tree");
    h.get_by_label(&group_label("2025", 1, true));
    h.get_by_label(&group_label("06 June", 1, true));
    h.get_by_label(&group_label("01 Sun", 1, true));
    h.get_by_label(&group_label("15 Tue", 1, true));
    h.get_by_label_contains("Foxtrot");
    h.get_by_label_contains("Delta");
    // Closed during the search, back as before once it is cleared.
    h.get_by_label(&group_label("2025", 1, true)).click();
    h.run();
    assert!(h.query_by_label_contains("Foxtrot").is_none());
    search_notes(&mut h, "");
    h.get_by_label(&group_label("2025", 1, false));
    h.get_by_label(&group_label("15 Tue", 1, false));
    h.get_by_label(&group_label("17 Thu", 2, true));
}

#[test]
fn notes_switch_between_tree_and_list() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    h.get_by_label(&group_label("2026", 4, true));
    list_button(&mut h, "Show as list");
    assert!(h.query_by_label_contains("2026 (").is_none());
    assert!(h.query_by_label("Expand all").is_none() && h.query_by_label("Collapse all").is_none());
    h.get_by_label("5 notes");
    let rows = ["2026-12-17 10:00 db Bravo", "2026-12-17 09:05 web Alpha", "2026-12-15 08:00 db Delta", "2026-11-30 12:00 ops Echo", "2025-06-01 07:00 web Foxtrot"];
    let tops = rows.map(|r| top_of(&h, r));
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
    // A filter keeps the layout.
    h.state_mut().sidebar.project = Some("web".into());
    h.run();
    h.get_by_label("2025-06-01 07:00 web Foxtrot");
    h.state_mut().sidebar.project = None;
    h.run();
    list_button(&mut h, "Show as tree");
    h.get_by_label(&group_label("2026", 4, true));
    h.state_mut().sidebar.project = Some("web".into());
    h.run();
    h.get_by_label(&group_label("2026", 1, true));
}

#[test]
fn a_search_shows_a_list_and_clearing_it_the_tree() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-15");
    // Spaces are not a search.
    search_notes(&mut h, "  ");
    h.get_by_label(&group_label("2026", 4, true));
    search_notes(&mut h, "t");
    h.get_by_label("2025-06-01 07:00 web Foxtrot");
    assert!(h.query_by_label_contains("2025 (").is_none());
    search_notes(&mut h, "");
    h.get_by_label(&group_label("15 Tue", 1, true));
    h.get_by_label(&group_label("2025", 1, false));
}

#[test]
fn browsing_and_searching_remember_their_layout() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    list_button(&mut h, "Show as list");
    search_notes(&mut h, "t");
    list_button(&mut h, "Show as tree");
    h.state_mut().save_layout();
    let dir = tmp.path().to_path_buf();
    let size = eframe::egui::vec2(1000.0, 700.0);
    let mut h = Harness::builder().with_size(size).build_eframe(move |_| SyspadApp::new(dir).start(crate::import::Start::Plain));
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.run();
    h.get_by_label("2025-06-01 07:00 web Foxtrot");
    search_notes(&mut h, "t");
    h.get_by_label(&group_label("2025", 1, true));
}

#[test]
fn expand_all_and_collapse_all() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    list_button(&mut h, "Expand all");
    for name in ["Alpha", "Bravo", "Delta", "Echo", "Foxtrot"] {
        h.get_by_label_contains(name);
    }
    click_row(&mut h, "Foxtrot", Modifiers::COMMAND);
    list_button(&mut h, "Collapse all");
    h.run();
    h.get_by_label(&group_label("2026", 4, false));
    h.get_by_label(&group_label("2025", 1, false));
    assert!(h.query_by_label_contains("December").is_none());
    assert!(selected(&h).is_empty());
    // The levels below are closed too.
    h.get_by_label(&group_label("2026", 4, false)).click();
    h.run();
    h.get_by_label(&group_label("12 December", 3, false));
}

#[test]
fn collapse_all_in_a_search_leaves_the_browsing_tree() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    search_notes(&mut h, "t");
    list_button(&mut h, "Show as tree");
    list_button(&mut h, "Collapse all");
    h.get_by_label(&group_label("2025", 1, false));
    list_button(&mut h, "Expand all");
    h.get_by_label_contains("Foxtrot");
    list_button(&mut h, "Collapse all");
    search_notes(&mut h, "");
    h.get_by_label(&group_label("17 Thu", 2, true));
    h.get_by_label(&group_label("2025", 1, false));
}

#[test]
fn list_rows_work_as_tree_rows() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let mut h = harness(tmp.path());
    list_button(&mut h, "Show as list");
    click_row(&mut h, "Alpha", Modifiers::COMMAND);
    click_row(&mut h, "Echo", Modifiers::SHIFT);
    assert_eq!(selected(&h), ["20261130_120000-ops.md", "20261215_080000-db.md", "20261217_090500-web.md"]);
    let at = h.get_by_label_contains("Foxtrot").rect().center();
    right_click(&mut h, at);
    h.get_by_label("Duplicate");
    assert!(h.query_by_label("Show in Notes").is_none(), "the note is in Notes already");
}

#[test]
fn show_in_notes_scrolls_the_list() {
    let tmp = tempfile::tempdir().unwrap();
    for n in 0..200 {
        fs::write(tmp.path().join(format!("202612{:02}_{:02}0000-infra.md", n % 28 + 1, n / 28)), format!("Note {n}")).unwrap();
    }
    fs::write(tmp.path().join("20250601_070000-web.md"), "Foxtrot").unwrap();
    let mut h = harness(tmp.path());
    list_button(&mut h, "Show as list");
    let row = "2025-06-01 07:00 web Foxtrot";
    assert!(h.query_by_label(row).is_none(), "the oldest note starts out of view");
    let meta = h.state().notes.iter().find(|n| n.title == "Foxtrot").cloned().unwrap();
    let ctx = h.ctx.clone();
    super::sidebar::show_in_notes(h.state_mut(), meta, &ctx);
    // The scroll bar fades in over a few frames.
    h.run_steps(15);
    h.get_by_label(row);
}

#[test]
fn new_note_button_matches_the_tab_height() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let new = h.get_by_label("➕").rect();
    let tab = h.get_all_by_label("New note").next().unwrap().rect();
    assert!((new.top() - tab.top()).abs() <= 1.0, "{new:?} {tab:?}");
    assert!((new.bottom() - tab.bottom()).abs() <= 1.0, "{new:?} {tab:?}");
}

#[test]
fn new_note_button_is_blue() {
    for dark in [false, true] {
        let v = super::theme::visuals(dark);
        assert_eq!(super::tabs::new_button_fill(&v), v.selection.bg_fill);
    }
}

const TOOLBAR: [&str; 14] = [
    "Bold", "Italic", "Strikethrough", "Inline code", "Heading", "Bullet list", "Numbered list", "Task list", "Quote", "Code block",
    "Table", "Link", "Horizontal rule", "Admonition",
];

#[test]
fn toolbar_lists_its_buttons_in_order() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    let rects: Vec<_> = TOOLBAR.iter().map(|name| h.get_by_role_and_label(Role::Button, name).rect()).collect();
    for (pair, names) in rects.windows(2).zip(TOOLBAR.windows(2)) {
        assert!(pair[0].right() <= pair[1].left(), "{} not left of {}", names[0], names[1]);
        assert!((pair[0].center().y - pair[1].center().y).abs() < 2.0, "{} and {} on two rows", names[0], names[1]);
    }
    // Below the top bar.
    let save = h.get_by_role_and_label(Role::Button, "Save").rect();
    assert!(rects[0].top() >= save.bottom(), "{:?} {save:?}", rects[0]);
}

#[test]
fn toolbar_wraps_in_a_narrow_window() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_path_buf();
    let mut h = Harness::builder().with_size(eframe::egui::vec2(500.0, 700.0)).build_eframe(move |_| SyspadApp::new(dir));
    h.run();
    let width = h.ctx.content_rect().right();
    let rects: Vec<_> = TOOLBAR.iter().map(|name| h.get_by_role_and_label(Role::Button, name).rect()).collect();
    for (i, r) in rects.iter().enumerate() {
        assert!(r.right() <= width + 0.5, "{} past the window: {r:?}", TOOLBAR[i]);
        for (j, o) in rects.iter().enumerate().skip(i + 1) {
            assert!(!r.shrink(0.5).intersects(o.shrink(0.5)), "{} overlaps {}", TOOLBAR[i], TOOLBAR[j]);
        }
    }
}

#[test]
fn toolbar_hides_in_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().preview = true;
    h.run();
    for name in TOOLBAR {
        assert!(h.query_by_role_and_label(Role::Button, name).is_none(), "{name} shows in preview");
    }
}

/// Opens a toolbar menu and gives the y of each entry, which must be there.
fn menu_rows(h: &mut Harness<'_, SyspadApp>, button: &str, entries: &[&str]) -> Vec<f32> {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
    entries.iter().map(|e| h.get_by_label(e).rect().center().y).collect()
}

#[test]
fn heading_menu_lists_levels() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "Setup");
    let ys = menu_rows(&mut h, "Heading", &["Normal text", "Heading 1", "Heading 2", "Heading 3", "Heading 4", "Heading 5"]);
    assert!(ys.windows(2).all(|p| p[0] < p[1]), "{ys:?}");
    h.get_by_label("Heading 2").click();
    h.run();
    assert_eq!(h.state().session.text, "## Setup");
}

#[test]
fn code_menu_lists_languages() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let mut entries = vec!["Plain"];
    entries.extend(crate::format::LANGUAGES);
    let ys = menu_rows(&mut h, "Code block", &entries);
    assert!(ys.windows(2).all(|p| p[0] < p[1]), "{ys:?}");
}

#[test]
fn admonition_menu_lists_twelve_types() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let ys = menu_rows(&mut h, "Admonition", &crate::format::ADMONITIONS);
    assert!(ys.windows(2).all(|p| p[0] < p[1]), "{ys:?}");
    h.get_by_label("warning").click();
    h.run();
    assert_eq!(h.state().session.text, "!!! warning \"Warning\"\n    ");
}

#[test]
fn toolbar_edit_undoes_in_one_step() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "ab");
    wait(&mut h);
    h.get_by_role_and_label(Role::Button, "Bold").click();
    h.run();
    assert_eq!(h.state().session.text, "ab****");
    assert!(h.state().session.is_dirty());
    press(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(h.state().session.text, "ab");
}

#[test]
fn table_dialog_has_defaults() {
    use egui_kittest::kittest::NodeT;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "text");
    h.get_by_role_and_label(Role::Button, "Table").click();
    h.run();
    assert_eq!(h.get_by_role_and_label(Role::TextInput, "Columns").accesskit_node().value().as_deref(), Some("3"));
    assert_eq!(h.get_by_role_and_label(Role::TextInput, "Rows").accesskit_node().value().as_deref(), Some("2"));
    let horizontal = h.get_by_role_and_label(Role::RadioButton, "Horizontal").accesskit_node().toggled();
    assert_eq!(horizontal, Some(eframe::egui::accesskit::Toggled::True));
    // Esc closes it and changes nothing.
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_role_and_label(Role::TextInput, "Columns").is_none());
    assert_eq!(h.state().session.text, "text");
    // Enter inserts the table.
    h.get_by_role_and_label(Role::Button, "Table").click();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "text\n\n| Column 1 | Column 2 | Column 3 |\n|---|---|---|\n|  |  |  |\n|  |  |  |\n");
    assert!(h.query_by_role_and_label(Role::TextInput, "Columns").is_none());
}

#[test]
fn table_dialog_refuses_bad_size() {
    use egui_kittest::kittest::NodeT;
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_role_and_label(Role::Button, "Table").click();
    h.run();
    for (field, typed, error) in [("Columns", "0", "Columns: 1 to 20"), ("Rows", "abc", "Rows: 1 to 100")] {
        h.get_by_role_and_label(Role::TextInput, field).click();
        h.run();
        press(&mut h, Modifiers::COMMAND, Key::A);
        type_text(&mut h, typed);
        h.get_by_label(error);
        assert!(h.get_by_role_and_label(Role::Button, "Insert").accesskit_node().is_disabled());
        press(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(h.state().session.text, "");
        assert!(h.query_by_role_and_label(Role::TextInput, field).is_some(), "the dialog stays open");
        // Put it right again for the next field.
        h.get_by_role_and_label(Role::TextInput, field).click();
        h.run();
        press(&mut h, Modifiers::COMMAND, Key::A);
        type_text(&mut h, "2");
    }
}

#[test]
fn task_inside_admonition_toggles() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().session.text = "!!! note\n    - [ ] check backups\n".into();
    h.state_mut().preview = true;
    h.run();
    h.get_by_role(Role::CheckBox).click();
    h.run();
    assert_eq!(h.state().session.text, "!!! note\n    - [x] check backups\n");
}

#[test]
fn ctrl_b_makes_bold() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "one two");
    press(&mut h, Modifiers::COMMAND, Key::A);
    press(&mut h, Modifiers::COMMAND, Key::B);
    assert_eq!(h.state().session.text, "**one two**");
    press(&mut h, Modifiers::COMMAND, Key::A);
    press(&mut h, Modifiers::COMMAND, Key::I);
    assert_eq!(h.state().session.text, "***one two***");
}

#[test]
fn ctrl_k_makes_link() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "docs");
    press(&mut h, Modifiers::COMMAND, Key::A);
    press(&mut h, Modifiers::COMMAND, Key::K);
    assert_eq!(h.state().session.text, "[docs](url)");
    // The url is selected, so typing replaces it.
    type_text(&mut h, "https://x");
    assert_eq!(h.state().session.text, "[docs](https://x)");
}

#[test]
fn palette_lists_format_actions() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    palette(&mut h, "");
    h.get_by_label("Format: Bold");
    h.get_by_label("Ctrl+B");
    h.get_by_label("Format: Table…");
    press(&mut h, Modifiers::NONE, Key::Escape);
    palette(&mut h, "format admonition warn");
    h.get_by_label("Format: Admonition warning");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "!!! warning \"Warning\"\n    ");
}

#[test]
fn help_describes_the_toolbar() {
    let help = super::help::HELP;
    for text in ["## Formatting toolbar", "| Ctrl+B | Bold", "| Ctrl+I | Italic", "| Ctrl+K | Link", "!!! note \"Backups\"", "**Table**", "**Vertical**"] {
        assert!(help.contains(text), "the help does not say {text:?}");
    }
}

/// A folder with only the templates Check and Note, none of the defaults.
fn check_and_note(dir: &Path) -> Harness<'static, SyspadApp> {
    two_notes(dir);
    let mut h = harness(dir);
    // Defaults, if the start added them, go: only these two stay.
    let _ = fs::remove_dir_all(dir.join("resources/templates"));
    template(dir, "Check.md", "# Check {{date}}\n");
    template(dir, "Note.md", "# Note\n");
    h.state_mut().reload_templates();
    h.run();
    h
}

/// Names of the entries of the "Choose a template" window, in order, and the selected one.
fn chooser(h: &Harness<'_, SyspadApp>) -> (Vec<String>, String) {
    h.get_by_label("Choose a template");
    use egui_kittest::kittest::NodeT;
    let names = ["Free style", "Check", "Note"];
    let mut rows: Vec<(f32, String, bool)> = names
        .iter()
        .filter_map(|n| h.query_by_role_and_label(Role::Button, n).map(|r| (r.rect().top(), n.to_string(), r.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True))))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let selected = rows.iter().find(|r| r.2).map(|r| r.1.clone()).unwrap_or_default();
    (rows.into_iter().map(|r| r.1).collect(), selected)
}

#[test]
fn new_note_asks_for_a_template() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(chooser(&h), (vec!["Free style".into(), "Check".into(), "Note".into()], "Free style".into()));
    assert_eq!(h.state().session.text, "ALPHA", "no note started yet");
    assert_eq!(h.state().tabs.len(), 1);
}

#[test]
fn plus_and_palette_ask_for_a_template() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    h.get_by_label("➕").click();
    h.run();
    h.get_by_label("Choose a template");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Choose a template").is_none());
    palette(&mut h, "New note");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Choose a template");
}

#[test]
fn chosen_template_fills_the_new_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    h.get_by_role_and_label(Role::Button, "Check").click();
    h.run();
    assert!(h.query_by_label("Choose a template").is_none());
    assert!(h.state().session.text.starts_with("# Check 20"), "{}", h.state().session.text);
    assert_eq!(h.state().session.meta, None);
    assert_eq!(tabs(&h).0.len(), 2);
}

#[test]
fn enter_picks_the_selected_entry() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Choose a template").is_none());
    assert!(h.state().session.is_blank());
    open_note(&mut h, "BRAVO");
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(chooser(&h).1, "Check");
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(chooser(&h).1, "Note", "stops at the last entry");
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.state().session.text.starts_with("# Check"));
}

#[test]
fn cancel_starts_no_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    open_note(&mut h, "ALPHA");
    let before = tabs(&h);
    press(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Choose a template").is_none());
    press(&mut h, Modifiers::COMMAND, Key::N);
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert!(h.query_by_label("Choose a template").is_none());
    assert_eq!(tabs(&h), before);
    assert_eq!(h.state().session.text, "ALPHA");
}

#[test]
fn no_templates_start_a_blank_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    fs::remove_dir_all(tmp.path().join("resources/templates")).unwrap();
    h.state_mut().reload_templates();
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert!(h.query_by_label("Choose a template").is_none());
    assert!(h.state().session.is_blank());
}

#[test]
fn gone_template_shows_an_error() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = check_and_note(tmp.path());
    open_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::N);
    fs::remove_file(tmp.path().join("resources/templates/Check.md")).unwrap();
    h.get_by_role_and_label(Role::Button, "Check").click();
    h.run();
    assert!(h.query_by_label("Choose a template").is_none());
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.starts_with("Can't open template Check: "), "{status}");
    assert_eq!(h.state().session.text, "ALPHA");
}

#[test]
fn help_describes_the_template_chooser() {
    let help = super::help::HELP;
    for text in ["**Choose a template**", "**Free style**", "With no templates"] {
        assert!(help.contains(text), "the help does not say {text:?}");
    }
}

/// Opens Change timestamp from the menu of note row `n`.
fn retime_row(h: &mut Harness<'_, SyspadApp>, n: usize) {
    row_menu(h, n, "Change timestamp…");
}

fn retime_input(h: &Harness<'_, SyspadApp>) -> Option<String> {
    h.state().retime_dialog.as_ref().map(|d| d.input.clone())
}

/// Types a timestamp in the open window and clicks Change.
fn retime_to(h: &mut Harness<'_, SyspadApp>, text: &str) {
    h.state_mut().retime_dialog.as_mut().unwrap().input = text.into();
    h.run();
    h.get_by_label("Change").click();
    h.run();
}

#[test]
fn change_timestamp_from_the_note_menu() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_193400-infra.md"), "Disk").unwrap();
    let mut h = harness(tmp.path());
    retime_row(&mut h, 0);
    h.get_by_label("Change timestamp");
    assert_eq!(retime_input(&h).as_deref(), Some("2026-12-01 19:34:00"));
    h.get_by_label("Cancel").click();
    h.run();
    assert!(retime_input(&h).is_none());
    assert_eq!(names(tmp.path()), ["20261201_193400-infra.md"]);
}

#[test]
fn change_timestamp_from_the_palette() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_193400-infra.md"), "Disk").unwrap();
    let mut h = harness(tmp.path());
    palette(&mut h, "Change timestamp");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(retime_input(&h).is_none());
    assert_eq!(h.state().status.as_deref(), Some("Save the note first"));
    open_note(&mut h, "Disk");
    palette(&mut h, "Change timestamp");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(retime_input(&h).as_deref(), Some("2026-12-01 19:34:00"));
}

#[test]
fn changed_timestamp_moves_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    let alpha = h.state().notes.iter().find(|n| n.title == "ALPHA").unwrap().clone();
    h.state_mut().toggle_bookmark(&alpha);
    // Newest first: BRAVO, then ALPHA.
    retime_row(&mut h, 1);
    retime_to(&mut h, "2026-11-30 08:00:00");
    assert!(retime_input(&h).is_none());
    let new = tmp.path().join("20261130_080000-aaa.md");
    assert_eq!(names(tmp.path()).iter().filter(|n| n.ends_with(".md")).collect::<Vec<_>>(), ["20261130_080000-aaa.md", "20261203_100000-bbb.md"]);
    assert_eq!(h.state().status.as_deref(), Some("Renamed 20261203_090000-aaa.md to 20261130_080000-aaa.md"));
    assert!(h.state().notes.iter().any(|n| n.path == new));
    assert!(h.state().bookmarks.contains(&new));
    // The parked tab follows, so a later save writes the new name.
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    assert_eq!(h.state().session.meta.as_ref().unwrap().path, new);
    assert_eq!(h.state().session.timestamp.format("%Y-%m-%d %H:%M:%S").to_string(), "2026-11-30 08:00:00");
    h.state_mut().preview = false;
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::End);
    type_text(&mut h, "!");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(fs::read_to_string(&new).unwrap(), "ALPHA!");
    assert!(!tmp.path().join("20261203_090000-aaa.md").exists());
}

#[test]
fn bad_timestamp_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_193400-infra.md"), "Disk").unwrap();
    let mut h = harness(tmp.path());
    retime_row(&mut h, 0);
    retime_to(&mut h, "30/11/2026");
    h.get_by_label("Use the form YYYY-MM-DD HH:MM:SS");
    assert!(retime_input(&h).is_some());
    assert_eq!(names(tmp.path()), ["20261201_193400-infra.md"]);
}

#[test]
fn taken_timestamp_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-infra.md"), "ALPHA").unwrap();
    fs::write(tmp.path().join("20261203_100000-infra.md"), "BRAVO").unwrap();
    let mut h = harness(tmp.path());
    retime_row(&mut h, 0);
    retime_to(&mut h, "2026-12-03 09:00:00");
    h.get_by_label("20261203_090000-infra.md already exists");
    assert!(retime_input(&h).is_some());
    assert_eq!(fs::read_to_string(tmp.path().join("20261203_090000-infra.md")).unwrap(), "ALPHA");
    assert_eq!(fs::read_to_string(tmp.path().join("20261203_100000-infra.md")).unwrap(), "BRAVO");
}

#[test]
fn changed_timestamp_is_committed() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    at_dec_2026(&mut h);
    retime_row(&mut h, 0);
    retime_to(&mut h, "2026-11-30 08:00:00");
    settle_commit(&mut h, &r, "syspad: rename 20261201_090000-infra.md to 20261130_080000-infra.md");
    assert_eq!(r.git().run(&["ls-files", "*.md"]).unwrap().stdout, "20261130_080000-infra.md\n");
}

#[test]
fn change_timestamp_asks_about_unsaved_text() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::End);
    type_text(&mut h, " more");
    retime_row(&mut h, 0);
    assert!(retime_input(&h).is_none());
    answer(&mut h, "Cancel");
    assert!(retime_input(&h).is_none());
    retime_row(&mut h, 0);
    answer(&mut h, "Save");
    assert_eq!(retime_input(&h).as_deref(), Some("2026-12-03 09:00:00"));
    assert_eq!(fs::read_to_string(tmp.path().join("20261203_090000-aaa.md")).unwrap(), "ALPHA more");
}

#[test]
fn help_describes_change_timestamp() {
    let help = super::help::HELP;
    for text in ["**Change timestamp…**", "YYYY-MM-DD HH:MM:SS", "already exists"] {
        assert!(help.contains(text), "the help does not say {text:?}");
    }
}

#[cfg(unix)]
#[test]
fn failed_rename_is_shown_in_the_window() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_193400-infra.md"), "Disk").unwrap();
    let mut h = harness(tmp.path());
    no_watch(&mut h);
    retime_row(&mut h, 0);
    fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o555)).unwrap();
    retime_to(&mut h, "2026-11-30 08:00:00");
    fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o755)).unwrap();
    // Root may write anywhere, so the failure can only be seen as another user.
    if tmp.path().join("20261130_080000-infra.md").exists() {
        return;
    }
    h.get_by_label_contains("Can't change the timestamp of 20261201_193400-infra.md:");
    assert!(retime_input(&h).is_some());
    assert!(tmp.path().join("20261201_193400-infra.md").exists());
}

/// A second notes folder named home, in the repository list of the app.
fn add_home(h: &mut Harness<'_, SyspadApp>, tmp: &Path) -> std::path::PathBuf {
    let home = tmp.join("home");
    fs::create_dir_all(&home).unwrap();
    let current = h.state().store.dir().to_path_buf();
    h.state_mut().repos = vec![
        crate::repos::Repo { name: "work".into(), dir: current, url: None },
        crate::repos::Repo { name: "home".into(), dir: home.clone(), url: None },
    ];
    h.run();
    home
}

/// Picks a repository in the "Move to repository" submenu of note row `n`.
fn move_row(h: &mut Harness<'_, SyspadApp>, n: usize, repo: &str) {
    click_nth(h, "•••", n);
    h.get_by_label("Move to repository").click();
    h.run();
    h.get_by_label(repo).click();
    h.run();
}

#[test]
fn move_menu_lists_other_repositories() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("notes")).unwrap();
    fs::write(tmp.path().join("notes/20261203_090000-aaa.md"), "ALPHA").unwrap();
    let (mut h, _, _) = harness_repos(tmp.path());
    click_nth(&mut h, "•••", 0);
    h.get_by_label("Move to repository").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Work");
    assert!(h.query_by_label("Gone").is_none());
}

#[test]
fn no_move_with_one_repository() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(tmp.path());
    click_nth(&mut h, "•••", 0);
    h.get_by_label("Duplicate");
    assert!(h.query_by_label("Move to repository").is_none());
}

#[test]
fn moved_note_leaves_the_list() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    open_note(&mut h, "ALPHA");
    move_row(&mut h, 0, "home");
    assert_eq!(fs::read_to_string(home.join("20261203_090000-aaa.md")).unwrap(), "ALPHA");
    assert!(!work.join("20261203_090000-aaa.md").exists());
    assert!(h.state().notes.is_empty());
    assert_eq!(tabs(&h).0, ["New note"]);
    assert_eq!(h.state().status.as_deref(), Some("Moved 20261203_090000-aaa.md to home"));
}

#[test]
fn palette_moves_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    palette(&mut h, "Move to repository");
    assert!(h.query_by_label("Move to repository: home").is_none(), "a new note can't move");
    press(&mut h, Modifiers::NONE, Key::Escape);
    open_note(&mut h, "ALPHA");
    palette(&mut h, "Move to repository");
    h.get_by_label("Move to repository: home").click();
    h.run();
    assert!(home.join("20261203_090000-aaa.md").exists());
    assert!(!work.join("20261203_090000-aaa.md").exists());
}

#[test]
fn taken_name_in_the_target_is_shown() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    fs::write(home.join("20261203_090000-aaa.md"), "OTHER").unwrap();
    move_row(&mut h, 0, "home");
    assert_eq!(h.state().status.as_deref(), Some("20261203_090000-aaa.md already exists in home"));
    assert_eq!(fs::read_to_string(work.join("20261203_090000-aaa.md")).unwrap(), "ALPHA");
}

#[test]
fn bookmark_moves_with_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    let alpha = h.state().notes[0].clone();
    h.state_mut().toggle_bookmark(&alpha);
    move_row(&mut h, 0, "home");
    assert!(!fs::read_to_string(work.join(".bookmarks")).unwrap_or_default().contains("20261203_090000-aaa.md"));
    assert!(crate::bookmarks::Bookmarks::load(&home).contains(&home.join("20261203_090000-aaa.md")));
}

#[test]
fn move_asks_about_unsaved_text() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    edit_note(&mut h, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::End);
    type_text(&mut h, " more");
    move_row(&mut h, 0, "home");
    assert!(work.join("20261203_090000-aaa.md").exists());
    answer(&mut h, "Save");
    assert_eq!(fs::read_to_string(home.join("20261203_090000-aaa.md")).unwrap(), "ALPHA more");
}

#[test]
fn move_is_committed_in_the_source() {
    let r = repo();
    with_upstream(&r);
    let mut h = sync_harness(&r);
    add_home(&mut h, r.tmp.path());
    at_dec_2026(&mut h);
    move_row(&mut h, 0, "home");
    settle_commit(&mut h, &r, "syspad: move 20261201_090000-infra.md to home");
    assert_eq!(r.git().run(&["ls-files", "*.md"]).unwrap().stdout, "");
}

fn subjects(git: &crate::git::Git) -> String {
    git.output(&["log", "--format=%s"]).map(|o| o.stdout).unwrap_or_default()
}

#[test]
fn move_is_committed_in_the_target() {
    let r = repo();
    with_upstream(&r);
    let home = r.init("home");
    fs::write(crate::settings::path(&home), "git_sync = true\n").unwrap();
    let mut h = sync_harness(&r);
    add_home(&mut h, r.tmp.path());
    let alpha = h.state().notes[0].clone();
    h.state_mut().toggle_bookmark(&alpha);
    at_dec_2026(&mut h);
    move_row(&mut h, 0, "home");
    let git = r.git_in(&home);
    settle(&mut h, |_| subjects(&git).lines().next() == Some("syspad: move 20261201_090000-infra.md from work"));
    assert_eq!(git.run(&["ls-files"]).unwrap().stdout, ".bookmarks\n20261201_090000-infra.md\n");
    assert_eq!(h.state().status.as_deref(), Some("Moved 20261201_090000-infra.md to home"));
}

#[test]
fn secret_note_is_not_committed_in_the_target() {
    let r = repo();
    with_upstream(&r);
    fs::write(r.notes.join("20261201_090000-infra.md"), "user=bob password=hunter2\n").unwrap();
    let home = r.init("home");
    fs::write(crate::settings::path(&home), "git_sync = true\n").unwrap();
    let mut h = sync_harness(&r);
    add_home(&mut h, r.tmp.path());
    at_dec_2026(&mut h);
    move_row(&mut h, 0, "home");
    assert!(home.join("20261201_090000-infra.md").exists());
    assert_eq!(h.state().status.as_deref(), Some("Moved 20261201_090000-infra.md to home, not committed there: it holds a secret"));
    assert_eq!(subjects(&r.git_in(&home)), "");
}

#[test]
fn failed_commit_in_the_target_is_shown() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("20261203_090000-aaa.md"), "ALPHA").unwrap();
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp.path());
    // Git sync is on there, but the folder is no git checkout.
    fs::write(crate::settings::path(&home), "git_sync = true\n").unwrap();
    move_row(&mut h, 0, "home");
    settle(&mut h, |a| a.status.as_deref().is_some_and(|s| s.contains("not committed there")));
    let status = h.state().status.clone().unwrap();
    assert!(status.starts_with("Moved 20261203_090000-aaa.md to home, not committed there: "), "{status}");
    assert!(home.join("20261203_090000-aaa.md").exists());
}

/// Two selected notes, ALPHA and BRAVO, in a folder `work` with a repository home next to it.
fn two_selected(tmp: &Path) -> (Harness<'static, SyspadApp>, std::path::PathBuf, std::path::PathBuf) {
    let work = tmp.join("work");
    fs::create_dir_all(&work).unwrap();
    two_notes(&work);
    let mut h = harness(&work);
    let home = add_home(&mut h, tmp);
    click_row(&mut h, "ALPHA", Modifiers::COMMAND);
    click_row(&mut h, "BRAVO", Modifiers::COMMAND);
    h.get_by_label("2 selected");
    (h, work, home)
}

fn move_selection(h: &mut Harness<'_, SyspadApp>, repo: &str) {
    h.get_by_label("Move to repository").click();
    h.run();
    h.get_by_label(repo).click();
    h.run();
}

#[test]
fn selection_moves_until_the_first_error() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, work, home) = two_selected(tmp.path());
    move_selection(&mut h, "home");
    assert!(home.join("20261203_090000-aaa.md").exists() && home.join("20261203_100000-bbb.md").exists());
    assert!(names(&work).iter().all(|n| !n.ends_with(".md")));
    assert!(h.state().sidebar.selection.paths.is_empty());
    assert_eq!(h.state().status.as_deref(), Some("Moved 2 notes to home"));

    let tmp = tempfile::tempdir().unwrap();
    let (mut h, work, home) = two_selected(tmp.path());
    fs::write(home.join("20261203_100000-bbb.md"), "OTHER").unwrap();
    move_selection(&mut h, "home");
    assert!(home.join("20261203_090000-aaa.md").exists());
    assert_eq!(fs::read_to_string(work.join("20261203_100000-bbb.md")).unwrap(), "BRAVO");
    assert_eq!(h.state().status.as_deref(), Some("20261203_100000-bbb.md already exists in home"));
}

#[test]
fn help_describes_moving_a_note() {
    let help = super::help::HELP;
    for text in ["**Move to repository**", "are copied", "not committed there"] {
        assert!(help.contains(text), "the help does not say {text:?}");
    }
}

/// `aaa` links to `bbb`, which links nowhere.
fn linked_notes(dir: &Path) {
    fs::write(dir.join("20261203_090000-aaa.md"), "# Alpha\n\nSee [the bravo note](20261203_100000-bbb.md) and [gone](20261101_000000-old.md).\n").unwrap();
    fs::write(dir.join("20261203_100000-bbb.md"), "# Bravo\n\nText.\n").unwrap();
}

#[test]
fn note_link_opens_the_note_which_lists_its_backlinks() {
    let tmp = tempfile::tempdir().unwrap();
    linked_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "Alpha");
    assert!(h.state().preview);
    h.get_by_role_and_label(Role::Link, "gone").click();
    h.run();
    assert_eq!(h.state().status.as_deref(), Some("Note not found: 20261101_000000-old.md"));
    h.get_by_role_and_label(Role::Link, "the bravo note").click();
    h.run();
    let open = h.state().session.meta.as_ref().map(|m| m.path.clone());
    assert_eq!(open, Some(tmp.path().join("20261203_100000-bbb.md")));
    h.get_by_label("Linked from");
    h.get_by_role_and_label(Role::Link, "Alpha · aaa").click();
    h.run();
    let open = h.state().session.meta.as_ref().map(|m| m.path.clone());
    assert_eq!(open, Some(tmp.path().join("20261203_090000-aaa.md")));
    // Alpha has no backlinks.
    assert!(h.query_by_label("Linked from").is_none());
}

#[test]
fn link_to_note_inserts_a_link_at_the_cursor() {
    let tmp = tempfile::tempdir().unwrap();
    linked_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "Bravo");
    super::editor::set_cursor(h.state(), &h.ctx, "# Bravo\n\nText.".chars().count());
    palette(&mut h, "Link to note");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Link to note");
    // The open note is not in the list.
    assert!(h.query_by_label("Bravo · bbb").is_none());
    type_text(&mut h, "alpha");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "# Bravo\n\nText.[Alpha](20261203_090000-aaa.md)\n");
    assert!(h.query_by_label("Link to note").is_none());
}

#[test]
fn renamed_note_keeps_its_links() {
    let tmp = tempfile::tempdir().unwrap();
    linked_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "Bravo");
    press(&mut h, Modifiers::COMMAND, Key::L);
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "ops");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::S);
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.ends_with("updated links in 1 note"), "{status}");
    let alpha = read(tmp.path(), "20261203_090000-aaa.md");
    assert!(alpha.contains("[the bravo note](20261203_100000-ops.md)"), "{alpha}");
    assert!(alpha.contains("[gone](20261101_000000-old.md)"), "{alpha}");
    // A new timestamp follows too.
    // The newest note is the first row.
    retime_row(&mut h, 0);
    assert_eq!(retime_input(&h).as_deref(), Some("2026-12-03 10:00:00"));
    retime_to(&mut h, "2026-12-04 08:00:00");
    let alpha = read(tmp.path(), "20261203_090000-aaa.md");
    assert!(alpha.contains("[the bravo note](20261204_080000-ops.md)"), "{alpha}");
}

#[test]
fn links_in_a_note_with_unsaved_text_are_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    linked_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "Alpha");
    type_text(&mut h, "x");
    h.state_mut().new_note();
    h.run();
    open_note(&mut h, "Bravo");
    h.state_mut().preview = false;
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::L);
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "ops");
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::S);
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.ends_with("links in 1 note with unsaved text not updated"), "{status}");
    assert!(read(tmp.path(), "20261203_090000-aaa.md").contains("(20261203_100000-bbb.md)"));
}

#[test]
fn tasks_view_lists_open_records_and_boxes() {
    let tmp = tempfile::tempdir().unwrap();
    let incident = "---\nCategory: Record\nPriority: High\nStatus: Open\nWorkType: Incident\n---\n# Disk full on db01\n\n- [x] page oncall\n- [ ] extend /var\n";
    fs::write(tmp.path().join("20261203_090000-db01.md"), incident).unwrap();
    let closed = "---\nStatus: Completed\nWorkType: Change\n---\n# Old change\n";
    fs::write(tmp.path().join("20261202_090000-web.md"), closed).unwrap();
    fs::write(tmp.path().join("20261201_090000-misc.md"), "# Shopping\n\n- [ ] buy cables\n").unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::Num6);
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Tasks);
    h.get_by_label("Open records (1)");
    h.get_by_label("Open boxes (2)");
    assert!(h.query_by_label_contains("Old change").is_none());
    assert!(h.query_by_label_contains("page oncall").is_none());
    // Types of work and notes are nodes, closed until opened.
    h.get_by_label("Incident (1)");
    assert!(h.query_by_label("☐ buy cables").is_none());
    h.get_by_label("Shopping · misc (1)").click();
    h.run();
    // A box opens its note.
    h.get_by_label("☐ buy cables").click();
    h.run();
    let open = h.state().session.meta.as_ref().map(|m| m.path.clone());
    assert_eq!(open, Some(tmp.path().join("20261201_090000-misc.md")));
    // The filter narrows both lists.
    h.state_mut().tasks.query = "db01".into();
    h.run();
    h.get_by_label("Open records (1)");
    h.get_by_label("Open boxes (1)");
    h.get_by_label_contains("Incident · Open · High · db01").click();
    h.run();
    let open = h.state().session.meta.as_ref().map(|m| m.path.clone());
    assert_eq!(open, Some(tmp.path().join("20261203_090000-db01.md")));
}

/// Ctrl+V of a small red picture.
fn paste_picture(h: &mut Harness<'_, SyspadApp>) {
    let image = eframe::egui::ColorImage::new([4, 3], vec![eframe::egui::Color32::RED; 12]);
    h.event(eframe::egui::Event::PasteImage(std::sync::Arc::new(image)));
    h.run();
}

/// Names of the files in the images folder.
fn pasted_files(dir: &Path) -> Vec<String> {
    let Ok(files) = fs::read_dir(dir.join("resources/images")) else { return Vec::new() };
    files.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()
}

#[test]
fn a_pasted_picture_is_saved_and_linked() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "Error on web01:\n");
    paste_picture(&mut h);
    h.get_by_label("Paste picture");
    assert!(pasted_files(tmp.path()).is_empty(), "nothing is saved before the user agrees");
    // Enter takes the suggested name.
    press(&mut h, Modifiers::NONE, Key::Enter);
    let names = pasted_files(tmp.path());
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].starts_with("screenshot-") && names[0].ends_with(".png"));
    let png = image::open(tmp.path().join("resources/images").join(&names[0])).unwrap();
    assert_eq!((png.width(), png.height()), (4, 3));
    let text = h.state().session.text.clone();
    assert_eq!(text, format!("Error on web01:\n![{0}](resources/images/{0})", names[0]));
    h.get_by_label_contains("Pasted picture");
    // Typing goes on in the note.
    type_text(&mut h, "!");
    assert!(h.state().session.text.ends_with(".png)!"));
}

#[test]
fn a_pasted_picture_gets_a_name_and_an_alternative_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    // The suggested name is selected, so typing replaces it. A typed extension is not doubled.
    type_text(&mut h, "disk full.PNG");
    press(&mut h, Modifiers::NONE, Key::Tab);
    type_text(&mut h, r"Usage of C:\ [db01]");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(pasted_files(tmp.path()), ["disk full.png"]);
    assert_eq!(h.state().session.text, r"![Usage of C:\\ \[db01\]](<resources/images/disk full.png>)");
}

/// The text of the name field in the Paste picture window.
fn paste_name(h: &Harness<'_, SyspadApp>) -> String {
    h.state().paste_dialog.as_ref().unwrap().name.clone()
}

#[test]
fn a_second_paste_suggests_the_next_name() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    type_text(&mut h, "db01-patch-1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-2");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let mut files = pasted_files(tmp.path());
    files.sort();
    assert_eq!(files, ["db01-patch-1.png", "db01-patch-2.png"]);
    // The suggestion is selected, so typing replaces it.
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-3");
    type_text(&mut h, "disk");
    press(&mut h, Modifiers::NONE, Key::Enter);
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "disk-01");
}

#[test]
fn the_next_name_skips_taken_images() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("resources/images")).unwrap();
    fs::write(tmp.path().join("resources/images/db01-patch-2.png"), "old").unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    type_text(&mut h, "db01-patch-1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-3");
    // A refused name and a canceled paste are not remembered.
    type_text(&mut h, "db01-patch-2");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("There is already an image called db01-patch-2.png");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Paste picture").is_none());
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-3");
}

#[test]
fn a_taken_or_unusable_name_keeps_the_paste_window_open() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("resources/images")).unwrap();
    fs::write(tmp.path().join("resources/images/disk.png"), "old").unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    type_text(&mut h, "disk");
    h.get_by_role_and_label(Role::Button, "Paste").click();
    h.run();
    h.get_by_label("There is already an image called disk.png");
    assert_eq!(fs::read(tmp.path().join("resources/images/disk.png")).unwrap(), b"old");
    // The name is selected again. One with nothing usable is refused too.
    type_text(&mut h, "??");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Give the image another name");
    assert_eq!(h.state().session.text, "");
    type_text(&mut h, "disk2");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Paste picture").is_none());
    assert_eq!(h.state().session.text, "![disk2.png](resources/images/disk2.png)");
}

#[test]
fn cancel_pastes_no_picture() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "Error");
    paste_picture(&mut h);
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label("Paste picture").is_none());
    paste_picture(&mut h);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Paste picture").is_none());
    assert!(pasted_files(tmp.path()).is_empty());
    assert_eq!(h.state().session.text, "Error");
    type_text(&mut h, "!");
    assert_eq!(h.state().session.text, "Error!");
}

#[test]
fn due_records_show_first_and_in_the_status_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let today = super::now().date();
    let day = |n: i64| (today + chrono::Duration::days(n)).format("%Y-%m-%d").to_string();
    let record = |due: &str| format!("---\nStatus: Open\nWorkType: Task\nDue: {due}\n---\n\n# Task\n");
    fs::write(tmp.path().join("20261201_090000-late.md"), record(&day(-2)).replace("# Task", "# Renew certificates")).unwrap();
    fs::write(tmp.path().join("20261202_090000-today.md"), record(&day(0)).replace("# Task", "# Patch web01")).unwrap();
    fs::write(tmp.path().join("20261203_090000-later.md"), record(&day(5)).replace("# Task", "# Plan upgrade")).unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label_contains("2 records due").click();
    h.run();
    assert_eq!(h.state().sidebar.tab, super::sidebar::Tab::Tasks);
    h.get_by_label("Due (3)");
    let row = |t: &str| h.get_all_by_label_contains(t).next().unwrap().rect().top();
    assert!(row("Renew certificates") < row("Patch web01") && row("Patch web01") < row("Plan upgrade"));
    h.get_by_label_contains("2 days late");
    h.get_by_label_contains("Due today");
    h.get_by_label_contains("Due in 5 days");
}

#[test]
fn tasks_view_follows_a_ticked_box() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-misc.md"), "# Shopping\n\n- [ ] buy cables\n").unwrap();
    let mut h = harness(tmp.path());
    pick_view(&mut h, "Tasks");
    h.get_by_label("Open boxes (1)");
    h.get_by_label("Shopping · misc (1)").click();
    h.run();
    h.get_by_label("☐ buy cables").click();
    h.run();
    assert!(h.state().preview);
    h.get_by_role(Role::CheckBox).click();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::S);
    h.get_by_label("Open boxes (0)");
}

#[test]
fn tasks_rows_have_the_note_menu_and_show_in_notes() {
    let tmp = tempfile::tempdir().unwrap();
    // An old record: the Recent period of the Notes view hides it.
    let incident = "---\nStatus: Open\nWorkType: Incident\n---\n# Disk full on db01\n";
    fs::write(tmp.path().join("20250103_090000-db01.md"), incident).unwrap();
    fs::write(tmp.path().join("20261201_090000-misc.md"), "# Shopping\n").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.project = Some("misc".into());
    h.run();
    assert!(h.query_by_label_contains("Disk full on db01").is_none());
    pick_view(&mut h, "Tasks");
    h.get_by_label("Incident (1)").click();
    h.run();
    let at = h.get_by_label_contains("Incident · Open").rect().center();
    right_click(&mut h, at);
    h.get_by_label("Move to trash");
    h.get_by_label("Show in Notes").click();
    h.run();
    let s = &h.state().sidebar;
    assert_eq!(s.tab, super::sidebar::Tab::Notes);
    assert_eq!((s.period, s.project.clone()), (crate::query::Period::All, None));
    let open = h.state().session.meta.as_ref().map(|m| m.path.clone());
    assert_eq!(open, Some(tmp.path().join("20250103_090000-db01.md")));
    // Its row is in the list, under its open day.
    h.get_by_label("09:00 db01 Disk full on db01");
}

#[test]
fn tab_has_the_note_menu() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-misc.md"), "# Shopping\n").unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label_contains("Shopping").click();
    h.run();
    // The tab: the Shopping button on the row of the new note button.
    let row = h.get_by_label("➕").rect().center().y;
    let tab = h.get_all_by_role_and_label(Role::Button, "Shopping").find(|n| (n.rect().center().y - row).abs() < 4.0);
    tab.expect("a tab").click_secondary();
    h.run();
    h.get_by_label("Show in Notes");
    h.get_by_label("Bookmark").click();
    h.run();
    assert!(h.state().bookmarks.contains(&tmp.path().join("20261201_090000-misc.md")));
}

#[test]
fn note_is_exported_as_html_with_its_images() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, out) = (tmp.path().join("notes"), tmp.path().join("out"));
    fs::create_dir_all(dir.join("resources/images")).unwrap();
    fs::create_dir(&out).unwrap();
    fs::write(dir.join("resources/images/disk.png"), b"PNG").unwrap();
    fs::write(dir.join("20261203_090000-db01.md"), "# Disk full\n\n![disk](resources/images/disk.png)\n").unwrap();
    let mut h = harness(&dir);
    let opened = fake_opener(h.state_mut(), Ok(()));
    row_menu(&mut h, 0, "Export as HTML…");
    h.get_by_label("Export as HTML");
    let default = h.state().files.as_ref().unwrap().path.clone();
    assert!(default.ends_with("20261203_090000-db01.html"), "{default}");
    export_to(&mut h, &out.join("disk"));
    let page = fs::read_to_string(out.join("disk.html")).unwrap();
    assert!(page.contains("<title>Disk full</title>") && page.contains("data:image/png;base64,UE5H"), "{page}");
    let status = h.state().status.clone().unwrap_or_default();
    assert!(status.ends_with("Print it from the web browser to get a PDF"), "{status}");
    // The web browser shows the page.
    assert_eq!(*opened.lock().unwrap(), [out.join("disk.html")]);
    // The palette exports the open note, once it is saved. The page is there: Replace overwrites it.
    open_note(&mut h, "Disk full");
    palette(&mut h, "Export as HTML");
    press(&mut h, Modifiers::NONE, Key::Enter);
    h.get_by_label("Export as HTML");
    export_to(&mut h, &out.join("disk"));
    h.get_by_label_contains("disk.html already exists. Replace it?");
    fs::write(out.join("disk.html"), "old").unwrap();
    h.get_by_label("Replace").click();
    h.run();
    assert!(h.state().files.is_none());
    assert!(fs::read_to_string(out.join("disk.html")).unwrap().contains("<title>Disk full</title>"));
    assert_eq!(opened.lock().unwrap().len(), 2);
}

#[test]
fn a_procedure_starts_a_change_whose_ticks_keep_their_time() {
    let tmp = tempfile::tempdir().unwrap();
    let note = "---\nCategory: Procedure\nDate: 2026-12-01\nServer: web01\nWorkType: Knowledge\n---\n\n# Restart nginx\n\n## Steps\n\n1. Stop it.\n2. Start it.\n";
    let mut h = preview_harness(tmp.path(), note, true);
    h.get_by_label_contains("Start a change").click();
    h.run();
    let s = &h.state().session;
    assert!(s.meta.is_none());
    assert_eq!(s.project, "infra");
    assert!(s.text.contains("Category: Record\n") && s.text.contains("Server: web01\n") && s.text.contains("WorkType: Change\n"), "{}", s.text);
    assert!(s.text.contains("- [ ] Stop it.\n- [ ] Start it.\n"), "{}", s.text);
    assert!(s.text.contains("[Restart nginx](20261201_090000-infra.md)"), "{}", s.text);
    assert!(s.text.contains("\n# Change: Restart nginx\n"), "{}", s.text);
    assert!(h.state().preview && s.is_dirty());
    assert_eq!(h.state().tabs.len(), 2);
    h.get_all_by_role(Role::CheckBox).next().unwrap().click();
    h.run();
    let stamp = super::now().format("%Y-%m-%d").to_string();
    let text = h.state().session.text.clone();
    assert!(text.contains(&format!("- [x] Stop it. (done {stamp}")), "{text}");
    h.get_all_by_role(Role::CheckBox).next().unwrap().click();
    h.run();
    assert!(h.state().session.text.contains("- [ ] Stop it.\n"), "{}", h.state().session.text);
}

#[test]
fn a_note_that_is_no_procedure_offers_no_change() {
    let tmp = tempfile::tempdir().unwrap();
    let h = preview_harness(tmp.path(), PANE_NOTE, true);
    assert!(h.query_by_label_contains("Start a change").is_none());
}

#[test]
fn open_tabs_and_panel_widths_come_back_on_the_next_run() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let layout = "sidebar = 350\ntab = 20261203_090000-aaa.md\ntab = gone.md\ntab = 20261203_100000-bbb.md\nactive = 0\n";
    fs::write(tmp.path().join(crate::layout::FILE_NAME), layout).unwrap();
    let dir = tmp.path().to_path_buf();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1200.0, 700.0))
        .build_eframe(move |_| SyspadApp::new(dir).start(crate::import::Start::Plain));
    h.run();
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "BRAVO".into()], 0));
    let side = h.state().layout.sidebar.unwrap();
    assert!((side - 350.0).abs() < 2.0, "{side}");
    // A new tab without a file is left out; the active one is kept.
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    h.state_mut().save_layout();
    let saved = crate::layout::Layout::load(tmp.path());
    assert_eq!(saved.tabs, vec!["20261203_090000-aaa.md".to_string(), "20261203_100000-bbb.md".to_string()]);
    assert_eq!(saved.active, 1);
}

#[test]
fn a_deleted_note_is_reported_in_spanish() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_note(&mut h, "ALPHA");
    open_note(&mut h, "BRAVO");
    fs::remove_file(tmp.path().join("20261203_090000-aaa.md")).unwrap();
    press(&mut h, Modifiers::COMMAND, Key::Tab);
    let path = tmp.path().join("20261203_090000-aaa.md").display().to_string();
    assert_eq!(h.state().status.as_deref(), Some(format!("{path} ya no existe. Ctrl+S lo vuelve a escribir").as_str()));
}

#[test]
fn spanish_preview_titles_the_backlinks() {
    let tmp = tempfile::tempdir().unwrap();
    linked_notes(tmp.path());
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    open_note(&mut h, "Bravo");
    h.get_by_label("Enlazada desde");
    assert!(h.query_by_label("Linked from").is_none());
}

#[test]
fn german_rename_error() {
    let tmp = tempfile::tempdir().unwrap();
    attach(tmp.path(), "a.txt", b"a");
    attach(tmp.path(), "b.txt", b"b");
    let mut h = harness(tmp.path());
    attachments_view(&mut h);
    set_language(&mut h, crate::i18n::Lang::De);
    h.get_all_by_label("✏").next().unwrap().click();
    h.run();
    press(&mut h, Modifiers::COMMAND, Key::A);
    type_text(&mut h, "b.txt");
    h.get_by_label("Umbenennen").click();
    h.run();
    h.get_by_label("Es gibt schon einen Anhang namens b.txt");
}

#[test]
fn too_big_paste_in_spanish() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    set_language(&mut h, crate::i18n::Lang::Es);
    // Noise does not compress, so its PNG is over 10 MB.
    let mut seed = 1u32;
    let pixels = (0..2000 * 1400)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let [r, g, b, _] = seed.to_le_bytes();
            eframe::egui::Color32::from_rgb(r, g, b)
        })
        .collect();
    let image = eframe::egui::ColorImage::new([2000, 1400], pixels);
    h.event(eframe::egui::Event::PasteImage(std::sync::Arc::new(image)));
    h.run();
    assert_eq!(h.state().status.as_deref(), Some("No se puede pegar la imagen: mayor de 10 MB"));
}

#[test]
fn spanish_restore_without_notes() {
    let tmp = tempfile::tempdir().unwrap();
    let empty = tmp.path().join("empty");
    fs::create_dir_all(&empty).unwrap();
    let mut h = harness(&tmp.path().join("notes"));
    files_dialog(&mut h, "Restore…", &empty);
    set_language(&mut h, crate::i18n::Lang::Es);
    h.get_by_role_and_label(Role::Button, "Restaurar").click();
    h.run();
    h.get_by_label(&format!("No se puede restaurar: no se encontraron notas en {}", empty.display()));
}

/// An archive of another tool: two notes in a folder, the image one links and a README.
fn sample_mdz(tmp: &Path) -> std::path::PathBuf {
    let setup: &[u8] = b"---\nDate: 2026-03-08 14:30\n---\n# Setup\n![m](../images/map.png)\n[n](next.md)\n";
    let next: &[u8] = b"---\nDate: 2026-03-09 10:00\n---\n# Next step\n";
    // Mode project: without a mode the archive is one document, and the report says so.
    let files: &[(&str, &[u8])] = &[
        ("manifest.json", br#"{"mode": "project"}"#),
        ("guide/setup.md", setup),
        ("guide/next.md", next),
        ("images/map.png", b"PNG"),
        ("README.md", b"# About this archive\n\nRead me first.\n"),
    ];
    crate::mdzip::archive::tests::zip_of(tmp, "Team Notes.mdz", files)
}

fn md_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir).map(|r| r.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".md")).collect()).unwrap_or_default();
    names.sort();
    names
}

#[test]
fn mdzip_import_opens_the_window() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    let mdz = sample_mdz(tmp.path());
    let mut h = harness(&dir);
    fake_picker(h.state_mut(), Some(vec![mdz.clone()]));
    menu_import(&mut h);
    h.get_by_label("Import Team Notes.mdz");
    assert!(md_files(&dir).is_empty(), "nothing is saved before Import");
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label("Import Team Notes.mdz").is_none());
    assert!(md_files(&dir).is_empty());
    // Dropping it on the window opens the same window.
    drop_files(&mut h, &[mdz]);
    h.get_by_label("Import Team Notes.mdz");
    assert!(h.state().drop_ask.is_none(), "not asked as notes or attachments");
}

#[test]
fn mdzip_import_warns_about_the_entry_point() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    let files: &[(&str, &[u8])] = &[("manifest.json", br#"{"entryPoint": "missing.md"}"#), ("index.md", b"# Hi")];
    let mdz = crate::mdzip::archive::tests::zip_of(tmp.path(), "bad.mdz", files);
    let mut h = harness(&dir);
    fake_picker(h.state_mut(), Some(vec![mdz]));
    menu_import(&mut h);
    // Seen on the first tab, before anything is imported.
    h.get_by_label("Notes (1)");
    h.get_by_label_contains("missing.md");
    h.get_by_label_contains("(ERR_ENTRYPOINT_MISSING)");
    assert!(md_files(&dir).is_empty());
}

#[test]
fn mdzip_import_refusal_is_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    let fake = tmp.path().join("broken.mdz");
    fs::write(&fake, "# not a zip\n").unwrap();
    let mut h = harness(&dir);
    fake_picker(h.state_mut(), Some(vec![fake]));
    menu_import(&mut h);
    h.get_by_label_contains("(ERR_ZIP_INVALID)");
    assert!(md_files(&dir).is_empty());
}

#[test]
fn mdzip_import_window() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    let mdz = sample_mdz(tmp.path());
    let mut h = harness(&dir);
    fake_picker(h.state_mut(), Some(vec![mdz]));
    menu_import(&mut h);
    for tab in ["Notes (2)", "Support files (1)", "Resources (1)"] {
        h.get_by_label(tab);
    }
    h.get_by_label_contains("20260308_143000-team-notes.md");
    assert_eq!(h.query_all_by_label_contains("date from the front matter").count(), 2);
    // A typed project renames the notes at once.
    h.get_by_label("Project").click();
    h.run();
    h.get_by_label("Project").type_text("Ops");
    h.run();
    h.get_by_label_contains("20260308_143000-ops.md");
    // The second note stays out, and the first one shows in full.
    h.get_by_label("guide/next.md").click();
    h.run();
    h.get_all_by_label("Show").next().unwrap().click();
    h.run();
    h.get_by_label_contains("Setup");
    // The README is read in the window and taken in.
    h.get_by_label("Support files (1)").click();
    h.run();
    assert!(!h.state().mdzip.as_ref().unwrap().plan.support[0].tick, "unticked at first");
    h.get_by_label("Show").click();
    h.run();
    h.get_by_label_contains("Read me first.");
    h.get_by_label("README.md").click();
    h.run();
    h.get_by_label("Resources (1)").click();
    h.run();
    h.get_by_label_contains("resources/images/map.png");
    h.get_by_label("Import").click();
    h.run();
    assert!(h.state().mdzip.is_none());
    assert_eq!(md_files(&dir), ["20260308_143000-ops.md", "20260308_143001-ops.md"]);
    let setup = read(&dir, "20260308_143000-ops.md");
    assert!(setup.contains("![m](resources/images/map.png)") && setup.contains("[n](next.md)"), "{setup}");
    assert!(read(&dir, "20260308_143001-ops.md").starts_with("# About this archive"));
    assert_eq!(fs::read(dir.join("resources/images/map.png")).unwrap(), b"PNG");
    assert_eq!(h.state().status.as_deref(), Some("Imported 2 notes and 1 image or attachment from Team Notes.mdz"));
}

#[test]
fn spanish_mdzip_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("notes");
    fs::create_dir(&dir).unwrap();
    seed(&dir);
    fs::write(dir.join(LOGS), "Rotate logs\npassword: hunter22secret\n").unwrap();
    let mdz = sample_mdz(tmp.path());
    let mut h = harness(&dir);
    open_day(&mut h, "2026-12-01");
    set_language(&mut h, crate::i18n::Lang::Es);
    let english = translated("", crate::i18n::Lang::Es);
    let left = |h: &Harness<'_, SyspadApp>| shown_texts(h).into_iter().filter(|s| english.contains(s)).collect::<Vec<_>>();
    // The export dialog, then its secrets question.
    row_menu(&mut h, 1, "Exportar como MDZip…");
    h.get_by_label("Exportar como MDZip");
    assert!(left(&h).is_empty(), "export: {:?}", left(&h));
    h.state_mut().files.as_mut().unwrap().path = tmp.path().join("es.mdz").display().to_string();
    h.run();
    h.get_by_label("Exportar").click();
    h.run();
    h.get_by_label("Exportar con los secretos ocultos");
    assert!(left(&h).is_empty(), "secrets: {:?}", left(&h));
    h.get_by_label("Cancelar").click();
    h.run();
    // The import window, tab by tab, with a text shown.
    fake_picker(h.state_mut(), Some(vec![mdz]));
    let ctx = h.ctx.clone();
    h.state_mut().pick_import(String::new(), &ctx);
    h.run();
    h.run();
    h.get_by_label("Importar Team Notes.mdz");
    h.get_all_by_label("Mostrar").next().unwrap().click();
    h.run();
    for tab in ["Notas (2)", "Archivos de apoyo (1)", "Recursos (1)", "Informe (0)"] {
        h.get_by_label(tab).click();
        h.run();
        assert!(left(&h).is_empty(), "{tab}: {:?}", left(&h));
    }
    h.get_by_label("Nada que informar.");
}

/// Four notes open in tabs, ALPHA to DELTA in that order, DELTA active.
fn four_tabs(dir: &Path) -> Harness<'static, SyspadApp> {
    two_notes(dir);
    fs::write(dir.join("20261203_110000-ccc.md"), "CHARLIE").unwrap();
    fs::write(dir.join("20261203_120000-ddd.md"), "DELTA").unwrap();
    let mut h = harness(dir);
    for t in ["ALPHA", "BRAVO", "CHARLIE", "DELTA"] {
        open_note(&mut h, t);
    }
    assert_eq!(tabs(&h).0.len(), 4);
    h
}

/// Picks an entry of the right-click menu of the tab with this title.
fn tab_menu(h: &mut Harness<'_, SyspadApp>, title: &str, entry: &str) {
    h.get_by_role_and_label(Role::Button, title).click_secondary();
    h.run();
    h.get_by_label(entry).click();
    h.run();
}

#[test]
fn close_tabs_to_the_right() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    h.state_mut().activate(2);
    h.run();
    tab_menu(&mut h, "BRAVO", "Close tabs to the right");
    assert_eq!(tabs(&h), (vec!["ALPHA".into(), "BRAVO".into()], 1));
}

#[test]
fn close_tabs_to_the_left() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    tab_menu(&mut h, "CHARLIE", "Close tabs to the left");
    assert_eq!(tabs(&h), (vec!["CHARLIE".into(), "DELTA".into()], 1));
}

#[test]
fn close_tabs_menu_greys_empty_sides() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    h.get_by_role_and_label(Role::Button, "ALPHA").click_secondary();
    h.run();
    assert!(h.get_by_label("Close tabs to the left").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Close tabs to the right").accesskit_node().is_disabled());
    press(&mut h, Modifiers::NONE, Key::Escape);
    h.get_by_role_and_label(Role::Button, "DELTA").click_secondary();
    h.run();
    assert!(h.get_by_label("Close tabs to the right").accesskit_node().is_disabled());
    assert!(!h.get_by_label("Close tabs to the left").accesskit_node().is_disabled());
}

#[test]
fn close_all_tabs_leaves_one() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    tab_menu(&mut h, "BRAVO", "Close all tabs");
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    assert!(h.state().session.meta.is_none());
}

#[test]
fn new_note_tab_has_the_close_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    h.state_mut().new_note();
    h.run();
    tab_menu(&mut h, "New note", "Close tabs to the left");
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
}

#[test]
fn close_all_tabs_asks_about_unsaved() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    fs::write(tmp.path().join("20261203_110000-ccc.md"), "CHARLIE").unwrap();
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    edit_note(&mut h, "BRAVO");
    type_text(&mut h, "x");
    open_note(&mut h, "CHARLIE");
    // Unsaved text is asked about before any tab closes, so Cancel keeps them all.
    tab_menu(&mut h, "ALPHA", "Close all tabs");
    assert_eq!(h.state().session.text, "BRAVOx");
    answer(&mut h, "Cancel");
    assert_eq!(tabs(&h).0, ["ALPHA", "BRAVOx", "CHARLIE"]);
    // Discard closes the rest.
    tab_menu(&mut h, "CHARLIE", "Close all tabs");
    answer(&mut h, "Discard");
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
    assert_eq!(read(tmp.path(), "20261203_100000-bbb.md"), "BRAVO");
}

#[test]
fn palette_closes_all_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = four_tabs(tmp.path());
    palette(&mut h, "close all tabs");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(tabs(&h), (vec!["New note".into()], 0));
}


/// Selects Disk full and Rotate logs of `seed` and opens Set project.
fn set_project_of_two(h: &mut Harness<'_, SyspadApp>) {
    open_day(h, "2026-12-01");
    click_row(h, "Disk full", Modifiers::COMMAND);
    click_row(h, "Rotate logs", Modifiers::COMMAND);
    assert_eq!(selected(h), [DISK, LOGS]);
    h.get_by_role_and_label(Role::Button, "Set project…").click();
    h.run();
}

#[test]
fn selection_bar_opens_set_project() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    set_project_of_two(&mut h);
    h.get_by_label("Set the project of 2 notes");
    type_text(&mut h, "inf");
    // The known projects show as suggestions.
    h.get_by_role_and_label(Role::Button, "infra");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label("Set the project of 2 notes").is_none());
    assert_eq!(names(tmp.path()), [DISK, LOGS, KERNEL]);
}

#[test]
fn set_project_renames_selected_notes() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    set_project_of_two(&mut h);
    type_text(&mut h, "DB 01");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Set the project of 2 notes").is_none());
    let (disk, logs) = ("20261201_090000-db-01.md", "20261201_100000-db-01.md");
    assert!(names(tmp.path()).iter().any(|n| n == disk), "{:?}", names(tmp.path()));
    assert_eq!(read(tmp.path(), disk), "Disk full on db01");
    assert_eq!(read(tmp.path(), logs), "Rotate logs");
    assert_eq!(selected(&h).len(), 2);
    assert!(h.state().notes.iter().filter(|n| n.project == "db-01").count() == 2);
    assert_eq!(h.state().status.as_deref(), Some("2 notes now have the project db-01"));
}

#[test]
fn set_project_updates_tabs_and_bookmarks() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    h.state_mut().bookmarks.set([tmp.path().join(DISK).as_path()], true).unwrap();
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Rotate logs");
    open_note(&mut h, "Disk full");
    set_project_of_two(&mut h);
    type_text(&mut h, "web");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let disk = tmp.path().join("20261201_090000-web.md");
    let s = &h.state().session;
    assert_eq!(s.meta.as_ref().unwrap().path, disk);
    assert_eq!(s.project, "web");
    assert!(!s.is_dirty());
    assert_eq!(h.state().picker.input, "web");
    let other = h.state().tab_session(0);
    assert_eq!((other.project.as_str(), other.is_dirty()), ("web", false));
    assert!(h.state().bookmarks.contains(&disk));
}

#[test]
fn set_project_asks_about_unsaved_text() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    edit_note(&mut h, "Disk full");
    type_text(&mut h, "x");
    set_project_of_two(&mut h);
    type_text(&mut h, "web");
    press(&mut h, Modifiers::NONE, Key::Enter);
    answer(&mut h, "Cancel");
    assert_eq!(names(tmp.path()), [DISK, LOGS, KERNEL]);
    assert!(h.state().session.text.ends_with('x'));
}

#[test]
fn set_project_stops_at_a_taken_name() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    fs::write(tmp.path().join("20261201_090000-web.md"), "Other").unwrap();
    let mut h = harness(tmp.path());
    set_project_of_two(&mut h);
    type_text(&mut h, "web");
    press(&mut h, Modifiers::NONE, Key::Enter);
    // The notes go oldest first: Disk full stops it, Rotate logs keeps its name.
    assert_eq!(read(tmp.path(), "20261201_090000-web.md"), "Other");
    assert_eq!(read(tmp.path(), DISK), "Disk full on db01");
    assert_eq!(read(tmp.path(), LOGS), "Rotate logs");
    let status = h.state().status.clone().unwrap();
    assert!(status.contains("20261201_090000-web.md already exists"), "{status}");
}

#[test]
fn pasted_name_series_survives_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    type_text(&mut h, "db01-patch-1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    // Written at once, not only when the window closes.
    assert!(read(tmp.path(), ".syspad.layout").contains("last_picture = db01-patch-1\n"));
    drop(h);
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-2");
}

#[test]
fn pasted_name_series_follows_the_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let (one, two) = (tmp.path().join("one"), tmp.path().join("two"));
    for (dir, last) in [(&one, "web-1"), (&two, "db-07")] {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(".syspad.layout"), format!("last_picture = {last}\n")).unwrap();
    }
    let mut h = harness(&one);
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "web-2");
    press(&mut h, Modifiers::NONE, Key::Escape);
    h.state_mut().use_folder(two.clone());
    h.run();
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db-08");
    press(&mut h, Modifiers::NONE, Key::Escape);
    // The first folder keeps its own series.
    assert!(read(&one, ".syspad.layout").contains("last_picture = web-1\n"));
}

#[test]
fn pasted_name_kept_when_layout_cannot_be_written() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join(".syspad.layout")).unwrap();
    let mut h = harness(tmp.path());
    paste_picture(&mut h);
    type_text(&mut h, "db01-patch-1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(pasted_files(tmp.path()), ["db01-patch-1.png"]);
    let status = h.state().status.clone().unwrap();
    assert!(status.contains("Pasted picture") && status.contains("couldn't remember its name"), "{status}");
    paste_picture(&mut h);
    assert_eq!(paste_name(&h), "db01-patch-2");
}

#[test]
fn selection_bar_opens_notes() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    open_note(&mut h, "Rotate logs");
    h.state_mut().new_note();
    h.run();
    for t in ["Disk full", "Rotate logs", "Kernel update"] {
        click_row(&mut h, t, Modifiers::COMMAND);
    }
    h.get_by_role_and_label(Role::Button, "Open").click();
    h.run();
    // One tab each, the empty tab used, the first of the list active.
    assert_eq!(tabs(&h), (vec!["Rotate logs".into(), "Kernel update".into(), "Disk full on db01".into()], 1));
    assert_eq!(selected(&h).len(), 3, "the selection stays");
}

#[cfg(unix)]
#[test]
fn open_selected_reports_an_unreadable_note() {
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    let mut h = harness(tmp.path());
    open_day(&mut h, "2026-12-01");
    click_row(&mut h, "Disk full", Modifiers::COMMAND);
    click_row(&mut h, "Rotate logs", Modifiers::COMMAND);
    // A file syspad can't read, such as one of another user.
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(tmp.path().join(LOGS), fs::Permissions::from_mode(0o000)).unwrap();
    h.get_by_role_and_label(Role::Button, "Open").click();
    h.run();
    assert_eq!(tabs(&h).0, ["Disk full on db01"]);
    let status = h.state().status.clone().unwrap();
    assert!(status.contains(LOGS), "{status}");
}

/// A harness that takes messages, as from later starts.
fn with_messages(dir: &Path) -> (Harness<'static, SyspadApp>, std::sync::mpsc::Sender<crate::instance::Message>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let dir = dir.to_path_buf();
    let mut h = Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 700.0))
        .with_max_steps(20)
        .build_eframe(move |_| SyspadApp::new(dir).listen_to(rx));
    h.run();
    (h, tx)
}

#[test]
fn another_start_makes_a_new_note() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    seed(tmp.path());
    crate::templates::add_defaults(tmp.path()).unwrap();
    let (mut h, tx) = with_messages(tmp.path());
    type_text(&mut h, "unsaved");
    tx.send(Message::New { project: "Web 01".into(), template: Some("incident".into()) }).unwrap();
    h.run();
    // The unsaved text stays in its own tab.
    assert_eq!(h.state().tabs.len(), 2);
    assert!(h.state().session.text.contains("# Title of the incident"));
    assert_eq!(h.state().session.project, "web-01");
    tx.send(Message::New { project: String::new(), template: Some("Nope".into()) }).unwrap();
    h.run();
    assert_eq!(h.state().status.as_deref(), Some("No template named Nope"));
    // A note another program just wrote.
    fs::write(tmp.path().join("20261205_080000-late.md"), "# Late note").unwrap();
    tx.send(Message::Note("20261205_080000-late.md".into())).unwrap();
    h.run();
    assert_eq!(h.state().session.text, "# Late note");
    tx.send(Message::Note("../secret.md".into())).unwrap();
    h.run();
    assert!(h.state().status.as_deref().unwrap().contains("../secret.md"));
}

#[test]
fn a_file_outside_is_edited_in_place() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let notes = tmp.path().join("notes");
    fs::create_dir(&notes).unwrap();
    seed(&notes);
    let file = tmp.path().join("nginx.conf");
    fs::write(&file, "# main\nuser www;\n").unwrap();
    let (mut h, tx) = with_messages(&notes);
    let edit = |f: &Path| Message::Edit(vec![f.to_string_lossy().into_owned()]);
    tx.send(edit(&file)).unwrap();
    h.run();
    assert_eq!(h.state().tab_titles(), ["nginx.conf"]);
    assert!(!h.state().preview);
    h.get_by_label("Outside file");
    // A configuration file has no note's metadata.
    assert!(h.query_by_label("Note not classified yet").is_none());
    let shown = h.state().settings.metadata;
    press(&mut h, Modifiers::COMMAND, Key::M);
    assert_eq!(h.state().settings.metadata, shown);
    type_text(&mut h, "x");
    press(&mut h, Modifiers::COMMAND, Key::S);
    let text = h.state().session.text.clone();
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    assert!(text.contains('x') && !h.state().session.is_dirty());
    // No note came from it.
    assert_eq!(names(&notes).iter().filter(|n| n.ends_with(".md")).count(), 3);
    // The same file goes back to its tab; a note opens as a note.
    tx.send(edit(&file)).unwrap();
    h.run();
    assert_eq!(h.state().tabs.len(), 1);
    tx.send(edit(&notes.join("20261201_100000-ops.md"))).unwrap();
    h.run();
    assert!(h.state().session.meta.is_some());
    assert_eq!(h.state().tabs.len(), 2);
    // Tabs of outside files are not remembered as notes.
    h.state_mut().write_layout().unwrap();
    assert_eq!(h.state().layout.tabs, ["20261201_100000-ops.md"]);
}

#[test]
fn files_that_cannot_be_edited_are_named() {
    use crate::instance::Message;
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, tx) = with_messages(tmp.path());
    let bad = tmp.path().join("image.bin");
    fs::write(&bad, [0xff, 0xfe, 0x00]).unwrap();
    for (file, want) in [(bad.clone(), "not UTF-8"), (tmp.path().to_path_buf(), "not a regular file"), (tmp.path().join("no/such/file"), "no/such/file")] {
        tx.send(Message::Edit(vec![file.to_string_lossy().into_owned()])).unwrap();
        h.run();
        let status = h.state().status.clone().unwrap();
        assert!(status.contains(want), "{status}");
        assert!(h.state().session.is_blank());
    }
    assert_eq!(fs::read(&bad).unwrap(), [0xff, 0xfe, 0x00]);
}

#[test]
fn an_outside_file_changed_elsewhere_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("hosts");
    fs::write(&file, "one\n").unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().edit_files(&[file.to_string_lossy().into_owned()]);
    h.run();
    h.state_mut().session.text.push_str("mine\n");
    fs::write(&file, "theirs\n").unwrap();
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(h.state().conflict);
    assert_eq!(fs::read_to_string(&file).unwrap(), "theirs\n");
    h.get_by_label("Load the file").click();
    h.run();
    assert_eq!(h.state().session.text, "theirs\n");
    assert!(h.state().session.outside().is_some() && !h.state().session.is_dirty());
}

#[test]
fn a_draft_of_an_outside_file_goes_back_to_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (notes, drafts) = (tmp.path().join("notes"), tmp.path().join("drafts"));
    fs::create_dir(&notes).unwrap();
    let file = tmp.path().join("hosts");
    fs::write(&file, "one\n").unwrap();
    let mut h = harness(&notes);
    h.state_mut().use_drafts(drafts.clone());
    h.state_mut().edit_files(&[file.to_string_lossy().into_owned()]);
    h.state_mut().session.text.push_str("two\n");
    h.state_mut().draft_tick(0.0);
    h.state_mut().draft_tick(100.0);
    let mut again = harness(&notes);
    again.state_mut().use_drafts(drafts);
    again.run();
    again.get_by_label("Restore").click();
    again.run();
    assert_eq!(again.state().session.outside().map(|p| p.file_name().unwrap().to_owned()), Some("hosts".into()));
    assert_eq!(again.state().session.text, "one\ntwo\n");
    assert!(again.state().session.is_dirty());
}

/// A program that writes its arguments, one per line, to a file.
#[cfg(unix)]
fn recorder(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let (program, log) = (dir.join("recorder"), dir.join("args"));
    fs::write(&program, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{0}.tmp'\nmv '{0}.tmp' '{0}'\n", log.display())).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    (program, log)
}

#[cfg(unix)]
fn recorded(log: &Path) -> String {
    for _ in 0..500 {
        if let Ok(text) = fs::read_to_string(log) {
            return text;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the program did not run");
}

#[cfg(unix)]
#[test]
fn a_command_runs_in_the_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::R);
    assert!(h.query_by_label("Run in terminal").is_none(), "no terminal on this desktop");
    let (program, log) = recorder(tmp.path());
    h.state_mut().desktop.terminal = Some(program);
    h.state_mut().command.as_mut().unwrap().command = "sudo dmesg 'x y'".into();
    h.run();
    h.get_by_label("Run in terminal").click();
    h.run();
    let args = recorded(&log);
    assert!(args.starts_with("sh\n-c\n"), "{args}");
    assert!(args.ends_with("\nsudo dmesg 'x y'\n"), "{args}");
    assert!(h.state().command.is_none());
    assert_eq!(h.state().last_command, "sudo dmesg 'x y'");
}

/// A harness with these notes, all open to online AI, and the window to send the first ones.
#[cfg(unix)]
fn harness_sending(tmp: &Path, notes: &[(&str, &str)], command: &str) -> Harness<'static, SyspadApp> {
    for (name, text) in notes {
        fs::write(tmp.join(name), text).unwrap();
    }
    fs::write(tmp.join(crate::access::FILE_NAME), "default = remote\nproject.acme = closed\n").unwrap();
    let mut h = harness(tmp);
    if !command.is_empty() {
        let choice = crate::assistant::Choice::of(crate::assistant::Service::Command, true);
        h.state_mut().assistant = crate::assistant::Choice { command: command.into(), ..choice };
    }
    h
}

#[cfg(unix)]
fn send(h: &mut Harness<'_, SyspadApp>, request: &str) {
    h.state_mut().agent_dialog.as_mut().unwrap().request = request.into();
    h.run_steps(3);
    h.get_by_label("Send").click();
    h.run_steps(3);
}

/// Waits until the AI has answered, or a proposal has opened.
#[cfg(unix)]
fn wait_answer(h: &mut Harness<'_, SyspadApp>) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.state().proposal_window.is_none() && h.query_by_label_contains("with the real names back").is_none() {
        assert!(std::time::Instant::now() < end, "no answer");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    h.run_steps(3);
}

#[cfg(unix)]
#[test]
fn a_note_goes_to_the_agent_without_its_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    let (program, log) = recorder(tmp.path());
    let mut h = harness_sending(tmp.path(), &[("20261201_090000-infra.md", "# DB\n\npassword=hunter2 on db1.lan\n")], "");
    h.state_mut().desktop.agent = Some(program);
    h.state_mut().desktop.agent_dir = Some(tmp.path().join("run"));
    let meta = h.state().notes[0].clone();
    h.state_mut().open_agent(&[meta]);
    h.run();
    // Nothing leaves without a request.
    h.get_by_label("Send").click();
    h.run();
    assert!(h.state().agent_dialog.is_some() && !log.exists());
    send(&mut h, "Explain it");
    let args = recorded(&log);
    let path = args.strip_prefix("Read the file ").and_then(|a| a.strip_suffix(" and do what its first lines ask.\n")).unwrap();
    let text = fs::read_to_string(path).unwrap();
    assert!(text.starts_with("Explain it\n") && text.contains("password=[REDACTED] on HOST-1"), "{text}");
    assert!(h.state().agent_dialog.is_none());
    assert!(crate::access::read_log(tmp.path(), 9)[0].ends_with("\tagent\tsend\t20261201_090000-infra.md"));
}

#[cfg(unix)]
#[test]
fn the_answer_shows_the_real_names() {
    let tmp = tempfile::tempdir().unwrap();
    let notes = [("20261201_090000-infra.md", "# DB\n\ndb1.lan is down\n"), ("20261202_090000-acme.md", "# Private\n\nhush\n")];
    let mut h = harness_sending(tmp.path(), &notes, "cat");
    let out = tmp.path().join("seen");
    h.state_mut().assistant.command = format!("tee '{}' | grep -o 'HOST-1 is.*'", out.display());
    let metas = h.state().notes.clone();
    h.state_mut().open_agent(&metas);
    h.run();
    h.get_by_label("Left out, because these projects are closed to this AI: acme");
    send(&mut h, "Why?");
    wait_answer(&mut h);
    h.get_by_label("db1.lan is down");
    let seen = fs::read_to_string(out).unwrap();
    assert!(!seen.contains("db1") && !seen.contains("hush") && !seen.contains("acme"), "{seen}");
    assert!(crate::access::read_log(tmp.path(), 9)[0].ends_with("\tcommand\tsend\t20261201_090000-infra.md"));
    h.get_by_label("Ask again").click();
    h.run();
    assert_eq!(h.state().agent_dialog.as_ref().unwrap().request, "Why?");
}

#[cfg(unix)]
#[test]
fn closed_projects_and_lost_logs_send_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("seen");
    let notes = [("20261202_090000-acme.md", "# Private\n"), ("20261201_090000-infra.md", "# DB\n")];
    let mut h = harness_sending(tmp.path(), &notes, &format!("tee '{}'", out.display()));
    let acme = h.state().notes.iter().find(|n| n.project == "acme").unwrap().clone();
    let infra = h.state().notes.iter().find(|n| n.project == "infra").unwrap().clone();
    h.state_mut().open_agent(&[acme]);
    send(&mut h, "Why?");
    assert!(crate::access::read_log(tmp.path(), 9).is_empty());
    // A folder in the place of the log: the log can't be written.
    fs::create_dir(tmp.path().join(crate::access::LOG_NAME)).unwrap();
    h.state_mut().open_agent(&[infra]);
    send(&mut h, "Why?");
    h.get_by_label_contains("Can't save: ");
    assert!(!out.exists());
}

#[cfg(unix)]
#[test]
fn opening_a_project_keeps_the_request() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_sending(tmp.path(), &[("20261202_090000-acme.md", "# Private\n")], "cat");
    let metas = h.state().notes.clone();
    h.state_mut().open_agent(&metas);
    h.state_mut().agent_dialog.as_mut().unwrap().request = "Why?".into();
    h.run();
    h.get_by_label("AI and agents…").click();
    h.run();
    fs::write(tmp.path().join(crate::access::FILE_NAME), "default = remote\n").unwrap();
    h.get_by_label("Close").click();
    h.run();
    assert!(h.query_by_label_contains("Left out").is_none());
    assert_eq!(h.state().agent_dialog.as_ref().unwrap().request, "Why?");
}

#[test]
fn the_send_action_needs_an_ai() {
    let tmp = tempfile::tempdir().unwrap();
    let h = harness(tmp.path());
    assert!(!h.state().has_agent());
}

#[test]
fn the_choice_of_ai_is_kept_for_this_computer() {
    use crate::assistant::{Choice, Service};
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders) = harness_machine(tmp.path());
    assert_eq!(h.state().assistant.service, Service::Off);
    super::ai::open(h.state_mut());
    h.run();
    h.get_by_role_and_label(Role::ComboBox, "Ask").click();
    h.run();
    h.get_by_label("Model on this computer (Ollama, llama.cpp)").click();
    h.run();
    h.get_by_label("Choose a model.");
    h.get_by_role_and_label(Role::TextInput, "Model").scroll_to_me();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Model").click();
    h.run();
    type_text(&mut h, "small");
    h.get_by_label("It gets notes of projects set to: AI on this computer");
    h.get_by_label("Close").click();
    h.run();
    let want = Choice { model: "small".into(), ..Choice::of(Service::Local, true) };
    assert_eq!(h.state().assistant, want);
    assert_eq!(Choice::parse(&folders.text().unwrap()), want);
    assert!(h.state().has_agent());
}

#[test]
fn words_that_cant_be_read_are_not_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let file = crate::names::path(tmp.path());
    fs::write(&file, [0xff]).unwrap();
    let mut h = harness(tmp.path());
    super::ai::open(h.state_mut());
    h.run();
    h.get_by_label_contains("Can't replace names");
    h.state_mut().ai_window.as_mut().unwrap().choice.names = false;
    h.run();
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(fs::read(&file).unwrap(), [0xff]);
}

// The list by day, the ticket at the top of a note, and the folded metadata.

const LATE_CHANGE: &str = "---\nCategory: Record\nDueDate: 2026-12-27\nEnvironment: Production\nPriority: High\nProduct: RHEL\nStatus: Planned\nWorkType: Change\n---\n\n# Patch the web servers\n\n- [x] Snapshot\n- [ ] Drain\n- [ ] Reboot\n";

#[test]
fn a_new_user_sees_the_list_by_day() {
    let tmp = tempfile::tempdir().unwrap();
    notes_tree(tmp.path());
    let dir = tmp.path().to_path_buf();
    let mut h = Harness::builder().with_size(eframe::egui::vec2(1000.0, 700.0)).build_eframe(move |_| SyspadApp::new(dir).start(crate::import::Start::Plain));
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.run();
    let tops = ["Thu, Dec 17", "2026-12-17 10:00 db Bravo", "2026-12-17 09:05 web Alpha", "Tue, Dec 15", "2026-12-15 08:00 db Delta"].map(|t| h.get_all_by_label_contains(t).next().unwrap().rect().top());
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
}

#[test]
fn days_are_named_from_today() {
    let day = |t: &str| chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d").unwrap();
    let label = |t: &str| super::sidebar::day_label(day(t), day("2027-01-02"));
    assert_eq!(label("2027-01-02"), "Today");
    assert_eq!(label("2027-01-01"), "Yesterday");
    assert_eq!(label("2027-01-09"), "Sat, Jan 9");
    assert_eq!(label("2026-12-30"), "Wed, Dec 30, 2026");
}

/// Every text drawn on the screen.
fn drawn(h: &Harness<'_, SyspadApp>) -> Vec<String> {
    let text = |s: &eframe::egui::Shape| if let eframe::egui::Shape::Text(t) = s { Some(t.galley.job.text.clone()) } else { None };
    h.output().shapes.iter().filter_map(|c| text(&c.shape)).collect()
}

#[test]
fn a_row_shows_kind_status_and_how_late_it_is() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261230_090000-web.md"), LATE_CHANGE).unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().sidebar.browse_tree = false;
    h.run();
    let late = (super::now().date() - chrono::NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()).num_days();
    let texts = drawn(&h);
    for want in ["Patch the web servers", " web Change, Planned", &format!("{late} days late")] {
        assert!(texts.iter().any(|t| t == want), "{want:?} is not in {texts:?}");
    }
    // A search shows the line it found instead.
    search_notes(&mut h, "snapshot");
    assert!(drawn(&h).iter().any(|t| t.starts_with(" web ") && t.contains("Snapshot")), "{:?}", drawn(&h));
}

#[test]
fn a_record_opens_with_its_ticket() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261230_090000-web.md"), LATE_CHANGE).unwrap();
    fs::write(tmp.path().join("20261230_080000-web.md"), "# Plain note\n").unwrap();
    let mut h = harness(tmp.path());
    open_note(&mut h, "Patch the web");
    for text in ["Planned", "High priority", "Production", "RHEL", "1 of 3 steps done"] {
        h.get_by_label(text);
    }
    assert!(h.get_by_label("Planned").rect().top() < h.get_by_label_contains("Drain").rect().top());
    // A ticked box moves the bar at once.
    h.get_all_by_role(Role::CheckBox).nth(1).unwrap().click();
    h.run();
    h.get_by_label("2 of 3 steps done");
    open_note(&mut h, "Plain note");
    assert!(h.query_by_label_contains("steps done").is_none());
}

#[test]
fn metadata_folds_in_the_editor() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261230_090000-web.md"), LATE_CHANGE).unwrap();
    let mut h = harness(tmp.path());
    edit_note(&mut h, "Patch the web");
    let height = |h: &Harness<'_, SyspadApp>| {
        let job = |s: &eframe::egui::Shape| match s {
            eframe::egui::Shape::Text(t) if t.galley.job.text.starts_with("---") => Some(t.galley.size().y),
            _ => None,
        };
        h.output().shapes.iter().find_map(|c| job(&c.shape)).expect("the text of the editor")
    };
    let folded = height(&h);
    h.get_by_label("9 lines of metadata").click();
    h.run();
    let open = height(&h);
    assert!(open - folded > 9.0 * 10.0, "{folded} folded, {open} open");
    h.get_by_label("9 lines of metadata").click();
    h.run();
    assert_eq!(height(&h), folded);
    // Typing goes where the cursor is, and the text never changes by folding.
    press(&mut h, Modifiers::COMMAND, Key::End);
    type_text(&mut h, "x");
    assert_eq!(h.state().session.text, format!("{LATE_CHANGE}x"));
    assert_eq!(height(&h), folded);
    // A cursor that goes to the top opens it.
    press(&mut h, Modifiers::CTRL | Modifiers::COMMAND, Key::Home);
    h.run();
    assert!(height(&h) > folded + 90.0);
}

#[test]
fn an_empty_folder_offers_a_first_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    h.get_by_label("This folder has no notes yet.");
    assert!(h.query_by_label("Period:").is_none());
    h.get_by_label("Write a note").click();
    h.run();
    type_text(&mut h, "First");
    press(&mut h, Modifiers::COMMAND, Key::S);
    assert!(h.query_by_label("This folder has no notes yet.").is_none());
    h.get_by_label("Period:");
}

#[test]
fn only_a_note_with_text_asks_for_a_project() {
    use super::editor::asks_for_project;
    assert!(!asks_for_project("", ""));
    assert!(asks_for_project("", "Disk full"));
    assert!(!asks_for_project("db01", "Disk full"));
}

#[test]
fn run_stands_apart_from_copy() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261230_090000-web.md"), "```bash\nreboot\n```\n").unwrap();
    let mut h = harness(tmp.path());
    open_note(&mut h, "bash");
    let copy = h.get_by_label("Copy").rect();
    let run = h.get_all_by_label("Run").map(|n| n.rect()).find(|r| (r.center().y - copy.center().y).abs() < 2.0).unwrap();
    assert!(copy.left() - run.right() >= 16.0, "{run:?} {copy:?}");
}

#[test]
fn a_cut_title_shows_in_full_on_hover() {
    let tmp = tempfile::tempdir().unwrap();
    let long = "Restore a tablespace from the backup server for the payroll system";
    fs::write(tmp.path().join("20261230_090000-db.md"), format!("# {long}\n")).unwrap();
    let mut h = harness(tmp.path());
    assert!(h.query_by_label(long).is_none());
    h.get_by_label_contains("Restore a tablespace").hover();
    h.run();
    h.get_by_label(long);
}

#[test]
fn a_ticket_keeps_its_words_whole_in_a_narrow_column() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261230_090000-web.md"), format!("{LATE_CHANGE}\n```bash\nsudo dnf update --security\n```\n")).unwrap();
    let mut h = harness(tmp.path());
    h.state_mut().settings.metadata = true;
    open_note(&mut h, "Patch the web");
    // The metadata panel also has these words, so the texts of the page are the leftmost ones.
    let line = h.get_by_label("1 of 3 steps done").rect().height();
    for text in ["Planned", "High priority", "Production"] {
        let rects = h.get_all_by_label(text).map(|n| n.rect());
        let r = rects.min_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
        assert!(r.height() < 1.8 * line, "{text} is broken: {r:?}");
    }
    let run = h.get_all_by_label("Run").map(|n| n.rect()).max_by(|a, b| a.top().total_cmp(&b.top())).unwrap();
    let code = h.get_all_by_label_contains("sudo dnf").map(|n| n.rect()).max_by(|a, b| a.top().total_cmp(&b.top())).unwrap();
    assert!(run.bottom() <= code.top() + 4.0, "Run {run:?} covers the code {code:?}");
}

/// ALPHA, BRAVO and CHARLIE open in tabs, used in this order.
fn three_tabs(dir: &Path) -> Harness<'static, SyspadApp> {
    two_notes(dir);
    fs::write(dir.join("20261203_110000-ccc.md"), "CHARLIE").unwrap();
    let mut h = harness(dir);
    for title in ["ALPHA", "BRAVO", "CHARLIE"] {
        open_note(&mut h, title);
    }
    h
}

#[test]
fn open_notes_list_goes_back_to_the_last_used_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = three_tabs(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "BRAVO");
    assert!(h.state().switcher.is_none());
    // Again: back to the one before, not on to the next tab.
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "CHARLIE");
    // The third one is two steps down.
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "ALPHA");
}

#[test]
fn open_notes_list_finds_by_title_and_project() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = three_tabs(tmp.path());
    h.get_by_label("3 open notes").click();
    h.run();
    type_text(&mut h, "alph");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "ALPHA");
    press(&mut h, Modifiers::COMMAND, Key::E);
    type_text(&mut h, "ccc");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(h.state().session.text, "CHARLIE");
    press(&mut h, Modifiers::COMMAND, Key::E);
    type_text(&mut h, "zzzz");
    h.get_by_label("No matching note");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.state().switcher.is_none());
    assert_eq!(h.state().session.text, "CHARLIE");
}

#[test]
fn open_notes_list_closes_notes_and_stays() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = three_tabs(tmp.path());
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert_eq!(tabs(&h).0, ["ALPHA", "CHARLIE"]);
    assert!(h.state().switcher.is_some());
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert_eq!(tabs(&h).0, ["CHARLIE"]);
    assert!(h.state().switcher.is_none());
}

#[test]
fn open_notes_list_asks_before_it_closes_unsaved_text() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    edit_note(&mut h, "ALPHA");
    type_text(&mut h, "more ");
    open_note(&mut h, "BRAVO");
    press(&mut h, Modifiers::COMMAND, Key::E);
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert!(h.state().session.pending.is_some());
    assert_eq!(h.state().tabs.len(), 2);
    h.get_by_label("Cancel").click();
    h.run();
    assert_eq!(h.state().tabs.len(), 2);
    assert!(h.state().session.is_dirty());
}

#[test]
fn open_notes_button_stays_in_sight_with_many_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..14 {
        fs::write(tmp.path().join(format!("20261203_09{i:02}00-aaa.md")), format!("Note number {i}")).unwrap();
    }
    let mut h = harness(tmp.path());
    assert!(h.query_by_label("1 open notes").is_none());
    let all = h.state().notes.clone();
    h.state_mut().open_notes_all(&all);
    h.run();
    for at in [0, 13] {
        h.state_mut().activate(at);
        h.run();
        let button = h.get_by_label("14 open notes").rect();
        assert!(button.right() <= 1000.0 && button.left() > 900.0, "{button:?}");
    }
    // The list hangs from it, and has room for every note.
    press(&mut h, Modifiers::COMMAND, Key::E);
    let button = h.get_by_label("14 open notes").rect();
    let rows: Vec<_> = h.get_all_by_label("×").map(|n| n.rect()).filter(|r| r.top() > button.bottom()).collect();
    assert_eq!(rows.len(), 14);
    assert!(rows.iter().all(|r| r.right() <= button.right() && r.right() > button.right() - 40.0 && r.bottom() < 700.0), "{rows:?}");
}

#[test]
fn file_path_and_name_are_copied() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let mut h = harness(tmp.path());
    open_note(&mut h, "ALPHA");
    let (name, other) = ("20261203_090000-aaa.md", "20261203_100000-bbb.md");
    let full = |n: &str| tmp.path().join(n).display().to_string();
    h.event(Event::Key { key: Key::C, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND | Modifiers::SHIFT });
    h.step();
    assert_eq!(copied(&h), [full(name)]);
    h.run();
    assert_eq!(h.state().status, Some(format!("Copied: {}", full(name))));
    // From the menu of a row, for a note that is not open.
    for (item, want) in [("Copy file path", full(other)), ("Copy file name", other.to_string())] {
        click_nth(&mut h, "•••", 0);
        h.get_by_label(item).click();
        h.step();
        h.step();
        assert_eq!(h.state().status, Some(format!("Copied: {want}")), "{item}");
        h.run();
    }
}

#[test]
fn a_note_never_saved_has_no_path_to_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    type_text(&mut h, "a");
    press(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::C);
    assert_eq!(h.state().status, Some(crate::tr!("save-first")));
}

/// Presses the left button at the row or tab and moves away, without letting go.
fn drag_from(h: &mut Harness<'_, SyspadApp>, from: eframe::egui::Pos2) {
    h.event(Event::PointerMoved(from));
    h.run();
    h.event(Event::PointerButton { pos: from, button: eframe::egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run();
    h.event(Event::PointerMoved(from + eframe::egui::vec2(30.0, 12.0)));
    h.step();
    h.step();
}

#[test]
fn rows_and_tabs_can_be_dragged_out() {
    let tmp = tempfile::tempdir().unwrap();
    two_notes(tmp.path());
    let (alpha, bravo) = (tmp.path().join("20261203_090000-aaa.md"), tmp.path().join("20261203_100000-bbb.md"));
    let start = |able: bool| {
        let mut h = harness(tmp.path());
        h.state_mut().carry.able = able;
        open_note(&mut h, "ALPHA");
        h
    };
    let row = |h: &Harness<'_, SyspadApp>| h.get_by_label_contains("BRAVO").rect().center();
    let mut h = start(true);
    let at = row(&h);
    drag_from(&mut h, at);
    assert_eq!(h.state().carry.wanted, std::slice::from_ref(&bravo));
    assert_eq!(h.state().session.text, "ALPHA", "a drag opens nothing");
    let mut h = start(true);
    let at = h.get_by_role_and_label(Role::Button, "ALPHA").rect().center();
    drag_from(&mut h, at);
    assert_eq!(h.state().carry.wanted, std::slice::from_ref(&alpha));
    // Selected notes go together.
    let mut h = start(true);
    h.state_mut().sidebar.selection.paths = [alpha.clone(), bravo.clone()].into();
    h.run();
    let at = row(&h);
    drag_from(&mut h, at);
    assert_eq!(h.state().carry.wanted, [alpha, bravo]);
    // A button held still for long drags nothing.
    let mut h = start(true);
    let at = row(&h);
    h.event(Event::PointerMoved(at));
    h.event(Event::PointerButton { pos: at, button: eframe::egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run_steps(80);
    assert!(h.state().carry.wanted.is_empty());
    // Where files can't leave the window, nothing starts.
    let mut h = start(false);
    let at = row(&h);
    drag_from(&mut h, at);
    assert!(h.state().carry.wanted.is_empty());
}

// AI and agents, similar incidents and notes that need care.

#[test]
fn a_project_opens_to_ai_only_after_a_choice() {
    use crate::access::{Access, Level};
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-acme.md"), "# A\n").unwrap();
    let mut h = harness(tmp.path());
    super::ai::open(h.state_mut());
    h.run();
    assert!(!tmp.path().join(crate::access::FILE_NAME).exists());
    h.get_by_role_and_label(Role::ComboBox, "acme").click();
    h.run();
    h.get_by_label("Online AI too").click();
    h.run();
    let access = Access::load(tmp.path());
    assert!(access.allows("acme", Level::Remote) && !access.allows("other", Level::Local));
    h.get_by_role_and_label(Role::ComboBox, "acme").click();
    h.run();
    h.get_by_label("As above (Closed)").click();
    h.run();
    assert_eq!(Access::load(tmp.path()), Access::default());
    h.get_by_label("Close").click();
    h.run();
    assert!(h.state().ai_window.is_none());
}

#[test]
fn a_closed_project_stays_closed_under_its_new_name() {
    use crate::access::{Access, Level};
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-acme.md"), "# A\n").unwrap();
    fs::write(tmp.path().join(crate::access::FILE_NAME), "default = remote\nproject.acme = closed\n").unwrap();
    let mut h = harness(tmp.path());
    let notes = h.state().notes.clone();
    super::project_dialog::apply(h.state_mut(), notes, "acme-new");
    assert!(tmp.path().join("20261201_090000-acme-new.md").exists());
    assert_eq!(Access::load(tmp.path()).level("acme-new"), Level::Closed);
}

#[test]
fn an_open_incident_lists_past_ones_like_it() {
    let tmp = tempfile::tempdir().unwrap();
    let write = |name: &str, status: &str, text: &str| {
        fs::write(tmp.path().join(name), format!("---\nStatus: {status}\nWorkType: Incident\n---\n\n{text}\n")).unwrap();
    };
    write("20261201_090000-a.md", "Completed", "# Archive area full\n\nThe archiver was stuck, oraarch had no space.");
    write("20261202_090000-a.md", "Open", "# Database hangs\n\nThe archiver is stuck again, oraarch is full.");
    let mut h = harness(tmp.path());
    open_note(&mut h, "Database hangs");
    h.get_by_label("Similar incidents");
    h.get_by_role_and_label(Role::Link, "Archive area full · a · 2026-12-01").click();
    h.run();
    // A solved one lists nothing.
    assert_eq!(h.state().session.meta.as_ref().map(|m| m.title.as_str()), Some("# Archive area full"));
    assert!(h.query_by_label("Similar incidents").is_none());
}

#[test]
fn the_tasks_view_lists_notes_that_need_care() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20200101_090000-a.md"), "---\nStatus: Draft\nWorkType: Knowledge\n---\n\n# Old plan\n").unwrap();
    let mut h = harness(tmp.path());
    super::sidebar::show_view(h.state_mut(), super::sidebar::Tab::Tasks);
    h.run();
    h.get_by_label("Needs care (1)").click();
    h.run();
    h.get_by_label("Old drafts (1)").click();
    h.run();
    h.get_by_label_contains("Old plan").click();
    h.run();
    assert_eq!(h.state().session.meta.as_ref().map(|m| m.title.as_str()), Some("# Old plan"));
}

#[test]
fn near_copies_show_when_their_search_ends() {
    let tmp = tempfile::tempdir().unwrap();
    let steps: String = (0..40).map(|i| format!("step{i} ")).collect();
    fs::write(tmp.path().join("20261201_090000-a.md"), format!("# First\n\n{steps}")).unwrap();
    fs::write(tmp.path().join("20261202_090000-a.md"), format!("# Second\n\n{steps}")).unwrap();
    let mut h = harness(tmp.path());
    super::sidebar::show_view(h.state_mut(), super::sidebar::Tab::Tasks);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while h.query_by_label("Needs care (1)").is_none() {
        assert!(std::time::Instant::now() < end, "no near copies");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run();
    }
    h.get_by_label("Needs care (1)").click();
    h.run();
    h.get_by_label("Near copies (1)").click();
    h.run();
    h.get_by_label_contains("Nearly the same as: First");
}

fn propose_edit(dir: &Path, old: &str, new: &str) {
    let change = crate::proposals::Change::Edit { file: "20261201_090000-infra.md".into(), edits: vec![(old.into(), new.into())] };
    crate::proposals::add(dir, super::now(), "claude-code", "It is wrong", change).unwrap();
}

const PROPOSED_ON: &str = "# DB\n\npassword: hunter2hunter2\nport 1521\n";

/// A note with one proposal, and the window that shows it.
fn harness_proposing(dir: &Path) -> Harness<'static, SyspadApp> {
    fs::write(dir.join("20261201_090000-infra.md"), PROPOSED_ON).unwrap();
    propose_edit(dir, "port 1521", "port 1522");
    let mut h = harness(dir);
    h.get_by_label_contains("1 proposal").click();
    h.run();
    h
}

fn click(h: &mut Harness<'_, SyspadApp>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

#[test]
fn an_accepted_proposal_changes_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_proposing(tmp.path());
    assert!(h.query_by_label_contains("claude-code").is_some() && h.query_by_label("It is wrong").is_some());
    assert!(h.query_by_label("- port 1521").is_some() && h.query_by_label("+ port 1522").is_some());
    click(&mut h, "Accept");
    let text = fs::read_to_string(tmp.path().join("20261201_090000-infra.md")).unwrap();
    assert_eq!(text, PROPOSED_ON.replace("1521", "1522"));
    assert!(h.state().proposal_window.is_none() && crate::proposals::load(tmp.path()).is_empty());
    assert_eq!(h.state().session.text, text);
}

#[test]
fn a_discarded_proposal_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_proposing(tmp.path());
    propose_edit(tmp.path(), "# DB", "# Database");
    h.state_mut().load_proposals();
    h.run();
    h.get_by_label("Next").click();
    h.run_steps(2);
    // A second click in the same place can't accept the next one unread.
    assert!(h.get_by_label("Accept").accesskit_node().is_disabled());
    assert!(h.query_by_label("+ # Database").is_some());
    click(&mut h, "Discard");
    assert!(h.query_by_label("+ port 1522").is_some());
    click(&mut h, "Discard");
    assert!(h.state().proposals.is_empty() && h.state().proposal_window.is_none());
    assert_eq!(fs::read_to_string(tmp.path().join("20261201_090000-infra.md")).unwrap(), PROPOSED_ON);
}

#[test]
fn a_proposal_never_writes_over_newer_text() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("20261201_090000-infra.md");
    let mut h = harness_proposing(tmp.path());
    // Another program changes the note while the window shows the old differences.
    let newer = format!("{PROPOSED_ON}more\n");
    fs::write(&file, &newer).unwrap();
    click(&mut h, "Accept");
    assert!(h.query_by_label_contains("has just changed").is_some());
    assert_eq!(fs::read_to_string(&file).unwrap(), newer);
    click(&mut h, "Accept");
    assert_eq!(fs::read_to_string(&file).unwrap(), newer.replace("1521", "1522"));
}

#[test]
fn unsaved_text_stops_a_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_proposing(tmp.path());
    let meta = h.state().notes[0].clone();
    h.state_mut().open_note(meta);
    h.state_mut().session.text.push_str("mine");
    h.run();
    click(&mut h, "Accept");
    assert!(h.query_by_label_contains("not saved").is_some());
    assert!(h.state().session.text.ends_with("mine") && h.state().proposals.len() == 1);
    assert_eq!(fs::read_to_string(tmp.path().join("20261201_090000-infra.md")).unwrap(), PROPOSED_ON);
}

#[test]
fn a_proposed_note_is_saved_and_opened() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness(tmp.path());
    let change = crate::proposals::Change::New { project: "infra".into(), text: "# New one\n\nText\n".into() };
    crate::proposals::add(tmp.path(), super::now(), "x", "Why", change).unwrap();
    // The window finds it without a restart.
    h.state_mut().watch_proposals();
    h.run();
    h.get_by_label_contains("1 proposal").click();
    h.run();
    assert!(h.query_by_label("New note in infra").is_some());
    click(&mut h, "Accept");
    assert_eq!(h.state().notes.len(), 1);
    assert_eq!((h.state().session.text.as_str(), h.state().session.project.as_str()), ("# New one\n\nText\n", "infra"));
}

// Asking the AI about the open note.

const INCIDENT: &str = "---\nAuthor: Ana\nCategory: Record\nDate: 2026-12-01 09:00\nDocType: Reference\nProduct: RHEL\nScope: Storage\nStatus: Completed\nTag: space\nTopic: Backup\nWorkType: Incident\n---\n\n# Disk full\n\nIt was full.\n";

/// An incident that is open in the editor, and an AI that keeps the question in `seen` and prints `answer`.
#[cfg(unix)]
fn harness_asking(tmp: &Path, answer: &str) -> Harness<'static, SyspadApp> {
    fs::write(tmp.join("answer"), answer).unwrap();
    let command = format!("cat > '{0}/seen'; cat '{0}/answer'", tmp.display());
    let mut h = harness_sending(tmp, &[("20261201_090000-infra.md", INCIDENT), ("20261202_090000-acme.md", "---\nTopic: Hush\n---\n# Private\n")], &command);
    let meta = h.state().notes.iter().find(|n| n.project == "infra").unwrap().clone();
    h.state_mut().open_note(meta);
    h.state_mut().preview = false;
    h.run();
    h
}

#[cfg(unix)]
fn ask(h: &mut Harness<'_, SyspadApp>, task: crate::asks::Task) {
    let ctx = h.ctx.clone();
    h.state_mut().ask_ai(task, &ctx);
    // The window finds its height in the first frames.
    h.run_steps(6);
}

#[cfg(unix)]
#[test]
fn an_answer_goes_into_the_note() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_asking(tmp.path(), "Look at **df**.");
    h.get_by_label("Ask AI").click();
    h.run_steps(3);
    send(&mut h, "What now?");
    wait_answer(&mut h);
    click(&mut h, "Insert in the note");
    // The cursor was in the metadata, where no answer belongs.
    assert_eq!(h.state().session.text, format!("{INCIDENT}\nLook at **df**.\n"));
    assert_eq!(fs::read_to_string(tmp.path().join("20261201_090000-infra.md")).unwrap(), INCIDENT);
    click(&mut h, "Close");
    assert!(h.state().answer.is_none());
}

#[cfg(unix)]
#[test]
fn only_the_selection_is_explained() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_asking(tmp.path(), "ok");
    ask(&mut h, crate::asks::Task::Explain);
    h.get_by_label("There is no text to send.");
    h.state_mut().press_selection = Some("It was full.".into());
    ask(&mut h, crate::asks::Task::Explain);
    h.get_by_label("Send").click();
    h.run_steps(3);
    wait_answer(&mut h);
    let seen = fs::read_to_string(tmp.path().join("seen")).unwrap();
    assert!(seen.starts_with("Explain this text.") && seen.contains("It was full.") && !seen.contains("# Disk full"), "{seen}");
}

#[cfg(unix)]
#[test]
fn suggested_metadata_is_applied_with_a_click() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_asking(tmp.path(), "Topic: Monitoring\nScope: storage\nProduct:\nTag: Alert");
    ask(&mut h, crate::asks::Task::Metadata);
    h.get_by_label("Send").click();
    h.run_steps(3);
    wait_answer(&mut h);
    // Values of closed projects stay here.
    assert!(!fs::read_to_string(tmp.path().join("seen")).unwrap().contains("Hush"));
    h.get_by_label("Tag: alert").click();
    h.run();
    click(&mut h, "Apply");
    assert_eq!(h.state().session.text, INCIDENT.replace("Topic: Backup", "Topic: Monitoring"));
}

#[cfg(unix)]
#[test]
fn a_record_from_text_waits_as_a_proposal() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_asking(tmp.path(), "---\nProduct: RHEL\nScope: Storage\nTag: space\nTopic: Backup\n---\n# Full again\n\n## Timeline\n\n- 08:00 Alert from HOST-1\n");
    ask(&mut h, crate::asks::Task::Incident);
    h.state_mut().agent_dialog.as_mut().unwrap().pasted = "08:00 alert on db7.lan\npassword: hunter2hunter2".into();
    h.run_steps(3);
    h.get_by_label("Send").click();
    h.run_steps(3);
    wait_answer(&mut h);
    let seen = fs::read_to_string(tmp.path().join("seen")).unwrap();
    assert!(seen.contains("08:00 alert on HOST-1") && !seen.contains("hunter2") && !seen.contains("It was full"), "{seen}");
    h.get_by_label("New note in infra");
    click(&mut h, "Accept");
    let text = &h.state().session.text;
    assert!(text.starts_with("---\nAuthor: Ana\nCategory: Record\n") && text.contains("- 08:00 Alert from db7.lan\n"), "{text}");
}

#[cfg(unix)]
#[test]
fn a_procedure_links_back_to_its_incident() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = harness_asking(tmp.path(), "# Free the disk\n\nText\n");
    ask(&mut h, crate::asks::Task::Procedure);
    h.get_by_label("Send").click();
    h.run_steps(3);
    wait_answer(&mut h);
    // What the AI left out shows before the note is accepted.
    h.get_by_label_contains("Still to put right:");
    h.get_by_label("+ - [Disk full](20261201_090000-infra.md)");
}

#[cfg(unix)]
#[test]
fn a_handover_takes_the_days_and_older_open_records() {
    let tmp = tempfile::tempdir().unwrap();
    let recent = format!("{}-web.md", super::now().format("%Y%m%d_%H%M%S"));
    fs::write(tmp.path().join(&recent), "# Done today\n").unwrap();
    fs::write(tmp.path().join("20200101_090000-web.md"), INCIDENT.replace("Completed", "Open").replace("Disk full", "Very old")).unwrap();
    let mut h = harness_asking(tmp.path(), "# Handover\n\nText\n");
    ask(&mut h, crate::asks::Task::Handover);
    h.get_by_label("Send").click();
    h.run_steps(3);
    wait_answer(&mut h);
    let seen = fs::read_to_string(tmp.path().join("seen")).unwrap();
    assert!(seen.contains("# Done today") && seen.contains("20200101_090000-web.md\tVery old") && !seen.contains("It was full"), "{seen}");
    h.get_by_label("New note in handover");
}

#[test]
fn own_requests_are_kept_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("20261201_090000-infra.md"), INCIDENT).unwrap();
    let mut h = harness(tmp.path());
    let metas = h.state().notes.clone();
    h.state_mut().open_agent(&metas);
    h.state_mut().agent_dialog.as_mut().unwrap().request = "In one line".into();
    h.run();
    click(&mut h, "Save request…");
    h.get_by_role_and_label(Role::TextInput, "Name:").click();
    h.run();
    type_text(&mut h, "Short");
    // The other Save is the one of the note.
    h.get_all_by_label("Save").last().unwrap().click();
    h.run();
    let saved = || crate::requests::Requests::load(tmp.path()).list;
    assert_eq!((saved()[0].name.as_str(), saved()[0].text.as_str()), ("Short", "In one line"));
    click(&mut h, "Remove request");
    assert!(saved().is_empty());
}

// Search by meaning.

#[test]
fn a_search_by_meaning_puts_the_closest_note_first() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut h, folders) = harness_machine(tmp.path());
    let notes = tmp.path().join("notes");
    fs::write(notes.join("20261201_090000-infra.md"), "# Disk full\n\nNo space left on db01\n").unwrap();
    fs::write(notes.join("20261202_090000-mail.md"), "# Mail queue\n\nThe relay is down\n").unwrap();
    h.state_mut().rescan();
    h.state_mut().sidebar.period = crate::query::Period::All;
    h.run();
    assert!(h.query_by_label("Search by meaning").is_none());
    super::ai::open(h.state_mut());
    h.run();
    // Nothing is downloaded without a click.
    h.get_by_label_contains("one download of 124 MB");
    h.state_mut().meaning.loader = Some(crate::meaning::tests::by_words);
    h.run();
    h.get_by_label("Use search by meaning").scroll_to_me();
    h.run();
    click(&mut h, "Use search by meaning");
    click(&mut h, "Close");
    assert!(folders.text().unwrap().contains("meaning = on\n"));
    click(&mut h, "Search by meaning");
    search_notes(&mut h, "what space is left");
    let titles = |h: &Harness<'_, SyspadApp>| drawn(h).into_iter().filter(|t| t == "Disk full" || t == "Mail queue").collect::<Vec<_>>();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while titles(&h).len() < 2 || h.query_by_label_contains("Reading the notes").is_some() {
        assert!(std::time::Instant::now() < end, "nothing found");
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    h.run_steps(3);
    h.get_by_label("Closest in meaning first");
    assert_eq!(titles(&h), ["Disk full", "Mail queue"]);
    // The other filters still count, and the pattern search takes over.
    h.state_mut().sidebar.project = Some("mail".into());
    h.run();
    assert_eq!(titles(&h), ["Mail queue"]);
    click(&mut h, ".*");
    assert!(!h.state().sidebar.meaning && titles(&h).is_empty());
}
