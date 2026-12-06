/**
 Thrown when a recording holds no single handler for an event a verification asks
 about.

 The message names the event and how many handlers were registered for it, so a
 duplicate registration reads as a duplicate instead of as a missing handler.

 @module
 */

import type { ExtensionEventName, } from './recorded-call.ts';

//region The failure

/**
 The failure a lookup throws when an event carries no single handler.

 @example
 ```ts
 throw new HandlerLookupError({ event: 'agent_settled', registered: 2 });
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
   Builds the diagnostic a failed lookup throws.

   @param options - the event and the count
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
    },
  ) {
    super(
      `event "${options.event}" carries ${String(options.registered)} handler(s), `
        + 'and a verification reads a handler only where exactly one is registered',
    );
    this.name = 'HandlerLookupError';
    this.event = options.event;
    this.registered = options.registered;
  }
}

//endregion The failure
