# doodle-widget

Generates a single self-contained HTML file with a canvas-based doodling widget.

## Features

- Freehand pencil drawing on an HTML canvas (red,
   10px)
- SVG background support:
   doodle strokes render **behind** SVG paths
- Upload custom SVG backgrounds via the toolbar
- Ships with default SVG backgrounds (`src/asset/output_1.svg` and `src/asset/output_2.svg`)
- Strokes survive window resizes (stored in normalized coordinates)

## How it works

The build script reads the default SVG backgrounds,
embeds them unmodified,
and inlines everything (HTML via h-html,
CSS via h-css,
JavaScript) into a single `dist/final/index.html` file.

For SVG backgrounds,
the SVG is rendered as a `pointer-events: none` overlay
above the canvas so that SVG strokes visually sit on top of doodle strokes.

## Build

```sh
mise run //package/doodle-widget/app:build
```

Output:
`dist/final/index.html`

The build also writes `dist/final/node/index.mjs`,
which re-exports the DOM-free stroke state,
drawing configuration,
and eraser modules of `src/index.ts`.
No consumer imports it:
it exists so unit tests load a bundle rather than sibling source.

## Test

```sh
mise run //package/doodle-widget/app:test:unit
```

Unit tests live beside the modules they cover as `*.unit.test.ts`
and import `dist/final/node/index.mjs`,
which the task rebuilds first.
