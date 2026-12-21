/**
 The choices this package leaves to the plugin whose verification calls it, and
 the points where the host's own behaviour decides.

 Pi's extension interface was faked differently in four places, and issue 621
 lists them as defects or names them in its triage comment:
 a duplicate registration,
 an unexpected registration,
 the process-wide state a verification changes,
 and how a provider registration is recorded.
A fifth point, the thinking level a host reports before an extension sets one,
is answered two ways by the fakes counted on 2026-12-01.

 Two of those points are no longer a choice. A provider object names itself by
 its `id`, so that is the identity a registration records, and the host offers
 no other rendering. An event's handler is read only where exactly one is
 registered, so the host offers no lookup that picks one out of several.
The other three points stay a field a caller states,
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

 The shared default is `'off'`, which every verification of this repository
 states on 2026-12-06. `guardrail`, `neuralwatt`,
 `qwen-token-plan-individual` and `thinking-default` answered `'high'` on
 2026-12-01 only because their own fakes did, and none of those four extensions
 reads the level while it registers, so each of them states the default now and
 says beside the value what its extension does with the level.
 A verification whose extension does read the level before Pi's session selects
 one states the value that extension needs, and the sentence beside the value says
 why. This package takes the level as a value, so each caller keeps its own
 answer.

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
 `'home-restored'` sets `HOME` to a throwaway folder and clears
 `PI_CODING_AGENT_DIR` while the extension reads its settings. This keeps an
 explicit profile outside that temporary home out of the check too.

 Both variables and the working folder have their original values on return.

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
