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

## Checking against egui main

Per the egui issue template, the bug was confirmed on main as well. Main's
workspace version is 0.38.0, so the template's patch works as-is:

    [patch.crates-io]
    egui = { git = "https://github.com/emilk/egui", branch = "main" }
    eframe = { git = "https://github.com/emilk/egui", branch = "main" }

Result at 2026-12-10, main @ 92ccb0e (2026-12-08): the gesture copies
"State of the tree: commits b37cc68 " — the bug is present on main.
