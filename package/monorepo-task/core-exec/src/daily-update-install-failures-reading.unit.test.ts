/**
 Controls for reading the JSON file `chromapm install --write-failed-tools` writes and for asking `chromapm` once
 whether its `install` knows the two options.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CommandOutcome,
  type DailyUpdateEffects,
  INSTALL_HELP_COMMAND,
  installHoldsFailedTools,
  NO_INSTALL_FAILURES,
  readInstallFailures,
  type UpdateCommand,
} from '../dist/final/node/testing.mjs';
import { fixture, } from './daily-update-checks-fixture.ts';

/**
 One failed tool id.
 */
const FAILED_ID = 'github:openinterpreter/openinterpreter';

/**
 Its reason, holding a line break.
 */
const FAILED_REASON = 'bin install (i) failed: the archive holds a link\nsecond line';

/**
 The help text a `chromapm` that knows both options prints.
 */
const HELP_WITH_OPTIONS = 'Options:\n  --failed-tools-keep-their-rows-of <OLD_LOCK>\n  --write-failed-tools <FILE>\n';

/**
 Builds effects whose `runCommand` is the test's own.

 @param runCommand - the scripted command runner

 @returns the effects
 */
function effectsWith(runCommand: (command: UpdateCommand,) => Promise<CommandOutcome>,): DailyUpdateEffects {
  /**
   The package fixture's effects.
   */
  const { effects, } = fixture({ tracked: {}, },);
  return {
    ...effects,
    runCommand,
  };
}

/**
 The outcome of a command that succeeded with the given standard output.

 @param output - its standard output

 @returns the outcome
 */
function succeeded(output: string,): CommandOutcome {
  return {
    exitCode: 0,
    timedOut: false,
    outputTail: output,
    outputScan: output,
    outputScanStandardOutput: output,
  };
}

await describe({
  name: 'reading the failed-tools JSON file and asking chromapm about the options',
  children: [
    it({
      name: 'reads the failed tools out of the JSON file and escapes a newline in a reason',
      fn: async () => {
        /**
         The document chromapm writes for one failed tool.
         */
        const document = JSON.stringify({ failed: [{ id: FAILED_ID, reason: FAILED_REASON, },], },);
        expect(readInstallFailures(document,),)
          .toEqual([{ id: FAILED_ID, reason: FAILED_REASON, heldBy: 'install', },],);
      },
    },),
    it({
      name: 'answers no failures for empty text and every malformed document',
      fn: async () => {
        expect(readInstallFailures('',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{not json}',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"other":1}',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"failed":{}}',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"failed":[{"id":"a"}]}',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"failed":[3]}',),).toBe(NO_INSTALL_FAILURES,);
      },
    },),
    it({
      name: 'asks chromapm install --help once for both install steps and tells the journal when it lacks the options',
      fn: async () => {
        /**
         The commands the stand-in received.
         */
        const ran: UpdateCommand[] = [];
        /**
         The journal lines.
         */
        const logged: string[] = [];
        /**
         Effects answering help without the two options.
         */
        const effects = effectsWith(async function noOptions(command,) {
          ran.push(command,);
          return succeeded('Usage: chromapm install [OPTIONS]',);
        },);
        const effectsWithJournal: DailyUpdateEffects = {
          ...effects,
          log: function log(line,) {
            logged.push(line,);
          },
        };
        expect(await installHoldsFailedTools(effectsWithJournal,),).toBe(false,);
        expect(await installHoldsFailedTools(effectsWithJournal,),).toBe(false,);
        expect(ran,).toEqual([INSTALL_HELP_COMMAND,],);
        expect(logged.join('\n',),).toContain('does not name both --failed-tools-keep-their-rows-of and --write-failed-tools',);
        expect(logged.join('\n',),).toContain('still fails its whole toolchain group as before',);
      },
    },),
    it({
      name: 'answers that chromapm knows both options when its help names them',
      fn: async () => {
        /**
         The commands the stand-in received.
         */
        const ran: UpdateCommand[] = [];
        /**
         Effects answering help with both options.
         */
        const effects = effectsWith(async function knowsOptions(command,) {
          ran.push(command,);
          return succeeded(HELP_WITH_OPTIONS,);
        },);
        expect(await installHoldsFailedTools(effects,),).toBe(true,);
        expect(await installHoldsFailedTools(effects,),).toBe(true,);
        expect(ran,).toEqual([INSTALL_HELP_COMMAND,],);
      },
    },),
  ],
},);
