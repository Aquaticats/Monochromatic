// lookup event guard for inspect-language-toolchain.
import { isJsonObject } from './json-boundary.ts';
import type { LookupEvent } from './inspect-language-toolchain.snapshots-and-results.ts';

/**
 Assert a parsed event is LookupEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
export function assertLookupEvent(value: unknown): value is LookupEvent {
  return isJsonObject(value);
}
