/**
 The options a plugin states about the host its verification hands to its
 extension, and the host it gets back.

 Every field here answers a point two of the fakes counted on 2026-12-01 decided
 differently, so a plugin keeps its own answer and this package decides none of
 them; `policy.ts` names each value with the plugins that behave that way.

 @module
 */

import type {
  ExtensionAPI,
} from '@earendil-works/pi-coding-agent';

import type {
  InitialThinkingLevel,
  ProviderRecording,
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

 The two required fields are the points no shared behaviour can decide: two fakes
 recorded a provider registration three ways between them, and four reported a
 thinking level of `'high'` where four reported `'off'`.

 @example
 ```ts
 const options: FakeExtensionHostOptions = {
   recordsProviderAs: 'name-or-provider-id',
   thinkingLevel: 'off',
 };
 ```
 */
export type FakeExtensionHostOptions = {
  /**
   How a provider registration renders in the registration list.
   */
  readonly recordsProviderAs: ProviderRecording;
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
};

//endregion What a plugin states

//region What a plugin reads back

/**
 The fake host an extension factory is called with, and its recordings.

 @example
 ```ts
 const host = createFakeExtensionHost({ recordsProviderAs: 'name-or-provider-id', thinkingLevel: 'off' });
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
   The handler a plugin names, read by the lookup that plugin states.

   The type parameter is the event's payload and answer, which only the plugin
   knows: it names what it registered the handler for, and the host answers the
   handler Pi was given.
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
