/**
 PDF export for the doodle widget, using the statically imported PDF writer for Node callers and unit tests.
 
 The built page loads its PDF writer on first export instead, through {@link import('./pdf-export-on-demand.ts').exportAsPdfWhenAsked}.
 */

import { jsPDF, } from 'jspdf';

import {
  exportPagesAsPdf,
} from './export-pdf-pages.ts';
import type { ExportDeps, } from './export.ts';

/**
 Exports all pages as a multi-page PDF file.
 
 Pages are gathered with {@link import('./export-pdf-pages.ts').exportPagesAsPdf}, which renders strokes beneath SVG
 linework and overlays text annotations as selectable PDF text.
 
 @param deps - shared export dependencies
 
 @example
 ```ts
 await exportAsPdf({ container, overlay, drawCanvas, textLayer });
 ```
 */
export async function exportAsPdf(deps: ExportDeps,): Promise<void> {
  await exportPagesAsPdf({
    deps,
    JsPdfConstructor: jsPDF,
  },);
}
