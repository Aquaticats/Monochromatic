/**
 Regression coverage for issue 323: the live drawing canvas sized its backing
 store to CSS pixels and never accounted for `devicePixelRatio`, so HiDPI
 displays scaled a low-resolution bitmap into soft strokes.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  applyLiveCanvasSize,
  redraw,
  setStrokes,
  type StrokeData,
  watchLiveDevicePixelRatio,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 CSS layout width of the fake page at DPR 1.
 */
const CSS_WIDTH_PX = 613;

/**
 CSS layout height of the fake page at DPR 1.
 */
const CSS_HEIGHT_PX = 794;

/**
 Standard device pixel ratio on many desktop displays.
 */
const RETINA_DPR = 2;

/**
 Fractional device pixel ratio such as a 125 percent display scale.
 */
const FRACTIONAL_DPR = 1.25;

/**
 CSS layout width after a resize.
 */
const RESIZED_WIDTH_PX = 400;

/**
 CSS layout height after a resize.
 */
const RESIZED_HEIGHT_PX = 300;

/**
 CSS layout width larger than the first page.
 */
const WIDER_WIDTH_PX = 800;

/**
 CSS layout height larger than the first page.
 */
const WIDER_HEIGHT_PX = 600;

/**
 Stroke width in CSS pixels captured by the fixture stroke.
 */
const STROKE_WIDTH_PX = 10;

/**
 Stroke used to prove redraw calls stay in CSS-space units under a DPR transform.
 */
const FIXTURE_STROKE: StrokeData = {
  points: [
    [0.5, 0.5,],
    [0.75, 0.5,],
  ],
  color: '#c24e2e',
  width: STROKE_WIDTH_PX,
};

//endregion Fixtures

//region Stand-ins

/**
 Fake canvas carrying the backing size and inline CSS layout style.
 */
type FakeCanvas = {
  width: number;
  height: number;
  readonly style: {
    width: string;
    height: string;
  };
};

/**
 Recorded drawing-context calls used to inspect the transform and CSS-space coordinates.
 */
type RecordedCanvasContext = {
  readonly transforms: number[][];
  readonly clearRects: number[][];
  readonly moveTos: number[][];
  readonly lineTos: number[][];
  strokeStyle: string;
  lineWidth: number;
  lineCap: string;
  lineJoin: string;
  setTransform: (
    a: number,
    b: number,
    c: number,
    d: number,
    e: number,
    f: number,
  ) => void;
  clearRect: (
    x: number,
    y: number,
    width: number,
    height: number,
  ) => void;
  beginPath: () => void;
  moveTo: (x: number, y: number) => void;
  lineTo: (x: number, y: number) => void;
  stroke: () => void;
};

//endregion Stand-ins

//region Helpers

/**
 Creates a fake canvas with empty backing store and inline style.

 @returns fake canvas
 */
function createFakeCanvas(): FakeCanvas {
  return {
    width: 0,
    height: 0,
    style: {
      width: '',
      height: '',
    },
  };
}

/**
 Creates a fake context recording transform and path calls.

 @returns fake context
 */
function createRecordedContext(): RecordedCanvasContext {
  const transforms: number[][] = [];
  const clearRects: number[][] = [];
  const moveTos: number[][] = [];
  const lineTos: number[][] = [];
  return {
    transforms,
    clearRects,
    moveTos,
    lineTos,
    strokeStyle: '',
    lineWidth: 0,
    lineCap: '',
    lineJoin: '',
    setTransform: function setTransform(
      a: number,
      b: number,
      c: number,
      d: number,
      e: number,
      f: number,
    ): void {
      transforms.push(
        [
          a,
          b,
          c,
          d,
          e,
          f,
        ],
      );
    },
    clearRect: function clearRect(
      x: number,
      y: number,
      width: number,
      height: number,
    ): void {
      clearRects.push([
        x,
        y,
        width,
        height,
      ],);
    },
    beginPath: function beginPath(): void {},
    moveTo: function moveTo(x: number, y: number,): void {
      moveTos.push([
        x,
        y,
      ],);
    },
    lineTo: function lineTo(x: number, y: number,): void {
      lineTos.push([
        x,
        y,
      ],);
    },
    stroke: function stroke(): void {},
  };
}

//endregion Helpers

await describe({
  name: applyLiveCanvasSize.name,
  children: [
    it({
      name: 'sizes the backing store and transform at DPR 1 in CSS pixels',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: CSS_WIDTH_PX,
          cssHeight: CSS_HEIGHT_PX,
          devicePixelRatio: 1,
        },);

        expect(canvas.width,).toBe(CSS_WIDTH_PX,);
        expect(canvas.height,).toBe(CSS_HEIGHT_PX,);
        expect(canvas.style.width,).toBe(`${String(CSS_WIDTH_PX,)}px`,);
        expect(canvas.style.height,).toBe(`${String(CSS_HEIGHT_PX,)}px`,);
        expect(ctx.transforms.at(-1,),).toEqual([
          1,
          0,
          0,
          1,
          0,
          0,
        ],);
      },
    },),
    it({
      name: 'sizes the backing store at DPR 2 while keeping CSS layout size',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: CSS_WIDTH_PX,
          cssHeight: CSS_HEIGHT_PX,
          devicePixelRatio: RETINA_DPR,
        },);

        expect(canvas.width,).toBe(CSS_WIDTH_PX * RETINA_DPR,);
        expect(canvas.height,).toBe(CSS_HEIGHT_PX * RETINA_DPR,);
        expect(canvas.style.width,).toBe(`${String(CSS_WIDTH_PX,)}px`,);
        expect(canvas.style.height,).toBe(`${String(CSS_HEIGHT_PX,)}px`,);
        expect(ctx.transforms.at(-1,),).toEqual([
          RETINA_DPR,
          0,
          0,
          RETINA_DPR,
          0,
          0,
        ],);
      },
    },),
    it({
      name: 'scales the context by the actual backing ratio at a fractional DPR',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();
        const pixelWidth = Math.round(CSS_WIDTH_PX * FRACTIONAL_DPR,);
        const pixelHeight = Math.round(CSS_HEIGHT_PX * FRACTIONAL_DPR,);

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: CSS_WIDTH_PX,
          cssHeight: CSS_HEIGHT_PX,
          devicePixelRatio: FRACTIONAL_DPR,
        },);

        expect(canvas.width,).toBe(pixelWidth,);
        expect(canvas.height,).toBe(pixelHeight,);
        expect(canvas.style.width,).toBe(`${String(CSS_WIDTH_PX,)}px`,);
        expect(canvas.style.height,).toBe(`${String(CSS_HEIGHT_PX,)}px`,);
        expect(ctx.transforms.at(-1,),).toEqual([
          pixelWidth / CSS_WIDTH_PX,
          0,
          0,
          pixelHeight / CSS_HEIGHT_PX,
          0,
          0,
        ],);
      },
    },),
    it({
      name: 'updates backing size and transform after a resize and DPR change',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: WIDER_WIDTH_PX,
          cssHeight: WIDER_HEIGHT_PX,
          devicePixelRatio: RETINA_DPR,
        },);
        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: RESIZED_WIDTH_PX,
          cssHeight: RESIZED_HEIGHT_PX,
          devicePixelRatio: FRACTIONAL_DPR,
        },);

        expect(canvas.width,).toBe(Math.round(RESIZED_WIDTH_PX * FRACTIONAL_DPR,),);
        expect(canvas.height,).toBe(Math.round(RESIZED_HEIGHT_PX * FRACTIONAL_DPR,),);
        expect(canvas.style.width,).toBe(`${String(RESIZED_WIDTH_PX,)}px`,);
        expect(canvas.style.height,).toBe(`${String(RESIZED_HEIGHT_PX,)}px`,);
        expect(ctx.transforms.at(-1,),).toEqual([
          canvas.width / RESIZED_WIDTH_PX,
          0,
          0,
          canvas.height / RESIZED_HEIGHT_PX,
          0,
          0,
        ],);
      },
    },),
    it({
      name: 'keeps redraw coordinates and stroke width in CSS pixels under a DPR 2 transform',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();
        setStrokes([FIXTURE_STROKE,],);

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: WIDER_WIDTH_PX,
          cssHeight: WIDER_HEIGHT_PX,
          devicePixelRatio: RETINA_DPR,
        },);
        redraw({
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cw: WIDER_WIDTH_PX,
          ch: WIDER_HEIGHT_PX,
        },);

        expect(ctx.clearRects.at(-1,),).toEqual([
          0,
          0,
          WIDER_WIDTH_PX,
          WIDER_HEIGHT_PX,
        ],);
        expect(ctx.moveTos.at(-1,),).toEqual([
          WIDER_WIDTH_PX / 2,
          WIDER_HEIGHT_PX / 2,
        ],);
        expect(ctx.lineTos.at(-1,),).toEqual([
          (3 * WIDER_WIDTH_PX) / 4,
          WIDER_HEIGHT_PX / 2,
        ],);
        expect(ctx.lineWidth,).toBe(STROKE_WIDTH_PX,);
      },
    },),
    it({
      name: 'falls back to DPR 1 for a non-positive or non-finite ratio',
      fn: async () => {
        const canvas = createFakeCanvas();
        const ctx = createRecordedContext();

        applyLiveCanvasSize({
          canvas: canvas as unknown as HTMLCanvasElement,
          ctx: ctx as unknown as CanvasRenderingContext2D,
          cssWidth: CSS_WIDTH_PX,
          cssHeight: CSS_HEIGHT_PX,
          devicePixelRatio: Number.NaN,
        },);

        expect(canvas.width,).toBe(CSS_WIDTH_PX,);
        expect(canvas.height,).toBe(CSS_HEIGHT_PX,);
        expect(ctx.transforms.at(-1,),).toEqual([
          1,
          0,
          0,
          1,
          0,
          0,
        ],);
      },
    },),
    it({
      name: 're-arms the resolution query when the device pixel ratio changes',
      fn: async () => {
        const listeners: (() => void)[] = [];
        const queries: string[] = [];
        const host = {
          devicePixelRatio: RETINA_DPR,
          matchMedia: function matchMedia(query: string,) {
            queries.push(query,);
            return {
              addEventListener: function addEventListener(
                _type: string,
                listener: () => void,
              ): void {
                listeners.push(listener,);
              },
              removeEventListener: function removeEventListener(): void {},
            };
          },
        };
        let changes = 0;
        const dispose = watchLiveDevicePixelRatio({
          onChange: function countChange(): void {
            changes += 1;
          },
          target: host as unknown as Parameters<typeof watchLiveDevicePixelRatio>[0] extends {
            readonly target?: infer T;
          } ? T
            : never,
        },);

        host.devicePixelRatio = FRACTIONAL_DPR;
        listeners[0]?.();
        dispose();

        expect(changes,).toBe(1,);
        expect(queries,).toEqual([
          `(resolution: ${String(RETINA_DPR,)}dppx)`,
          `(resolution: ${String(FRACTIONAL_DPR,)}dppx)`,
        ],);
      },
    },),
    it({
      name: 'returns a no-op disposer when resolution media queries are unavailable',
      fn: async () => {
        const dispose = watchLiveDevicePixelRatio({
          onChange: function noop(): void {},
          target: {
            devicePixelRatio: RETINA_DPR,
          },
        },);

        expect(function callDispose() {
          dispose();
        },).not.toThrow();
      },
    },),
  ],
});
