# Paired text

This Rust library fits two names around a separator in one or two lines,
and breaks a headline into lines of about equal length.
The desktop and Android music players supply the metrics of the fonts they draw;
only the desktop player breaks headlines with it.
The library owns word boundaries,
width sharing,
middle cuts and positions in physical pixels.
It has no window or playback dependencies.

## Fitting a pair

Implement [`Metrics`](src/lib.rs) for the renderer.
Measure each style at its display size and include the requested letter spacing.
An ink range starts at the first visible pixel and ends just past the last one.
Use the physical pixel grid throughout and leave the text origin free to fall outside the ink.
The line may start with a parenthesis or end with a full-width punctuation mark.

Pass both full names and a `Space` to [`layout`](src/layout.rs).
It tries a single line and then wrapping either or both names.
If a name fits in less than its share,
the other can use the extra room.
A short pair stays centered.
The slash sits the same distance from the nearest stroke of each column.
Draw both column starts at the returned origins and align single lines to a common baseline.
Keep the originals as accessible names and action targets.

[Break selection](src/breaks.rs) uses ICU word and grapheme boundaries and case transitions.
The renderer returns the advance of each UTF-16 unit for estimating breaks.
A complete cluster uses one advance and zero for its continuations.
The final candidate goes back through the renderer to account for kerning,
ligatures and font fallback.

[Spacing and middle cuts](src/fitting.rs) use the limits from the [design study](../design/HANDOFF.md).
A pair that still overflows can keep the start and end of each name with an ellipsis between them.
Try trading an interior folder word for a longer version name only if its ending recovers at least as many graphemes.
A shorter line can stop before the edge when filling the available space would stretch its letters too far.

## Breaking a headline evenly

Implement [`LineMeasure`](src/even_line_break.rs) for the renderer:
the width of a piece of text drawn on one line,
trailing spaces included.
Pass one written line,
without newlines,
and the room in the same unit to `break_evenly_or_leave_unchanged`.
It returns the text with newlines between the lines.
It uses no more lines than filling each line as far as it goes,
ends as few lines as it can with a word of one or two letters,
then makes the longest line as short as it can.
Text that fits one line,
or holds a word wider than the room,
comes back unchanged,
so the renderer's own wrapping decides.
Words are what single spaces separate.
The work grows with the square of the word count,
so it suits headlines,
not long passages.

## Checks

See the [approved examples](../design/questions/deck-heading-edges.html)
and [research](../design/evidence/deck-heading-prior-art.md).

Run `pants --no-pantsd export-codegen //package/music-player/paired-text:test` and
`pants --no-pantsd export-codegen //package/music-player/paired-text:lint.clippy` from the repository root.
