/**
 Thrown when a verification asks a recording for a handler it cannot answer.

 The message names the event, how many handlers were registered for it, and what
 the lookup required, so a duplicate registration reads as a duplicate instead of
 as a missing handler.

 @module
 */

import type { HandlerLookup, } from './policy.ts';
import type { ExtensionEventName, } from './recorded-call.ts';

//region The failure

/**
 The failure a lookup throws when the recording cannot answer it.

 @example
 ```ts
 throw new HandlerLookupError({ event: 'agent_settled', registered: 2, lookup: 'exactly-one' });
 ```
 */
export class HandlerLookupError extends Error {
  /**
   Event whose handler the verification asked for.
   */
  readonly event: ExtensionEventName;
  /**
   How many handlers the extension registered for that event.
   */
  readonly registered: number;
  /**
   The lookup the verification stated.
   */
  readonly lookup: HandlerLookup;

  /**
   Builds the diagnostic a failed lookup throws.

   @param options - the event, the count and the lookup
   */
  constructor(
    options: {
      /**
       Event whose handler the verification asked for.
       */
      readonly event: ExtensionEventName;
      /**
       How many handlers the extension registered for that event.
       */
      readonly registered: number;
      /**
       The lookup the verification stated.
       */
      readonly lookup: HandlerLookup;
    },
  ) {
    super(
      `event "${options.event}" carries ${String(options.registered)} handler(s), `
        + `and this verification reads it as "${options.lookup}"`,
    );
    this.name = 'HandlerLookupError';
    this.event = options.event;
    this.registered = options.registered;
    this.lookup = options.lookup;
  }
}

//endregion The failure
