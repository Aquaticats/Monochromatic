/**
 Reading the JSON report `chromapm install --write-failed-tools <file>` writes, and asking the installed `chromapm`
 once whether it knows the two options that hold back only the failed tools' rows.

 @module
 */

import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import {
  INSTALL_TIMEOUT_MS,
  type UpdateCommand,
} from './daily-update-plan-shapes.ts';
import type { HeldTool, } from './daily-update-update-report.ts';

//region Constants

/**
 Option naming the old lock whose rows failed tools keep.
 */
export const FAILED_TOOLS_KEEP_THEIR_ROWS_OPTION = '--failed-tools-keep-their-rows-of';

/**
 Option naming the JSON file the install always writes.
 */
export const WRITE_FAILED_TOOLS_OPTION = '--write-failed-tools';

/**
 Command that asks `chromapm` which `install` options it knows.
 */
export const INSTALL_HELP_COMMAND: UpdateCommand = {
  label: 'chromapm install --help',
  argv: [
    'chromapm',
    'install',
    '--help',
  ],
  timeoutMs: INSTALL_TIMEOUT_MS,
};

/**
 Answer of {@link readInstallFailures} for text that names no readable failed-tool list.
 */
export const NO_INSTALL_FAILURES: unique symbol = Symbol('failed-tool list absent or not the agreed JSON shape',);

/**
 Answers of the one help question, per journal writer of a run.
 */
const supportByLog = new WeakMap<DailyUpdateEffects['log'], Promise<boolean>>();

//endregion Constants

//region Reading the JSON report

/**
 Whether a value read from JSON is an object record.

 @param value - the value to narrow

 @returns true when it is a record
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads the failed tools out of the JSON file `chromapm install --write-failed-tools` writes.

 @param text - the file's text

 @returns the failed tools, or {@link NO_INSTALL_FAILURES} when the text is not the agreed shape

 @example
 ```ts
 const failed = readInstallFailures('{"failed":[{"id":"node","reason":"no archive"}]}',);
 ```
 */
export function readInstallFailures(text: string,): readonly HeldTool[] | typeof NO_INSTALL_FAILURES {
  /**
   The parsed document.
   */
  let parsed: unknown = undefined;
  try {
    parsed = JSON.parse(text,);
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    return NO_INSTALL_FAILURES;
  }
  if ((!isRecord(parsed,)) || (!Array.isArray(parsed.failed,)))
    return NO_INSTALL_FAILURES;
  /**
   Failed tools read so far.
   */
  const failed: HeldTool[] = [];
  for (const entry of parsed.failed) {
    if ((!isRecord(entry,))
      || ((typeof entry.id) !== 'string')
      || ((typeof entry.reason) !== 'string'))
      return NO_INSTALL_FAILURES;
    failed.push({
      id: entry.id,
      reason: entry.reason,
      heldBy: 'install',
    },);
  }
  return failed;
}

//endregion Reading the JSON report

//region Asking whether chromapm knows the options

/**
 Asks the run's `chromapm` once whether its `install` knows both options, and says so in the journal when it does not.

 The probe can go once the `chromapm` row of `chromapm.lock.json` pins a release that has
 `--failed-tools-keep-their-rows-of` and `--write-failed-tools`, because the update then always runs a copy that knows
 them.

 @param effects - the outside world of the run

 @returns whether both options are in `chromapm install --help`

 @example
 ```ts
 if (await installHoldsFailedTools(effects,)) argv.push(WRITE_FAILED_TOOLS_OPTION, file,);
 ```
 */
export function installHoldsFailedTools(effects: DailyUpdateEffects,): Promise<boolean> {
  /**
   The answer already asked of this run, when there is one.
   */
  const known = supportByLog.get(effects.log,);
  if (known !== undefined)
    return known;
  /**
   The one question this run asks.
   */
  const asked = askInstallHelp(effects,);
  supportByLog.set(
    effects.log,
    asked,
  );
  return asked;
}

/**
 Runs `chromapm install --help` and reports whether both options are named.

 @param effects - the outside world of the run

 @returns whether both options are in the help text
 */
async function askInstallHelp(effects: DailyUpdateEffects,): Promise<boolean> {
  /**
   What the help command answered.
   */
  const answer = await effects.runCommand(INSTALL_HELP_COMMAND,);
  /**
   The help text from both streams.
   */
  const help = `${answer.outputScan}\n${answer.outputScanStandardOutput}`;
  /**
   Whether the command succeeded and names both options.
   */
  const supported = (answer.exitCode === 0)
    && help.includes(FAILED_TOOLS_KEEP_THEIR_ROWS_OPTION,)
    && help.includes(WRITE_FAILED_TOOLS_OPTION,);
  if (!supported) {
    effects.log(
      'chromapm install --help does not name both --failed-tools-keep-their-rows-of and --write-failed-tools, so '
        + 'a failed install still fails its whole toolchain group as before',
    );
  }
  return supported;
}

//endregion Asking whether chromapm knows the options
