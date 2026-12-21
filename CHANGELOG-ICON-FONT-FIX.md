# Icon and toolbar rendering fix

- Removed font-dependent Unicode and emoji glyphs from application controls.
- Replaced icon-only toolbar actions with explicit labels: Save, + Code, Move Up,
  Move Down, Run, Run All, Stop Kernel, Restart, Find, and Shortcuts.
- Replaced cell action glyphs with Run, Delete, Up, Down, and Edit labels.
- Replaced explorer folder/notebook emoji with plain text type labels.
- Replaced the brand glyph with a small vector-drawn mark using egui painter shapes.
- Replaced typographic arrows and decorative symbols in UI hints with ASCII text.

This keeps controls readable without depending on optional system emoji or symbol fonts.
