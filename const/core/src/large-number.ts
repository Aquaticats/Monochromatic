/**
 Names for the powers of one thousand, on the short scale.

 @example
 ```ts
 import { MILLION, } from '@monochromatic-dev/const-core';
 ```

 @module
 */

/**
 One thousand, 10^3.

 @example
 ```ts
 const views = 12 * THOUSAND;
 ```
 */
export const THOUSAND = 1_000;

/**
 One million, 10^6: {@link THOUSAND} squared.

 @example
 ```ts
 const pricePerMillionTokens = pricePerToken * MILLION;
 ```
 */
export const MILLION: number = THOUSAND * THOUSAND;

/**
 One billion on the short scale, 10^9: {@link MILLION} times {@link THOUSAND}.

 @example
 ```ts
 const people = 8 * BILLION;
 ```
 */
export const BILLION: number = MILLION * THOUSAND;

/**
 One trillion on the short scale, 10^12: {@link BILLION} times {@link THOUSAND}.

 @example
 ```ts
 const parameters = 2 * TRILLION;
 ```
 */
export const TRILLION: number = BILLION * THOUSAND;
