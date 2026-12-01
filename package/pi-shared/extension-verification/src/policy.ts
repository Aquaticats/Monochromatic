/**
 The choices this package leaves to the plugin whose verification calls it.

 Four points of Pi's extension interface are faked differently by the plugins'
 own verifications, and issue 621 lists them as defects or names them in its
 triage comment:
 a duplicate registration,
 an unexpected registration,
 the process-wide state a verification changes,
 and how a provider registration is recorded.
A fifth point, the thinking level a host reports before an extension sets one,
is answered two ways by the fakes counted on 2026-12-01.
This package decides none of them:
each is a field a caller must state,
and every value here is one a fake of 2026-12-01 already behaved like.

The doc comment of each value names the plugins that behave that way, so a
later round that moves one of them reads its own answer off this file.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import type { Provider, } from '@earendil-works/pi-ai';

//region The thinking level a host reports

/**
 What `getThinkingLevel()` answers before an extension changes the level.

 The fakes of 2026-12-01 disagreed: `guardrail`, `neuralwatt`,
 `qwen-token-plan-individual` and `thinking-default` answered `'high'`, and
 `advisor`, `current-time-context`, `search-fetch` and `spawn` answered `'off'`.
This package takes the level as a value, so each caller keeps its own answer.

 @example
 ```ts
 const level: InitialThinkingLevel = 'off';
 ```
 */
export type InitialThinkingLevel = ReturnType<ExtensionAPI['getThinkingLevel']>;

//endregion The thinking level a host reports

//region How a provider registration is recorded

/**
 How `registerProvider()` renders in the recorded registration list.

 The value each caller states is the rendering its own fake produced:
 `'name-or-complete-provider-marker'` is what `guardrail` and
 `thinking-default` record,
 `'name-or-provider-id'` is what `advisor`, `neuralwatt` and
 `qwen-token-plan-individual` record,
 and `'name-or-string-form'` is what `search-fetch` records.

 @example
 ```ts
 const recording: ProviderRecording = 'name-or-provider-id';
 ```
 */
export type ProviderRecording =
  | 'name-or-complete-provider-marker'
    | 'name-or-provider-id'
    | 'name-or-string-form';

/**
 Renders the provider identity a registration records.

 @param providerOrName - first argument the extension passed

 @param recordsProviderAs - how this caller records a provider

 @returns the identity that follows `provider:` in the registration list

 @example
 ```ts
 providerIdentity({ providerOrName: 'neuralwatt', recordsProviderAs: 'name-or-provider-id' });
 ```
 */
export function providerIdentity(
  {
    providerOrName,
    recordsProviderAs,
  }: {
    readonly providerOrName: Provider | string;
    readonly recordsProviderAs: ProviderRecording;
  },
): string {
  if ((typeof providerOrName) === 'string')
    return providerOrName;

  if (recordsProviderAs === 'name-or-string-form') {
    // `search-fetch` recorded `String(providerOrName)` for whatever it was given,
    // so an object renders as JavaScript's own default form here.
    /* oxlint-disable-next-line typescript/no-base-to-string -- the caller asked for this plugin's own rendering, which is the default string form of a provider object. */
    return String(providerOrName,);
  }

  if (recordsProviderAs === 'name-or-provider-id') {
    /**
     Identity a complete provider declares, when it declares one.
     */
    const id = Reflect.get(
      providerOrName,
      'id',
    );
    return (typeof id) === 'string' ? id : COMPLETE_PROVIDER_MARKER;
  }

  return COMPLETE_PROVIDER_MARKER;
}

/**
 Identity recorded for a provider registration that names none.

 `guardrail` and `thinking-default` record this word for every non-string
 argument, and the other two renderings fall back to it for an argument that is
 neither a provider name nor a provider carrying an id.

 @example
 ```ts
 const marker: string = COMPLETE_PROVIDER_MARKER;
 ```
 */
export const COMPLETE_PROVIDER_MARKER = 'complete-provider';

//endregion How a provider registration is recorded

//region How a handler is looked up

/**
 How a verification reads the handler one event carries.

 `agent-settled-notification` required exactly one handler and threw when a
 second was registered on 2026-12-01, which is `'exactly-one'`.
 `current-time-context`, `spawn`, `statusline` and `terminal-title` took the
 first of however many were registered, which is `'first'`.

 A plugin that wants another reading, such as the last handler registered,
 reads `handlersFor()` and picks its own.

 @example
 ```ts
 const lookup: HandlerLookup = 'exactly-one';
 ```
 */
export type HandlerLookup = 'exactly-one' | 'first';

//endregion How a handler is looked up

//region What a verification does about what it did not expect

/**
 What a verification does with a registration it did not expect.

 `search-fetch` refused one on 2026-12-01, which is `'refused'`.
 Every other verification of that date named only the registrations it expected,
 so an extra one passed, which is `'accepted'`.

 @example
 ```ts
 const handling: UnexpectedRegistrationHandling = 'accepted';
 ```
 */
export type UnexpectedRegistrationHandling = 'accepted' | 'refused';

//endregion What a verification does about what it did not expect

//region What a verification does with the state it runs under

/**
 What a verification does with the process-wide state it runs under.

 `'unchanged'` sets no `HOME` and leaves the working folder where it is, which is
 what twelve of the fourteen verifications that faked the host did on 2026-12-01: they set no `HOME`.
 `'home-restored'` sets `HOME` to a throwaway folder and puts back the one it
 found, which is what `guardrail` did.
 `'home-and-directory-left-changed'` sets `HOME` and moves the working folder to
 that folder and restores neither, which is what `search-fetch` did.

 A verification that sets `HOME` reads no user's Pi configuration through it.

 @example
 ```ts
 const state: ProcessStateHandling = 'home-restored';
 ```
 */
export type ProcessStateHandling =
  | 'unchanged'
    | 'home-restored'
    | 'home-and-directory-left-changed';

//endregion What a verification does with the state it runs under
