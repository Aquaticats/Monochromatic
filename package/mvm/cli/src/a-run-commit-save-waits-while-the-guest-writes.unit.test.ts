/**
 The save at the end of a local `run-commit`: the guest is waited for while it
 writes, given up after two quiet minutes with the old template and the
 command's status kept, and an interrupt during the wait saves nothing.

 The host tools are stand-ins (`fixture.run-commit-save.ts`,
 `fixture.fake-virsh.ts`). The clock the waits read is moved forward at every
 reading, so minutes pass in a few looks. No libvirt domain or guest exists.
 HOME points at a disposable directory.

 @module
 */

import {
  execFileSync,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process, set before the package loads.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-run-commit-save-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
process.env.GIT_CONFIG_GLOBAL = '/dev/null';
process.env.GIT_CONFIG_NOSYSTEM = '1';
// The preflight's `git` is the host's own, as in the other run-commit controls.
process.env.PATH = [
  '/usr/bin',
  String(process.env.PATH,),
].join(delimiter,);

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit the stand-in `virsh` answers for.
 */
await using _session = await templateSession(home,);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  process.execPath,
  join(
    import.meta.dirname,
    'fixture.fake-virsh.ts',
  ),
],);

assertMvmFoldersInsideHome({
  home,
  mvmFolders: await import('../dist/final/node/index.mjs'),
},);
const {
  COMMAND_STATUS,
  runAndSave,
  SAVED_TEMPLATE_NAME,
  SAVED_TEXT,
} = await import('./fixture.run-commit-save.ts');

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Text of the template that stands before each run.
 */
const OLD_TEXT = 'the old template';

/**
 Milliseconds one case may take.
 */
const CASE_DEADLINE_MS = 120_000;

/**
 Milliseconds the clock moves at each reading in the cases that move it.
 */
const CLOCK_STEP_MS = 30_000;

/**
 Mebibytes a slow guest writes between two looks, above what two quiet minutes allow.
 */
const SLOW_GUEST_BYTES = 2_097_152;

/**
 State queries a slow shutdown takes.
 */
const SLOW_LOOKS = 8;

/**
 Seconds of the shortest quiet a bake gives a guest up after, far above what
 `run-commit` allows even on the moved clock.
 */
const BAKE_STALL_SECONDS = 1_200;

/**
 A clean checkout whose one commit its bare remote holds.

 @returns the worktree folder
 */
async function pushedWorktree(): Promise<string> {
  /**
   Folder of the checkout and its remote.
   */
  const root = await mkdtemp(join(
    home,
    'git-',
  ),);
  /**
   Bare remote and checkout.
   */
  const bare = join(
    root,
    'bare.git',
  );
  const work = join(
    root,
    'work',
  );
  /**
   Runs one Git command with no global or system configuration.
   */
  function git(args: readonly string[],): void {
    execFileSync(
      standingGitProgram,
      [...args,],
      {
        env: {
          ...fixtureGitEnvironment(),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          HOME: home,
        },
      },
    );
  }
  git(['init', '--bare', '--quiet', bare,],);
  git(['init', '--quiet', '--initial-branch', 'main', work,],);
  /**
   Configured remote, HTTPS-shaped and rewritten to the bare repository.
   */
  const remote = 'https://example.invalid/owner/repo.git';
  git(['-C', work, 'config', 'user.email', 'test@example.invalid',],);
  git(['-C', work, 'config', 'user.name', 'Test',],);
  git(['-C', work, 'remote', 'add', 'origin', remote,],);
  git(['-C', work, 'config', `url.${bare}.insteadOf`, remote,],);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  git(['-C', work, 'add', 'file.txt',],);
  git(['-C', work, 'commit', '--quiet', '--message', 'first', '--', 'file.txt',],);
  git(['-C', work, 'push', '--quiet', 'origin', 'main',],);
  return work;
}

/**
 One run's folders: the stand-in's state with its scenario, and the templates
 folder holding the old template.

 @param scenario - what the stand-in `virsh` does

 @returns the three folders a run takes
 */
async function prepared(scenario: Readonly<Record<string, unknown>>,): Promise<{
  readonly state: string;
  readonly templates: string;
  readonly work: string;
}> {
  /**
   Stand-in state of this case.
   */
  const state = await mkdtemp(join(
    home,
    'virsh-state-',
  ),);
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify(scenario,),
  );
  /**
   Templates folder of this case.
   */
  const templates = join(
    state,
    'templates',
  );
  await mkdir(templates,);
  await writeFile(
    join(
      templates,
      `${SAVED_TEMPLATE_NAME}.qcow2`,
    ),
    OLD_TEXT,
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
  return {
    state,
    templates,
    work: await pushedWorktree(),
  };
}

/**
 What the templates folder holds: every name, and the template's text.

 @param templates - templates folder

 @returns names that are not backing links of a machine, and the template's text
 */
async function held(templates: string,): Promise<{
  readonly names: readonly string[];
  readonly text: string;
}> {
  return {
    names: (await readdir(templates,)).toSorted(),
    text: await readFile(
      join(
        templates,
        `${SAVED_TEMPLATE_NAME}.qcow2`,
      ),
      'utf8',
    ),
  };
}

//endregion Fixtures

await describe({
  name: runAndSave.name,
  concurrency: 1,
  children: [
    it({
      name: 'saves the template of a slow guest that goes on writing past two minutes',
      timeout: CASE_DEADLINE_MS,
      fn: async ctx => {
        /**
         Folders of this run.
         */
        const run = await prepared({
          statesBeforeOff: SLOW_LOOKS,
          writtenBytes: Array.from(
            { length: SLOW_LOOKS * 2, },
            function total(_unused, index,) {
              return (index + 1) * SLOW_GUEST_BYTES;
            },
          ),
        },);
        /**
         The moved clock.
         */
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(function later(): number {
          clock.now += CLOCK_STEP_MS;
          return clock.now;
        },);
        expect(await runAndSave(run,),).toBe(COMMAND_STATUS,);
        expect((await held(run.templates,)).text,).toBe(SAVED_TEXT,);
      },
    },),
    it({
      name: 'gives a quiet guest up after two minutes and keeps the old template and the command status',
      timeout: CASE_DEADLINE_MS,
      fn: async ctx => {
        /**
         Folders of this run.
         */
        const run = await prepared({ shutdownRequestsLost: 1_000, },);
        /**
         The moved clock.
         */
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(function later(): number {
          clock.now += CLOCK_STEP_MS;
          return clock.now;
        },);
        /**
         Lines the run reported.
         */
        const reported: string[] = [];
        ctx.sinon.stub(process.stderr, 'write',).callsFake(function capture(chunk: unknown,): boolean {
          reported.push(String(chunk,),);
          return true;
        },);
        expect(await runAndSave(run,),).toBe(COMMAND_STATUS,);
        expect((await held(run.templates,)).text,).toBe(OLD_TEXT,);
        /**
         The one line saying what was given up.
         */
        const line = reported.find(function givenUp(text,) {
          return text.includes('could not update the template',);
        },) ?? '';
        expect(line,).toContain('so it hangs. This run\'s disk is not saved as the template; the next run starts from the old template.',);
        /**
         Seconds the wait had taken when it gave up.
         */
        const waited = Number(line.slice(
          line.indexOf('did not shut down: ',) + 'did not shut down: '.length,
          line.indexOf('s after the wait began',),
        ),);
        expect(waited,).toBeGreaterThanOrEqual(120,);
        expect(waited,).toBeLessThan(BAKE_STALL_SECONDS,);
      },
    },),
    it({
      name: 'ends on Ctrl-C during the wait and leaves nothing half saved',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        /**
         Folders of this run.
         */
        const run = await prepared({ shutdownRequestsLost: 1_000, },);
        /**
         The run in a process group of its own, which a terminal's Ctrl-C signals whole.
         */
        const child = startProcess(
          process.execPath,
          [
            join(
              import.meta.dirname,
              'fixture.run-commit-save.ts',
            ),
            run.state,
            run.templates,
            run.work,
          ],
          {
            detached: true,
            stdio: 'ignore',
          },
        );
        /**
         How the run ended.
         */
        const ended = once(
          child,
          'exit',
        );
        /**
         Whether the wait has looked at the guest's disks, so it is under way.
         */
        const waiting = { seen: false, };
        while (!waiting.seen) {
          // oxlint-disable-next-line no-await-in-loop -- one look after another
          await wait(100,);
          // oxlint-disable-next-line no-await-in-loop -- one look after another
          const names = await readdir(run.state,);
          // oxlint-disable-next-line no-await-in-loop -- one look after another
          waiting.seen = names.includes('calls.jsonl',) && (await readFile(
            join(
              run.state,
              'calls.jsonl',
            ),
            'utf8',
          )).includes('"domstats"',);
        }
        // Past that look's own processes, into the pause between two looks.
        await wait(500,);
        process.kill(
          -Number(child.pid,),
          'SIGINT',
        );
        expect((await ended)[1],).toBe('SIGINT',);
        /**
         What the run left.
         */
        const left = await held(run.templates,);
        expect(left.text,).toBe(OLD_TEXT,);
        expect(left.names.filter(function isPartOrTemplate(name,) {
          return name.includes('.part',) || (name === `${SAVED_TEMPLATE_NAME}.qcow2`);
        },),).toEqual([`${SAVED_TEMPLATE_NAME}.qcow2`,],);
      },
    },),
  ],
},);
