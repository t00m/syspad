//! The answer of the AI, in a panel next to the note: to read, to insert, or to apply as metadata.

use std::path::PathBuf;

use eframe::egui;

use super::agent::{problem_text, AgentDialog};
use super::{editor, now, SyspadApp};
use crate::asks::{self, Suggestion, Task};
use crate::assistant::{Answer, Pending, Problem};
use crate::metadata::{self, Context};
use crate::names::Names;
use crate::proposals::{self, Change};

/// The preview keeps its scroll position by tab; no tab has this number.
const SCROLL: u64 = u64::MAX;

pub(super) struct AnswerPanel {
    /// The question, to ask again.
    pub(super) dialog: AgentDialog,
    /// Turns the stand-ins back.
    names: Names,
    asking: Option<Pending<Result<Answer, Problem>>>,
    answer: Option<Answer>,
    error: Option<String>,
    /// Suggested metadata, each with its tick.
    suggested: Vec<(Suggestion, bool)>,
    /// The note the question was about.
    about: Option<PathBuf>,
}

enum Press {
    Stop,
    Again,
    Close,
    Copy,
    Insert,
    Apply,
}

impl AnswerPanel {
    pub(super) fn new(dialog: AgentDialog, names: Names, asking: Pending<Result<Answer, Problem>>, about: Option<PathBuf>) -> Self {
        Self { dialog, names, asking: Some(asking), answer: None, error: None, suggested: Vec::new(), about }
    }
}

/// Takes the answer when it is there. A whole note goes to the proposals.
pub(super) fn poll(app: &mut SyspadApp) {
    let Some(p) = &mut app.answer else { return };
    let Some(result) = p.asking.as_ref().and_then(Pending::poll) else { return };
    p.asking = None;
    let answer = match result.unwrap_or(Err(Problem::Empty)) {
        Ok(answer) => Answer { text: p.names.restore(&answer.text), cut: answer.cut },
        Err(problem) => {
            p.error = Some(problem_text(&problem));
            return;
        }
    };
    let task = p.dialog.task;
    if task == Task::Metadata {
        p.suggested = asks::suggestions(&answer.text, &p.dialog.values(&app.assistant)).into_iter().map(|s| (s, true)).collect();
    }
    let Some(kind) = task.writes() else {
        p.answer = Some(answer);
        return;
    };
    let author = app.dictionary.most_used("Author").unwrap_or_default();
    let products = app.dictionary.products();
    let text = asks::note(&answer.text, kind, &author, &Context { now: now(), products: &products }, &p.dialog.sources());
    let change = Change::New { project: p.dialog.target_project(), text };
    match proposals::add(app.store.dir(), now(), app.assistant.service.name(), &p.dialog.request, change) {
        Ok(proposal) => {
            // A note that ends early stays next to its proposal as a warning.
            if answer.cut {
                p.answer = Some(answer);
            } else {
                app.answer = None;
            }
            super::proposals::open_at(app, &proposal.id);
        }
        Err(e) => {
            p.error = Some(crate::tr!("proposal-failed", error = e));
            p.answer = Some(answer);
        }
    }
}

/// The suggested values with a tick each, next to what the note has now.
fn suggestions(ui: &mut egui::Ui, list: &mut [(Suggestion, bool)], text: &str) {
    let block = metadata::find(text);
    for (suggestion, on) in list {
        ui.checkbox(on, format!("{}: {}", suggestion.key, suggestion.text()));
        ui.indent(suggestion.key, |ui| {
            let old = block.as_ref().map(|m| m.values(suggestion.key).join(", ")).filter(|v| !v.is_empty());
            if let Some(old) = old {
                ui.weak(crate::tr!("answer-now", value = old));
            }
            let new: Vec<&str> = suggestion.values.iter().filter(|(_, known)| !known).map(|(v, _)| v.as_str()).collect();
            if !new.is_empty() {
                ui.weak(crate::tr!("answer-new", values = new.join(", ")));
            }
        });
    }
}

pub(super) fn show(app: &mut SyspadApp, ui: &mut egui::Ui) {
    let Some(mut p) = app.answer.take() else { return };
    let here = app.session.meta.as_ref().map(|m| m.path.clone()) == p.about;
    let outside = app.session.outside().is_some();
    let has_metadata = metadata::find(&app.session.text).is_some();
    let mut press = None;
    egui::Panel::right("answer").resizable(true).default_size(380.0).min_size(260.0).max_size((ui.available_width() * 0.6).max(260.0)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.heading(super::agent::task_name(p.dialog.task));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(crate::tr!("answer-close")).clicked() {
                    press = Some(Press::Close);
                }
            });
        });
        ui.add(egui::Label::new(egui::RichText::new(&p.dialog.request).weak()).truncate()).on_hover_text(&p.dialog.request);
        if let Some(asking) = &p.asking {
            let seconds = asking.since.elapsed().as_secs();
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(crate::tr!("agent-asking", secs = seconds.to_string()));
                if ui.button(crate::tr!("agent-stop")).clicked() {
                    press = Some(Press::Stop);
                }
            });
            ui.ctx().request_repaint_after_secs(0.5);
            return;
        }
        if let Some(e) = &p.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let Some(answer) = &p.answer else {
            if ui.button(crate::tr!("agent-again")).clicked() {
                press = Some(Press::Again);
            }
            return;
        };
        ui.weak(crate::tr!("agent-answer"));
        if answer.cut {
            ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("agent-cut"));
        }
        ui.horizontal_wrapped(|ui| {
            if p.suggested.is_empty() {
                if p.dialog.task != Task::Metadata && ui.button(crate::tr!("answer-insert")).on_hover_text(crate::tr!("answer-insert-hover")).clicked() {
                    press = Some(Press::Insert);
                }
                if ui.button(crate::tr!("agent-copy")).clicked() {
                    press = Some(Press::Copy);
                }
            } else {
                let ready = here && !outside && has_metadata && p.suggested.iter().any(|(_, on)| *on);
                if ui.add_enabled(ready, egui::Button::new(crate::tr!("answer-apply"))).on_hover_text(crate::tr!("answer-apply-hover")).clicked() {
                    press = Some(Press::Apply);
                }
            }
            if ui.button(crate::tr!("agent-again")).clicked() {
                press = Some(Press::Again);
            }
        });
        ui.separator();
        if p.suggested.is_empty() {
            if p.dialog.task == Task::Metadata {
                ui.label(crate::tr!("answer-no-suggestions"));
            }
            // Without a folder, code blocks get no Run button: nothing an AI writes is a click away from running.
            _ = super::preview::show(ui, &answer.text, SCROLL, None, None, None, &[], None);
            return;
        }
        if !here {
            ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("answer-other-note"));
        } else if !has_metadata {
            ui.colored_label(ui.visuals().warn_fg_color, crate::tr!("answer-no-metadata"));
        }
        suggestions(ui, &mut p.suggested, if here { &app.session.text } else { "" });
    });
    let ctx = ui.ctx().clone();
    match press {
        Some(Press::Close) => return,
        Some(Press::Stop) => {
            p.asking = None;
            p.error = Some(problem_text(&Problem::Stopped));
        }
        Some(Press::Again) => {
            app.agent_dialog = Some(p.dialog);
            app.refresh_agent();
            return;
        }
        Some(Press::Copy) => ctx.copy_text(p.answer.as_ref().map(|a| a.text.clone()).unwrap_or_default()),
        Some(Press::Insert) => insert(app, &ctx, p.answer.as_ref().map(|a| a.text.trim()).unwrap_or_default()),
        Some(Press::Apply) => {
            for (suggestion, _) in p.suggested.iter().filter(|(_, on)| *on) {
                metadata::set(&mut app.session.text, suggestion.key, &suggestion.text());
            }
            app.session.mark_typing(now());
            app.status = Some(crate::tr!("answer-applied"));
            return;
        }
        None => {}
    }
    app.answer = Some(p);
}

/// Puts the answer at the cursor, or at the end if the cursor is not in the body of the note. The user still saves it.
fn insert(app: &mut SyspadApp, ctx: &egui::Context, text: &str) {
    let end = app.session.text.chars().count();
    let at = editor::byte_at(&app.session.text, editor::caret(app, ctx).min(end));
    let body = metadata::find(&app.session.text).map_or(0, |m| m.range.end);
    if app.preview || at <= body {
        app.preview = false;
        editor::set_cursor(app, ctx, end);
    }
    editor::insert_block(app, ctx, &format!("\n{text}\n"));
}
