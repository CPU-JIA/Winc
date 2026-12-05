# Restored viewport evidence for Winc issue 1197

Native Windows screenshots with the same two 300-line files and saved positions.
Before: dev 5fac00cafd60dbfd86242611e255070f77164166.
After: fix 0c4ed67d, built with Rust 1.99.1.

The saved zero-based caret positions are (2,1) and (5,1), with viewport tops 120 and 180.
The baseline moved the viewports to 1 and 4 when the tabs were first activated.
The candidate preserved 120 and 180 through two launches and tab switches.
Opening first.txt:221:3 still revealed the requested position (caret 220,2; top 211).

Each run used isolated configuration/state and a separate native desktop. No user data is shown.
