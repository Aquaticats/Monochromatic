/**
 Failure of a request selector the command or library does not recognize.
 
 @module
 */

import { REQUEST_SELECTORS, } from './api-request-log-reading.ts';

/**
 Error raised when a caller names no supported request selector.
 */
class UnknownRequestSelectorError extends Error {
  /**
   Name that survives bundling for diagnostics.
   */
  override readonly name = 'UnknownRequestSelectorError';

  /**
   Selector text the caller supplied.
   */
  readonly selector: string;

  /**
   Selectors the command accepts.
   */
  readonly acceptedSelectors: readonly string[];

  /**
   Builds the error naming the selector and every accepted value.

   @param selector - unsupported selector text

   @example
   ```ts
   throw new UnknownRequestSelectorError({ selector: 'middle' });
   ```
   */
  constructor({ selector, }: { readonly selector: string; },) {
    super(`Unknown request selector ${JSON.stringify(selector,)}; use one of ${REQUEST_SELECTORS.join(', ',)}.`,);
    this.selector = selector;
    this.acceptedSelectors = REQUEST_SELECTORS;
  }
}

export { UnknownRequestSelectorError, };
