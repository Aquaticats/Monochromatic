/**
 Unit-test surface of the doodle widget.

 The widget ships as one self-contained HTML file, so the browser bundle in
 `dist/client/` exports nothing a unit test can import. This entry re-exports
 the DOM-free stroke state, drawing configuration, and eraser modules, which
 `rolldown.node.config.ts` bundles to `dist/final/node/`, so unit tests load
 built output rather than sibling source, as `test-import/require-eventual-artifact`
 requires.

 Every export is internal: the package declares no `exports` map and nothing
 outside the package imports this entry, so it tracks the tests rather than a
 consumer contract.

 @module
 */

/**
 Stroke state the eraser reads and replaces, so a test can arrange a canvas.

 @internal
 */
export {
  getStrokes,
  redraw,
  setStrokes,
  type NormalizedPoint,
  type StrokeData,
} from './client/drawing.ts';

/**
 Active stroke configuration, so pointer tests can change the toolbar mid-gesture
 and assert a stroke keeps the values it captured at creation.

 @internal
 */
export {
  getStrokeColor,
  getStrokeWidth,
  setStrokeColor,
  setStrokeWidth,
} from './client/drawing-config.ts';

/**
 Eraser geometry: per-point and per-segment erasure, and stroke splitting.

 @internal
 */
export { eraseStrokesAt, } from './client/eraser-strokes.ts';

/**
 PDF export whose overlay replacement is restored on every exit path.

 @internal
 */
export { exportAsPdf, } from './client/export-pdf.ts';

/**
 Shared letter-size export dimensions and the download trigger, which export
 coordinate and download tests exercise directly.

 @internal
 */
export {
  getExportSize,
  triggerDownload,
} from './client/export.ts';

/**
 PNG export, exported so tests can verify placed annotation coordinates reach its canvas calls.

 @internal
 */
export { exportAsPng, } from './client/export-png.ts';

/**
 SVG export, exported so tests can verify placed annotation coordinates reach its serialized markup.

 @internal
 */
export { exportAsSvg, } from './client/export-svg.ts';

/**
 Percentage position parsing, exported so tests can cover its grammar directly.

 @internal
 */
export {
  InvalidTextPositionError,
  parsePercentagePosition,
} from './client/export-text-config.ts';

/**
 Page-state initialization and switching, which the PDF export failure tests
 use to make the active page differ from the page a failing export renders first.

 @internal
 */
export {
  initPages,
  switchToPage,
} from './client/pages.ts';

/**
 Toolbar handler wiring, exported so the failure tests exercise the export button's
 catch path and the upload change handler.

 @internal
 */
export { setupToolbarHandlers, } from './client/toolbar-handlers.ts';

/**
 Sets the text layer used by text clearing, so an upload failure test can assert
 existing annotations are not discarded.

 @internal
 */
export { setTextLayer, } from './client/text.ts';

/**
 Pointer handlers exported so tests can drive click-only gestures and observe
 incremental stroke styling.

 @internal
 */
export { setupPointerHandlers, } from './client/pointer-handlers.ts';

/**
 Zoom pointer handlers exported so tests can switch tools mid-gesture and
 observe timer and pan cleanup.

 @internal
 */
export { setupZoomPointerHandlers, } from './client/pointer-handlers-zoom.ts';

/**
 Zoom state getters and reset exported so zoom gesture tests arrange and read
 scale and pan offsets.

 @internal
 */
export {
  getPanX,
  getPanY,
  getScale,
  resetZoom,
} from './client/zoom.ts';

/**
 Background insertion, exported so tests can check uploaded SVG markup is
 sanitized before it reaches the overlay.

 @internal
 */
export { setSvgBackground, } from './client/background.ts';

/**
 Page rendering, exported so tests can cover the script-data JSON escaping that
 embeds background markup inside the generated document.

 @internal
 */
export { renderPage, } from './page.ts';

/**
 Embedded page-backgrounds JSON parsing, exported so tests can pin its element
 validation.

 @internal
 */
export { parsePageBackgrounds, } from './client/page-backgrounds.ts';

/**
 Live canvas sizing, exported so tests can pin device-pixel backing stores and
 CSS-space coordinates across DPR changes and resizes.

 @internal
 */
export {
  applyLiveCanvasSize,
  watchLiveDevicePixelRatio,
} from './client/live-canvas.ts';

/**
 Zoom toast stylesheet, exported so tests can check its reduced-motion rule.

 @internal
 */
export { renderToastStyles, } from './styles-toast.ts';
