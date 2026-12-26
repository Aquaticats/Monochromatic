# A filled path of femtovg reaches past its clip

Checked on 2026-12-25 with femtovg 0.28.0 and Slint 1.19.1,
in `package/system-monitor/app/ui/graph.slint`.

## Symptom

A filled area with a very narrow valley,
two or three dots wide and twenty deep,
has a faint streak in the colour of the filling below its lowest edge,
up to eight dots long.
A Slint `Rectangle` with `clip: true` around the `Path` does not cut it off.

## Cause

Two things of femtovg come together.

- For a smooth edge `expand_fill` moves each point of a path half a dot inwards
  (`src/path/cache.rs`).
  At a sharp corner that move is long:
  it may be as long as the shorter of the two lines that meet there.
  At the bottom of a valley "inwards" is down,
  so the smoothed edge ends below the area itself.
- `fill_clip` drops the clip for a path that lies inside it
  (`src/clip.rs`).
  It looks at the bounds of the path's own points,
  not at those of the smoothed edge,
  so exactly the paths that touch the edge of the clip from inside are drawn without one.

## What works

Let the area end a little outside the clip.
Its bounds are then not inside,
the clip stays,
and it cuts off the streak together with the extra piece:

```slint
Rectangle {
    clip: true;
    // The outline goes down to `self.height + 1px`.
    Path { width: 100%; height: 100%; fit: preserve; commands: ...; fill: ...; }
}
```

## What does not work

- The clip alone,
  for the reason above.
- `stroke-line-join: bevel`:
  the streak belongs to the filling and not to a line.
  It is still right for the lines of a chart,
  because a pointed corner draws a sharp peak higher than its value.

## Not reported yet

No report of it was looked for or sent.
