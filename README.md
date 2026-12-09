# egui repro: releasing past a label's edge copies the neighbouring run

Minimal repro for an egui multi-widget text selection bug: with
`multi_widget_text_select` on, a drag that starts inside one label and is
released a few pixels past its right edge copies the whole neighbouring
run to the clipboard instead of the selection. Releasing at or inside the
edge copies correctly.

- `cargo run` — window: drag inside `b37cc68`, release the mouse 2–3 px
  past its right edge, press Ctrl+C, read the `clipboard:` line at the
  bottom.
- `cargo run -- --selftest` — the same gesture without a window; prints
  what would land on the clipboard.

egui/eframe 0.38 from crates.io, no patches, no fork.
