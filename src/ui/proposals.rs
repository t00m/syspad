//! The "Proposals" window: what an AI wants to write, with the differences, to accept or discard.

use eframe::egui;

use super::{note_name, now, SyspadApp};
use crate::diff::{self, Line};
use crate::proposals::{self, Change, Proposal, Trouble};
use crate::store::NoteMeta;

/// Changed lines drawn at most: more would slow the window down.
const LINES_MAX: usize = 3000;
/// Seconds that Accept waits when the next proposal shows.
const PAUSE: f64 = 0.8;

/// What accepting a proposal would do, as the window shows it.
struct Built {
    /// The note the proposal changes, and its text when this was made. None for a new note.
    note: Option<(NoteMeta, String)>,
    result: Result<(String, Vec<Line>), String>,
    /// Rules a new note still breaks.
    problems: Vec<String>,
}

#[derive(Default)]
pub(super) struct Window {
    at: usize,
    built: Option<(String, Built)>,
    /// Accept waits until this time, so a double click can't accept the next proposal unread.
    wait_until: f64,
    /// What went wrong, or changed, since the last click.
    message: Option<String>,
}

enum Press {
    Accept,
    Discard,
    Step(usize),
    Close,
}

fn trouble_text(trouble: Trouble) -> String {
    match trouble {
        Trouble::Missing | Trouble::Several => crate::tr!("proposal-moved"),
        Trouble::Secret => crate::tr!("proposal-secret"),
        Trouble::Nothing => crate::tr!("proposal-nothing"),
    }
}

/// How many proposals wait, in the status bar. A click opens the first one.
pub(super) fn waiting(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let n = app.proposals.len();
    if n == 0 {
        return;
    }
    let text = format!("{} {}", egui_phosphor::regular::SPARKLE, crate::tr!("proposals-count", n = n));
    if ui.add(egui::Button::new(text).frame(false)).on_hover_text(crate::tr!("proposals-count-hover")).clicked() {
        open(app);
    }
    ui.separator();
}

pub(super) fn open(app: &mut SyspadApp) {
    app.load_proposals();
    app.proposal_window = Some(Window::default());
}

/// Opens the window at one proposal.
pub(super) fn open_at(app: &mut SyspadApp, id: &str) {
    open(app);
    let at = app.proposals.iter().position(|p| p.id == id).unwrap_or_default();
    app.proposal_window = Some(Window { at, ..Window::default() });
}

impl SyspadApp {
    /// Reads the proposals again when one came or went.
    pub(super) fn watch_proposals(&mut self) {
        if proposals::stamp(self.store.dir()) != self.proposals_stamp {
            self.load_proposals();
        }
    }

    pub(super) fn load_proposals(&mut self) {
        // Taken first, so one that lands now is found on the next look.
        self.proposals_stamp = proposals::stamp(self.store.dir());
        self.proposals = proposals::load(self.store.dir());
    }

    fn build(&self, proposal: &Proposal) -> Built {
        let problems = Vec::new();
        match &proposal.change {
            Change::New { text, .. } => {
                let products = self.dictionary.products();
                let problems = proposals::broken("", text, &crate::metadata::Context { now: now(), products: &products });
                Built { note: None, result: Ok((text.clone(), diff::lines("", text))), problems }
            }
            Change::Edit { file, edits } => {
                let Some(meta) = self.notes.iter().find(|m| note_name(&m.path) == *file).cloned() else {
                    return Built { note: None, result: Err(crate::tr!("note-not-found", name = file.to_string())), problems };
                };
                match self.store.load(&meta.path) {
                    Ok(text) => {
                        let result = proposals::apply(&text, edits).map_err(trouble_text);
                        let result = result.map(|new| {
                            let lines = diff::lines(&text, &new);
                            (new, lines)
                        });
                        Built { note: Some((meta, text)), result, problems }
                    }
                    Err(e) => Built { note: None, result: Err(crate::tr!("cant-read", path = file.to_string(), error = e.to_string())), problems },
                }
            }
        }
    }

    /// Writes what the window shows. An error leaves the proposal where it is.
    fn accept(&mut self, proposal: &Proposal, built: &Built) -> Result<(), String> {
        let Ok((text, _)) = &built.result else { return Ok(()) };
        let failed = |e: crate::store::SaveError| crate::tr!("proposal-failed", error = e.to_string());
        let saved = match (&built.note, &proposal.change) {
            (Some((meta, old)), _) => {
                if self.tab_of(&meta.path).is_some_and(|i| self.tab_session(i).needs_save()) {
                    return Err(crate::tr!("proposal-unsaved"));
                }
                // Only what the user saw is written.
                if self.store.load(&meta.path).ok().as_ref() != Some(old) {
                    return Err(crate::tr!("proposal-changed"));
                }
                let saved = self.store.save_existing(meta, &meta.project, text).map_err(failed)?;
                self.index.replace(None, &saved, text);
                saved
            }
            (None, Change::New { project, .. }) => self.store.save_new(now(), project, text).map_err(failed)?,
            (None, Change::Edit { .. }) => return Ok(()),
        };
        self.commit_saved(None, &saved.path);
        self.rescan();
        self.reload_active();
        self.status = Some(crate::tr!("saved", name = note_name(&saved.path)));
        self.open_note(saved);
        Ok(())
    }

    fn drop_proposal(&mut self, id: &str) -> Result<(), String> {
        proposals::remove(self.store.dir(), id).map_err(|e| crate::tr!("proposal-failed", error = e.to_string()))?;
        self.load_proposals();
        Ok(())
    }
}

fn differences(ui: &mut egui::Ui, lines: &[Line]) {
    let visuals = ui.visuals();
    let (old, new, weak, plain) = (visuals.error_fg_color, super::theme::admonition("tip", visuals.dark_mode).0, visuals.weak_text_color(), visuals.text_color());
    for line in lines.iter().take(LINES_MAX) {
        let (text, color) = match line {
            Line::Same(t) => (format!("  {t}"), plain),
            // The sign says it too, for who can't tell the colors apart.
            Line::Old(t) => (format!("- {t}"), old),
            Line::New(t) => (format!("+ {t}"), new),
            Line::Gap(n) => {
                let n: usize = *n;
                (format!("  {}", crate::tr!("proposal-gap", n = n)), weak)
            }
        };
        ui.add(egui::Label::new(egui::RichText::new(text).monospace().color(color)).wrap());
    }
    let more: usize = lines.len().saturating_sub(LINES_MAX);
    if more > 0 {
        ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("proposal-more", n = more));
    }
}

pub(super) fn show(app: &mut SyspadApp, ctx: &egui::Context) {
    let Some(mut w) = app.proposal_window.take() else { return };
    let count = app.proposals.len();
    w.at = w.at.min(count.saturating_sub(1));
    let proposal = app.proposals.get(w.at).cloned();
    if let Some(p) = &proposal
        && w.built.as_ref().is_none_or(|(id, _)| *id != p.id)
    {
        w.built = Some((p.id.clone(), app.build(p)));
    }
    let time = ctx.input(|i| i.time);
    if time < w.wait_until {
        ctx.request_repaint_after_secs((w.wait_until - time) as f32);
    }
    let mut press = None;
    let modal = egui::Modal::new(egui::Id::unique("proposals")).show(ctx, |ui| {
        ui.set_width(760.0);
        ui.heading(crate::tr!("proposals-title"));
        let (Some(p), Some((_, built))) = (&proposal, &w.built) else {
            ui.label(crate::tr!("proposals-none"));
            if let Some(message) = &w.message {
                ui.colored_label(ui.visuals().error_fg_color, message);
            }
            if ui.button(crate::tr!("settings-close")).clicked() {
                press = Some(Press::Close);
            }
            return;
        };
        if count > 1 {
            ui.horizontal(|ui| {
                if ui.add_enabled(w.at > 0, egui::Button::new(crate::tr!("proposal-previous"))).clicked() {
                    press = Some(Press::Step(w.at - 1));
                }
                if ui.add_enabled(w.at + 1 < count, egui::Button::new(crate::tr!("proposal-next"))).clicked() {
                    press = Some(Press::Step(w.at + 1));
                }
                let (at, count) = ((w.at + 1).to_string(), count.to_string());
                ui.label(crate::tr!("proposal-of", at = at, count = count));
            });
        }
        let what = match (&p.change, &built.note) {
            (Change::New { project, .. }, _) => crate::tr!("proposal-new", project = project.to_string()),
            (_, Some((meta, _))) => crate::tr!("proposal-edit", note = super::note_label(meta)),
            (Change::Edit { file, .. }, None) => crate::tr!("proposal-edit", note = file.to_string()),
        };
        ui.strong(what);
        ui.weak(crate::tr!("proposal-from", agent = p.agent.to_string(), when = p.when.to_string()));
        ui.label(&p.reason);
        ui.separator();
        match &built.result {
            Ok((_, lines)) => {
                let room = (ctx.content_rect().height() - 300.0).clamp(120.0, 520.0);
                egui::ScrollArea::vertical().id_salt(("proposal", &p.id)).max_height(room).auto_shrink([false, true]).show(ui, |ui| differences(ui, lines));
            }
            Err(e) => _ = ui.colored_label(ui.visuals().warn_fg_color, e),
        }
        ui.separator();
        if let Some(message) = &w.message {
            ui.colored_label(ui.visuals().error_fg_color, message);
        }
        if !built.problems.is_empty() {
            ui.colored_label(ui.visuals().warn_fg_color, format!("{} {}", crate::tr!("proposal-problems"), built.problems.join(". ")));
        }
        ui.weak(crate::tr!("proposal-check"));
        ui.horizontal(|ui| {
            if ui.add_enabled(built.result.is_ok() && time >= w.wait_until, egui::Button::new(crate::tr!("proposal-accept"))).clicked() {
                press = Some(Press::Accept);
            }
            if ui.button(crate::tr!("proposal-discard")).clicked() {
                press = Some(Press::Discard);
            }
            if ui.button(crate::tr!("settings-close")).clicked() {
                press = Some(Press::Close);
            }
        });
    });
    if press.is_none() && modal.should_close() {
        press = Some(Press::Close);
    }
    let done = match (press, &proposal) {
        (Some(Press::Close), _) => return,
        (Some(Press::Step(at)), _) => {
            w.at = at;
            Ok(())
        }
        (Some(Press::Accept), Some(p)) => match &w.built {
            Some((_, built)) => app.accept(p, built).and_then(|()| app.drop_proposal(&p.id)),
            None => Ok(()),
        },
        (Some(Press::Discard), Some(p)) => app.drop_proposal(&p.id),
        _ => {
            app.proposal_window = Some(w);
            return;
        }
    };
    // Another proposal for the same note now has another text to change.
    w.built = None;
    w.message = done.err();
    if w.message.is_none() {
        w.wait_until = time + PAUSE;
    }
    // After the last one there is nothing left to show.
    if w.message.is_some() || !app.proposals.is_empty() {
        app.proposal_window = Some(w);
    }
}
