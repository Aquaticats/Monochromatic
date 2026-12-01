/**
 The fake Pi extension host: one object Pi's own interface types whole.

 It is the answer to the twenty-two fakes that cast a partial object with
 `as unknown as ExtensionAPI` and the six that typed a full one, counted over
 `package/pi-plugin` and `package/search-fetch/pi-plugin` on 2026-12-01.
A member Pi adds to `ExtensionAPI` is a compile error here and nowhere in a
plugin, and every plugin's verification reads the same recording of what a built
 extension registered.

 The members are built in two siblings, one for what registers something and one
 for what answers a read or changes state, and this file joins them into the
 interface's own type. A member either sibling drops is a compile error at that
 join, which is the one place a new member of Pi's interface has to be answered.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';

import { answerOrChange, } from './the-members-that-answer-a-read-or-change-state.ts';
import { readingAHandlerOutOf, } from './reading-a-handler-out-of-a-recording.ts';
import { registerSomething, } from './the-members-that-register-something.ts';
import { createRecording, } from './the-recording-a-host-keeps.ts';
import type {
  RecordedCall,
  RecordedHandler,
  RecordedTool,
  SentMessage,
} from './recorded-call.ts';
import type {
  FakeExtensionHost,
  FakeExtensionHostOptions,
} from './what-a-plugin-states-about-its-host.ts';

//region Building the host

/**
 Builds a fake Pi extension host that records what a built extension registers.

 Every member of `ExtensionAPI` is implemented, so the object is checked against
 the whole interface the installed Pi declares: a member Pi adds, removes or
 retypes fails this module's type check rather than a plugin's verification.

 A read answers what the caller opted into, a registration is recorded under the
 name a verification compares, and a state change is recorded without rendering a
 name.

 @param options - what no shared behaviour can decide for a plugin

 @returns the host and its recordings

 @example
 ```ts
 const { api, registrations } = createFakeExtensionHost({ recordsProviderAs: 'name-or-provider-id', thinkingLevel: 'off' });
 registrations();
 ```
 */
export function createFakeExtensionHost(
  options: FakeExtensionHostOptions,
): FakeExtensionHost {
  /**
   Everything the extension did, appended by the members below.
   */
  const recording = createRecording();

  /**
   Pi's extension interface, typed whole, as this host answers it.
   */
  const api: ExtensionAPI = {
    ...registerSomething({
      recording,
      stated: options,
    },),
    ...answerOrChange({
      recording,
      stated: options,
    },),
  };

  return {
    api,
    calls: function callsOfMember(member,): readonly RecordedCall[] {
      return member === undefined
        ? recording.calls()
        : recording.calls(member,);
    },
    registrations: recording.registrations,
    handlersFor: function handlersOfEvent(event,): readonly RecordedHandler[] {
      return [...recording.handlersByEvent
        .get(event,)
        ?? [],];
    },
    handlerFor: readingAHandlerOutOf(recording,),
    sentMessages: function messagesSent(): readonly SentMessage[] {
      return [...recording.messages,];
    },
    tools: function registeredTools(): readonly RecordedTool[] {
      return [...recording.tools,];
    },
  };
}

//endregion Building the host
