/**
 Controls for zoom gestures interrupted by a tool switch.

 A long-press armed in zoom must not zoom the page after another tool is
 selected. Releasing the pointer in the other tool must still clear the armed
 timer and end the pan gesture, so a later zoom hover cannot pan from stale
 gesture-start coordinates.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getPanX,
  getPanY,
  getScale,
  resetZoom,
  setupZoomPointerHandlers,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Canvas width in CSS pixels used by the fake layout.
 */
const CANVAS_WIDTH_PX = 800;

/**
 Canvas height in CSS pixels used by the fake layout.
 */
const CANVAS_HEIGHT_PX = 600;

/**
 Pointer identifier used by every synthetic pointer event.
 */
const POINTER_ID = 1;

/**
 Long-press duration in milliseconds matching the handler's own timer.
 */
const LONG_PRESS_MS = 500;

/**
 Point where the first tap zooms the widget in from 1x.
 */
const ZOOM_POINT_X_PX = 400;

/**
 Vertical coordinate of the first tap's zoom point.
 */
const ZOOM_POINT_Y_PX = 300;

/**
 Point where the interrupted gesture starts.
 */
const GESTURE_START_X_PX = 100;

/**
 Vertical coordinate where the interrupted gesture starts.
 */
const GESTURE_START_Y_PX = 100;

/**
 Far hover point whose displacement exceeds the drag threshold.
 */
const HOVER_X_PX = 500;

/**
 Vertical coordinate of the far hover point.
 */
const HOVER_Y_PX = 500;

/**
 Tool mode used by every zoom gesture control.
 */
type ToolMode = 'draw' | 'erase' | 'text' | 'zoom';

//endregion Fixtures

//region Stand-ins

/**
 Listener signature recorded by the fake canvas and document.
 */
type FakeListener = (event?: unknown) => unknown;

/**
 Canvas stand-in exposing retained listeners and pointer capture calls.
 */
type FakeCanvas = {
  readonly listeners: Map<string, FakeListener[]>;
  readonly style: { cursor: string; };
  addEventListener: (type: string, listener: FakeListener) => void;
  setPointerCapture: (pointerId: number,) => void;
};

/**
 Page stand-in providing the container rectangle zoom math reads.
 */
type FakePage = {
  getBoundingClientRect: () => {
    readonly left: number;
    readonly top: number;
    readonly width: number;
    readonly height: number;
  };
};

/**
 Zoom layer stand-in recording transform changes.
 */
type FakeZoomLayer = {
  readonly style: {
    transform: string;
    transformOrigin: string;
  };
};

/**
 Shared module-level tool mode stand-in so a control can switch it mid-gesture.
 */
type MutableMode = {
  value: ToolMode;
};

//endregion Stand-ins

//region Helpers

/**
 Installs one global value, returning a disposable that restores or removes it.

 @param options - global name and stand-in value to install

 @returns disposable restoring the previous property state
 */
function installGlobal({
  name,
  value,
}: {
  readonly name: string;
  readonly value: unknown;
},): Disposable {
  const original = Object.getOwnPropertyDescriptor(
    globalThis,
    name,
  );
  Object.defineProperty(
    globalThis,
    name,
    {
      configurable: true,
      writable: true,
      value,
    },
  );
  return {
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(
          globalThis,
          name,
        );
      else
        Object.defineProperty(
          globalThis,
          name,
          original,
        );
    },
  };
}

/**
 Creates a canvas stand-in that records listeners.

 @returns canvas stand-in
 */
function createFakeCanvas(): FakeCanvas {
  const listeners = new Map<string, FakeListener[]>();
  return {
    listeners,
    style: { cursor: '', },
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
    setPointerCapture: function setPointerCapture(_pointerId: number,): void {},
  };
}

/**
 Creates a page stand-in reporting the fake container rectangle.

 @returns page stand-in
 */
function createFakePage(): FakePage {
  return {
    getBoundingClientRect: function getBoundingClientRect() {
      return {
        left: 0,
        top: 0,
        width: CANVAS_WIDTH_PX,
        height: CANVAS_HEIGHT_PX,
      };
    },
  };
}

/**
 Creates a zoom layer stand-in with empty styles.

 @returns zoom layer stand-in
 */
function createFakeZoomLayer(): FakeZoomLayer {
  return {
    style: {
      transform: '',
      transformOrigin: '',
    },
  };
}

/**
 Builds a synthetic pointer event with the given client position.

 @param options - pointer coordinates in client space

 @returns pointer event stand-in
 */
function createPointerEvent({
  clientX,
  clientY,
}: {
  readonly clientX: number;
  readonly clientY: number;
},): PointerEvent {
  return {
    pointerId: POINTER_ID,
    clientX,
    clientY,
    shiftKey: false,
    preventDefault: function preventDefault(): void {},
  } as unknown as PointerEvent;
}

/**
 Dispatches one event to every listener the fake canvas retained for its type.

 @param options - canvas, event type and event object

 @returns promise settling after every listener has run
 */
async function dispatchCanvasEvent({
  canvas,
  type,
  event,
}: {
  readonly canvas: FakeCanvas;
  readonly type: string;
  readonly event: PointerEvent;
},): Promise<void> {
  const listeners = canvas.listeners.get(type,)
    ?? [];
  await Promise.all(
    listeners.map(async function callListener(listener,) {
      await listener(event);
    },),
  );
}

/**
 Wires the zoom handlers around fake canvas, page and zoom-layer stand-ins.

 @returns stand-ins and mutable mode for the control
 */
function setupZoomControl(): {
  readonly canvas: FakeCanvas;
  readonly zoomLayer: FakeZoomLayer;
  readonly mode: MutableMode;
} {
  const canvas = createFakeCanvas();
  const page = createFakePage();
  const zoomLayer = createFakeZoomLayer();
  const mode: MutableMode = { value: 'zoom', };
  setupZoomPointerHandlers({
    canvas: canvas as unknown as HTMLCanvasElement,
    ctx: {} as CanvasRenderingContext2D,
    getToolMode: function getToolMode() {
      return mode.value;
    },
    getCanvasSize: function getCanvasSize() {
      return {
        cw: CANVAS_WIDTH_PX,
        ch: CANVAS_HEIGHT_PX,
      };
    },
    textLayer: {} as HTMLDivElement,
    pushSnapshot: function pushSnapshot(): void {},
    page: page as unknown as HTMLDivElement,
    zoomLayer: zoomLayer as unknown as HTMLDivElement,
  },);
  return {
    canvas,
    zoomLayer,
    mode,
  };
}

/**
 Taps the zoom tool once so the scale moves from 1x to 2x.

 @param canvas - fake canvas carrying the zoom listeners

 @returns promise settling after both pointer events
 */
async function zoomInByTap(canvas: FakeCanvas,): Promise<void> {
  const point = createPointerEvent({
    clientX: ZOOM_POINT_X_PX,
    clientY: ZOOM_POINT_Y_PX,
  },);
  await dispatchCanvasEvent({
    canvas,
    type: 'pointerdown',
    event: point,
  },);
  await dispatchCanvasEvent({
    canvas,
    type: 'pointerup',
    event: point,
  },);
}

/**
 Cleans any gesture state on the given canvas before a control arranges its own.

 @param canvas - fake canvas carrying the zoom listeners

 @returns promise settling after the cancel event
 */
async function cancelGesture(canvas: FakeCanvas,): Promise<void> {
  await dispatchCanvasEvent({
    canvas,
    type: 'pointercancel',
    event: createPointerEvent({
      clientX: 0,
      clientY: 0,
    },),
  },);
}

//endregion Helpers

await describe({
  name: '',
  // Zoom scale, pan offsets and pan gesture state are process-wide.
  concurrency: 1,
  children: [
    describe({
      name: setupZoomPointerHandlers.name,
      children: [
        //region Long-press timer

        it({
          name: 'does not fire an armed long-press zoom after a tool switch',
          fn: async function ignoreLongPressAfterToolSwitch(ctx,) {
            using _document = installGlobal({
              name: 'document',
              value: { addEventListener: function addEventListener(): void {}, },
            },);
            const clock = ctx.sinon.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout',], },);
            const control = setupZoomControl();
            await cancelGesture(control.canvas,);
            resetZoom(control.zoomLayer as unknown as HTMLElement,);
            await zoomInByTap(control.canvas,);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: createPointerEvent({
                clientX: GESTURE_START_X_PX,
                clientY: GESTURE_START_Y_PX,
              },),
            },);
            control.mode.value = 'draw';
            clock.tick(LONG_PRESS_MS,);

            expect(getScale(),).toBe(2,);
            await cancelGesture(control.canvas,);
          },
        },),

        it({
          name: 'clears the pending long-press timer when release arrives in another tool',
          fn: async function clearTimerOnReleaseInOtherTool(ctx,) {
            using _document = installGlobal({
              name: 'document',
              value: { addEventListener: function addEventListener(): void {}, },
            },);
            const clock = ctx.sinon.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout',], },);
            const control = setupZoomControl();
            await cancelGesture(control.canvas,);
            resetZoom(control.zoomLayer as unknown as HTMLElement,);
            await zoomInByTap(control.canvas,);
            const start = createPointerEvent({
              clientX: GESTURE_START_X_PX,
              clientY: GESTURE_START_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: start,
            },);
            control.mode.value = 'draw';
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerup',
              event: start,
            },);
            control.mode.value = 'zoom';
            clock.tick(LONG_PRESS_MS,);

            expect(getScale(),).toBe(2,);
            await cancelGesture(control.canvas,);
          },
        },),

        //endregion Long-press timer

        //region Pan cleanup

        it({
          name: 'ends an in-progress pan when release arrives in another tool',
          fn: async function endPanOnReleaseInOtherTool(ctx,) {
            using _document = installGlobal({
              name: 'document',
              value: { addEventListener: function addEventListener(): void {}, },
            },);
            const clock = ctx.sinon.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout',], },);
            const control = setupZoomControl();
            await cancelGesture(control.canvas,);
            resetZoom(control.zoomLayer as unknown as HTMLElement,);
            await zoomInByTap(control.canvas,);
            const panBefore = {
              x: getPanX(),
              y: getPanY(),
            };
            const start = createPointerEvent({
              clientX: GESTURE_START_X_PX,
              clientY: GESTURE_START_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: start,
            },);
            control.mode.value = 'draw';
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerup',
              event: start,
            },);
            control.mode.value = 'zoom';
            clock.tick(LONG_PRESS_MS,);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointermove',
              event: createPointerEvent({
                clientX: HOVER_X_PX,
                clientY: HOVER_Y_PX,
              },),
            },);

            expect(getPanX(),).toBe(panBefore.x,);
            expect(getPanY(),).toBe(panBefore.y,);
            await cancelGesture(control.canvas,);
          },
        },),

        //endregion Pan cleanup
      ],
    },),
  ],
},);
