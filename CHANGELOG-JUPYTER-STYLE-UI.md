# Jupyter Notebook 7-inspired interface update (0.3.0)

The UI was reorganized around the structure documented by the Jupyter Notebook project: notebook title, menu bar, toolbar and a cell-oriented notebook canvas.

- Added File, Edit, View, Run, Kernel, Settings and Help menus.
- Added a compact toolbar with save, add cell, move, run, kernel and cell-type controls.
- Added code/Markdown/Raw cell type selection.
- Added `In [ ]:` / `Out [ ]:` prompt gutters and active-cell border states.
- Added command/edit mode focus handling (`Esc` / `Enter`) and `Shift+Enter` run-and-advance.
- Fresh notebooks begin with one empty code cell.
- New installs default to a clean light palette; legacy v1 sessions migrate from the old Midnight default to Light, and Dark/Midnight remain available.

This is a native egui implementation inspired by Jupyter Notebook 7's layout and interaction patterns. It is not a pixel-identical port of the browser application and does not include its complete extension ecosystem.
