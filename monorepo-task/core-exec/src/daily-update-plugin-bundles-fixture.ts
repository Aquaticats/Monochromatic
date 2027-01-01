/**
 Fixtures for the daily update's plugin-bundle step: one night whose update commit moved `pnpm-lock.yaml`, and scripted
 GitHub answers for the runs, jobs, logs, branches and artifact the step reads.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  dailyUpdateGroups,
  type GhRequest,
  type GhResult,
  PLUGIN_BUNDLES_CHECK_STEP_NAME,
  runUpdateWithChecks,
  type UpdateWithChecksResult,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  type Fixture,
  type FixtureOptions,
  type FixtureWorld,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

export {
  FIXTURE_GLOBAL_LOCK,
} from './daily-update-checks-fixture.ts';

/**
 The command whose edit makes the dependency group's commit.
 */
export const GROUP_COMMAND = 'cargo-shadow update';

/**
 One committed plugin bundle's package folder.
 */
export const GUARDRAIL = 'package/claude-code-plugin/guardrail';

/**
 The guardrail plugin's committed bundle file.
 */
export const BUNDLE_A: string = `${GUARDRAIL}/bundle/node/index.mjs`;

/**
 A source file the guardrail plugin owns, which another commit can change.
 */
export const SOURCE_A: string = `${GUARDRAIL}/src/index.ts`;

/**
 The terminal-title plugin's package folder.
 */
export const TERMINAL_TITLE = 'package/claude-code-plugin/terminal-title';

/**
 The terminal-title plugin's committed bundle file.
 */
export const BUNDLE_B: string = `${TERMINAL_TITLE}/bundle/node/index.mjs`;

/**
 The committed bundle text of the guardrail plugin before GitHub builds it.
 */
export const OLD_A = 'export const old = true;\n';

/**
 The bundle text GitHub built for the guardrail plugin.
 */
export const NEW_A = 'export const built = true;\n';

/**
 The committed bundle text of the terminal-title plugin before GitHub builds it.
 */
export const OLD_B = 'old terminal-title\n';

/**
 The bundle text GitHub built for the terminal-title plugin.
 */
export const NEW_B = 'new terminal-title\n';

/**
 The tracked files the fixture repository holds.
 */
export const TRACKED: Readonly<Record<string, string>> = {
  'pnpm-lock.yaml': 'old lock\n',
  [BUNDLE_A]: OLD_A,
  [BUNDLE_B]: OLD_B,
  [SOURCE_A]: 'export const source = true;\n',
};

/**
 The commit the fixture's dependency group makes when its command changes `pnpm-lock.yaml` and the group commits.
 */
export const UPDATE_COMMIT = 'n1';

/**
 A successful `gh` answer.

 @param stdout - standard output

 @returns the answer

 @example
 ```ts
 ok('{}');
 ```
 */
export function ok(stdout = '',): GhResult {
  return {
    exitCode: 0,
    stdout,
    stderr: '',
  };
}

/**
 One run as a list of the push-checks workflow names it.

 @param id - the run number

 @param commit - the commit the run ran at

 @param event - the event that started the run

 @param status - whether the run is queued, running or completed

 @param conclusion - how the run ended

 @param branch - the branch the run ran on

 @returns the API's run object

 @example
 ```ts
 runEntry({});
 ```
 */
export function runEntry({
  id = 3,
  commit = UPDATE_COMMIT,
  event = 'push',
  status = 'completed',
  conclusion = 'failure',
  branch = 'main',
}: {
  readonly id?: number;
  readonly commit?: string;
  readonly event?: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly branch?: string;
},): Record<string, unknown> {
  return {
    id,
    head_sha: commit,
    head_branch: branch,
    event,
    status,
    conclusion,
  };
}

/**
 A run list answer holding the given runs.

 @param runs - the runs

 @returns the `gh api` answer

 @example
 ```ts
 runsAnswer([runEntry({})]);
 ```
 */
export function runsAnswer(runs: readonly Record<string, unknown>[],): GhResult {
  return ok(JSON.stringify({ workflow_runs: runs, }),);
}

/**
 A jobs answer holding one job with the plugin-bundles step in the given conclusion.

 @param jobId - the job number

 @param conclusion - the step's conclusion

 @returns the `gh api` answer

 @example
 ```ts
 jobsAnswer({ jobId: 7, conclusion: 'failure' });
 ```
 */
export function jobsAnswer({
  jobId = 7,
  conclusion = 'failure',
}: {
  readonly jobId?: number;
  readonly conclusion?: string;
},): GhResult {
  return ok(JSON.stringify({
    jobs: [{
      id: jobId,
      steps: [{
        name: PLUGIN_BUNDLES_CHECK_STEP_NAME,
        conclusion,
      },],
    },],
  },),);
}

/**
 The path of one `gh api` call.

 @param request - the call

 @returns the path with its query

 @example
 ```ts
 apiPathOf({ args: ['api', '--method', 'GET', 'repos/{owner}/{repo}/actions/runs'], stdin: '', });
 ```
 */
export function apiPathOf(request: GhRequest,): string {
  return request.args
    .find(function isRepositoryPath(argument: string,): boolean {
      return argument.startsWith('repos/',);
    },)
    ?? '';
}

/**
 The HTTP method of one `gh api` call.

 @param request - the call

 @returns the method, `GET` when none was named

 @example
 ```ts
 apiMethodOf({ args: ['api', '--method', 'POST', 'repos/{owner}/{repo}/git/refs'], stdin: '', });
 ```
 */
export function apiMethodOf(request: GhRequest,): string {
  /**
   Where `--method` stands.
   */
  const at = request.args
    .indexOf('--method',);
  return at === (-1) ? 'GET' : (request.args[at + 1] ?? 'GET');
}

/**
 A `gh` stand-in that writes artifact files into the `--dir` folder `run download` is given.

 @param files - artifact files by repository-relative path

 @param afterWrite - what to do after writing them, for a test that moves the branch then

 @returns the `gh` effect

 @example
 ```ts
 downloadWriter({ files: { [BUNDLE_A]: NEW_A } });
 ```
 */
export function downloadWriter({
  files,
  afterWrite,
}: {
  readonly files: Readonly<Record<string, string>>;
  readonly afterWrite?: (world: FixtureWorld,) => void;
},): (
  request: GhRequest,
  world?: FixtureWorld,
) => GhResult | Promise<GhResult> {
  return async function writeDownload(
    request,
    world,
  ) {
    if ((request.args[0] === 'run') && (request.args[1] === 'download')) {
      /**
       Where `--dir` stands.
       */
      const at = request.args
        .indexOf('--dir',);
      /**
       The folder `--dir` names.
       */
      const directory = request.args[at + 1] ?? '';
      await Promise.all(Object.entries(files,)
        .map(async function writeArtifact(entry: readonly [
          string,
          string
        ],): Promise<void> {
          /**
           The file's relative path and text.
           */
          const [path, content,] = entry;
          /**
           The file's path inside the download folder.
           */
          const destination = join(
            directory,
            path,
          );
          await mkdir(
            dirname(destination,),
            { recursive: true, },
          );
          await writeFile(
            destination,
            content,
          );
        },),);
      if ((afterWrite !== undefined) && (world !== undefined)) afterWrite(world,);
      return ok();
    }
    return answerLikeAnEmptyTracker(request,);
  };
}

/**
 Runs one night over the plugin-bundle fixture.

 @param temporaryRoot - temporary folder the artifact is downloaded into

 @param api - scripted GitHub API answers

 @param gh - the stand-in for other `gh` calls

 @param pluginBundlesWait - how long a started run is waited for

 @param wrapEffects - a wrapper around the fixture effects

 @returns the world and what the update returned

 @example
 ```ts
 await runPluginNight({ temporaryRoot: '/t' });
 ```
 */
export async function runPluginNight({
  temporaryRoot,
  api,
  gh,
  pluginBundlesWait,
  wrapEffects,
}: {
  readonly temporaryRoot: string;
  readonly api?: FixtureOptions['api'];
  readonly gh?: FixtureOptions['gh'];
  readonly pluginBundlesWait?: {
    readonly looks: number;
    readonly pauseMs: number
  };
  readonly wrapEffects?: (effects: Fixture['effects'],) => Fixture['effects'];
},): Promise<{
  readonly world: FixtureWorld;
  readonly result: UpdateWithChecksResult;
}> {
  /**
   The fixture world and effects.
   */
  const made = fixture({
    tracked: TRACKED,
    earlierCommits: ['u1',],
    edits: {
      [GROUP_COMMAND]: {
        'pnpm-lock.yaml': 'updated lock\n',
      },
    },
    temporaryRoot,
    ...(api === undefined ? {} : { api, }),
    ...(gh === undefined ? {} : { gh, }),
  },);
  /**
   The effects the run uses.
   */
  const effects = wrapEffects === undefined ? made.effects : wrapEffects(made.effects,);
  /**
   What the update returned.
   */
  const result = await runUpdateWithChecks({
    effects,
    checkEffects: made.checkEffects,
    groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
    ...(pluginBundlesWait === undefined ? {} : { pluginBundlesWait, }),
  },);
  return {
    world: made.world,
    result,
  };
}
