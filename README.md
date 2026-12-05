# Terminal layout restoration (#1191)

Native Windows 11 verification, 150% scaling, using an isolated desktop and fresh application data.

The input state contains five named shells in two terminal groups: a build/tests split (30/70), a separate spare tab, and a server/logs split (60/40). The first group selects tests, and the global foreground shell is server in the second group. The native probe starts real cmd.exe shells from this saved state, closes the app, and checks the state written by the application.

- Before: the prior debug build at 48435a1f (the terminal implementation matches upstream dev 0e5d3b03) ignores split metadata, renders independent tabs and writes no layout. The separate source regression also failed before the production change because saving a live named split omitted its layout.
- After: the patched application restores both splits and the selected tabs. A second launch reads the state written by the first and preserves names, proportions, foreground panes and selected tabs. A third launch with the panel closed preserves the pending layout when exiting without opening the panel.

The screenshots show the native rendered windows. The after screenshot is from the second launch, using application-written state. Shell output wraps to the restored pane widths. Existing shell restart semantics are unchanged; running programs are not resumed.

- before.png: unpatched restore
- after.png: patched second launch
- hidden.png: patched closed-panel launch

The portable regression tests cover saving, JSON round trips, malformed layout fallback, rebuilding panel/editor splits, per-group selection, pending cancellation and excluding run configurations. The Unix snapshot integration test is included in the patch but was not run locally on Windows.
