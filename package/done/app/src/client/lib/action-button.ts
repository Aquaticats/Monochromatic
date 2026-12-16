/**
 Resolves the nearest `[data-action]` button above a click target.
 
 The click may land on an SVG glyph inside the button, which is an `Element`
 but not an `HTMLElement`, so the walk starts from `Element` and returns the
 owning HTML button the action dataset belongs to.

 @module
 */

/**
 Sentinel returned when a click target sits outside every action button.
 */
export const NO_ACTION_BUTTON: unique symbol = Symbol('click target outside any data-action button',);

/**
 Finds the nearest ancestor button carrying `data-action` for a click target.
 
 @param target - Click event target, never null because the caller returns on null first
 
 @returns Owning action button, or {@link NO_ACTION_BUTTON} when the click was outside one
 
 @example
 ```ts
 const button = actionButtonOf(event.target);
 ```
 */
export function actionButtonOf(target: EventTarget,): HTMLElement | typeof NO_ACTION_BUTTON {
  if (!(target instanceof Element))
    return NO_ACTION_BUTTON;
  return target.closest<HTMLElement>('[data-action]',)
    ?? NO_ACTION_BUTTON;
}
