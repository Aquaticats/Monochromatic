/**
 Controls for the canvas pointer handlers' draw gestures.

 A click with no movement must leave no invisible stroke behind and push no
 no-op undo snapshot. A moved gesture must keep its stroke and push one
 snapshot, and its incremental segments must use the color and width captured
 when the stroke began rather than the toolbar's later values.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getStrokes,
  setStrokeColor,
  setStrokeWidth,
  setStrokes,
  setupPointerHandlers,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Canvas width in CSS pixels used by the fake layout and context.
 */
const CANVAS_WIDTH_PX = 800;

/**
 Canvas height in CSS pixels used by the fake layout and context.
 */
const CANVAS_HEIGHT_PX = 600;

/**
 Pointer identifier used by every synthetic pointer event.
 */
const POINTER_ID = 1;

/**
 Starting client coordinates of every draw gesture.
 */
const START_X_PX = 100;

/**
 Starting client coordinate on the vertical axis.
 */
const START_Y_PX = 100;

/**
 Ending client coordinates of a gesture that crosses the drag distance.
 */
const MOVE_X_PX = 140;

/**
 Ending client coordinate on the vertical axis of a moved gesture.
 */
const MOVE_Y_PX = 140;

/**
 Color active when the measured stroke begins.
 */
const CAPTURED_COLOR = '#112233';

/**
 Width active when the measured stroke begins.
 */
const CAPTURED_WIDTH_PX = 11;

/**
 Color set on the toolbar mid-gesture, which the live segment must ignore.
 */
const LATER_COLOR = '#445566';

/**
 Width set on the toolbar mid-gesture, which the live segment must ignore.
 */
const LATER_WIDTH_PX = 22;

/**
 Tool mode used by every draw gesture control.
 */
type ToolMode = 'draw' | 'erase' | 'text' | 'zoom';

//endregion Fixtures

//region Stand-ins

/**
 Listener signature recorded by the fake canvas.
 */
type FakeListener = (event?: unknown) => unknown;

/**
 One listener and the options the fake canvas recorded with it.
 */
type FakeListenerRegistration = {
  readonly listener: FakeListener;
  readonly options: unknown;
};

/**
 Canvas stand-in exposing retained listeners and pointer capture calls.
 */
type FakeCanvas = {
  readonly listeners: Map<string, FakeListenerRegistration[]>;
  readonly style: { cursor: string; };
  addEventListener: (type: string, listener: FakeListener, options?: unknown) => void;
  setPointerCapture: (pointerId: number,) => void;
  getBoundingClientRect: () => {
    readonly left: number;
    readonly top: number;
    readonly width: number;
    readonly height: number;
  };
};

/**
 Stroke style recorded when the fake context strokes a segment.
 */
type RecordedSegment = {
  readonly strokeStyle: string;
  readonly lineWidth: number;
};

/**
 Canvas context stand-in recording each incremental stroke's style.
 */
type FakeCanvasContext = {
  strokeStyle: string;
  lineWidth: number;
  lineCap: string;
  lineJoin: string;
  clearRect: (...args: number[]) => void;
  beginPath: () => void;
  moveTo: (...args: number[]) => void;
  lineTo: (...args: number[]) => void;
  stroke: () => void;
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
 Creates a canvas stand-in that records listeners and reports a fixed layout.

 @returns canvas stand-in
 */
function createFakeCanvas(): FakeCanvas {
  const listeners = new Map<string, FakeListenerRegistration[]>();
  return {
    listeners,
    style: { cursor: '', },
    addEventListener: function addEventListener(
      type: string,
      listener: FakeListener,
      options?: unknown,
    ): void {
      const existing = listeners.get(type,)
        ?? [];
      existing.push({
        listener,
        options,
      },);
      listeners.set(
        type,
        existing,
      );
    },
    setPointerCapture: function setPointerCapture(_pointerId: number,): void {},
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
 Creates a context stand-in recording each stroke's style.

 @param recorded - list collecting the style each stroke call observed

 @returns context stand-in
 */
function createFakeContext(recorded: RecordedSegment[],): FakeCanvasContext {
  const ctx: FakeCanvasContext = {
    strokeStyle: '',
    lineWidth: 0,
    lineCap: 'butt',
    lineJoin: 'miter',
    clearRect: function clearRect(): void {},
    beginPath: function beginPath(): void {},
    moveTo: function moveTo(): void {},
    lineTo: function lineTo(): void {},
    stroke: function stroke(): void {
      recorded.push({
        strokeStyle: ctx.strokeStyle,
        lineWidth: ctx.lineWidth,
      },);
    },
  };
  return ctx;
}

/**
 Builds a synthetic pointer event with the given client position.

 @param options - pointer coordinates in client space

 @returns pointer event stand-in
 */
function createPointerEvent({
  clientX,
  clientY,
  prevented,
}: {
  readonly clientX: number;
  readonly clientY: number;
  readonly prevented?: { count: number; };
},): PointerEvent {
  return {
    pointerId: POINTER_ID,
    clientX,
    clientY,
    preventDefault: function preventDefault(): void {
      if (prevented !== undefined)
        prevented.count += 1;
    },
  } as unknown as PointerEvent;
}

/**
 Builds a synthetic touch event that records each preventDefault call.

 @param prevented - counter incremented by preventDefault

 @returns touch event stand-in
 */
function createTouchEvent(prevented: { count: number; },): TouchEvent {
  return {
    preventDefault: function preventDefault(): void {
      prevented.count += 1;
    },
  } as unknown as TouchEvent;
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
  readonly event: unknown;
},): Promise<void> {
  const listeners = canvas.listeners.get(type,)
    ?? [];
  await Promise.all(
    listeners.map(async function callListener(registration,) {
      await registration.listener(event);
    },),
  );
}

/**
 Wires the draw pointer handlers around fake canvas and context stand-ins.

 @returns the stand-ins and the mutable tool mode the control switches
 */
function setupPointerControl(): {
  readonly canvas: FakeCanvas;
  readonly recordedSegments: RecordedSegment[];
  readonly snapshots: { calls: number; };
  readonly mode: MutableMode;
} {
  const canvas = createFakeCanvas();
  const recordedSegments: RecordedSegment[] = [];
  const snapshots = { calls: 0, };
  const mode: MutableMode = { value: 'draw', };
  setupPointerHandlers({
    canvas: canvas as unknown as HTMLCanvasElement,
    ctx: createFakeContext(recordedSegments,) as unknown as CanvasRenderingContext2D,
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
    pushSnapshot: function pushSnapshot(): void {
      snapshots.calls += 1;
    },
    page: {} as HTMLDivElement,
    zoomLayer: {} as HTMLDivElement,
  },);
  return {
    canvas,
    recordedSegments,
    snapshots,
    mode,
  };
}

//endregion Helpers

await describe({
  name: '',
  // The drawing module keeps strokes and stroke configuration in process-wide state.
  concurrency: 1,
  children: [
    describe({
      name: setupPointerHandlers.name,
      children: [
        //region Click-only gestures

        it({
          name: 'drops a click-only stroke and pushes no undo snapshot',
          fn: async function dropClickOnlyStroke() {
            setStrokes([],);
            const control = setupPointerControl();
            const point = createPointerEvent({
              clientX: START_X_PX,
              clientY: START_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: point,
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerup',
              event: point,
            },);

            expect(getStrokes(),).toHaveLength(0,);
            expect(control.snapshots.calls,).toBe(0,);
          },
        },),

        it({
          name: 'drops a cancelled click-only stroke',
          fn: async function dropCancelledClickStroke() {
            setStrokes([],);
            const control = setupPointerControl();
            const point = createPointerEvent({
              clientX: START_X_PX,
              clientY: START_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: point,
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointercancel',
              event: point,
            },);

            expect(getStrokes(),).toHaveLength(0,);
          },
        },),

        it({
          name: 'keeps a stroke that moved and pushes one undo snapshot',
          fn: async function keepMovedStroke() {
            setStrokes([],);
            const control = setupPointerControl();
            const start = createPointerEvent({
              clientX: START_X_PX,
              clientY: START_Y_PX,
            },);
            const moved = createPointerEvent({
              clientX: MOVE_X_PX,
              clientY: MOVE_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: start,
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointermove',
              event: moved,
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerup',
              event: moved,
            },);

            const strokes = getStrokes();
            expect(strokes,).toHaveLength(1,);
            expect(strokes[0]?.points,).toHaveLength(2,);
            expect(control.snapshots.calls,).toBe(1,);
          },
        },),

        //endregion Click-only gestures

        //region Captured stroke configuration

        it({
          name: 'paints incremental segments with the stroke captured color and width',
          fn: async function useCapturedStrokeStyle() {
            setStrokes([],);
            setStrokeColor(CAPTURED_COLOR,);
            setStrokeWidth(CAPTURED_WIDTH_PX,);
            const control = setupPointerControl();
            const start = createPointerEvent({
              clientX: START_X_PX,
              clientY: START_Y_PX,
            },);
            const moved = createPointerEvent({
              clientX: MOVE_X_PX,
              clientY: MOVE_Y_PX,
            },);

            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: start,
            },);
            setStrokeColor(LATER_COLOR,);
            setStrokeWidth(LATER_WIDTH_PX,);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointermove',
              event: moved,
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerup',
              event: moved,
            },);

            expect(control.recordedSegments,).toEqual([
              {
                strokeStyle: CAPTURED_COLOR,
                lineWidth: CAPTURED_WIDTH_PX,
              },
            ],);
            expect(getStrokes()[0]?.color,).toBe(CAPTURED_COLOR,);
            expect(getStrokes()[0]?.width,).toBe(CAPTURED_WIDTH_PX,);
          },
        },),

        //endregion Captured stroke configuration

        //region iOS touch fallback

        it({
          name: 'prevents iOS native gestures on the draw, erase and text touch listeners and pointerdown',
          fn: async function blockIosNativeGestures() {
            setStrokes([],);
            const control = setupPointerControl();
            expect(
              control.canvas.listeners.get('touchstart',)?.map(function optionsOf(registration,) {
                return registration.options;
              },),
            ).toEqual([{ passive: false, },],);
            expect(
              control.canvas.listeners.get('touchmove',)?.map(function optionsOf(registration,) {
                return registration.options;
              },),
            ).toEqual([{ passive: false, },],);

            const touchChecks = (['draw', 'erase', 'text',] as const)
              .map(function setUpMode(mode,) {
                const modeControl = setupPointerControl();
                modeControl.mode.value = mode;
                return {
                  control: modeControl,
                  prevented: { count: 0, },
                };
              },);
            const touchCounts = await Promise.all(
              touchChecks.map(async function countPrevented(check,) {
                await dispatchCanvasEvent({
                  canvas: check.control.canvas,
                  type: 'touchstart',
                  event: createTouchEvent(check.prevented,),
                },);
                await dispatchCanvasEvent({
                  canvas: check.control.canvas,
                  type: 'touchmove',
                  event: createTouchEvent(check.prevented,),
                },);
                return check.prevented.count;
              },),
            );
            expect(touchCounts,).toEqual([2, 2, 2,],);

            const pointerPrevented = { count: 0, };
            control.mode.value = 'draw';
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointerdown',
              event: createPointerEvent({
                clientX: START_X_PX,
                clientY: START_Y_PX,
                prevented: pointerPrevented,
              },),
            },);
            expect(pointerPrevented.count,).toBe(1,);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'pointercancel',
              event: createPointerEvent({
                clientX: START_X_PX,
                clientY: START_Y_PX,
              },),
            },);

            control.mode.value = 'zoom';
            const zoomPrevented = { count: 0, };
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'touchstart',
              event: createTouchEvent(zoomPrevented,),
            },);
            await dispatchCanvasEvent({
              canvas: control.canvas,
              type: 'touchmove',
              event: createTouchEvent(zoomPrevented,),
            },);
            expect(zoomPrevented.count,).toBe(0,);
          },
        },),

        //endregion iOS touch fallback
      ],
    },),
  ],
},);
