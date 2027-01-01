/**
 Settings write failure classification for the Qwen Token Plan Individual
 route: the marker lists and predicates that tell a transient contention
 refusal, a deferral past the host's open reload transaction, and a permanent
 refusal apart. @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

//region Transient contention

/**
 Message fragments marking one settings write as a transient failure worth
 retrying, each quoted from the tool that throws it:

 - `atomic-write: timed out waiting for the writer lock at `: `@deepseek-ai/dsh-atomic-write` `withFileLock` gave up its `DEFAULT_LOCK_WAIT_MS` wait on the profile writer lock, which a boot-time or plugin-manager writer holds across a loader reload.
 - `Configuration entry changed during reload`, `Configuration entry is no longer available`, `Configuration plugin is no longer active`: `@deepseek-ai/dsh-config-editor` `ConfigEditor.edit` refused mid-recompose; the next attempt re-reads the entry.

 Every other refusal (no `llm-pi-ai` entry, a config overridden by a home
 patch, a schema rejection) is permanent and surfaces immediately without
 burning the retry budget.
 */
export const QWEN_TOKEN_PLAN_INDIVIDUAL_SETTINGS_WRITE_TRANSIENT_FAILURE_MARKERS: readonly string[] = [
  'atomic-write: timed out waiting for the writer lock at ',
  'Configuration entry changed during reload',
  'Configuration entry is no longer available',
  'Configuration plugin is no longer active',
];

/**
 Whether one failed settings write is a transient contention shape, keyed on
 the message text of the throwing tool because `@deepseek-ai/dsh-atomic-write`
 and `@deepseek-ai/dsh-config-editor` throw plain `Error`s with no class to
 discriminate on.

 @param error - caught failure from `settings.update`

 @returns whether the write earns another attempt

 @example
 ```ts
 isTransientQwenTokenPlanIndividualSettingsWriteFailure({
   error: new Error('atomic-write: timed out waiting for the writer lock at /x/package.json.lock'),
 });
 ```
 */
export function isTransientQwenTokenPlanIndividualSettingsWriteFailure({
  error,
}: {
  readonly error: unknown;
}): boolean {
  /**
   Rendered failure text the markers are matched against.
   */
  const text = caughtValueText(error);
  return QWEN_TOKEN_PLAN_INDIVIDUAL_SETTINGS_WRITE_TRANSIENT_FAILURE_MARKERS
    .some(function byMarker(marker) {
      return text.includes(marker);
    });
}

//endregion Transient contention

//region Reload-transaction deferral

/**
 Message fragments marking one settings write as deferred past the host's open
 reload transaction rather than failed, each quoted from the tool that throws
 it:

 - `HMR transactions cannot be nested`: `@deepseek-ai/dsh-hmr` `runExclusive`
   refuses the `@deepseek-ai/dsh-config-editor` `ConfigEditor.edit` write while
   the calling chain already runs inside a reload transaction
   (`dsh-hmr` `lib/index.js:749`). The refusing chain keeps that transaction's
   async context for the rest of its life (2026-11-11: both mount writes of one
   refresh refused together at 2026-11-11T15:54:00Z on the live web host), so an
   in-chain retry can never land and the write must be re-rooted outside.

 The plugin-manager composes this plugin inside exactly that transaction on
 every `set_plugin`, `install_bundle`, and `set_bundle`
 (`dsh-plugin-manager` `configure` → `runExclusive`), so this is the shape a
 live re-trigger takes.
 */
export const QWEN_TOKEN_PLAN_INDIVIDUAL_SETTINGS_WRITE_DEFERRAL_MARKERS: readonly string[] = [
  'HMR transactions cannot be nested',
];

/**
 Whether one failed settings write is a deferral past the host's open reload
 transaction, keyed on the message text of the throwing tool because
 `@deepseek-ai/dsh-hmr` throws a plain `Error` with no class to discriminate on.

 @param error - caught failure from `settings.update`

 @returns whether the write is owed a retry from outside that transaction

 @example
 ```ts
 isQwenTokenPlanIndividualSettingsWriteDeferral({
   error: new Error('HMR transactions cannot be nested'),
 });
 ```
 */
export function isQwenTokenPlanIndividualSettingsWriteDeferral({
  error,
}: {
  readonly error: unknown;
}): boolean {
  /**
   Rendered failure text the markers are matched against.
   */
  const text = caughtValueText(error);
  return QWEN_TOKEN_PLAN_INDIVIDUAL_SETTINGS_WRITE_DEFERRAL_MARKERS
    .some(function byMarker(marker) {
      return text.includes(marker);
    });
}

//endregion Reload-transaction deferral
