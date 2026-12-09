//! Minimal repro for an egui (emilk/egui) selection bug, on VANILLA 0.37
//! from crates.io — no patch, no fork:
//!
//! with multi-widget text selection on (the markdown backend paints every
//! inline run as its own label), a drag that starts inside one run and is
//! released a few pixels past its right edge copies the WHOLE following run
//! to the clipboard instead of the selection.
//!
//! `cargo run` — window mode: select inside `b37cc68`, release a few pixels
//! past its right edge, press Ctrl+C, read the clipboard line at the bottom.
//! `cargo run -- --selftest` — the same gesture without a window; prints
//! what would land on the clipboard.

use eframe::egui::RichText;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};

const TEXT: &str = "State of the tree: commits `b37cc68` (pointer probe) and `c32c818` (turn wait); fmt, 520 tests, clippy — zero.";

fn ui_frame(ui: &mut eframe::egui::Ui, clip: &mut String, cache: &mut CommonMarkCache) {
    ui.heading("egui repro: copy drags the next run");
    ui.label("Select inside b37cc68, release a few pixels past its right edge, then Ctrl+C.");
    ui.label("Expected: only the selection inside b37cc68. Bug: the following run too.");
    ui.separator();
    CommonMarkViewer::new().show(ui, cache, TEXT);
    ui.separator();
    ui.label(RichText::new(format!("clipboard: {clip:?}")).monospace());
}

struct App {
    cache: CommonMarkCache,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        let mut clip = arboard::Clipboard::new()
            .and_then(|mut c| c.get_text())
            .unwrap_or_default();
        ui_frame(ui, &mut clip, &mut self.cache);
    }
}

fn press(pos: eframe::egui::Pos2, pressed: bool) -> eframe::egui::Event {
    eframe::egui::Event::PointerButton {
        pos,
        button: eframe::egui::PointerButton::Primary,
        pressed,
        modifiers: eframe::egui::Modifiers::default(),
    }
}

fn selftest() {
    let ctx = eframe::egui::Context::default();
    let mut clip = String::new();
    let mut cache = CommonMarkCache::default();
    let mut span = None;
    for i in 0..4 {
        let mut out = ctx.run_ui(
            eframe::egui::RawInput::default(),
            |ui| ui_frame(ui, &mut clip, &mut cache),
        );
        if i == 3 {
            for cs in &out.shapes {
                if let eframe::egui::Shape::Text(t) = &cs.shape {
                    if t.galley.text() == "b37cc68" {
                        span = Some(eframe::egui::Rect::from_min_size(t.pos, t.galley.size()));
                    }
                }
            }
        }
        out.textures_delta.clear();
    }
    let span = span.expect("the code span is painted");
    let y = span.center().y;
    let x0 = span.min.x + 2.0;
    let x1 = span.max.x + 2.0; // a few pixels past the run's right edge
    let ev = |e: Vec<eframe::egui::Event>| eframe::egui::RawInput {
        events: e,
        ..Default::default()
    };
    for e in vec![
        vec![eframe::egui::Event::PointerMoved(eframe::egui::pos2(x0, y))],
        vec![press(eframe::egui::pos2(x0, y), true)],
        vec![eframe::egui::Event::PointerMoved(eframe::egui::pos2(x1, y))],
        vec![press(eframe::egui::pos2(x1, y), false)],
        vec![],
    ] {
        let mut o = ctx.run_ui(ev(e), |ui| ui_frame(ui, &mut clip, &mut cache));
        o.textures_delta.clear();
    }
    let mut out = ctx.run_ui(ev(vec![eframe::egui::Event::Copy]), |ui| {
        ui_frame(ui, &mut clip, &mut cache)
    });
    let copied = out
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            eframe::egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        });
    out.textures_delta.clear();
    println!("clipboard after the gesture: {copied:?}");
    println!("expected: the selection inside b37cc68 only (\"b37cc68\" at most)");
}

fn main() {
    if std::env::args().any(|a| a == "--selftest") {
        selftest();
        return;
    }
    let opts = eframe::NativeOptions::default();
    eframe::run_native(
        "egui repro: copy drags the next run",
        opts,
        Box::new(|_| Ok(Box::new(App { cache: CommonMarkCache::default() }))),
    )
    .expect("window");
}