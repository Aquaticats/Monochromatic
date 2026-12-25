/**
 Entry point of the separately bundled PDF exporter, which the built page carries as inert text and loads on the
 first PDF export so opening and drawing on the page does not parse or run the PDF writer.
 */
export { exportAsPdf, } from './export-pdf.ts';
