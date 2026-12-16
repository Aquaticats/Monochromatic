/**
 Reading the one handler a recording holds for an event.

 The fakes counted on 2026-12-01 answered this point two ways: one required
 exactly one handler for an event and threw on a second, and four took the first
 of however many were registered. This package decides the strict reading: a
 verification reads a handler only where exactly one is registered, and an event
 that carries none or more than one throws. A plugin that wants another reading,
 such as the last handler registered, reads `handlersFor()` and picks its own.

 @module
 */

import { HandlerLookupError, } from './a-handler-the-lookup-could-not-read.ts';
import type {
  ExtensionEventName,
  RecordedHandler,
} from './recorded-call.ts';
import type { HostRecording, } from './the-recording-a-host-keeps.ts';

//region The lookup

/* oxlint-disable typescript/no-unnecessary-type-parameters -- The type parameter is the whole point of this reader: it is where a plugin names the event payload type it registered against, and the recording cannot know it. */
/**
 A reader that answers one event's handler, named as the plugin names its event.

 The event must carry exactly one handler. A plugin that wants to pick among
 several reads `handlersFor()`.

 The type parameter is the event's payload and answer, which only the plugin
 knows: it names what it registered the handler for, and the host answers the
 handler Pi was given.

 @example
 ```ts
 const handlerFor: HandlerReader = readingAHandlerOutOf(recording);
 ```
 */
export type HandlerReader = <THandler extends RecordedHandler>(
  options: {
    /**
     Event whose handler the plugin needs.
     */
    readonly event: ExtensionEventName;
  },
) => THandler;
/* oxlint-enable typescript/no-unnecessary-type-parameters */

/**
 Builds the reader a host answers `handlerFor()` with.

 @param recording - the recording the host keeps

 @returns a reader that answers the one handler an event carries, and throws
 when it carries none or more than one

 @example
 ```ts
 const handlerFor = readingAHandlerOutOf(recording);
 const handler = handlerFor({ event: 'agent_settled' });
 ```
 */
export function readingAHandlerOutOf(
  recording: HostRecording,
): HandlerReader {
  /* oxlint-disable-next-line typescript/no-unnecessary-type-parameters -- the reader's public type is where a plugin names its event payload, so the implementation's type parameter mirrors it. */
  return function handlerOf<THandler extends RecordedHandler>(
    { event, }: { readonly event: ExtensionEventName; },
  ): THandler {
    /**
     Handlers the extension registered for the event.
     */
    const registered = recording.handlersByEvent
      .get(event,)
      ?? [];
    /**
     The one handler the event carries, when it carries one.
     */
    const [handler,] = registered;
    if ((handler === undefined) || (registered.length > 1)) {
      throw new HandlerLookupError({
        event,
        registered: registered.length,
      },);
    }
    // The host keeps every handler Pi was given without naming an event's
    // payload type, so the plugin names the shape its own event carries.
    /* oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the recorded handler is the one Pi was given for this event; the plugin names the event's payload type it registered against. */
    return handler as unknown as THandler;
  };
}

//endregion The lookup
