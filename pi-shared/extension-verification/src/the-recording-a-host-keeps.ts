/**
 What one fake host records while a built extension registers against it.

 The recording is the seam between the host's members and the readings a
 verification compares: every member appends to it, and the host answers from it,
 so no member keeps a list of its own.

 @module
 */

import type {
  RecordedCall,
  RecordedHandler,
  RecordedTool,
  SentMessage,
} from './recorded-call.ts';

//region The recording

/**
 What a host keeps of the calls one extension made.

 @example
 ```ts
 const recording = createRecording();
 recording.registrations();
 ```
 */
export type HostRecording = {
  /**
   Appends one call to the recording.
   */
  readonly record: (call: RecordedCall) => void;
  /**
   Every call in arrival order, or the calls to one member.
   */
  readonly calls: (member?: RecordedCall['member']) => readonly RecordedCall[];
  /**
   The registration list, in the order the extension registered things.
   */
  readonly registrations: () => readonly string[];
  /**
   Handlers recorded per event name, in registration order.
   */
  readonly handlersByEvent: Map<string, RecordedHandler[]>;
  /**
   Messages the extension sent, in the order it sent them.
   */
  readonly messages: SentMessage[];
  /**
   Tools the extension registered, in registration order.
   */
  readonly tools: RecordedTool[];
};

/**
 Builds an empty recording.

 @returns a recording that grows as an extension calls the host

 @example
 ```ts
 const recording = createRecording();
 ```
 */
export function createRecording(): HostRecording {
  /**
   Every call the extension made, in arrival order.
   */
  const calls: RecordedCall[] = [];

  return {
    record: function record(call,): void {
      calls.push(call,);
    },
    calls: function callsOfMember(member,): readonly RecordedCall[] {
      return member === undefined
        ? [...calls,]
        : calls.filter(function isMember(call,) {
          return call.member === member;
        },);
    },
    registrations: function registrationNames(): readonly string[] {
      return calls.flatMap(function registrationOf(call,) {
        return call.registration === undefined ? [] : [call.registration,];
      },);
    },
    handlersByEvent: new Map(),
    messages: [],
    tools: [],
  };
}

/**
 Registers one handler for an event and records its registration name.

 Pi answers a registration with the way back out of it, which a plugin that
 unsubscribes renders as its own registration name.

 @param recording - the recording the handler joins

 @param event - event name the handler is registered for

 @param handler - handler the extension passed

 @example
 ```ts
 recordHandler({ recording, event: 'agent_settled', handler });
 ```
 */
export function recordHandler(
  {
    recording,
    event,
    handler,
  }: {
    readonly recording: HostRecording;
    readonly event: string;
    readonly handler: RecordedHandler;
  },
): void {
  /**
   Handlers this event already carries.
   */
  const existing = recording.handlersByEvent
    .get(event,)
    ?? [];
  recording.handlersByEvent
    .set(
    event,
    [
      ...existing,
      handler,
    ],
    );
  recording.record({
    member: 'on',
    arguments: [
      event,
      handler,
    ],
    registration: `event:${event}`,
  },);
}

//endregion The recording
