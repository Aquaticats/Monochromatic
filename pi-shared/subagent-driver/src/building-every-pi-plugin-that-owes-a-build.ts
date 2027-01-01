/**
 Building every plugin of this repository that owes Pi a built file, once one start has claimed the right to.

 A merge is one event however many starts meet it, so the builds of every plugin run at once and the bundler's own work on one package
 measured under a second. What each build answers decides three things: a file whose bytes changed is one a start now loads as `main`
 holds it, a build that failed leaves the file that was there and is named in one line, and a file that changed nothing is one the merge
 did not touch.

 A bundle is not always the whole of a package's build: three plugin packages write a file their bundle imports, and the package's own
 Pants targets say which target writes it. Those steps are run first, through Pants, in the order the package declares them
 (`./steps-a-plugin-declares-before-its-bundle.ts`), and a step that does not end at 0 keeps the bundler from running at all: a bundle
 made without the file the step writes is not the one the package's own build would produce, and writing it would replace the file Pi
 loads with bytes no commit produces.

 @module
 */

import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { RunCommand, } from './run-command.ts';
import {
  type BuiltFilesStamp,
  type PiPluginBuiltFile,
  lineOfAFailedRebuild,
  lineOfARefreshAnotherStartIsDoing,
  linesOfTheFilesRebuilt,
  stampIsCurrentFor,
} from './built-files-of-the-pi-plugins.ts';
import {
  fingerprintOf,
  keepTheStamp,
  stampIn,
} from './the-record-and-the-claim-of-a-pi-plugins-refresh.ts';
import { builtFileStampsOf, } from './the-record-of-the-last-refresh-of-the-pi-plugins.ts';
import type { PiPluginsRefresh, } from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
import { runTheStepsDeclaredBeforeTheBundle, } from './steps-a-plugin-declares-before-its-bundle.ts';
import { complaintOf, } from './the-complaint-of-a-failed-command.ts';

//region Constants

/**
 The file, beside a package's own sources, that emits the built entry. It is the command the package's own `build:js:node` task runs,
 named here because the task runner's nested commands measured 10.4 s a package against 0.6 s of rolldown, which is a start's delay
 and not a start's work. What those nested tasks run before the bundler is read from the package and run here instead of
 dropped (`./steps-a-plugin-declares-before-its-bundle.ts`), and a bundle that cannot load is caught by the start's own question about
 Pi.
 */
const BUILD_CONFIG_FILE = 'rolldown.node.config.ts';

/**
 The bundler's command line, below the main checkout.
 */
const BUNDLER_COMMAND_FILE_PARTS: readonly string[] = [
  'node_modules',
  'rolldown',
  'bin',
  'cli.mjs',
];

/**
 Words the bundler is given, which are the ones the repository's `build:js:node` task gives it.
 */
const BUNDLER_WORDS: readonly string[] = [
  '--configLoader',
  'native',
  '--config',
  BUILD_CONFIG_FILE,
];

/**
 Seconds one plugin's build may take. Rolldown reported 0.2 to 1.0 s a package on 2026-11-30, so a build still running after two
 minutes is one that will not end, and the start must not wait for it.
 */
const BUILD_SECONDS = 120;

/**
 How long between two looks at another start's refresh, which is a question of a file and costs a stat.
 */
const LOOK_AGAIN_MILLISECONDS = 100;

//endregion Constants

//region What one build answers

/**
 What one plugin's build answered.
 */
export type BuildAnswer = {
  /**
   The plugin whose built file was rebuilt.
   */
  readonly plugin: PiPluginBuiltFile;

  /**
   The fingerprint of the built file before this build, which differs from every other build's when the file was not there.
   */
  readonly before: string;

  /**
   The fingerprint of the built file after this build.
   */
  readonly after: string;

  /**
   Why the build failed, which is empty when it did not.
   */
  readonly reason: string;
};

//endregion What one build answers

//region Building one plugin

/**
 Builds one plugin, and says which of its bytes this build changed.

 @param mainCheckout - the checkout the bundler is run from

 @param plugin - the plugin whose built file is rebuilt

 @param run - how a command is run

 @returns the fingerprints before and after, and why the build failed when it did

 @example
 ```ts
 const answer = await buildOne({ mainCheckout: '/repo', plugin, run, },);
 ```
 */
export async function buildOne({
  mainCheckout,
  plugin,
  run,
}: {
  readonly mainCheckout: string;
  readonly plugin: PiPluginBuiltFile;
  readonly run: RunCommand;
},): Promise<BuildAnswer> {
  /**
   What the built file held before this build.
   */
  const before = await fingerprintOf({ path: plugin.builtFile, },);
  /**
   Why a step the package declares before it bundles did not end at 0, which is empty when every one of them ran.
   */
  const stepProblem = await runTheStepsDeclaredBeforeTheBundle({
    mainCheckout,
    run,
    plugin,
  },);
  if (stepProblem.length > 0) {
    // The bundler is not run: without the file the step writes it would either fail, which says less than the step's own words, or
    // bundle the stale copy of that file and replace the file Pi loads with bytes the package's own build would not produce. What is
    // read here is what the file holds, which is what this start loads.
    /**
     What the built file holds now, which no step of this build wrote.
     */
    const unbuilt = await fingerprintOf({ path: plugin.builtFile, },);
    return {
      plugin,
      before: before.fingerprint,
      after: unbuilt.fingerprint,
      reason: stepProblem,
    };
  }
  /**
   What the bundler answered, run in the package folder so its own config and its own imports resolve.
   */
  const answered = await run({
    command: process.execPath,
    words: [
      join(
        mainCheckout,
        ...BUNDLER_COMMAND_FILE_PARTS,
      ),
      ...BUNDLER_WORDS,
    ],
    folder: plugin.folder,
    timeoutMilliseconds: BUILD_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  /**
   What the built file holds now.
   */
  const after = await fingerprintOf({ path: plugin.builtFile, },);
  /**
   What the program said, taken from both ends of its complaint.
   */
  const complaint = complaintOf({ answered, },);
  /**
   Why this build failed, which is empty when it did not.
   */
  const reason = reasonOfABuild({
    plugin,
    before,
    after,
    answered,
    complaint,
  },);
  return {
    plugin,
    before: before.fingerprint,
    after: after.fingerprint,
    reason,
  };
}

/**
 What one built file held at a moment: its hash, and why it could not be read when it could not.
 */
type BuiltFileFingerprint = {
  /**
   The hash of what the file holds, which is empty when no file is there.
   */
  readonly fingerprint: string;

  /**
   What the reader answered when the file is there and cannot be read, absent when it could be read or is not there.
   */
  readonly problem?: string;
};

/**
 Reads what one build answered as the reason a start names, which is empty when the build left the file the plugin's sources produce.

 A build that never ran to an exit is one the runner already names: its own bound ended it, or no process could be started. A build that
 exited 0 and left no file is a failure too, because Pi loads a folder's entry only when the file exists and otherwise drops the plugin
 with no line of its own (`resolveExtensionEntries` in the installed `@earendil-works/pi-coding-agent`).

 @param plugin - the plugin whose file this build was asked for

 @param before - what the built file held before the build

 @param after - what it held after the build, which is empty when no file is there

 @param answered - what the bundler answered

 @param complaint - what the bundler said, taken from both ends of its standard error

 @returns why the build failed, or nothing when it left a file

 @example
 ```ts
 const reason = reasonOfABuild({ plugin, before, after, answered, complaint: '' },);
 ```
 */
function reasonOfABuild({
  plugin,
  before,
  after,
  answered,
  complaint,
}: {
  readonly plugin: PiPluginBuiltFile;
  readonly before: BuiltFileFingerprint;
  readonly after: BuiltFileFingerprint;
  readonly answered: {
    readonly status: number;
    readonly problem?: string;
  };
  readonly complaint: string;
},): string {
  if (answered.problem !== undefined) {
    return answered.problem;
  }
  if (answered.status !== 0) {
    return `${String(answered.status,)}${complaint.length === 0 ? '' : `: ${complaint}`}`;
  }
  if (after.fingerprint === '') {
    return `the build exited 0 and left no file at ${plugin.builtFile}`;
  }
  return before.problem
    ?? after.problem
    ?? '';
}

//endregion Building one plugin

//region Waiting for another start

/**
 The wait between two looks at another start's refresh.

 @example
 ```ts
 await waitBetweenTheLooks();
 ```
 */
async function waitBetweenTheLooks(): Promise<void> {
  await wait(LOOK_AGAIN_MILLISECONDS,);
}

/**
 Waits for the start that holds the claim, and says so when it is still building at the bound.

 @param mainCheckout - the checkout the other start is rebuilding

 @param head - the commit both starts want the files at

 @param waitBetweenLooks - how the wait between two looks is made

 @param claimWaitMilliseconds - how long this start waits

 @param lines - the lines this start already owes a reader

 @returns the lines to print and the plugins this start rebuilt, which is none

 @example
 ```ts
 const answer = await waitForAnotherStartsRefresh({ mainCheckout: '/repo', head, waitBetweenLooks, claimWaitMilliseconds: 0, lines: [], },);
 ```
 */
export async function waitForAnotherStartsRefresh({
  mainCheckout,
  head,
  waitBetweenLooks = waitBetweenTheLooks,
  claimWaitMilliseconds,
  lines,
}: {
  readonly mainCheckout: string;
  readonly head: string;
  readonly waitBetweenLooks?: () => Promise<void>;
  readonly claimWaitMilliseconds: number;
  readonly lines: readonly string[];
},): Promise<PiPluginsRefresh> {
  /**
   When this start stops waiting for the other one.
   */
  const deadline = Date.now() + claimWaitMilliseconds;
  /**
   How many looks fit before that instant, so the loop says of itself when it ends.
   */
  const looks = Math.max(
    1,
    Math.ceil(claimWaitMilliseconds / LOOK_AGAIN_MILLISECONDS),
  );
  for (let look = 0; look < looks; look += 1) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a look, then one wait, then the next look is the whole point: the other start's answer is a file this one reads again after waiting; see doc/lint/sequential-awaits.md
    await waitBetweenLooks();
    /* oxlint-disable eslint/no-await-in-loop -- the look itself is two awaits of one file's answer, and the second asks what the first one left; see doc/lint/sequential-awaits.md */
    /**
     What that start recorded once it finished, when it has.
     */
    const record = await stampIn({ mainCheckout, },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (stampIsCurrentFor({
      recorded: record,
      head,
    },)) {
      return {
        lines,
        rebuilt: [],
        failed: [],
        current: true,
        head,
      };
    }
    if (Date.now() >= deadline) {
      break;
    }
  }
  return {
    lines: [
      ...lines,
      lineOfARefreshAnotherStartIsDoing({ mainCheckout, },),
    ],
    rebuilt: [],
    failed: [],
    current: false,
    head,
  };
}

//endregion Waiting for another start

//region Recording what the builds left

/**
 The names of the plugins a list of answers is about.

 @param answers - what the builds answered

 @returns the plugin names, in the order the answers came

 @example
 ```ts
 const names = namesOf({ answers, },);
 ```
 */
function namesOf({ answers, }: { readonly answers: readonly BuildAnswer[] },): readonly string[] {
  return answers.map(function nameOf(answer: BuildAnswer,): string {
    return answer.plugin
      .name;
  },);
}

/**
 Builds every plugin that owes a build, records what the files now hold, and says which of them changed.

 @param mainCheckout - the checkout being rebuilt

 @param run - how a command is run

 @param head - the commit the files are brought to

 @param plugins - every plugin of the checkout, which is what the record names and what the line counts

 @param build - the plugins this refresh builds, which is all of them after a move and the ones whose file the record does not match
 when a file changed behind it

 @param unreadable - the lines naming the records and manifests no reader could read

 @returns the lines to print, and the plugins whose file changed or could not be rebuilt

 @example
 ```ts
 const answer = await refreshWithTheClaimHeld({ mainCheckout: '/repo', run, head, plugins, build: plugins, unreadable: [], },);
 ```
 */
export async function refreshWithTheClaimHeld({
  mainCheckout,
  run,
  head,
  plugins,
  build,
  unreadable,
}: {
  readonly mainCheckout: string;
  readonly run: RunCommand;
  readonly head: string;
  readonly plugins: readonly PiPluginBuiltFile[];
  readonly build: readonly PiPluginBuiltFile[];
  readonly unreadable: readonly string[];
},): Promise<PiPluginsRefresh> {
  /**
   What every build this refresh makes answered, which runs them all at once because a merge is one event however many starts meet
   it.
   */
  const answers = await Promise.all(build.map(async function buildPlugin(plugin: PiPluginBuiltFile,) {
    return await buildOne({
      mainCheckout,
      plugin,
      run,
    },);
  },),);
  /**
   The plugins whose build failed.
   */
  const failed = answers.filter(function hasAReason(answer: BuildAnswer,): boolean {
    return answer.reason
      .length
      > 0;
  },);
  /**
   The plugins whose built bytes this refresh changed.
   */
  const changed = answers.filter(function changedBytes(answer: BuildAnswer,): boolean {
    return (answer.reason
      .length
      === 0) && (answer.after !== answer.before);
  },);
  /**
   The names of the plugins whose built bytes changed.
   */
  const changedNames = namesOf({ answers: changed, },);
  /**
   The names of the plugins whose build failed.
   */
  const failedNames = namesOf({ answers: failed, },);
  /**
   The plugins this refresh did not build, whose files the record still names.
   */
  const builtNames: ReadonlySet<string> = new Set<string>(answers.map(function nameOf(answer: BuildAnswer,): string {
    return answer.plugin
      .name;
  },),);
  /**
   What each file this refresh did not build holds, which the record carries forward so a later start compares it with the disk.
   */
  const untouched = await Promise.all(plugins
    .filter(function wasNotBuilt(plugin: PiPluginBuiltFile,): boolean {
      return !builtNames.has(plugin.name,);
    },)
    .map(async function printOf(plugin: PiPluginBuiltFile,) {
      return {
        name: plugin.name,
        fingerprint: (await fingerprintOf({ path: plugin.builtFile, },)).fingerprint,
      };
    },),);
  /**
   What each plugin's file holds now, which the next start reads instead of rebuilding.
   */
  const files: Record<string, string> = {};
  for (const print of untouched) {
    files[print.name] = print.fingerprint;
  }
  for (const answer of answers) {
    files[answer.plugin
      .name] = answer.after;
  }
  /**
   The metadata stamps of the built files now, which the record carries for a start's cheap question.
   */
  const stamps = await builtFileStampsOf({
    mainCheckout,
    plugins,
  },);
  /**
   The record of this refresh, which a start at the same commit reads instead of building.
   */
  const stamp: BuiltFilesStamp = {
    head,
    refreshedAt: new Date().toISOString(),
    files,
    stamps,
  };
  // A refresh that could not rebuild every plugin records nothing: a record naming this commit would tell the next start that the
  // files are the ones this commit would produce, and the plugin whose build failed would never be tried again.
  if (failed.length === 0) {
    await keepTheStamp({
      mainCheckout,
      stamp,
    },);
  }
  return {
    lines: [
      ...unreadable,
      ...linesOfTheFilesRebuilt({
        mainCheckout,
        head,
        rebuilt: changedNames,
        offered: plugins.length,
      },),
      ...failed.map(function lineOf(answer: BuildAnswer,): string {
        return lineOfAFailedRebuild({
          mainCheckout,
          plugin: answer.plugin,
          head,
          reason: answer.reason,
        },);
      },),
    ],
    rebuilt: changedNames,
    failed: failedNames,
    // A plugin whose build failed loads the file built before it, which no caller may read as the file this commit would produce.
    current: failed.length === 0,
    head,
  };
}

//endregion Recording what the builds left
