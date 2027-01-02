/**
 Caught-value text preserving diagnostic information and exposing possible
 caller-defined conversion effects.
 
 @example
 ```ts
 import { caughtValueText, } from '@monochromatic-dev/caught-value-core';
 
 caughtValueText(new Error('offline')); // 'offline'
 caughtValueText({ toString: () => 'details' }); // 'details'
 ```
 
 @packageDocumentation
 */

/**
 Formats a caught value without discarding its diagnostic text.
 
 Error values contribute their message. Every other value follows JavaScript
 string conversion so thrown objects can provide their own diagnostic text.
 
 @param value - Caught value to render.
 
 @returns Error message or string-coerced thrown value.
 
 @throws TypeError when `value` is not an Error and cannot be converted to a primitive, such as a null-prototype object.
 
 @mutates value - Reading an Error message or string conversion may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 
 @example
 ```ts
 caughtValueText(new Error('offline')); // 'offline'
 caughtValueText(404); // '404'
 ```
 */
export function caughtValueText(value: unknown,): string {
  if (Error.isError(value,))
    return value.message;
  return String(value,);
}

/**
 Formats a caught value with Error stack detail when available.
 
 @param value - Caught value to render.
 
 @returns Error stack, Error message, or string-coerced thrown value.
 
 @throws TypeError when `value` is not an Error and cannot be converted to a primitive, such as a null-prototype object.
 
 @mutates value - Reading Error fields or string conversion may invoke getters, proxy traps, `Symbol.toPrimitive`, `toString`, or `valueOf`.
 
 @example
 ```ts
 caughtValueStack(new Error('offline')); // stack containing "offline"
 ```
 */
export function caughtValueStack(value: unknown,): string {
  if (Error.isError(value,))
    return value.stack ?? value.message;
  return String(value,);
}

/**
 Reads the code a caught value carries, so a caller can tell a missing path from
 another failure without reading the message a program chose to print.
 
 @param value - Caught value to read.
 
 @returns Code, or empty text when the value carries none.
 
 @mutates value - Reading the code may invoke a getter or a proxy trap.
 
 @example
 ```ts
 errorCodeOf({ code: 'ENOENT', }); // 'ENOENT'
 errorCodeOf(new Error('offline')); // ''
 ```
 */
export function errorCodeOf(value: unknown,): string {
  if (((typeof value) !== 'object') || (value === null)
    || (!('code' in value)))
    return '';
  return ((typeof value.code) === 'string') ? value.code : '';
}
