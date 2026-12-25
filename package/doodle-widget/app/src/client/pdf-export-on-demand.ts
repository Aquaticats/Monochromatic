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
  const element = document.getElementById(PDF_EXPORTER_SOURCE_ELEMENT_ID,);
  if (!(element instanceof HTMLScriptElement))
    throw new Error(`the page has no script element with id ${PDF_EXPORTER_SOURCE_ELEMENT_ID}`,);
  const { textContent, } = element;
  if (textContent === null)
    throw new Error('the PDF exporter source script has no text',);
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
 Imports the embedded PDF exporter bundle as a blob module and checks its export.

 @returns the PDF exporter module

 @throws Error when the embedded source cannot become a module exposing `exportAsPdf`
 */
async function loadPdfExporter(): Promise<PdfExporterModule> {
  const [existing,] = pdfExporterReadies;
  if (existing !== undefined)
    return existing;
  const blob = new Blob(
    [readPdfExporterSource(),],
    { type: 'text/javascript', },
  );
  const url = URL.createObjectURL(blob,);
  const ready: Promise<PdfExporterModule> = import(url,)
    .then(function validateLoadedModule(module: unknown,): PdfExporterModule {
      URL.revokeObjectURL(url,);
      if (!isPdfExporterModule(module,))
        throw new Error('the loaded PDF exporter module does not export exportAsPdf',);
      return module;
    },);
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

 @returns nothing; the PDF file download starts when it resolves

 @throws Error when the embedded PDF exporter source cannot be loaded
 */
export async function exportAsPdfWhenAsked(deps: ExportDeps,): Promise<void> {
  const exporter = await loadPdfExporter();
  await exporter.exportAsPdf(deps,);
}
