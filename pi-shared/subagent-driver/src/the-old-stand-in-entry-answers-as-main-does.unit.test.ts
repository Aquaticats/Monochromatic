/**
 The entry every run armed before this change holds a link to, started the way such a link starts it: the kernel runs
 `src/system-manager-guard-stand-in.ts` in place of the tool, with nothing between the caller's words and Node, which is what a run's
 guard folder holds a link to in the main checkout.

 This is the control that keeps the files of that entry standing, and the reason they may not be deleted yet. It pins the answers a run
 armed before this change gives for a list of allowed and refused calls, so a change that would alter them fails here rather than under
 twenty-four running rounds. The list's first allowed call is the one the rounds of 2026-11-30 logged 1,717 refusals for.

 It is also the record of what that entry cannot do, which is why a shell stands in front of a tool now:
 `doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md`.

 One answer of the list moved on 2026-12-07: a `systemd-run --user --scope` call now gains `--slice=agent.slice` in front of its own
 words, because the unit it starts would otherwise stand outside the polkit rule's match and a request from inside it would put a
 password dialog on the owner's desktop (`package/pi-shared/subagent-driver/README.md`, "The system service manager a run may not
 ask"). That row is this file doing its work rather than a control weakened: a run armed before the change reads the main checkout's
 copy of these files, so the word reaches those runs as well, which is what the change is for.

 Every tool and every link is a file this test writes under the harness's scratch root, so no test asks any service manager for
 anything.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  SLICE_WORD_OF_A_RUNS_UNIT,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
} from '../dist/final/node/index.mjs';

/**
 The source entry an old link points at, beside this test.

 A run armed before this change was handed links to `package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts` in the
 main checkout, so this is the same file under the same kind of path, and Node runs it by stripping its types just as it does there.
 */
const GUARD_ENTRY = join(import.meta.dirname, 'system-manager-guard-stand-in.ts',);

/**
 Records every word it was handed, one a line, and ends with the status its caller named, so a test reads which words the real tool
 was given rather than which words the entry was given.
 */
const RECORDS_ITS_WORDS = `#!/bin/sh
# What: writes every word it was handed, one a line, to the file its caller named, and ends with the status that caller named.
for word in "$@"; do printf '%s\\n' "$word"; done > "$MONOCHROMATIC_TEST_RECORD"
exit "\${MONOCHROMATIC_TEST_TOOL_STATUS:-0}"
`;

/**
 One call of the list, and what a run armed before this change is answered with.

 The words are the call's own, after the program's name, and the recorded words are what the real tool is handed, which is how a
 reader sees whether the entry let the call through untouched.
 */
type OneCallOfTheList = {
  /**
   What the row is, in the words a reader of a failing test needs.
   */
  readonly what: string;

  /**
   The program the call names, which is the link it reaches.
   */
  readonly program: string;

  /**
   The words after the program's own name.
   */
  readonly words: readonly string[];

  /**
   What the entry answers: the words the real tool is handed, or that the call is refused.
   */
  readonly answered:
    | { readonly ran: readonly string[] }
      | { readonly refused: true };
};

/**
 The list of calls an old link's answers are pinned to.

 Every row is a call this repository's own rounds make: the first is the one the rounds of 2026-11-30 logged 1,717 refusals for, and
 the rest are a read of a system unit, a read of the run's own manager, a scope, a verb that changes a unit, a name that ends the
 machine, a call that names another machine's manager, and a scope whose command word is a name the guard stands in front of.
 */
const THE_LIST_OF_CALLS: readonly OneCallOfTheList[] = [
  {
    what: 'a systemctl that names --user and reads a unit of the run\'s own manager, which is the incident\'s call',
    program: 'systemctl',
    words: ['--user', 'show', 'app.slice', '--property=ControlGroup', '--property=Job',],
    answered: {
      ran: ['--user', 'show', 'app.slice', '--property=ControlGroup', '--property=Job',],
    },
  },
  {
    what: 'a systemctl that names --user and only reads',
    program: 'systemctl',
    words: ['--user', 'is-active', 'an-ordinary-unit.service',],
    answered: { ran: ['--user', 'is-active', 'an-ordinary-unit.service',], },
  },
  {
    what: 'a systemctl that only reads a system unit, which gains --no-ask-password',
    program: 'systemctl',
    words: ['is-active', 'an-ordinary-unit.service',],
    answered: { ran: ['--no-ask-password', 'is-active', 'an-ordinary-unit.service',], },
  },
  {
    what: 'a systemd-run that says --user --scope with the required properties, which gains the slice word',
    program: 'systemd-run',
    words: ['--user', '--scope', '--property=RuntimeMaxSec=60', '--property=MemoryMax=64M', '--property=CPUQuota=10%', '--property=TasksMax=16', '--', 'true',],
    answered: { ran: [SLICE_WORD_OF_A_RUNS_UNIT, '--user', '--scope', '--property=RuntimeMaxSec=60', '--property=MemoryMax=64M', '--property=CPUQuota=10%', '--property=TasksMax=16', '--', 'true',], },
  },
  {
    what: 'a systemctl whose verb changes a unit of the system manager',
    program: 'systemctl',
    words: ['kill', 'an-ordinary-unit.service',],
    answered: { refused: true, },
  },
  {
    what: 'a name that only ends the machine',
    program: 'reboot',
    words: ['now',],
    answered: { refused: true, },
  },
  {
    what: 'a systemctl that names another machine\'s manager',
    program: 'systemctl',
    words: ['--machine=another', 'status', 'a.service',],
    answered: { refused: true, },
  },
  {
    what: 'a systemd-run whose command word is a name the guard stands in front of',
    program: 'systemd-run',
    words: ['--user', '--', 'systemctl', 'suspend',],
    answered: { refused: true, },
  },
];

/**
 A folder of one test's own, holding the links an old armed run reaches, the real tools behind them, and the run folder its refusals
 are noted in.
 */
type TestArms = {
  /**
   The folder the links are in, which is first on the `PATH` an old armed run was handed.
   */
  readonly links: string;

  /**
   The folder the real tools are written into.
   */
  readonly realTools: string;

  /**
   The folder a refused call is noted in.
   */
  readonly runFolder: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes the links an old armed run holds, each pointing at the entry itself, and one real tool behind each.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the folders and the links

 @example
 ```ts
 await using arms = await makeTestArms('the-list-of-calls');
 ```
 */
async function makeTestArms(name: string,): Promise<TestArms> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), `old-stand-in-${name}-`,),);
  /**
   The folder the links are in.
   */
  const links = join(folder, 'links',);
  /**
   The folder the real tools are written into.
   */
  const realTools = join(folder, 'real-tools',);
  /**
   The folder a refused call is noted in.
   */
  const runFolder = join(folder, 'run',);
  await Promise.all([links, realTools, runFolder,].map(async function makeOne(directory,) {
    await mkdir(directory, { recursive: true, },);
  },));
  await Promise.all([
    'systemctl',
    'systemd-run',
    'reboot',
  ].map(async function makeOneLink(program,) {
    /**
     One real tool, which records what it was handed and ends with the status this test named.
     */
    const real = join(realTools, program,);
    await writeFile(real, RECORDS_ITS_WORDS,);
    await chmod(real, 0o700,);
    await symlink(GUARD_ENTRY, join(links, program,),);
  },));
  return {
    links,
    realTools,
    runFolder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The environment one call of an old armed run is given: this test's `PATH`, the variables the driver wrote, and what the fixture tool
 reads.

 @param arms - the folders of this test

 @returns the environment for one call

 @example
 ```ts
 const environment = environmentOfTheCall({ arms });
 ```
 */
function environmentOfTheCall({ arms, record, }: {
  readonly arms: TestArms;
  readonly record: string;
},): Readonly<Record<string, string>> {
  return {
    PATH: `${arms.links}:/usr/bin:/bin`,
    [REAL_SYSTEMCTL_VARIABLE]: join(arms.realTools, 'systemctl',),
    [REAL_SYSTEMD_RUN_VARIABLE]: join(arms.realTools, 'systemd-run',),
    [CALLS_REFUSED_VARIABLE]: join(arms.runFolder, CALLS_REFUSED_FILE_NAME,),
    MONOCHROMATIC_TEST_RECORD: record,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the entry an old link points at',
      children: [
        ...THE_LIST_OF_CALLS.map(function oneCall(one,) {
          return it({
            name: `${('refused' in one.answered) ? 'refuses' : 'lets through'} ${one.what}`,
            fn: async () => {
              await using arms = await makeTestArms(`a-call-${one.program}-${one.words.join('-')}`,);
              /**
               The file the real tool records its own words to.
               */
              const record = join(arms.runFolder, 'the-words-the-tool-was-handed',);
              /**
               What the call printed and ended with.
               */
              const run = spawnSync(
                join(arms.links, one.program,),
                one.words,
                {
                  encoding: 'utf8',
                  env: environmentOfTheCall({ arms, record, }),
                },
              );
              if ('refused' in one.answered) {
                expect(run.status,).toBe(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,);
                expect(run.stderr,).toContain('is refused, and nothing was sent',);
                // A refused call never reaches a tool, so no record is written.
                expect(spawnSync('test', ['-e', record,],).status,).toBe(1,);
                return;
              }
              expect(run.status,).toBe(0,);
              expect(await readFile(record, 'utf8',),).toBe(`${one.answered.ran.join('\n',)}\n`,);
            },
          },);
        },),
        it({
          name: 'gives back one pipe buffer of a megabyte written to it, which is why a shell stands in front of a tool now',
          fn: async () => {
            await using arms = await makeTestArms('one-pipe-buffer',);
            /**
             What the tool behind the link wrote back, counted by `wc`.
             */
            const run = spawnSync(
              '/bin/sh',
              [
                '-c',
                `head -c 1000000 /dev/zero | '${join(arms.links, 'systemd-run',)}' --user --scope --property=RuntimeMaxSec=60 --property=MemoryMax=64M --property=CPUQuota=10% --property=TasksMax=16 -- cat | wc --bytes`,
              ],
              {
                encoding: 'utf8',
                env: environmentOfTheCall({ arms, record: join(arms.runFolder, 'unused',), }),
              },
            );
            // `cat` through this entry reads a pipe Node left non-blocking, so it stops after the one buffer already there
            // (`doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md`).
            expect(
              Number(run.stdout.trim(),),
            ).toBeLessThan(1_000_000,);
          },
        },),
      ],
    },),
  ],
},);
