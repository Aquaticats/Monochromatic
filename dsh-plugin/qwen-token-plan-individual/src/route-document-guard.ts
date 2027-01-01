/**
 Route document guard for the Qwen Token Plan Individual route: the structural
 equality that protects an unchanged user document from a rewrite, and the
 stored-profile readback the skip decision compares against. @module
 */

import {
  QWEN_TOKEN_PLAN_INDIVIDUAL_ROUTE,
} from './constants.ts';

//region Structural equality

/**
 Structural equality over JSON-shaped values. The route write is skipped only
 on a true content match, and YAML round-trips may reorder keys, so the walk
 compares key sets instead of serialized text.

 @param left - stored-side value the skip decision treats as already present

 @param right - freshly mapped value the skip decision would otherwise write

 @returns whether both candidates hold the same JSON-shaped content

 @example
 ```ts
 sameJsonShape({ left: { id: 'a', models: [] }, right: { models: [], id: 'a' } });
 ```
 */
export function sameJsonShape({
  left,
  right,
}: {
  readonly left: unknown;
  readonly right: unknown;
}): boolean {
  if (Object.is(
    left,
    right
  )) return true;
  if (Array.isArray(left) || Array.isArray(right)) {
    /**
     Right candidate narrowed to an array shape for element-wise comparison,
     captured before the callback because narrowing does not reach closures.
     */
    const rightItems: readonly unknown[] = Array.isArray(right) ? right : [];
    return Array.isArray(left)
      && Array.isArray(right)
      && (left.length === rightItems.length)
      && left.every(function byElement(
        item,
        index
      ) {
        return sameJsonShape({
          left: item,
          right: rightItems[index]
        });
      });
  }
  if (
    ((typeof left) !== 'object')
      || (left === null)
      || ((typeof right) !== 'object')
      || (right === null)
  ) return false;
  /**
   Left candidate narrowed to an object shape for field-wise comparison,
   captured before the callback because narrowing does not reach closures.
   */
  const leftObject: object = left;
  /**
   Right candidate narrowed to an object shape for field-wise comparison,
   captured before the callback because narrowing does not reach closures.
   */
  const rightObject: object = right;
  /**
   Own keys of the left candidate; the right candidate must carry exactly these.
   */
  const leftKeys = Object.keys(leftObject);
  return (leftKeys.length
    === Object.keys(rightObject)
      .length)
    && leftKeys.every(function byKey(key) {
      /**
       Stored field under one shared own key, compared field-wise.
       */
      const leftField: unknown = Reflect.get(
        leftObject,
        key
      );
      /**
       Freshly mapped field under the same shared own key.
       */
      const rightField: unknown = Reflect.get(
        rightObject,
        key
      );
      return Object.hasOwn(
        rightObject,
        key
      )
        && sameJsonShape({
          left: leftField,
          right: rightField
        });
    });
}

//endregion Structural equality

//region Stored route readback

/**
 Stored route profile inside a settings form value. Any shape other than the
 expected `providers` mapping counts as absent, so an unreadable stored value
 can only cause the route write to run again.

 @param value - settings form value read back from `describe`

 @returns stored route profile, or undefined when the form carries none

 @example
 ```ts
 storedRouteOf({ providers: { 'qwen-token-plan-individual': { models: [] } } });
 ```
 */
export function storedRouteOf(value: unknown): unknown {
  if (((typeof value) !== 'object') || (value === null)) return undefined;
  /**
   Provider dict the stored form carries, before the per-route lookup.
   */
  const providers: unknown = Reflect.get(
    value,
    'providers'
  );
  if (((typeof providers) !== 'object') || (providers === null)) return undefined;
  /**
   Stored route profile under the served route key.
   */
  const route: unknown = Reflect.get(
    providers,
    QWEN_TOKEN_PLAN_INDIVIDUAL_ROUTE
  );
  return route;
}

//endregion Stored route readback
