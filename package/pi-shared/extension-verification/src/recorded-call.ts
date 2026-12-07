/**
 What a fake host records when an extension reaches into it.

 One record is kept per call, in call order, whatever the member:
 a registration renders a name in the list a verification compares,
 and a read or a state change carries none.

 @module
 */

import type {
  ExtensionAPI,
  ExtensionEvent,
} from '@earendil-works/pi-coding-agent';

//region Names Pi owns

/**
 A member of Pi's extension interface.

 Every key the interface declares but its event bus is a call an extension can
 make, so this union follows the installed interface instead of restating it,
 and a member Pi adds becomes a member this package must answer for.

 @example
 ```ts
 const member: ExtensionMemberName = 'registerTool';
 ```
 */
export type ExtensionMemberName = Exclude<keyof ExtensionAPI, 'events'>;

/**
 An event name Pi's extension interface declares.

 The names come from the event payload union, because the interface's `on`
 overloads carry them per event and reaching through one overload would name a
 single event instead of all of them.

 @example
 ```ts
 const event: ExtensionEventName = 'agent_settled';
 ```
 */
export type ExtensionEventName = ExtensionEvent['type'];

//endregion Names Pi owns

//region What an extension hands over

/**
 A handler as this host keeps it.

 The parameters are `never` because the host records whichever handler Pi was
 given without naming any one event's payload type; a plugin names the shape its
 own event carries when it asks for the handler back, through
 `handlerFor()`.

 @example
 ```ts
 const handler: RecordedHandler = (event, context) => { void event; void context; };
 ```
 */
export type RecordedHandler = (
  event: never,
  context: never
) => unknown;

/**
 A tool as this host reads it when one is registered.

 The name is the registration identity the list records; the parameter schema
 stays `unknown` so a plugin narrows it with the guard its own tool uses.

 @example
 ```ts
 const tool: RecordedTool = { name: 'web_search' };
 ```
 */
export type RecordedTool = {
  /**
   Name the tool is registered under.
   */
  readonly name: string;
  /**
   Parameter schema the tool declares, when it declares one.
   */
  readonly parameters?: unknown;
};

/**
 A message an extension sent through the host.

 The message is kept whole, because a plugin's own test asserts what it
 delivered: the custom type names it in the registration list, and the content,
 the display flag and the details are what Pi was given. The options are kept as
 they were passed, for a plugin that asserts how a message was queued.

 @example
 ```ts
 const sent: SentMessage = { message: { customType: 'spawn-pi', content: 'done', display: true } };
 ```
 */
export type SentMessage = {
  /**
   Message the extension passed, as Pi types it.
   */
  readonly message: {
    /**
     Custom type the message is logged under.
     */
    readonly customType: string;
    /**
     What the message carries, as the extension passed it.
     */
    readonly content: unknown;
    /**
     Whether Pi shows the message to the user.
     */
    readonly display: boolean;
    /**
     Data the message carries for a renderer, when it carries any.
     */
    readonly details?: unknown;
  };
  /**
   Delivery options the extension passed beside the message.
   */
  readonly options?: unknown;
};

//endregion What an extension hands over

//region What the host recorded

/**
 One call an extension made into the fake host.

 @example
 ```ts
 const call: RecordedCall = { member: 'registerTool', arguments: [{ name: 'web_search' }], registration: 'tool:web_search' };
 ```
 */
export type RecordedCall = {
  /**
   Member of Pi's interface the call arrived at.
   */
  readonly member: ExtensionMemberName;
  /**
   Arguments the extension passed, in the order the interface declares them.
   */
  readonly arguments: readonly unknown[];
  /**
   The name this call adds to the registration list, for a call that registers
   something.
   */
  readonly registration?: string;
};

//endregion What the host recorded
