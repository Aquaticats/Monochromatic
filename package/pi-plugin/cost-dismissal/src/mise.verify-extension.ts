/**
 Verifies what the built pi cost-dismissal extension registers with Pi.

 The `verify:extension` task of this package has named this file since
 `094f868e2b` (2026-10-29) wrote the task, and no round had written the file, so
 the task failed with `MODULE_NOT_FOUND` on every run until 2026-12-06.

 Two states are verified, because the extension has two, and the file's own doc
 names both: the default factory the Pi run loads registers nothing while the
 extension is off, and {@link recordCostDismissals}, which
 `package/pi-plugin/cost-dismissal/src/index.ts` says is the one call that turns
 the extension on again, registers one handler on each of its four events.

 The off state is stated as an empty expectation with `unexpectedRegistrations:
 'refused'`, so a registration the off extension must not make fails the task by
 name instead of passing as an extra.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import {
  type ExtensionEventName,
  type RegistrationOutcome,
  createFakeExtensionHost,
  verifyBuiltExtension,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Exports this package's module promises beside its factory.

 `recordCostDismissals` is the recorder the extension's doc names as the one
 call that turns it on again, and the on-state check below drives it.
 */
const REQUIRED_EXPORTS = ['recordCostDismissals',] as const;

/**
 Events the recorder registers one handler on each of while the extension is on.

 The four are the ones `index.ts` passes to `pi.on`, in the order it registers
 them: the finished assistant message the prose is folded out of, the two tool
 boundaries, and the turn that ends with no action.
 */
const EVENTS_THE_RECORDER_REGISTERS: readonly ExtensionEventName[] = [
  'message_end',
  'tool_call',
  'tool_result',
  'turn_end',
];

/**
 Registration names the recorder makes while the extension is on, one per event,
 in the order it registers them.
 */
const EXPECTED_RECORDER_REGISTRATIONS: readonly string[] = EVENTS_THE_RECORDER_REGISTERS
  .map(function asAnEventRegistration(event,) {
    return `event:${event}`;
  },);

/**
 Host answers no built extension of this package reads.

 The off extension registers handlers and nothing else, and the on-state
 recorder registers handlers and nothing else, so neither reads the thinking
 level, registers a provider, reads settings or reads another extension's MCP
 servers. The two fields the host requires are stated all the same, with the
 values the two fakes that answer them differently were given on 2026-12-01.
 */
const HOST_ANSWERS_NOTHING_BOTH_STATES_READ = {
  recordsProviderAs: 'name-or-provider-id',
  thinkingLevel: 'off',
} as const;

//endregion Constants

//region The on-state check

/**
 What the built module must carry for the on-state check.
 */
type ModuleThatRecordsCostDismissals = {
  /**
   The recorder, which registers the four events while the extension is on.

   @param pi - pi extension API the recorder registers against
   */
  readonly recordCostDismissals: (pi: ExtensionAPI,) => void;
};

/**
 Whether a built module carries the recorder this package's module exports.

 @param value - namespace the runner imported the built file as

 @returns whether the module carries a callable `recordCostDismissals`

 @example
 ```ts
 if (isModuleThatRecordsCostDismissals(module)) module.recordCostDismissals(host.api);
 ```
 */
function isModuleThatRecordsCostDismissals(
  value: unknown,
): value is ModuleThatRecordsCostDismissals {
  if ((value === null) || ((typeof value) !== 'object')) return false;
  return (typeof Reflect.get(
    value,
    'recordCostDismissals',
  )) === 'function';
}

/**
 Drives the recorder the fix calls, on a host of its own, and refuses a
 registration list other than the four events.

 The runner compares the off state before this runs, so the recorder's own
 registrations neither join nor hide that comparison. A host of its own is what
 keeps them apart.

 @param outcome - the host, module and registrations the runner recorded

 @throws when the built module carries no recorder, or the recorder registers
 other than one handler on each of its four events

 @example
 ```ts
 await registersOneHandlerPerEventWhenTurnedOn({ host, module, registrations });
 ```
 */
async function registersOneHandlerPerEventWhenTurnedOn(
  {
    module,
  }: RegistrationOutcome,
): Promise<void> {
  if (!isModuleThatRecordsCostDismissals(module,)) {
    throw new Error(
      'the built module exports no callable `recordCostDismissals` for the on-state check',
    );
  }
  /**
   Host the recorder registers against, apart from the one the runner compared.
   */
  const recorderHost = createFakeExtensionHost(HOST_ANSWERS_NOTHING_BOTH_STATES_READ,);
  module.recordCostDismissals(recorderHost.api,);
  /**
   Registrations the recorder made, in the order it made them.
   */
  const registered = recorderHost.registrations();
  /**
   True when the recorder made exactly the stated registrations, once each.
   */
  const asStated = (registered.length === EXPECTED_RECORDER_REGISTRATIONS.length)
    && registered.every(function atTheStatedPlace(name, index,) {
      return name === EXPECTED_RECORDER_REGISTRATIONS[index];
    },);
  if (asStated) return;
  throw new Error(
    `the built extension's recordCostDismissals registered ` +
      `[${registered.join(', ',)}], ` +
      `not the ${EXPECTED_RECORDER_REGISTRATIONS.join(', ',)} it registers ` +
      `when the extension is on`,
  );
}

//endregion The on-state check

//region Verification

/**
 What the verification proved.

 @throws when the built module is not an extension, carries no recorder, the off
 factory registers anything, or the recorder registers other than its four events

 @example
 ```sh
 mise run //package/pi-plugin/cost-dismissal:verify:extension
 ```
 */
const { message, } = await verifyBuiltExtension({
  subject: 'pi cost-dismissal built extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  // Empty on purpose: the extension is off by the owner's word of 2026-12-02,
  // and `index.ts` keeps its default factory registering nothing.
  expectedRegistrations: [],
  requires: REQUIRED_EXPORTS,
  // An extension that registers nothing must register nothing: with the
  // expectation empty, every registration is one this package refuses.
  unexpectedRegistrations: 'refused',
  // Neither state of this extension sets `HOME`, reads a user's Pi settings or
  // changes the working folder; the off factory touches the API nowhere.
  processState: 'unchanged',
  host: HOST_ANSWERS_NOTHING_BOTH_STATES_READ,
  afterRegistration: registersOneHandlerPerEventWhenTurnedOn,
},);

console.log(`${message}while the extension is off; its recorder registers ` +
  `${EXPECTED_RECORDER_REGISTRATIONS.join(', ',)}`,);

//endregion Verification
