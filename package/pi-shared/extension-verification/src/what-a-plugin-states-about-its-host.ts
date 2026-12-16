/**
 The options a plugin states about the host its verification hands to its
 extension, and the host it gets back.

 Every field here answers a point the fakes counted on 2026-12-01 decided
 differently, so a plugin keeps its own answer and this package decides none of
 them; `policy.ts` names each value with the plugins that behave that way. How a
 provider registration renders is not one of them: the host records a provider
 object under its own `id`, one rendering for every caller.

 @module
 */

import type {
  ExtensionAPI,
} from '@earendil-works/pi-coding-agent';

import type {
  InitialThinkingLevel,
} from './policy.ts';
import type { HandlerReader, } from './reading-a-handler-out-of-a-recording.ts';
import type {
  ExtensionEventName,
  ExtensionMemberName,
  RecordedCall,
  RecordedHandler,
  RecordedTool,
  SentMessage,
} from './recorded-call.ts';

//region What a plugin states

/**
 What a plugin states about itself when it asks for a host.

 The one required field is a point no shared behaviour can decide: four fakes
 reported a thinking level of `'high'` where four reported `'off'`.

 @example
 ```ts
 const options: FakeExtensionHostOptions = {
   thinkingLevel: 'off',
 };
 ```
 */
export type FakeExtensionHostOptions = {
  /**
   What `getThinkingLevel()` answers before an extension sets a level.
   */
  readonly thinkingLevel: InitialThinkingLevel;
  /**
   Called with every message the extension sends, beside the record the host
   keeps: the spy `bash-poke` and `spawn` inject today.
   */
  readonly onMessageSent?: (sent: SentMessage) => void;
  /**
   What `getSettings()` answers, for a plugin that reads settings while it
   registers; absent, the empty settings every fake of 2026-12-01 answered.
   */
  readonly settings?: ReturnType<ExtensionAPI['getSettings']>;
  /**
   What `getMcpServers()` answers, for a plugin that reads the servers another
   extension registered; absent, none, as every fake of 2026-12-01 answered.
   */
  readonly mcpServers?: ReturnType<ExtensionAPI['getMcpServers']>;
  /**
   The pending namespace list returned by the host fixture, independent of the registrations it records.
   */
  readonly pendingNamespaces?: ReturnType<ExtensionAPI['getPendingNamespaces']>;
};

//endregion What a plugin states

//region What a plugin reads back

/**
 The fake host an extension factory is called with, and its recordings.

 @example
 ```ts
 const host = createFakeExtensionHost({ thinkingLevel: 'off' });
 host.registrations();
 ```
 */
export type FakeExtensionHost = {
  /**
   The extension interface Pi hands a factory, whole.
   */
  readonly api: ExtensionAPI;
  /**
   Every call the extension made in order, or the calls to one member.
   */
  readonly calls: (member?: ExtensionMemberName) => readonly RecordedCall[];
  /**
   The registration list, in the order the extension registered things.
   */
  readonly registrations: () => readonly string[];
  /**
   Every handler registered for one event, in registration order, none dropped.
   */
  readonly handlersFor: (event: ExtensionEventName) => readonly RecordedHandler[];
  /**
   The one handler an event carries.

   The type parameter is the event's payload and answer, which only the plugin
   knows: it names what it registered the handler for, and the host answers the
   handler Pi was given. An event that carries none or more than one throws
   `HandlerLookupError`; a plugin that wants to pick among several reads
   `handlersFor()`.
   */
  readonly handlerFor: HandlerReader;
  /**
   Every message the extension sent, in the order it sent them.
   */
  readonly sentMessages: () => readonly SentMessage[];
  /**
   Every tool the extension registered, in registration order.
   */
  readonly tools: () => readonly RecordedTool[];
};

//endregion What a plugin reads back
