# monochromatic-dash-layout

Lays out the dashes of a line so that no peak and no valley falls into a gap.

Dashes are usually counted along a line whatever they hit.
On five minutes of real readings from a desktop computer,
41% of the peaks and valleys were in a gap that way
([measurement](../../system-monitor/app/design/README.md#measured)).

## Use

```rust
//! A line gets three points and is drawn.
// any caller

/// The line, its pattern and the pen that draws it.
use monochromatic_dash_layout::{DashedLine, Pattern, Pen, Place};

let mut line = DashedLine::new(Pattern { ink: 6.0, gap: 3.0, dot: None });
for (x, y) in [(0.0, 40.0), (20.0, 5.0), (40.0, 40.0)] {
    line.push(Place { x, y });
}
let mut outline = String::new();
for (pen, place) in line.strokes(0.0) {
    let letter = if pen == Pen::PutDown { 'M' } else { 'L' };
    outline.push_str(&format!("{letter}{} {}", place.x, place.y));
}
```

- `push` adds a point on the right.
- `lift` ends the line where readings are missing,
  and the next point begins it anew.
- `forget_before` lets go of what has left on the left.
- `strokes` lists what a pen has to do,
  so the crate knows nothing about the picture it is drawn into.

## How it works

A row of justified text fits whole words between two edges.
A line is cut at its turns,
the peaks and valleys of at least `TURN` dots,
and each stretch between two turns gets whole repetitions of the pattern:

- The ink takes up the difference,
  and a gap always has its full length.
- Both ends of a stretch are ink.
- A stretch that is too short for a repetition gets one gap halfway,
  or none.
- A level line is cut after a few repetitions,
  so a new point never costs more than that.

A stretch is laid out once,
when the line turns,
and never again.
A new point costs the same however long the line is,
and the dashes move with the line and do not flicker.

When the size or the scale of a picture changes,
the line has to be laid out anew,
because the length of a sloping line changes with it.

## Tests

`tests/no_peak_falls_into_a_gap.rs` looks for turns in the gaps of made-up lines,
with a search that shares no code with the layout.
`tests/time_grows_linearly.rs` fails when the time grows faster than the number of points.
