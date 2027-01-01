/**
 Runs this repository's own refresh of the built files Pi loads inside the factory Pi awaits before it imports the next plugin.

 Pi awaits the factory of every extension before it continues starting (`docs/extensions.md` of the installed
 `@earendil-works/pi-coding-agent` 1.10.0: "If the factory returns a `Promise`, Pi awaits it before continuing startup"), and it
 imports extension modules one at a time in settings order (`dist/core/extensions/loader.js`). The plugin therefore awaits this
 refresh inside its factory, so the later plugins' imports read the files it rebuilt and Pi is never reloaded.

 The refresh is not reimplemented here. It is the same command by hand
 (`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:refresh-pi-plugins`), which resolves the main checkout from the folder it is run in, reads
 the commit that checkout stands at, and rebuilds what owes a build. This module only starts it, runs it in the checkout this plugin
 was loaded from (whatever folder Pi was started in), and turns what it said into one line.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  dirname,
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import {
  promisify,
} from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

//region Constants

/**
 The driver's by-hand refresh, from the folder this plugin's entry sits in.

 The plugin sits at `<checkout>/package/pi-plugin/refresh-before-load/src/index.ts`, so three folders up is `<checkout>/package`.

 The entry is TypeScript that Node runs directly, and it resolves its own dependencies from the checkout it lives in, so nothing of the
 driver is imported into Pi's own loader.
 */
const REFRESH_ENTRY_IN_A_CHECKOUT: readonly string[] = [
  '..',
  '..',
  '..',
  'pi-shared',
  'subagent-driver',
  'src',
  'refresh-the-built-files-of-the-pi-plugins.ts',
];

/**
 The folders between this plugin's own `src` folder and the checkout it was loaded from.

 `src`, the plugin's folder, `pi-plugin`, `package`, and there the checkout is. A session may be started anywhere, so the refresh is
 given this folder and never the one Pi was started in.
 */
const FOLDERS_ABOVE_THE_PLUGIN_IN_ITS_CHECKOUT: readonly string[] = [
  '..',
  '..',
  '..',
  '..',
];

/**
 The word the refresh understands as "say nothing when every built file is already current", so a start that has nothing to do prints
 nothing at all.
 */
const QUIET_WHEN_CURRENT = '--quiet-when-current';

/**
 What a command exited with, which a killed or unstartable command reports as a status no shell produces.
 */
export const STATUS_OF_A_COMMAND_THAT_DID_NOT_RUN = -1;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How long the refresh may run before this start stops it.

 This is read from the refresh's own bounds: one build is bounded at 120 seconds by the driver
 (`building-every-pi-plugin-that-owes-a-build.ts`), the plugins are built at once, and a start that meets another start's refresh
 waits up to 60 seconds for it (`the-record-and-the-claim-of-a-pi-plugins-refresh.ts`), which leaves 180 seconds for one round plus
 that wait. The person's start waits for the refresh now, and this bound keeps a wedged child process from holding the start past the
 refresh's own bounds.

 The refresh's own bound is the one that stops a build; this one only keeps a wedged child process from outliving it.
 */
const REFRESH_SECONDS = 180;

/**
 How much of the refresh's standard error is kept. The refresh prints one line per plugin it rebuilt or could not, and seventeen is
 its whole list, so this bound is far above what it says.
 */
const KEPT_BYTES = 1_048_576;

/**
 `execFile` with a promise result, which never goes through a shell. Typed through Node's own adapter contract, because the generic
 `promisify(execFile)` form trips `strict-void-return`
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs the refresh without a shell and waits for it to end.
 */
const execFileWithAPromise: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

//endregion Constants

//region Types

/**
 What one command answered, in the shape this module reads.
 */
export type AnswerOfARefresh = {
  /**
   What the command exited with, which is {@link STATUS_OF_A_COMMAND_THAT_DID_NOT_RUN} when the operating system ended it or it
   could not be started.
   */
  readonly status: number;

  /**
   What the command wrote on its standard error, which is where the refresh says what it rebuilt or what stopped it.
   */
  readonly stderr: string;

  /**
   What this module knows about the end that the command did not say itself, such as its own bound stopping it. Empty or absent
   when the command answered on its own.
   */
  readonly problem?: string;
};

/**
 How a refresh is started, which a test replaces with an answer of its own.
 */
export type RunARefresh = (options: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
},) => Promise<AnswerOfARefresh>;

/**
 What a refresh before a load did, as the session is told it.
 */
export type RefreshBeforeLoad = {
  /**
   The lines the refresh printed, in its own words, which name what it rebuilt or what stopped it. Empty when every built file was
   already current.
   */
  readonly lines: readonly string[];

  /**
   What went wrong that the refresh did not say itself: a plugin folder that holds no refresh, or a command that ended without a word.
   Empty when the refresh answered.
   */
  readonly problem: string;

  /**
   Whether the refresh changed a built file, which is the one state worth showing the person the refresh's own line for.
   */
  readonly rebuilt: boolean;
};

//endregion Types

//region Running the refresh

/**
 The refresh's entry, resolved from the file that holds this plugin's own code.

 @param entryUrl - the URL of the module that was loaded, which is inside the checkout this plugin came from

 @returns the absolute path of the driver's by-hand refresh

 @example
 ```ts
 const entry = refreshEntryOf({ entryUrl: import.meta.url, },);
 ```
 */
export function refreshEntryOf({ entryUrl, }: { readonly entryUrl: string; },): string {
  /**
   The folder of the module that was loaded, which is this plugin's `src` folder.
   */
  const folder = dirname(fileURLToPath(entryUrl,),);
  return join(
    folder,
    ...REFRESH_ENTRY_IN_A_CHECKOUT,
  );
}

/**
 Starts the driver's by-hand refresh in a folder, with the word that keeps a start quiet when nothing needed doing.

 @param command - the program to start

 @param words - the words it is given

 @param folder - the folder it runs in

 @returns what the command exited with and what it wrote on its standard error

 @example
 ```ts
 const answered = await runTheRefresh({ command: process.execPath, words: [entry, '--quiet-when-current'], folder: checkout, },);
 ```
 */
async function runTheRefresh({
  command,
  words,
  folder,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
},): Promise<AnswerOfARefresh> {
  try {
    /**
     What the command answered, which is a rejection for every status but zero.
     */
    const answered = await execFileWithAPromise(
      command,
      [...words,],
      {
        cwd: folder,
        encoding: 'utf8',
        maxBuffer: KEPT_BYTES,
        timeout: REFRESH_SECONDS * MILLISECONDS_PER_SECOND,
      },
    );
    return {
      status: 0,
      stderr: answered.stderr,
    };
  }
  catch (error) {
    // `execFile` rejects for a non-zero status, for a timeout and for a command that could not be started, and the three carry the
    // standard error in the same field. The refresh itself says what it rebuilt before it exits non-zero, so that text is the answer; a
    // command that was never started has no text of its own, and the operating system's message is what a person is told instead.
    /**
     What the rejection carries, read as the fields Node and the operating system put there rather than asserted into a shape of mine.
     */
    const status = exitStatusIn({ error, },);
    /**
     What the command wrote before it ended, which the rejection carries when it wrote anything.
     */
    const standardError = standardErrorIn({ error, },);
    /**
     What this module knows about the end when its own bound stopped the command.
     */
    const problem = killedByItsOwnBoundIn({ error, },)
      ? `the refresh of the Pi plugins exceeded its bound of ${String(REFRESH_SECONDS,)} seconds and was stopped`
      : '';
    return {
      status,
      stderr: standardError,
      ...(problem === '' ? {} : { problem, }),
    };
  }
}

/**
 Reads whether the bound `execFile` was given is what ended the command, which Node reports as `killed`.

 @param error - what the command's promise refused with

 @returns whether this module's bound stopped the command

 @example
 ```ts
 const killed = killedByItsOwnBoundIn({ error },);
 ```
 */
function killedByItsOwnBoundIn({ error, }: { readonly error: unknown },): boolean {
  if ((!Error.isError(error)) || (!('killed' in error))) {
    return false;
  }
  return error.killed === true;
}

/**
 Reads the status a rejection carries.

 @param error - what the command's promise refused with

 @returns the status, or {@link STATUS_OF_A_COMMAND_THAT_DID_NOT_RUN} when the rejection reports no exit status

 @example
 ```ts
 const status = exitStatusIn({ error },);
 ```
 */
function exitStatusIn({ error, }: { readonly error: unknown },): number {
  if ((!Error.isError(error)) || (!('code' in error))) {
    return STATUS_OF_A_COMMAND_THAT_DID_NOT_RUN;
  }
  return (typeof error.code) === 'number' ? error.code : STATUS_OF_A_COMMAND_THAT_DID_NOT_RUN;
}

/**
 Reads what a rejection carries on its standard error.

 @param error - what the command's promise refused with

 @returns what the command wrote, or the rejection's own words when it wrote nothing

 @example
 ```ts
 const stderr = standardErrorIn({ error },);
 ```
 */
function standardErrorIn({ error, }: { readonly error: unknown },): string {
  if ((!Error.isError(error)) || (!('stderr' in error))) {
    return caughtValueText(error,);
  }
  return (typeof error.stderr) === 'string' ? error.stderr : caughtValueText(error,);
}

/**
 The checkout this plugin was loaded from, which is the one whose built files it refreshes.

 The plugin sits at `<checkout>/package/pi-plugin/refresh-before-load/src/index.ts`, so the checkout is four folders above the folder the
 loaded module sits in. It is read from the module's own URL rather than from `process.cwd()`, because the folder Pi was started in is
 where the person was, not where this repository's plugins are: a session started in another repository, or in a folder with no
 repository above it, owes the same refresh of this checkout.

 @param entryUrl - the URL of the module that was loaded

 @returns the absolute path of the checkout holding this plugin

 @example
 ```ts
 const checkout = checkoutOf({ entryUrl: import.meta.url, },);
 ```
 */
export function checkoutOf({ entryUrl, }: { readonly entryUrl: string; },): string {
  /**
   The module's own file, which is inside the checkout's `package/pi-plugin/refresh-before-load/src` folder.
   */
  const modulePath = fileURLToPath(entryUrl,);
  return join(
    dirname(modulePath,),
    ...FOLDERS_ABOVE_THE_PLUGIN_IN_ITS_CHECKOUT,
  );
}

/**
 Turns what the refresh printed into the lines a session shows.

 @param answered - what the command exited with and wrote

 @returns the lines, and the problem when the command ended without saying one

 @example
 ```ts
 const { lines } = linesOfTheAnswer({ answered: { status: 0, stderr: 'pi plugins: …\n' }, });
 ```
 */
export function linesOfTheAnswer({ answered, }: { readonly answered: AnswerOfARefresh; },): RefreshBeforeLoad {
  /**
   What the refresh said, one line per thing it rebuilt or could not.
   */
  const lines = answered.stderr
    .split('\n',)
    .filter(function isNotEmpty(line,) {
      return line.trim()
        .length
        > 0;
    },);
  /**
   What this module knows about the end that the command did not say itself, or the empty string.
   */
  const boundProblem = answered.problem ?? '';
  if (boundProblem !== '') {
    return {
      lines,
      problem: boundProblem,
      rebuilt: false,
    };
  }
  if ((lines.length === 0) && (answered.status !== 0)) {
    return {
      lines,
      problem: `the refresh of the Pi plugins ended with status ${String(answered.status,)} and said nothing`,
      rebuilt: false,
    };
  }
  return {
    lines,
    problem: '',
    rebuilt: saidItRebuilt({
      answered,
      lines,
    },),
  };
}

/**
 Says whether an answer means that a built file changed.

 Asked to be quiet when every built file is current, the refresh prints a line only when it rebuilt one, and it exits zero only when
 every file is the one the checkout's commit would produce (`refresh-the-built-files-of-the-pi-plugins.ts`, `NOT_CURRENT_STATUS`). So a
 zero status with a line is a rebuild, and every other combination is a refusal or nothing at all.

 @param answered - what the command exited with

 @param lines - the lines it printed

 @returns whether a built file changed

 @example
 ```ts
 const rebuilt = saidItRebuilt({ answered: { status: 0, stderr: 'pi plugins: 1 of 18 …' }, lines: ['pi plugins: 1 of 18 …'], },);
 ```
 */
function saidItRebuilt({
  answered,
  lines,
}: {
  readonly answered: AnswerOfARefresh;
  readonly lines: readonly string[];
},): boolean {
  return (answered.status === 0) && (lines.length > 0);
}

/**
 Brings the built files of this repository's plugins up to date, before Pi imports the next one.

 A plugin is loaded from source, so this cannot itself be stale, and it is expected to be the first extension Pi imports: a plugin
 listed earlier in the settings is imported before it. That ordering cannot be promised from here; `README.md` says what was measured
 and what it depends on.

 Nothing here refuses a start. A folder that holds no refresh, a command that cannot be started, and a refresh that says nothing while
 exiting non-zero all end in a line for the session, and Pi then loads the plugins it was going to load.

 @param entryUrl - the URL of the module holding this plugin, which names the checkout whose refresh runs

 @param runRefresh - how the refresh is started, which a test replaces

 @returns the lines to show, or nothing when every built file was already current

 @example
 ```ts
 const outcome = await refreshThePiPluginsBeforePiLoadsThem({ entryUrl: import.meta.url, },);
 ```
 */
export async function refreshThePiPluginsBeforePiLoadsThem({
  entryUrl,
  runRefresh = runTheRefresh,
}: {
  readonly entryUrl: string;
  readonly runRefresh?: RunARefresh;
},): Promise<RefreshBeforeLoad> {
  /**
   The driver's by-hand refresh, which is run in the checkout this plugin was loaded from.
   */
  const entry = refreshEntryOf({ entryUrl, },);
  try {
    /**
     What the refresh answered.
     */
    const answered = await runRefresh({
      command: process.execPath,
      words: [
        entry,
        QUIET_WHEN_CURRENT,
      ],
      folder: checkoutOf({ entryUrl, },),
    },);
    return linesOfTheAnswer({ answered, },);
  }
  catch (error) {
    // A refresh a test hands in may throw instead of answering, and a start must still go ahead.
    return {
      lines: [],
      problem: `the refresh of the Pi plugins could not be started: ${String(error,)}`,
      rebuilt: false,
    };
  }
}

//endregion Running the refresh
