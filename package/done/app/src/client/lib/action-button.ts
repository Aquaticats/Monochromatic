/**
 Resolves the nearest `[data-action]` button above a click target.
 
 The click may land on an SVG glyph inside the button, which is an `Element`
 but not an `HTMLElement`, so the walk starts from `Element` and returns the
 owning HTML button the action dataset belongs to.

 @module
 */

/**
 Finds the nearest ancestor button carrying `data-action` for a click target.
 
 @param target - Click event target, or null when the event carries none
 
 @returns Owning action button, or null when the click was outside one
 
 @example
 ```ts
 const button = actionButtonOf(event.target);
 ```
 */
export function actionButtonOf(target: EventTarget | null,): HTMLElement | null {
  if (!(target instanceof Element))
    return null;
  return target.closest<HTMLElement>('[data-action]',);
}
