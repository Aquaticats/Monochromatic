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

Uploaded SVG backgrounds are parsed with the browser's inert XML parser before insertion.
Script elements,
event-handler attributes,
`foreignObject` and other embedded-HTML elements,
animation elements,
and script-capable `href` values are removed,
and only the cleaned SVG root is serialized into the overlay.
A file that is not an SVG document clears the overlay.

Background markup is embedded in the generated page as JSON inside a script data block.
Every `<` is escaped as `\u003c`,
so SVG text cannot close that block or open a script-data comment or nested script sequence.

## PDF export failure

PDF export temporarily replaces the live `#svg-overlay` markup with each page's background.
The active page's overlay is restored when the export finishes and when any step fails:
image decode,
canvas conversion,
blob reading,
PDF image composition,
text composition,
or saving.
The failure keeps its original error text,
is shown to the person in the `#export-error` alert prefixed with `Export failed:`,
and is rethrown by `exportAsPdf`;
a successful export clears the alert and downloads `doodle.pdf`.

## Build

```sh
mise run //package/doodle-widget/app:build
```

Output:
`dist/final/index.html`

The build also writes `dist/final/node/index.mjs`,
which re-exports the DOM-free stroke state,
drawing configuration,
eraser,
SVG, PNG and PDF export,
percentage position parsing,
page-state,
and toolbar-handler modules of `src/index.ts`.
No consumer imports it:
it exists so unit tests load a bundle rather than sibling source.

## Test

```sh
mise run //package/doodle-widget/app:test:unit
```

Unit tests live beside the modules they cover as `*.unit.test.ts`
and import `dist/final/node/index.mjs`,
which the task rebuilds first.
`src/client/export-pdf.unit.test.ts` plants one failure at each export step,
and checks overlay restoration and the `#export-error` alert.
`src/client/export-text-config.unit.test.ts` covers percentage position parsing,
and `src/client/export-text-position.unit.test.ts` proves a placed annotation
reaches finite coordinates in the SVG,
PNG and PDF export paths.
`src/client/background.unit.test.ts` covers sanitizing uploaded SVG markup,
and `src/page.unit.test.ts` covers the script-data escaping of embedded backgrounds.
