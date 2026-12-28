# doodle-widget

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Generates a single self-contained HTML file with a canvas-based doodling widget.

## Features

- Freehand pencil drawing on an HTML canvas (red,
   10px)
- SVG background support:
   doodle strokes render **behind** SVG paths
- Upload custom SVG backgrounds via the toolbar
- Ships with default SVG backgrounds (`src/asset/output_1.svg` and `src/asset/output_2.svg`)
- Strokes survive window resizes (stored in normalized coordinates)
- The live canvas sizes its backing store to device pixels for crisp strokes on HiDPI displays while drawing stays in CSS pixels
- Toolbar controls carry programmatic labels,
  and the tool and page radio sets are named groups

## How it works

The build script reads the default SVG backgrounds,
embeds them unmodified,
and inlines everything (HTML via h-html,
CSS via h-css,
JavaScript) into a single `dist/final/index.html` file.

The PDF writer library is bundled on its own and embedded as inert JSON text in a second script data block.
The page loads it on the first PDF export,
so opening the page and drawing on it neither parses nor runs the PDF writer.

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

## Background upload failure

An uploaded SVG background is read and cleaned before the current drawing and annotations are cleared.
If reading the file or cleaning it fails,
the drawing,
its pixels,
the previous background
and its undo history stay as they were,
the alert shows `Upload failed:` followed by the original error,
and the file input clears its value so the same filename can be selected again.

## Stroke gestures

A click with no movement leaves no stroke,
no undo snapshot and no exported geometry.
Incremental drawing uses the color and width captured when the stroke began,
matching the stored stroke and every later redraw or export.
A zoom long-press or pan gesture cancelled by a tool switch clears its timer and pan state,
so no zoom fires later and no stale hover pans the view.

## iOS Safari touch behaviour

The drawing canvas sets `touch-action: none`,
which iOS Safari does not reliably honor:
WebKit can fire `pointercancel` mid-gesture and cancel a draw or erase stroke.
The handlers therefore also prevent default on `touchstart` and `touchmove` with `{ passive: false }`
and on `pointerdown`,
and the canvas sets `-webkit-touch-callout: none`.
The workaround follows the browser behaviour documented in
[`doc/troubleshooting/ios-safari-touch.md`](../../../doc/troubleshooting/ios-safari-touch.md);
no iOS device was available to try it in the change that added it.

## Download trigger

PNG,
SVG and PDF downloads attach the anchor to the document before clicking it and remove
the anchor and revoke the object URL in a later task,
so Firefox can start the blob fetch
before the URL is revoked.

## Build

```sh
pants --no-pantsd export-codegen //package/doodle-widget/app:build
```

Output:
`dist/final/index.html`

The build also writes `dist/final/node/index.mjs`,
which re-exports the DOM-free stroke state,
drawing configuration,
eraser,
SVG,
PNG and PDF export,
percentage position parsing,
page-state,
and toolbar-handler modules of `src/index.ts`.
No consumer imports it:
it exists so unit tests load a bundle rather than sibling source.

## Test

```sh
pants --no-pantsd export-codegen //package/doodle-widget/app:test.unit
```

`src/page.browser.test.ts` opens the built `dist/final/index.html` in a browser,
draws on it,
works it from the keyboard and reads what it exports.
Build first,
then run it in the Playwright container:

```sh
# from the repository root
pants --no-pantsd export-codegen //package/doodle-widget/app:build
pants --no-pantsd run //:test.browser -- package/doodle-widget/app/src/page.browser.test.ts
```

Unit tests live beside the modules they cover as `*.unit.test.ts`
and import `dist/final/node/index.mjs`,
which the task rebuilds first.
`src/client/export-pdf.unit.test.ts` plants one failure at each export step,
and checks overlay restoration and the `#export-error` alert.
`src/client/export-text-config.unit.test.ts` covers percentage position parsing,
and `src/client/export-text-position.unit.test.ts` proves a placed annotation reaches finite coordinates in the SVG,
PNG and PDF export paths.
`src/client/background.unit.test.ts` covers sanitizing uploaded SVG markup,
and `src/page.unit.test.ts` covers the script-data escaping of embedded backgrounds and of the PDF exporter source.
