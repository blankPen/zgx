---
section: fixed
---
- **A clamped label's ellipsis no longer slices past the text** (zgx-text): a rich text clamped to one line is shaped from `text[..cut] + '…'` while the layout keeps the original text, so the ellipsis' glyphs pointed up to its width past the end — a screen reader asking for the text's lines then sliced out of bounds and panicked. Every range taken from a glyph now stays inside the text.
