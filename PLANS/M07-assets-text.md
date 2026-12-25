# M07 · Load resources and typeset the HUD

**Outcome:** The player can read score, level, next cluster, high score and controls on the same logical canvas as the board.

## Contract and ownership

`crates/vonk-asset` stores named byte resources with explicit size limits. `crates/vonk-text` decodes an original compact bitmap font and draws through M03. Use embedded data for the default font so running from a different directory works. Both resources and fonts can be prepared before the desktop host exists.

## Work and handoff

1. Define resource insertion, bounded reader loading and lookup by name. Reject duplicate names, overflow, interrupted or failed loads without partially installing data. Test missing values, exact budgets and one byte over budget.
2. Design a small bitmap alphabet with uppercase letters, digits, punctuation and a fallback. Reject malformed glyph dimensions or counts. Measure text and draw integer-scaled rows with deterministic spacing, line breaks and clipped coordinates. Test an exact glyph mask, empty text, fallback and multi-line measurement.
3. Load the game font through the asset store once at startup. Draw dynamic numbers and labels, ensuring large scores fit and text is legible on dark surfaces. Expose measurement for M09 button placement.

## Acceptance

Run `cargo test --locked -p vonk-asset -p vonk-text`. In the integrated game, compare pixels in the HUD before and after the score changes. Test that a failed replacement leaves an existing resource available. Keep audio data and font data separate from M10 save files.
