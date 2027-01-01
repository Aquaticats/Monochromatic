/**
 Sizes the live drawing canvas backing store for device pixels while keeping all
 drawing coordinates, stroke widths, and layout in CSS pixels, and watches for
 device pixel ratio changes.
 */

/**
 Host object whose device pixel ratio and media queries are observed.
 */
export type DevicePixelRatioTarget = {
  readonly devicePixelRatio: number;
  matchMedia?: (query: string) => MediaQueryList;
};

/**
 Applies the backing-store resolution, CSS layout size, and drawing-context
 transform for one canvas sizing pass.
 
 @param options - canvas, context, CSS layout size, and device pixel ratio
 
 @example
 ```ts
 applyLiveCanvasSize({ canvas, ctx, cssWidth: 800, cssHeight: 600, devicePixelRatio: 2 });
 ```
 */
export function applyLiveCanvasSize(options: {
  readonly canvas: HTMLCanvasElement;
  readonly ctx: CanvasRenderingContext2D;
  readonly cssWidth: number;
  readonly cssHeight: number;
  readonly devicePixelRatio: number;
},): void {
  /**
   Destructured options so the body reads without the options prefix.
   */
  const {
    canvas,
    ctx,
    cssWidth,
    cssHeight,
    devicePixelRatio,
  } = options;
  /**
   Ratio used for the backing store, falling back to 1 for unusable values.
   */
  const ratio = (Number.isFinite(devicePixelRatio) && (devicePixelRatio > 0))
    ? devicePixelRatio
    : 1;
  /**
   CSS layout width kept non-negative before deriving the backing store.
   */
  const layoutWidth = Math.max(
    0,
    cssWidth,
  );
  /**
   CSS layout height kept non-negative before deriving the backing store.
   */
  const layoutHeight = Math.max(
    0,
    cssHeight,
  );
  /**
   Device-pixel backing width, rounded to the nearest whole pixel.
   */
  const deviceWidth = Math.max(
    1,
    Math.round(layoutWidth * ratio,),
  );
  /**
   Device-pixel backing height, rounded to the nearest whole pixel.
   */
  const deviceHeight = Math.max(
    1,
    Math.round(layoutHeight * ratio,),
  );

  canvas.width = deviceWidth;
  canvas.height = deviceHeight;
  canvas.style
    .width = `${String(layoutWidth,)}px`;
  canvas.style
    .height = `${String(layoutHeight,)}px`;
  ctx.setTransform(
    layoutWidth > 0 ? deviceWidth / layoutWidth : 1,
    0,
    0,
    layoutHeight > 0 ? deviceHeight / layoutHeight : 1,
    0,
    0,
  );
}

/**
 Watches for device pixel ratio changes and invokes a callback after each one,
 re-arming for the new ratio.
 
 @param onChange - callback invoked after each ratio change
 
 @param target - optional host object carrying the ratio and media query function
 
 @returns disposer that stops watching
 
 @example
 ```ts
 const stop = watchLiveDevicePixelRatio({ onChange: sizeCanvas });
 ```
 */
export function watchLiveDevicePixelRatio({
  onChange,
  target,
}: {
  readonly onChange: () => void;
  readonly target?: DevicePixelRatioTarget;
},): () => void {
  /**
   Host whose media query reports resolution changes.
   */
  const host = target
    ?? globalThis;
  /**
   Watch state container keeping the active query and disposal flag.
   */
  const state: {
    disposed: boolean;
    query?: MediaQueryList;
  } = {
    disposed: false,
  };
  /**
   Media query function read from the host before the availability check.
   */
  const { matchMedia, } = host;
  if (matchMedia === undefined)
    return function noopDisposer(): void {
      state.disposed = true;
    };
  /**
   Bound media query request that always runs against the host object.
   */
  const requestQuery: (query: string) => MediaQueryList = matchMedia.bind(
    host,
  );
  /**
   Removes the listener from the currently active media query, when armed.
   */
  function removeActiveQuery(): void {
    /**
     Currently armed media query, when one exists.
     */
    const current = state.query;
    if (current !== undefined)
      current.removeEventListener(
        'change',
        handleChange,
      );
  }
  /**
   Armed media query listener whose change handler re-registers the next ratio.
   */
  function handleChange(): void {
    if (state.disposed)
      return;
    onChange();
    listen();
  }
  /**
   Arms a one-shot resolution query matching the current device pixel ratio.
   */
  function listen(): void {
    if (state.disposed)
      return;
    removeActiveQuery();
    /**
     New one-shot media query matching the current device pixel ratio.
     */
    const query = requestQuery(
      `(resolution: ${String(host.devicePixelRatio,)}dppx)`,
    );
    state.query = query;
    query.addEventListener(
      'change',
      handleChange,
      { once: true, },
    );
  }
  listen();
  return function disposeWatch(): void {
    state.disposed = true;
    removeActiveQuery();
  };
}
