/**
 Test support for current-time-context pi extension checks.

 The fake Pi host is the shared one:
 `createFakeExtensionHost()` from
 `@monochromatic-dev/pi-shared-extension-verification`, which the extension's
 verification calls too. This package used to carry a member-by-member copy of
 its own, and the two copies drifted from every other plugin's; what stays here
 is what only current-time-context's checks need, the `before_agent_start` event
 and the extension context the handler is driven with.

 @module
 */

import {
  type BeforeAgentStartEvent,
  type BeforeAgentStartEventResult,
  type ExtensionContext,
  type ExtensionHandler,
} from '@earendil-works/pi-coding-agent';

//region Types

/**
 Minimal handler signature for `before_agent_start` checks.
 */
export type BeforeAgentStartHandler = ExtensionHandler<BeforeAgentStartEvent, BeforeAgentStartEventResult>;

//endregion Types

//region Events and context

/**
 Creates minimal before-agent-start event for handler invocation.
 
 @returns before-agent-start event with empty prompt metadata
 
 @example
 ```typescript
 const event = createBeforeAgentStartEvent();
 ```
 */
function createBeforeAgentStartEvent(): BeforeAgentStartEvent {
  return {
    type: 'before_agent_start',
    messageType: 'user',
    prompt: 'Reply with ok.',
    systemPrompt: '',
    // Pi 0.87 hands handlers collection-complete options; `normalizeBuildSystemPromptOptions` is not exported.
    systemPromptOptions: {
      cwd: process.cwd(),
      selectedTools: [],
      hiddenTools: [],
      toolSnippets: {},
      toolGuidelines: {},
      promptGuidelines: [],
      appendSystemPrompt: '',
      sections: {},
      contextFiles: [],
      skills: [],
    },
  } satisfies BeforeAgentStartEvent;
}

/**
 Creates minimal extension context for handler invocation.
 
 @returns extension context unused by current-time handler
 
 @example
 ```typescript
 const ctx = createExtensionContext();
 ```
 */
function createExtensionContext(): ExtensionContext {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Mirrors @earendil-works/pi-coding-agent ExtensionContext at the test boundary; the current-time-context handler ignores ctx, so an empty stand-in suffices for registration verification.
  return {} as unknown as ExtensionContext;
}

//endregion Events and context

export {
  createBeforeAgentStartEvent,
  createExtensionContext,
};
