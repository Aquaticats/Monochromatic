/**
 Loads the PDF exporter bundle on the first PDF export, so the page does not parse or run its PDF writer while a
 person only opens the page and draws on it.
 */

import { PDF_EXPORTER_SOURCE_ELEMENT_ID, } from '../pdf-exporter-source-element-id.ts';
import type { ExportDeps, } from './export.ts';

/**
 Shape of the module exported by the lazily loaded PDF exporter bundle.
 */
type PdfExporterModule = {
  readonly exportAsPdf: (deps: ExportDeps,) => Promise<void>;
};

/**
 Promises of the PDF exporter module, holding at most one entry once a first export started.
 */
const pdfExporterReadies: Promise<PdfExporterModule>[] = [];

/**
 Reads the embedded PDF exporter source text from its JSON script element.

 @returns bundled PDF exporter JavaScript source

 @throws Error when the page lacks the source element or it does not hold a JSON string
 */
function readPdfExporterSource(): string {
  /**
   Script element carrying the inert PDF exporter source.
   */
  const element = document.getElementById(PDF_EXPORTER_SOURCE_ELEMENT_ID,);
  if (!(element instanceof HTMLScriptElement))
    throw new Error(`the page has no script element with id ${PDF_EXPORTER_SOURCE_ELEMENT_ID}`,);
  /**
   Text of the data script element, absent only when the element holds no child text.
   */
  const { textContent, } = element;
  if (textContent === null)
    throw new Error('the PDF exporter source script has no text',);
  /**
   Parsed JSON value, expected to be the source string.
   */
  const source: unknown = JSON.parse(textContent,);
  if ((typeof source) !== 'string')
    throw new Error('the PDF exporter source script does not hold a JSON string',);
  return source;
}

/**
 Checks whether a dynamically loaded module has the PDF exporter function.

 @param value - value resolved by the dynamic import

 @returns `true` when value exports a callable `exportAsPdf`
 */
function isPdfExporterModule(value: unknown,): value is PdfExporterModule {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if (!('exportAsPdf' in value))
    return false;
  return (typeof value.exportAsPdf) === 'function';
}

/**
 Imports one blob URL as a module and checks that it exports the PDF exporter, revoking the URL afterwards.

 @param url - blob URL holding the bundled PDF exporter source

 @returns the checked PDF exporter module

 @throws Error when the loaded module does not export `exportAsPdf`
 */
async function importCheckedPdfExporter(url: string,): Promise<PdfExporterModule> {
  try {
    /**
     Value the blob module resolved to.
     */
    const loaded: unknown = await import(url,);
    if (!isPdfExporterModule(loaded,))
      throw new Error('the loaded PDF exporter module does not export exportAsPdf',);
    return loaded;
  }
  finally {
    URL.revokeObjectURL(url,);
  }
}

/**
 Returns the PDF exporter module, importing the embedded source on first use and sharing that one promise with
 later callers.

 @returns the PDF exporter module

 @throws Error when the embedded source cannot become a module exposing `exportAsPdf`
 */
async function loadPdfExporter(): Promise<PdfExporterModule> {
  /**
   First entry of the shared promise list, when a first load already started.
   */
  const [existing,] = pdfExporterReadies;
  if (existing !== undefined)
    return existing;
  /**
   Blob holding the bundled PDF exporter source.
   */
  const blob = new Blob(
    [readPdfExporterSource(),],
    { type: 'text/javascript', },
  );
  /**
   Blob URL the dynamic import reads the module from.
   */
  const url = URL.createObjectURL(blob,);
  /**
   Shared promise of the checked exporter module.
   */
  const ready: Promise<PdfExporterModule> = importCheckedPdfExporter(url,);
  pdfExporterReadies.push(ready,);
  try {
    return await ready;
  }
  catch (error) {
    pdfExporterReadies.length = 0;
    throw error;
  }
}

/**
 Exports the pages as a PDF after loading the PDF exporter bundle on first use.

 @param deps - shared export dependencies

 @throws Error when the embedded PDF exporter source cannot be loaded

 @example
 ```ts
 await exportAsPdfWhenAsked(deps,);
 ```
 */
export async function exportAsPdfWhenAsked(deps: ExportDeps,): Promise<void> {
  /**
   PDF exporter module loaded on demand.
   */
  const exporter = await loadPdfExporter();
  await exporter.exportAsPdf(deps,);
}
