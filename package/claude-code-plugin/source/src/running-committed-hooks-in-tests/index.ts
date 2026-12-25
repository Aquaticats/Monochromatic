/**
 Running a Claude Code plugin's committed hook bundle the way its manifest starts it, for the plugin packages' tests.

 A test makes a fixture, names an event, and asks for the hook's answer:
 the plugin's own manifest says which command runs,
 and the process gets nothing of the account that runs the test.

 The files of this folder, each using only those before it:

 - `hook-fixture-with-its-own-home.ts`
 - `command-the-manifest-runs.ts`
 - `hook-process-run.ts`
 - `hook-answer.ts`
 - `answer-time-against-a-hook-that-does-nothing.ts`

 `private-bus-that-records-notifications.ts` is exported on its own and not from here.

 @module
 */

export {
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  writeFixtureProgram,
} from './hook-fixture-with-its-own-home.ts';
export {
  commandTheManifestRuns,
  ManifestCommandCountError,
} from './command-the-manifest-runs.ts';
export {
  type HookRun,
  pluginHookEnvironment,
  runAsTheManifestDoes,
  runHookCommand,
  runHookCommandOnTerminal,
} from './hook-process-run.ts';
export {
  answerOf,
  type HookAnswer,
  NoHookAnswerError,
} from './hook-answer.ts';
export {
  expectAnswerWithinTimesOfDoingNothing,
  TimedHookFailedError,
} from './answer-time-against-a-hook-that-does-nothing.ts';
