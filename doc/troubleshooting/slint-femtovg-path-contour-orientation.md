# Slint 1.19.1 femtovg fills overlapping path contours differently from the software renderer

Tool under test:
Slint 1.19.1 (`slint-viewer 1.19.1`,
`i-slint-renderer-femtovg 1.19.1`,
`i-slint-renderer-software 1.19.1`)
through `SLINT_BACKEND=winit-femtovg` in the nested Wayland compositor.

## Symptom

A `Path` whose two contours overlap with opposite winding draws differently in the two Slint renderers.
The desktop player's default winit femtovg renderer fills the overlap;
the software renderer leaves the overlap open.

The player's `volume_off` icon in `package/music-player/desktop-app/ui/settings.slint`
shows the difference:
the slash contour and the speaker contour overlap,
and femtovg fills their shared pixels while the software renderer shows a hole there.
The old `path_commands` fixture
`M4 12 q4 -10 8 0 t8 0 M6 18 a6 6 0 0 1 12 0 z`
shows the same split:
its two contours overlap and run against each other,
femtovg draws their union and the software renderer leaves the overlap open.

## Root cause

Slint's femtovg path renderer does not pass the authored SVG winding straight to femtovg.
In `i-slint-renderer-femtovg-1.19.1` (`src/itemrenderer.rs`,
around lines 404 to 481)
it walks the fitted path events,
sums `(p.x - prev.x) * (p.y + prev.y)` over segment end points only
(`OrientationCalculator::add_point`),
and marks the contour `Solidity::Solid` when the sum is non-negative and `Solidity::Hole` when it is negative.
That sum omits the closing segment and ignores Bézier control points,
so an open or curved contour can get a different sign from its true winding.

femtovg then computes the flattened contour's signed area and reverses the points
when a `Solid` contour has negative area or a `Hole` contour has positive area
(`femtovg-0.25.1/src/path/cache.rs`,
`polygon_area` and the solidity block around lines 226 to 238).
Every contour therefore ends with the winding sign of Slint's endpoint-only sum,
and under the default `fillRule::NonZero` two contours with the same inferred sign fill their overlap.

The software renderer passes Slint's `FillRule` directly to zeno
(`i-slint-renderer-software-1.19.1/src/path.rs`,
`render_filled_path`)
without that orientation normalisation,
so it keeps the authored SVG winding and leaves opposite-wound overlaps open.
The default `fill-rule` itself is SVG's nonzero rule
(`i-slint-common-1.19.1/src/enums.rs`).

## Verification

Version under test:
`slint-viewer 1.19.1`,
`femtovg 0.25.1`,
`i-slint-renderer-femtovg 1.19.1`,
`i-slint-renderer-software 1.19.1`.

A minimal fixture:

```slint
// A two-contour path whose contours overlap with opposite winding.
export component Probe inherits Window {
    width: 48px;
    height: 48px;
    background: white;
    Path {
        width: 48px;
        height: 48px;
        viewbox-width: 24;
        viewbox-height: 24;
        fill: #3366CC;
        commands: "M4 12 q4 -10 8 0 t8 0 M6 18 a6 6 0 0 1 12 0 z";
    }
}
```

Working cleanly:
`SLINT_BACKEND=software slint-viewer --screenshot probe-software.png probe.slint`
leaves the overlap open.
Failing against the other renderer:
this command,
with a `screenshot` control command after it,
fills the overlap.

```sh
# run where probe.slint lies
monochromatic-nested-wayland-session --headless --gpu software --size 48x48 --scale 1 -- \
  env SLINT_BACKEND=winit-femtovg slint-viewer probe.slint
```

A simplified orientation probe is the player's `settings_volume_off` path
in `package/compose-from-slint/compose-support/fixtures/player_path_pictures.slint`;
the committed `path_commands_1.png` reference was drawn with winit femtovg
and differs from the software renderer on 15 pixels of that icon at 1x.

## Verified workarounds

`package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintPathCommandsParser.kt`
uses the same rule for Compose:
it records each contour's Slint endpoint orientation sum including the fitted viewbox translation,
measures the flattened contour's signed area,
and reverses a contour whose sign disagrees.
That makes Compose draw the union on femtovg's overlapping contours
and preserves holes on nested contours.
Its tradeoff is that Compose matches the desktop player's default winit femtovg renderer,
not the software renderer's SVG winding.
The viewbox translation changes Slint's endpoint-only sum by twice the vertical translation
times the contour's horizontal travel,
so the parser accounts for the fitted viewbox translation as well.

## What does not work

Using the authored nonzero winding alone matches the software renderer
but leaves the same overlap hole as `volume_off` in `player_path_pictures.slint`
where the desktop player fills it.
Setting `fill-rule: evenodd` changes only parity and leaves the same split.

## Upstream filing decision

Nothing to add:
the split is a renderer difference in the desktop default path,
and our boundary mirrors the renderer the player uses rather than asking upstream to change it.
