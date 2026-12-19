# Paired text

This Rust library fits two names around a separator in one or two lines.
The desktop and Android music players supply the metrics of the fonts they draw.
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

## Checks

See the [approved examples](../design/questions/deck-heading-edges.html)
and [research](../design/evidence/deck-heading-prior-art.md).

Run `pants --no-pantsd export-codegen //package/music-player/paired-text:test` and
`pants --no-pantsd export-codegen //package/music-player/paired-text:lint.clippy` from the repository root.
