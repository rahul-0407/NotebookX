# Rust editor borrow fix

Fixed Rust compiler error E0499 in the cell editor by constructing the code-cell `TextEdit` after the cell-tools toolbar closure. The toolbar can now transform the cell source before the editor takes its mutable borrow. Markdown edit mode uses a separate `TextEdit` instance.

The Indent, Outdent, Comment, Uncomment, basic autocomplete, and kernel IntelliSense controls are retained.

Validation performed for this patch: source-level structure checks and Linux/Windows source parity checks. A full `cargo check` / `cargo test` must still be run on a machine with the Rust toolchain installed.
