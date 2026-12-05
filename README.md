# Markdown task checkbox command: native Windows evidence

Source commit: `14873cbf97450f0daa0285edf9925efc52ef44ad`.
Date: December 5, 2026. Windows 11, Rust 1.99.1, debug build.

Screenshots are captured from a real Winc window on a separate Windows desktop with isolated configuration, state, and sample files. `before.png` and `after.png` show the same source document before and after invoking the new command, both using this commit. `command.png` shows command-palette discovery. `preview.png` shows the operation in editable preview.

The probe invoked the command from the palette in source mode and from a custom F6 binding in editable preview. In each mode it selected the document, toggled task states, saved, checked exact file contents, then invoked Undo once, saved, and checked that the original contents were restored. The fenced code remained unchanged. The screenshots are unaltered native captures.

Other test-only bindings were F2 for preview, F7 for Save, F8 for Undo, and F9 for Select All. These are isolated probe settings, not product defaults. Product defaults (Windows/Linux Alt+X; macOS Option+Command+X), their contexts, and custom binding replacement were checked by keymap tests for both presets and all three platforms. No native macOS or Linux run is claimed.

Local checks: fmt, warning-denied workspace Clippy and documentation, debug build, and locked workspace tests passed (2,652 passed / 35 ignored / 0 failed). There was no benchmark run: this adds an explicit editing command and does not change startup or scrolling paths.
