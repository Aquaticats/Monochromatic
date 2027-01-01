/**
 Regression coverage for issue 4028: `isExportFormat` used the `in` operator,
 so inherited property names such as `toString`, `constructor`, and `__proto__`
 passed the guard and fell through to the SVG export branch.
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { setupToolbarHandlers, } from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Inherited property names that are not export formats but answer true to the
 `in` operator on a plain object.
 */
const INHERITED_OBJECT_KEYS: readonly string[] = [
  'toString',
  'constructor',
  '__proto__',
  'hasOwnProperty',
];

/**
 Canvas width in CSS pixels used by the fake layout.
 */
const PAGE_WIDTH_PX = 816;

/**
 Canvas height in CSS pixels used by the fake layout.
 */
const PAGE_HEIGHT_PX = 1_056;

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
 Wires the toolbar handlers around fake elements and selects an export format.

 @param options - export format value placed on the fake select

 @returns fake export target, alert element, and button
 */
function setupExportControl({
  format,
}: {
  readonly format: string;
},): {
  readonly exportBtn: FakeElement;
  readonly exportError: FakeElement;
} {
  const exportBtn = createFakeElement();
  const exportError = createFakeElement();
  const formatSelect = createFakeElement();
  formatSelect.value = format;

  setupToolbarHandlers({
    colorPicker: createFakeElement() as unknown as HTMLInputElement,
    sizeSlider: createFakeElement() as unknown as HTMLInputElement,
    clearBtn: createFakeElement() as unknown as HTMLButtonElement,
    exportBtn: exportBtn as unknown as HTMLButtonElement,
    formatSelect: formatSelect as unknown as HTMLSelectElement,
    uploadBtn: createFakeElement() as unknown as HTMLButtonElement,
    uploadInput: createFakeElement() as unknown as HTMLInputElement,
    page: createFakeElement() as unknown as HTMLDivElement,
    svgOverlay: createFakeElement() as unknown as HTMLDivElement,
    drawCanvas: createFakeElement() as unknown as HTMLCanvasElement,
    textLayer: createFakeElement() as unknown as HTMLDivElement,
    ctx: {} as unknown as CanvasRenderingContext2D,
    getCanvasSize: function getCanvasSize() {
      return {
        cw: PAGE_WIDTH_PX,
        ch: PAGE_HEIGHT_PX,
      };
    },
    sizeCanvas: function sizeCanvas(): void {},
    pushSnapshot: function pushSnapshot(): void {},
    exportError: exportError as unknown as HTMLDivElement,
  },);

  return {
    exportBtn,
    exportError,
  };
}

/**
 Dispatches the export button's click listener and waits for queued microtasks.

 @param exportBtn - fake button carrying the retained click listener

 @returns promise settling after the handler's async work has run
 */
async function dispatchExportClick(exportBtn: FakeElement,): Promise<void> {
  const listeners = exportBtn.listeners.get('click',)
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
  name: 'toolbar export format guard',
  concurrency: 1,
  children: INHERITED_OBJECT_KEYS.map(function inheritedKeyCase(key,) {
    return it({
      name: `ignores inherited object key ${key} as an export format`,
      fn: async () => {
        const control = setupExportControl({
          format: key,
        },);

        await dispatchExportClick(control.exportBtn,);

        expect(control.exportError.hidden,).toBe(true,);
        expect(control.exportError.textContent,).toBe('',);
      },
    },);
  },),
});
