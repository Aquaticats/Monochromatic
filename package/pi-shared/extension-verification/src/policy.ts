/**
 The choices this package leaves to the plugin whose verification calls it, and
 the one point where the host's own behaviour decides.

 Pi's extension interface was faked differently in four places, and issue 621
 lists them as defects or names them in its triage comment:
 a duplicate registration,
 an unexpected registration,
 the process-wide state a verification changes,
 and how a provider registration is recorded.
A fifth point, the thinking level a host reports before an extension sets one,
is answered two ways by the fakes counted on 2026-12-01.

 How a provider registration is recorded is no longer a choice: a provider
 object names itself by its `id`, so that is the identity a registration
 records, and the host offers no other rendering.
The other four points stay a field a caller states,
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
 Renders the provider identity a registration records.

 A provider object names itself by its `id`, so one rendering answers every
 caller: the name a string carries, the `id` a provider object carries, and
 `COMPLETE_PROVIDER_MARKER` for an argument that carries neither.

 @param providerOrName - first argument the extension passed to `registerProvider()`

 @returns the identity that follows `provider:` in the registration list

 @example
 ```ts
 providerIdentity('neuralwatt'); // 'neuralwatt'
 providerIdentity(provider); // the provider's own id
 ```
 */
export function providerIdentity(providerOrName: Provider | string,): string {
  if ((typeof providerOrName) === 'string')
    return providerOrName;

  /**
   Identity the provider declares, when the value carries one.
   */
  const id: unknown = (providerOrName === null) || ((typeof providerOrName) !== 'object')
    ? undefined
    : Reflect.get(
      providerOrName,
      'id',
    );
  return (typeof id) === 'string' ? id : COMPLETE_PROVIDER_MARKER;
}

/**
 Identity recorded for a registration argument that names no provider.

 A name answers itself and a provider object answers its `id`; an argument that
 is neither, which is what a broken extension could pass, records this word.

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
 What a verification does with the process-wide state it runs under, which is also
 every value the type admits.

 `'unchanged'` sets no `HOME` and leaves the working folder where it is, which is
 what twelve of the fourteen verifications that faked the host did on 2026-12-01: they set no `HOME`.
 `'home-restored'` sets `HOME` to a throwaway folder and puts back the one it
 found, which is what `guardrail` did.
 `'home-and-directory-left-changed'` sets `HOME` and moves the working folder to
 that folder and restores neither, which is what `search-fetch` did.

 A verification that sets `HOME` reads no user's Pi configuration through it.

 A case that must run every value reads this list rather than typing a second
 one, so a value added later cannot escape it.

 @example
 ```ts
 const everyState: readonly ProcessStateHandling[] = PROCESS_STATE_HANDLINGS;
 ```
 */
export const PROCESS_STATE_HANDLINGS = [
  'unchanged',
  'home-restored',
  'home-and-directory-left-changed',
] as const;

/**
 One answer a verification gives about the process-wide state it runs under.

 @example
 ```ts
 const state: ProcessStateHandling = 'home-restored';
 ```
 */
export type ProcessStateHandling = (typeof PROCESS_STATE_HANDLINGS)[number];

//endregion What a verification does with the state it runs under
