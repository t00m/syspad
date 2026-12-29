//! Mermaid diagrams of the preview, drawn on a worker thread and kept per diagram text.

use eframe::egui;

/// What the preview shows for one diagram in this frame.
pub(super) enum Shown {
    /// Not drawn yet: the preview shows the source.
    Drawing,
    /// The picture and its size in points.
    Ready(egui::TextureHandle, egui::Vec2),
    /// It cannot be drawn, for this reason.
    Failed(String),
}

/// Diagrams kept at most; the oldest goes first, with its texture.
const KEPT: usize = 32;

/// One diagram: being drawn, drawn into pixels by the worker, or ready to show.
enum State {
    Drawing,
    Drawn(Result<(Vec<u8>, [u32; 2]), String>),
    Ready(egui::TextureHandle, egui::Vec2),
    Failed(String),
}

#[derive(Default)]
struct Cache {
    states: std::collections::HashMap<u64, State>,
    /// Keys from the oldest to the latest asked for.
    order: Vec<u64>,
    started: usize,
}

type Shared = std::sync::Arc<std::sync::Mutex<Cache>>;

fn cache(ctx: &egui::Context) -> Shared {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Shared>(egui::Id::unique("preview-diagrams")).clone())
}

/// The diagram drawn from `source`, starting the drawing when it is new.
pub(super) fn shown(ctx: &egui::Context, source: &str) -> Shown {
    let scale = ctx.pixels_per_point();
    let max_side = ctx.input(|i| i.max_texture_side) as u32;
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (source, scale.to_bits(), max_side).hash(&mut h);
        h.finish()
    };
    let shared = cache(ctx);
    let mut c = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    c.order.retain(|k| *k != key);
    c.order.push(key);
    while c.order.len() > KEPT {
        let old = c.order.remove(0);
        c.states.remove(&old);
    }
    let state = match c.states.remove(&key) {
        None => {
            c.started += 1;
            let (shared, ctx, source) = (shared.clone(), ctx.clone(), source.to_string());
            std::thread::spawn(move || {
                #[cfg(test)]
                while paused(&source) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                let drawn = crate::mermaid::svg(&source).and_then(|svg| crate::mermaid::image(&svg, scale, max_side));
                let mut c = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                // A diagram dropped from the cache meanwhile stays dropped.
                if let Some(state) = c.states.get_mut(&key) {
                    *state = State::Drawn(drawn);
                }
                ctx.request_repaint();
            });
            State::Drawing
        }
        Some(State::Drawn(Ok((rgba, [w, h])))) => {
            let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let texture = ctx.load_texture(format!("mermaid-{key:x}"), image, egui::TextureOptions::LINEAR);
            State::Ready(texture, egui::vec2(w as f32, h as f32) / scale)
        }
        Some(State::Drawn(Err(reason))) => State::Failed(reason),
        Some(other) => other,
    };
    let shown = match &state {
        State::Drawing | State::Drawn(_) => Shown::Drawing,
        State::Ready(texture, size) => Shown::Ready(texture.clone(), *size),
        State::Failed(reason) => Shown::Failed(reason.clone()),
    };
    c.states.insert(key, state);
    shown
}

/// Diagram texts whose drawing waits, so a test can see the preview while it draws.
#[cfg(test)]
static PAUSED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
fn paused(source: &str) -> bool {
    PAUSED.lock().is_ok_and(|p| p.iter().any(|s| s == source))
}

/// Holds or lets go the drawing of `source`.
#[cfg(test)]
pub(super) fn pause(source: &str, on: bool) {
    let mut p = PAUSED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    p.retain(|s| s != source);
    if on {
        p.push(source.to_string());
    }
}

#[cfg(test)]
pub(super) fn started(ctx: &egui::Context) -> usize {
    cache(ctx).lock().map(|c| c.started).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asks for the diagram until it is no longer being drawn.
    fn settled(ctx: &egui::Context, source: &str) -> Shown {
        for _ in 0..500 {
            let s = shown(ctx, source);
            if !matches!(s, Shown::Drawing) {
                return s;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Shown::Drawing
    }

    #[test]
    fn same_text_is_drawn_once() {
        let ctx = egui::Context::default();
        let source = "flowchart TD\n  A[Start] --> B[End]";
        assert!(matches!(shown(&ctx, source), Shown::Drawing));
        assert!(matches!(settled(&ctx, source), Shown::Ready(..)));
        assert!(matches!(shown(&ctx, source), Shown::Ready(..)));
        assert_eq!(started(&ctx), 1);
    }

    #[test]
    fn changed_text_is_drawn_again() {
        let ctx = egui::Context::default();
        assert!(matches!(settled(&ctx, "flowchart TD\n  A[Start] --> B[End]"), Shown::Ready(..)));
        assert!(matches!(settled(&ctx, "flowchart TD\n  A[Start] --> B[Ends]"), Shown::Ready(..)));
        assert_eq!(started(&ctx), 2);
    }

    #[test]
    fn broken_diagram_fails_with_its_reason() {
        let ctx = egui::Context::default();
        assert!(matches!(settled(&ctx, "flowchart TD\n  A -->"), Shown::Failed(r) if !r.is_empty()));
    }

    #[test]
    fn size_is_in_points() {
        let ctx = egui::Context::default();
        let Shown::Ready(texture, size) = settled(&ctx, "flowchart TD\n  A[Start] --> B[End]") else { panic!("not drawn") };
        let [w, _] = texture.resolution();
        assert!((size.x * ctx.pixels_per_point() - w as f32).abs() <= 1.0, "{size:?} {w}");
    }
}
