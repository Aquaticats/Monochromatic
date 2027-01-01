/**
 One element as Compose's Kotlin test wrote it to `compose.json`, turned into an element measurement with
 JSON null fields omitted.
 */

import type {
  ElementMeasurement,
} from './measurement.ts';

/**
 One element as Compose's Kotlin test wrote it to `compose.json`, where absent states are JSON null.
 */
export type RawElement = {
  /**
   Element name.
   */
  readonly name: string;
  /**
   Drawing kind: Text or Box.
   */
  readonly kind: string;
  /**
   Left edge in logical pixels.
   */
  readonly x: number;
  /**
   Top edge in logical pixels.
   */
  readonly y: number;
  /**
   Width in logical pixels.
   */
  readonly width: number;
  /**
   Height in logical pixels.
   */
  readonly height: number;
  /**
   Raw screen-reader role or JSON null.
   */
  readonly role?: string;
  /**
   Raw screen-reader name or JSON null.
   */
  readonly label?: string;
  /**
   Raw screen-reader value or JSON null.
   */
  readonly value?: string;
  /**
   Raw screen-reader description or JSON null.
   */
  readonly description?: string;
  /**
   Raw checked state or JSON null.
   */
  readonly checked?: boolean;
  /**
   Whether the element accepts input.
   */
  readonly enabled: boolean;
  /**
   Raw selected state or JSON null.
   */
  readonly selected?: boolean;
  /**
   Screen-reader actions.
   */
  readonly actions: readonly string[];
};

/**
 Turns one element from Compose's JSON into an element measurement, omitting JSON null fields.

 @param raw - element object as Compose wrote it

 @returns the element measurement with absent optional fields omitted

 @example
 ```ts
 elementFromJson(rawElement);
 ```
 */
export function elementFromJson(raw: RawElement,): ElementMeasurement {
  return {
    name: raw.name,
    kind: raw.kind,
    x: raw.x,
    y: raw.y,
    width: raw.width,
    height: raw.height,
    enabled: raw.enabled,
    actions: raw.actions,
    ...((typeof raw.role) === 'string' ? { role: raw.role, } : {}),
    ...((typeof raw.label) === 'string' ? { label: raw.label, } : {}),
    ...((typeof raw.value) === 'string' ? { value: raw.value, } : {}),
    ...((typeof raw.description) === 'string' ? { description: raw.description, } : {}),
    ...((typeof raw.checked) === 'boolean' ? { checked: raw.checked, } : {}),
    ...((typeof raw.selected) === 'boolean' ? { selected: raw.selected, } : {}),
  };
}
