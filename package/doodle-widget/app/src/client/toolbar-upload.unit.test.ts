/**
 Failure and re-selection controls for the toolbar's background upload handler.

 A background is cleaned before it is shown, and a failed file read or cleaning
 step must leave the drawing, its pixels and the previous background untouched,
 report the original error to the person, and not escape as an unhandled
 rejection. Every selection must clear the file input value so the same filename
 can be chosen again.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getStrokes,
  setStrokes,
  setTextLayer,
  setupToolbarHandlers,
  type StrokeData,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Canvas width in CSS pixels used by the fake layout and context.
 */
const PAGE_WIDTH_PX = 816;

/**
 Canvas height in CSS pixels used by the fake layout and context.
 */
const PAGE_HEIGHT_PX = 1_056;

/**
 Two-point stroke that a failed upload must keep in drawing state.
 */
const EXISTING_STROKE: StrokeData = {
  points: [
    [0.25, 0.25,],
    [0.75, 0.75,],
  ],
  color: '#123456',
  width: 10,
};

/**
 Raw SVG markup returned by a successful upload fixture.
 */
const UPLOADED_SVG = '<svg id="uploaded"><path d="M0 0"></path></svg>';

/**
 Cleaned markup the fake sanitizer serializes, distinct from the raw upload so
 the control proves cleaning ran before the background was shown.
 */
const CLEANED_SVG = '<svg id="cleaned"><path d="M0 0"></path></svg>';

/**
 Previous background markup that a failed cleaning must leave in the overlay.
 */
const INITIAL_BACKGROUND_SVG = '<svg id="original"><rect width="1" height="1"></rect></svg>';

/**
 Filename stored on the fake file input before a selection.
 */
const SAME_FILE_NAME = 'background.svg';

/**
 Error text a failed upload fixture rejects with.
 */
const PLANTED_READ_FAILURE = 'planted upload read failure';

/**
 Error text a cleaning fixture throws with.
 */
const PLANTED_CLEAN_FAILURE = 'planted background cleaning failure';

/**
 Prefix the toolbar would show before an upload failure's original text.
 */
const UPLOAD_ERROR_PREFIX = 'Upload failed: ';

//endregion Fixtures

//region Stand-ins

/**
 Listener signature recorded by the fake event targets.
 */
type FakeListener = (event?: unknown) => unknown;

/**
 Minimal element stand-in for the toolbar event targets.
 */
type FakeElement = {
  innerHTML: string;
  value: string;
  hidden: boolean;
  textContent: string;
  readonly listeners: Map<string, FakeListener[]>;
  addEventListener: (type: string, listener: FakeListener) => void;
  click: () => void;
};

/**
 File input stand-in carrying the current value and selected files.
 */
type FakeFileInput = FakeElement & {
  files: { readonly item: (index: number,) => FakeFile; };
};

/**
 Uploaded file stand-in exposing only the text read the handler calls.
 */
type FakeFile = {
  text: () => Promise<string>;
};

/**
 Text layer stand-in recording every clear operation.
 */
type FakeTextLayer = {
  replaceChildrenCalls: number;
  querySelectorAll: (selector: string,) => readonly unknown[];
  replaceChildren: () => void;
};

/**
 Canvas context stand-in recording the clear calls the handler triggers.
 */
type FakeCanvasContext = {
  readonly clearRectCalls: readonly unknown[];
  clearRect: (x: number, y: number, width: number, height: number,) => void;
};

/**
 Minimal parsed SVG node stand-in for the sanitizer walk.
 */
type FakeSvgNode = {
  localName: string;
  readonly attributes: readonly unknown[];
  querySelectorAll: (selector: string,) => readonly FakeSvgNode[];
  remove: () => void;
  removeAttribute: (name: string,) => void;
};

//endregion Stand-ins

//region Helpers

/**
 Creates an element stand-in with listener capture and a no-op click.

 @returns element stand-in for the toolbar deps
 */
function createFakeElement(): FakeElement {
  const listeners = new Map<string, FakeListener[]>();
  return {
    innerHTML: '',
    value: '',
    hidden: true,
    textContent: '',
    listeners,
    addEventListener: function addEventListener(
      type: string,
      listener: FakeListener,
    ): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push(listener,);
      listeners.set(
        type,
        existing,
      );
    },
    click: function click(): void {},
  };
}

/**
 Creates a file input stand-in holding the given selected file.

 @param options - file offered by the input's file list

 @returns file input stand-in
 */
function createFakeFileInput({
  file,
}: {
  readonly file: FakeFile;
},): FakeFileInput {
  return {
    ...createFakeElement(),
    files: {
      item: function item(_index: number,): FakeFile {
        return file;
      },
    },
  };
}

/**
 Creates a file stand-in with the given text read.

 @param options - text resolution or rejection for the read

 @returns file stand-in
 */
function createFakeFile({
  read,
}: {
  readonly read: () => Promise<string>;
},): FakeFile {
  return {
    text: read,
  };
}

/**
 Creates a text layer stand-in that counts every clear.

 @returns text layer stand-in
 */
function createFakeTextLayer(): FakeTextLayer {
  const layer: FakeTextLayer = {
    replaceChildrenCalls: 0,
    querySelectorAll: function querySelectorAll(_selector: string,) {
      return [];
    },
    replaceChildren: function replaceChildren(): void {
      layer.replaceChildrenCalls += 1;
    },
  };
  return layer;
}

/**
 Creates a canvas context stand-in recording every clear call.

 @param calls - list collecting clearRect arguments

 @returns context stand-in
 */
function createFakeCanvasContext({
  calls,
}: {
  readonly calls: unknown[];
},): FakeCanvasContext {
  return {
    clearRectCalls: calls,
    clearRect: function clearRect(
      x: number,
      y: number,
      width: number,
      height: number,
    ): void {
      calls.push([
        x,
        y,
        width,
        height,
      ],);
    },
  };
}

/**
 Builds the minimal parsed SVG root the sanitizer walks.

 @returns fake SVG root node with no attributes or children
 */
function createFakeSvgRoot(): FakeSvgNode {
  return {
    localName: 'svg',
    attributes: [],
    querySelectorAll: function querySelectorAll(_selector: string,) {
      return [];
    },
    remove: function remove(): void {},
    removeAttribute: function removeAttribute(_name: string,): void {},
  };
}

/**
 Installs fake DOMParser and XMLSerializer globals around one control.

 @param options - serializer output or failure and call counter

 @returns disposable restoring the previous globals, carrying the parse count
 */
function installFakeDom({
  serialize,
  parseCalls,
}: {
  readonly serialize: () => string;
  readonly parseCalls: { count: number; };
},): Disposable {
  const parserDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'DOMParser',);
  const serializerDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'XMLSerializer',);
  function FakeDOMParser(this: { parseFromString: (markup: string, mimeType: string,) => unknown; },) {
    this.parseFromString = function parseFromString(_markup: string, mimeType: string,) {
      if (mimeType !== 'image/svg+xml')
        throw new Error(`unexpected MIME type ${mimeType}`,);
      parseCalls.count += 1;
      return { documentElement: createFakeSvgRoot(), };
    };
  }
  function FakeXMLSerializer(this: { serializeToString: (node: FakeSvgNode,) => string; },) {
    this.serializeToString = function serializeToString(_node: FakeSvgNode,): string {
      return serialize();
    };
  }
  Object.defineProperty(globalThis, 'DOMParser', {
    configurable: true,
    writable: true,
    value: FakeDOMParser,
  },);
  Object.defineProperty(globalThis, 'XMLSerializer', {
    configurable: true,
    writable: true,
    value: FakeXMLSerializer,
  },);
  return {
    [Symbol.dispose](): void {
      if (parserDescriptor === undefined)
        Reflect.deleteProperty(globalThis, 'DOMParser',);
      else
        Object.defineProperty(globalThis, 'DOMParser', parserDescriptor,);
      if (serializerDescriptor === undefined)
        Reflect.deleteProperty(globalThis, 'XMLSerializer',);
      else
        Object.defineProperty(globalThis, 'XMLSerializer', serializerDescriptor,);
    },
  };
}

/**
 Captures any unhandled rejection during a control so it reports instead of killing the run.

 @returns disposable exposing captured rejection reasons
 */
function captureUnhandledRejections(): Disposable & {
  readonly reasons: unknown[];
} {
  const reasons: unknown[] = [];
  function record(reason: unknown,): void {
    reasons.push(reason,);
  }
  process.on(
    'unhandledRejection',
    record,
  );
  return {
    reasons,
    [Symbol.dispose](): void {
      process.off(
        'unhandledRejection',
        record,
      );
    },
  };
}

/**
 Wires the toolbar handlers around the fake upload input and records its effects.

 @param options - file offered by the upload input

 @returns stand-ins and recorded calls for the control
 */
function setupUploadControl({
  file,
}: {
  readonly file: FakeFile;
},): {
  readonly uploadInput: FakeFileInput;
  readonly overlay: FakeElement;
  readonly exportError: FakeElement;
  readonly clearRectCalls: unknown[];
  readonly sizeCanvasMeter: { calls: number; };
  readonly snapshotMeter: { calls: number; };
  readonly textLayer: FakeTextLayer;
} {
  const uploadInput = createFakeFileInput({ file, },);
  const overlay = createFakeElement();
  const exportError = createFakeElement();
  const clearRectCalls: unknown[] = [];
  const sizeCanvasMeter = { calls: 0, };
  const snapshotMeter = { calls: 0, };
  const textLayer = createFakeTextLayer();
  setTextLayer(textLayer as unknown as HTMLDivElement,);

  setupToolbarHandlers({
    colorPicker: createFakeElement() as unknown as HTMLInputElement,
    sizeSlider: createFakeElement() as unknown as HTMLInputElement,
    clearBtn: createFakeElement() as unknown as HTMLButtonElement,
    exportBtn: createFakeElement() as unknown as HTMLButtonElement,
    formatSelect: createFakeElement() as unknown as HTMLSelectElement,
    uploadBtn: createFakeElement() as unknown as HTMLButtonElement,
    uploadInput: uploadInput as unknown as HTMLInputElement,
    page: createFakeElement() as unknown as HTMLDivElement,
    svgOverlay: overlay as unknown as HTMLDivElement,
    drawCanvas: createFakeElement() as unknown as HTMLCanvasElement,
    textLayer: textLayer as unknown as HTMLDivElement,
    ctx: createFakeCanvasContext({ calls: clearRectCalls, },) as unknown as CanvasRenderingContext2D,
    getCanvasSize: function getCanvasSize() {
      return {
        cw: PAGE_WIDTH_PX,
        ch: PAGE_HEIGHT_PX,
      };
    },
    sizeCanvas: function sizeCanvas(): void {
      sizeCanvasMeter.calls += 1;
    },
    pushSnapshot: function pushSnapshot(): void {
      snapshotMeter.calls += 1;
    },
    exportError: exportError as unknown as HTMLDivElement,
  },);

  return {
    uploadInput,
    overlay,
    exportError,
    clearRectCalls,
    sizeCanvasMeter,
    snapshotMeter,
    textLayer,
  };
}

/**
 Dispatches the upload input's change listener and waits for queued microtasks.

 @param uploadInput - fake input carrying the retained listener

 @returns promise settling after the handler's async work has run
 */
async function dispatchFileChange(uploadInput: FakeFileInput,): Promise<void> {
  const listeners = uploadInput.listeners.get('change',)
    ?? [];
  await Promise.all(
    listeners.map(async function callListener(listener,) {
      await listener();
    },),
  );
  await delay(0,);
}

//endregion Helpers

await describe({
  name: 'background upload handler',
  // Stroke state, text layer binding and process rejection listeners are shared.
  concurrency: 1,
  children: [
    it({
      name: 'keeps strokes and pixels and reports a failed file read',
      fn: async function keepDrawingOnFailedUpload() {
        setStrokes([EXISTING_STROKE,],);
        using rejections = captureUnhandledRejections();
        const control = setupUploadControl({
          file: createFakeFile({
            read: async function rejectRead(): Promise<string> {
              throw new Error(PLANTED_READ_FAILURE,);
            },
          },),
        },);

        await dispatchFileChange(control.uploadInput,);

        expect(getStrokes(),).toEqual([EXISTING_STROKE,],);
        expect(control.textLayer.replaceChildrenCalls,).toBe(0,);
        expect(control.clearRectCalls,).toHaveLength(0,);
        expect(control.exportError.hidden,).toBe(false,);
        expect(control.exportError.textContent,).toContain(UPLOAD_ERROR_PREFIX,);
        expect(control.exportError.textContent,).toContain(PLANTED_READ_FAILURE,);
        expect(rejections.reasons,).toHaveLength(0,);
      },
    },),

    it({
      name: 'cleans and replaces the background when the file read succeeds',
      fn: async function applySuccessfulUpload() {
        setStrokes([EXISTING_STROKE,],);
        const parseCalls = { count: 0, };
        using _dom = installFakeDom({
          serialize: function serializeCleaned(): string {
            return CLEANED_SVG;
          },
          parseCalls,
        },);
        const control = setupUploadControl({
          file: createFakeFile({
            read: async function readSvg(): Promise<string> {
              return UPLOADED_SVG;
            },
          },),
        },);

        await dispatchFileChange(control.uploadInput,);

        expect(parseCalls.count,).toBe(1,);
        expect(getStrokes(),).toHaveLength(0,);
        expect(control.overlay.innerHTML,).toBe(CLEANED_SVG,);
        expect(control.sizeCanvasMeter.calls,).toBe(1,);
        expect(control.snapshotMeter.calls,).toBe(1,);
      },
    },),

    it({
      name: 'keeps the drawing and background and reports a file that fails in cleaning',
      fn: async function keepDrawingOnFailedCleaning() {
        setStrokes([EXISTING_STROKE,],);
        using rejections = captureUnhandledRejections();
        const parseCalls = { count: 0, };
        using _dom = installFakeDom({
          serialize: function rejectSerialize(): string {
            throw new Error(PLANTED_CLEAN_FAILURE,);
          },
          parseCalls,
        },);
        const control = setupUploadControl({
          file: createFakeFile({
            read: async function readSvg(): Promise<string> {
              return UPLOADED_SVG;
            },
          },),
        },);
        control.overlay.innerHTML = INITIAL_BACKGROUND_SVG;

        await dispatchFileChange(control.uploadInput,);

        expect(parseCalls.count,).toBe(1,);
        expect(getStrokes(),).toEqual([EXISTING_STROKE,],);
        expect(control.textLayer.replaceChildrenCalls,).toBe(0,);
        expect(control.overlay.innerHTML,).toBe(INITIAL_BACKGROUND_SVG,);
        expect(control.clearRectCalls,).toHaveLength(0,);
        expect(control.exportError.hidden,).toBe(false,);
        expect(control.exportError.textContent,).toContain(UPLOAD_ERROR_PREFIX,);
        expect(control.exportError.textContent,).toContain(PLANTED_CLEAN_FAILURE,);
        expect(rejections.reasons,).toHaveLength(0,);
      },
    },),

    it({
      name: 'resets the file input value after a file is selected',
      fn: async function resetFileInputValue() {
        const parseCalls = { count: 0, };
        using _dom = installFakeDom({
          serialize: function serializeCleaned(): string {
            return CLEANED_SVG;
          },
          parseCalls,
        },);
        const control = setupUploadControl({
          file: createFakeFile({
            read: async function readSvg(): Promise<string> {
              return UPLOADED_SVG;
            },
          },),
        },);
        control.uploadInput.value = SAME_FILE_NAME;

        await dispatchFileChange(control.uploadInput,);

        expect(control.uploadInput.value,).toBe('',);
      },
    },),
  ],
},);
