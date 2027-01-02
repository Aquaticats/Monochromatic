/**
 Controls for `mvm --backend beam run-commit` started in a folder below the top
 of a worktree: it does what it does at the top, and `--pull` still writes into
 the folder the run started in.

 The stand-in `git` below refuses every question whose `-C` folder is below the
 nearest folder holding `.git`, with the one-line `require-root` JSON finding
 the real wrapper prints, and delegates every other question to the real Git.
 The JSON shape is the wrapper's producer
 `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_controls_tests.rs:38`,
 and the refusal is also what this worktree's wrapper answered to
 `git -C package/mvm rev-parse --show-toplevel` (exit 1). The message text is
 the stand-in's own shortened wording; no claim about the wrapper rests on it.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { RUN_COMMIT_REPOSITORY_DIR, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  copyGitRepository,
  FIXTURE_REMOTE_URL,
} from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  beamEnv,
  prepareBeamWorld,
} from '../beam/fixture.beam-world.ts';

//region Fixtures

/**
 Text the Beam stand-in holds as the guest's `report.txt`.
 */
const REPORT_TEXT = 'the report\n';

/**
 Guest path of that file inside the checkout.
 */
const REPORT_GUEST_PATH = `${RUN_COMMIT_REPOSITORY_DIR}/report.txt`;

/**
 Refusal the stand-in prints below the top, in the real wrapper's JSON shape.
 */
const REFUSAL = '{"schemaVersion":1,"sequence":0,"type":"finding","policyId":"require-root","severity":"error","code":"require-root/not-at-root","message":"stand-in: not at the root of the git repository"}';

/**
 Installs the refusing stand-in `git` in a sandbox and names its call log.

 @param sandbox - sandbox whose `bin` folder receives the stand-in

 @returns the log file every question's `-C` folder is appended to
 */
async function refusingGitIn({
  sandbox,
}: {
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Log file that records each question's `-C` folder.
   */
  const callsFile = join(
    sandbox.state,
    'git-calls.log',
  );
  /**
   Stand-in script, moving the arguments through without shell quoting.
   */
  const script = `#!/bin/sh
root="$2"
printf '%s\\n' "$root" >> '${callsFile}'
top="$root"
while [ ! -e "$top/.git" ] && [ "$top" != "/" ]; do top=$(dirname "$top"); done
if [ "$root" != "$top" ] && [ -e "$top/.git" ]; then
  printf '%s\\n' '${REFUSAL}' >&2
  exit 1
fi
exec '${standingGitProgram}' "$@"
`;
  await writeFile(
    join(sandbox.bin, 'git',),
    script,
    { mode: 0o755, },
  );
  return callsFile;
}

/**
 Runs one Git command in a fixture checkout with no global or system config.

 @param args - words after `git -C <work>`

 @param work - checkout the command runs in

 @returns its trimmed standard output
 */
function gitIn({
  args,
  work,
}: {
  readonly args: readonly string[];
  readonly work: string;
},): string {
  return execFileSync(
    standingGitProgram,
    [
      '-C',
      work,
      ...args,
    ],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
      },
    },
  ).trim();
}

/**
 Runs `mvm --backend beam run-commit --pull report.txt -- true` from a folder
 and answers what it printed, what it wrote there, and the Git folders asked.

 @param commit - full commit hash the run names with `--commit`, or omitted

 @param cwd - folder the person stands in

 @param sandbox - sandbox holding the stand-in `git` and Beam stand-in

 @returns the run's exit status, error output, pulled text and Git folders
 */
async function runFrom({
  commit,
  cwd,
  sandbox,
}: {
  readonly commit?: string;
  readonly cwd: string;
  readonly sandbox: Sandbox;
},): Promise<{
  readonly exitCode: number;
  readonly folders: readonly string[];
  readonly pulled?: string;
  readonly stderr: string;
}> {
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario: {
      fileContents: { [REPORT_GUEST_PATH]: REPORT_TEXT, },
    },
  },);
  /**
   Folder where the stand-in Git logs the `-C` argument of each question.
   */
  const callsFile = await refusingGitIn({ sandbox, },);
  const result = await runCli({
    args: [
      'run-commit',
      ...(commit === undefined ? [] : ['--commit', commit,]),
      '--pull',
      'report.txt',
      '--',
      'true',
    ],
    backendWords: ['--backend', 'beam',],
    cwd,
    env: {
      ...beamEnv({ state, },),
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      PATH: `${sandbox.bin}:/usr/bin`,
    },
    sandbox: { ...sandbox, },
  },);
  /**
   Where the pulled file would stand beside the folder the person stands in.
   */
  const pulledPath = join(cwd, 'report.txt',);
  return {
    exitCode: result.exitCode,
    folders: existsSync(callsFile,)
      ? (await readFile(callsFile, 'utf8',)).split('\n',).filter(function notEmpty(line,) {
        return line !== '';
      },)
      : [],
    ...(existsSync(pulledPath,) ? { pulled: await readFile(pulledPath, 'utf8',), } : {}),
    stderr: result.stderr,
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'does what it does at the top from a folder below the top, and pulls into the folder the person stands in',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({
          root: join(sandbox.home, 'below-the-top',),
        },);
        /**
         Folder three levels below the top, like this repository's own package folders.
         */
        const below = join(
          fixture.work,
          'one',
          'two',
          'three',
        );
        await mkdir(
          below,
          { recursive: true, },
        );
        const ran = await runFrom({
          commit: fixture.commit,
          cwd: below,
          sandbox,
        },);
        expect(ran.exitCode === 0 ? '' : ran.stderr,).toBe('',);
        expect(ran.exitCode,).toBe(0,);
        expect(ran.pulled,).toBe(REPORT_TEXT,);
        /**
         File path where a pull written beside the top would stand.
         */
        const reportAtTop = join(fixture.work, 'report.txt',);
        expect(existsSync(reportAtTop,),).toBe(false,);
        expect(ran.folders.includes(below,),).toBe(false,);
        expect(ran.folders.includes(fixture.work,),).toBe(true,);
      },
    },),
    it({
      name: 'reads the worktree from a folder Git ignores, where its HEAD commit is what the guest checks out',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({
          root: join(sandbox.home, 'ignored-folder',),
        },);
        await writeFile(
          join(fixture.work, '.git', 'info', 'exclude',),
          'ignored/\n',
        );
        /**
         Folder below the top that `.git/info/exclude` hides from Git.
         */
        const ignored = join(
          fixture.work,
          'ignored',
          'deep',
        );
        await mkdir(
          ignored,
          { recursive: true, },
        );
        const ran = await runFrom({
          cwd: ignored,
          sandbox,
        },);
        expect(ran.exitCode === 0 ? '' : ran.stderr,).toBe('',);
        expect(ran.exitCode,).toBe(0,);
        expect(ran.pulled,).toBe(REPORT_TEXT,);
        /**
         File path where a pull written beside the top would stand.
         */
        const reportAtTop = join(fixture.work, 'report.txt',);
        expect(existsSync(reportAtTop,),).toBe(false,);
        expect(ran.folders.includes(ignored,),).toBe(false,);
        expect(ran.folders.includes(fixture.work,),).toBe(true,);
      },
    },),
    it({
      name: 'reads the submodule itself from a folder inside it, not the checkout that holds it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const sub = await copyGitRepository({
          root: join(sandbox.home, 'submodule',),
        },);
        const superproject = await copyGitRepository({
          root: join(sandbox.home, 'superproject',),
        },);
        gitIn({
          args: ['-c', 'protocol.file.allow=always', 'submodule', 'add', sub.work, 'sub',],
          work: superproject.work,
        },);
        /**
         Checked-out submodule folder inside the superproject.
         */
        const submodule = join(superproject.work, 'sub',);
        gitIn({
          args: ['remote', 'set-url', 'origin', FIXTURE_REMOTE_URL,],
          work: submodule,
        },);
        gitIn({
          args: ['config', `url.${sub.bare}.insteadOf`, FIXTURE_REMOTE_URL,],
          work: submodule,
        },);
        /**
         Folder below the submodule's own top.
         */
        const inside = join(submodule, 'deep',);
        await mkdir(inside, { recursive: true, },);
        const ran = await runFrom({
          cwd: inside,
          sandbox,
        },);
        expect(ran.exitCode === 0 ? '' : ran.stderr,).toBe('',);
        expect(ran.exitCode,).toBe(0,);
        expect(ran.pulled,).toBe(REPORT_TEXT,);
        /**
         File path where a pull written beside the submodule's top would stand.
         */
        const reportAtSubmoduleTop = join(submodule, 'report.txt',);
        expect(existsSync(reportAtSubmoduleTop,),).toBe(false,);
        expect(ran.folders.includes(submodule,),).toBe(true,);
        expect(ran.folders.includes(superproject.work,),).toBe(false,);
      },
    },),
    it({
      name: 'gives a folder in no repository the same sentence as before',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder with no checkout above it, and a folder below that.
         */
        const outside = join(
          sandbox.home,
          'no-repository',
          'below',
        );
        await mkdir(
          outside,
          { recursive: true, },
        );
        const ran = await runFrom({
          cwd: outside,
          sandbox,
        },);
        expect(ran.exitCode,).not.toBe(0,);
        expect(ran.stderr,).toContain(
          `the worktree at '${outside}' could not be read by git status, so no machine is made`,
        );
        expect(ran.pulled,).toBe(undefined,);
      },
    },),
  ],
},);
