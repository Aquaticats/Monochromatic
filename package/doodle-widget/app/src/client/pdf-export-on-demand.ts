/**
 Loads the PDF writer library on the first PDF export, so the page does not parse or run it while a person only
 opens the page and draws on it.
 */

import { PDF_EXPORTER_SOURCE_ELEMENT_ID, } from '../pdf-exporter-source-element-id.ts';
import type { ExportDeps, } from './export.ts';
import {
  exportPagesAsPdf,
  type JsPdfConstructor,
} from './export-pdf-pages.ts';

/**
 Shape of the module exported by the lazily loaded PDF writer bundle.
 */
type JsPdfModule = {
  readonly jsPDF: JsPdfConstructor;
};

/**
 Promises of the PDF writer module, holding at most one entry once a first export started.
 */
const pdfWriterReadies: Promise<JsPdfModule>[] = [];

/**
 Reads the embedded PDF writer source text from its JSON script element.

 @returns bundled PDF writer JavaScript source

 @throws Error when the page lacks the source element or it does not hold a JSON string
 */
function readPdfWriterSource(): string {
  /**
   Script element carrying the inert PDF writer source.
   */
  const element = document.querySelector<HTMLScriptElement>(`#${PDF_EXPORTER_SOURCE_ELEMENT_ID}`,);
  if (!(element instanceof HTMLScriptElement))
    throw new Error(`the page has no script element with id ${PDF_EXPORTER_SOURCE_ELEMENT_ID}`,);
  /**
   Text of the data script element, absent only when the element holds no child text.
   */
  const { textContent, } = element;
  if (textContent === null)
    throw new Error('the PDF writer source script has no text',);
  /**
   Parsed JSON value, expected to be the source string.
   */
  const source: unknown = JSON.parse(textContent,);
  if ((typeof source) !== 'string')
    throw new Error('the PDF writer source script does not hold a JSON string',);
  return source;
}

/**
 Checks whether a dynamically loaded module has the PDF writer constructor.

 @param value - value resolved by the dynamic import

 @returns `true` when value exports a callable `jsPDF`
 */
function isJsPdfModule(value: unknown,): value is JsPdfModule {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if (!('jsPDF' in value))
    return false;
  return (typeof value.jsPDF) === 'function';
}

/**
 Revokes one blob URL when the using scope ends.

 @param url - blob URL to revoke

 @returns disposable revoking the URL
 */
function revokeObjectUrlAtScopeEnd(url: string,): Disposable {
  return {
    [Symbol.dispose](): void {
      URL.revokeObjectURL(url,);
    },
  };
}

/**
 Imports one blob URL as a module and checks that it exports the PDF writer, revoking the URL afterwards.

 @param url - blob URL holding the bundled PDF writer source

 @returns the checked PDF writer module

 @throws Error when the loaded module does not export `jsPDF`
 */
async function importCheckedPdfWriter(url: string,): Promise<JsPdfModule> {
  /**
   Disposable that revokes the blob URL when this import scope ends.
   */
  using revokeUrlAtScopeEnd = revokeObjectUrlAtScopeEnd(url,);
  /**
   Value the blob module resolved to.
   */
  const loaded: unknown = await import(url,);
  if (!isJsPdfModule(loaded,))
    throw new Error('the loaded PDF writer module does not export jsPDF',);
  return loaded;
}

/**
 Imports the PDF writer package directly for Node callers and unit tests, which have no browser page script element.

 @returns the PDF writer module

 @throws Error when the package does not export `jsPDF`
 */
async function importPdfWriterForNode(): Promise<JsPdfModule> {
  /**
   Value the package import resolved to.
   */
  const loaded: unknown = await import('jspdf',);
  if (!isJsPdfModule(loaded,))
    throw new Error('the imported PDF writer package does not export jsPDF',);
  return loaded;
}

/**
 Returns the PDF writer module, importing the embedded source on first use and sharing that one promise with later
 callers.

 @returns the PDF writer module

 @throws Error when the embedded source cannot become a module exposing `jsPDF`
 */
async function loadPdfWriter(): Promise<JsPdfModule> {
  /**
   First entry of the shared promise list, when a first load already started.
   */
  const [existing,] = pdfWriterReadies;
  if (existing !== undefined)
    return existing;
  if ((typeof HTMLScriptElement) === 'undefined')
    return importPdfWriterForNode();
  /**
   Blob holding the bundled PDF writer source.
   */
  const blob = new Blob(
    [readPdfWriterSource(),],
    { type: 'text/javascript', },
  );
  /**
   Blob URL the dynamic import reads the module from.
   */
  const url = URL.createObjectURL(blob,);
  /**
   Shared promise of the checked PDF writer module.
   */
  const ready: Promise<JsPdfModule> = importCheckedPdfWriter(url,);
  pdfWriterReadies.push(ready,);
  try {
    return await ready;
  }
  catch (error) {
    pdfWriterReadies.length = 0;
    throw error;
  }
}

/**
 Exports the pages as a PDF after loading the PDF writer library on first use.

 @param deps - shared export dependencies

 @throws Error when the embedded PDF writer source cannot be loaded

 @example
 ```ts
 await exportAsPdfWhenAsked(deps,);
 ```
 */
export async function exportAsPdfWhenAsked(deps: ExportDeps,): Promise<void> {
  /**
   PDF writer module loaded on demand.
   */
  const writer = await loadPdfWriter();
  await exportPagesAsPdf({
    deps,
    JsPdfConstructor: writer.jsPDF,
  },);
}
