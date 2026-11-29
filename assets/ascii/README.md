# Terminal lockup

The terminal logo is the drawn DBWarp Blueprint lockup:
`blueprint-wide.{txt,ans}` on one line from 90 columns,
`blueprint-stacked.{txt,ans}` with DBWarp over Blueprint from 48 columns, and
the name as one line of text in narrower terminals. "DBWarp" is the slant
wordmark from `dbwarp-ansi-glyph.txt` without its chevrons; "Blueprint" is
upright, in Blueprint Sky. The `.ans` files are the same drawings in colour.

The logo appears on `--help` and `--version` only when output goes to a
terminal; `--banner` always draws it. Every `--banner-mode` value draws this
lockup.
