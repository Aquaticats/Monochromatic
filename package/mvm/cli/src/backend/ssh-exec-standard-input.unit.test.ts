/**
 The input a guest's command reads over ssh, and the line the remote shell reads.

 ssh forwards its own standard input to the guest's command, so an input the
 caller leaves open is what a command that reads its input waits on for ever; the
 input must already be at its end unless the caller hands one in. Both ssh
 backends are held to the same cases here, because they are two copies of one
 behavior and a mend to one of them is a defect in the other.

 No machine is reached and no network is opened: each case runs a stand-in `ssh`
 of this package's own, which reads its own input and writes down what it read and
 the words it was given (`fixture.fake-ssh-that-reads-its-input.ts`).

 @module
 */

import {
  once,
} from 'node:events';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { spawn, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  hetznerSshExec,
  ovhSshExec,
} from '../../dist/final/node/index.mjs';
import { installEnv, } from './ovh/fixture.ovh-api-stand-in.ts';

//region The stand-in and the world one case runs in

/**
 The stand-in `ssh` every case here runs.
 */
const FIXTURE_PATH = join(
  import.meta.dirname,
  'fixture.fake-ssh-that-reads-its-input.ts',
);

/**
 The built package a child process imports to hand its own input through.
 */
const INDEX_URL = pathToFileURL(join(
  import.meta.dirname,
  '..',
  '..',
  'dist',
  'final',
  'node',
  'index.mjs',
),).href;

/**
 Address every case names, which is the documentation range and reaches nothing.
 */
const IP = '203.0.113.7';

/**
 Login account the OVHcloud images name, which the ssh argv carries.
 */
const USER = 'ubuntu';

/**
 Text a case hands its own input, which the guest's command must read back.
 */
const FORWARDED_TEXT = 'forwarded-input\n';

/**
 How long the stand-in waits for its input to end before it reports an input that
 never ended, kept short so a case that fails does so inside a test's own bound.
 */
const STAND_IN_DEADLINE_MS = 2_000;

/**
 One backend's name and the function that runs a command through it.
 */
type BackendCase = {
  /**
   The word a case's name carries.
   */
  readonly name: 'hetzner' | 'ovh';
};

/**
 The backends, which answer the same cases.
 */
const BACKENDS: readonly BackendCase[] = [
  { name: 'ovh', },
  { name: 'hetzner', },
];

/**
 What the stand-in wrote down about one invocation.
 */
type InputReport = {
  /**
   Whether the input reached its end.
   */
  readonly ended: boolean;
  /**
   Everything the input held.
   */
  readonly text: string;
  /**
   The words ssh was given, of which the last is the line the remote shell reads.
   */
  readonly words: readonly string[];
};

/**
 One case's private world: the environment its backend reads, a directory holding
 the stand-in, and the report the stand-in appends to.
 */
type World = AsyncDisposable & {
  /**
   Directory holding the stand-in `ssh` first on `PATH`.
   */
  readonly bin: string;
  /**
   What the stand-in wrote down about each invocation, oldest first.
   */
  readonly reports: () => Promise<readonly InputReport[]>;
};

/**
 Creates the world one case runs in.

 The OVHcloud backend reads its `ssh` from `MVM_OVH_SSH_COMMAND`, which
 {@link installEnv} sets for this scope; the Hetzner backend runs `ssh` from
 `PATH`, so the stand-in goes first on it.

 @param backend - the backend the case exercises

 @returns the world, whose disposal restores the environment and removes the directory

 @example
 ```ts
 await using world = await worldOf({ backend: 'ovh' });
 ```
 */
async function worldOf({ backend, }: { readonly backend: BackendCase; },): Promise<World> {
  /**
   Directory this case owns; the stand-in, the key directory and the report land here.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'ssh-input-',
  ),);
  /**
   Directory holding the stand-in `ssh`.
   */
  const bin = join(
    dir,
    'bin',
  );
  await mkdir(bin,);
  /**
   Path the stand-in appends its report lines to.
   */
  const reportPath = join(
    dir,
    'reports.jsonl',
  );
  await writeFile(
    reportPath,
    '',
  );
  await writeFile(
    join(
      bin,
      'ssh',
    ),
    `#!${process.execPath}\nimport(${
      JSON.stringify(pathToFileURL(FIXTURE_PATH,)
        .href,)
    });\n`,
    { mode: 0o700, },
  );
  /**
   The OVHcloud backend's whole environment, disposed with this world.
   */
  const ovhEnv = (backend.name === 'ovh')
    ? await installEnv({
      sshCommand: [
        process.execPath,
        FIXTURE_PATH,
      ],
    },)
    : undefined;
  /**
   Variables this world set, with the value each held before it.
   */
  const restore = new Map<string, string>();
  /**
   Variables this world unset, restored by unsetting them again.
   */
  const added = new Set<string>();
  for (const [name, value,] of [
    ['MVM_FAKE_SSH_INPUT_REPORT', reportPath,],
    ['MVM_FAKE_SSH_INPUT_DEADLINE_MS', String(STAND_IN_DEADLINE_MS,),],
    // The Hetzner key path only has to be somewhere disposable: no ssh reads it.
    ['MVM_HCLOUD_DATA_DIR', join(dir, 'hetzner-data',),],
  ] as const) {
    /**
     Value the variable held before this world, when it held one.
     */
    const before = process.env[name];
    if (before === undefined)
      added.add(name,);
    else
      restore.set(
        name,
        before,
      );
    process.env[name] = value;
  }
  /**
   `PATH` as it stood, which the stand-in is put in front of.
   */
  const pathBefore = process.env.PATH ?? '';
  process.env.PATH = `${bin}:${pathBefore}`;
  return {
    bin,
    async reports(): Promise<readonly InputReport[]> {
      /**
       Everything the stand-in wrote, as one text.
       */
      const written = await readFile(
        reportPath,
        'utf8',
      );
      return written
        .split('\n',)
        .filter(function isReportLine(line,) {
          return line !== '';
        },)
        .map(function parseReport(line,) {
          return JSON.parse(line,) as InputReport;
        },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      process.env.PATH = pathBefore;
      for (const [name, value,] of restore)
        process.env[name] = value;
      for (const name of added)
        Reflect.deleteProperty(
          process.env,
          name,
        );
      if (ovhEnv !== undefined)
        await ovhEnv[Symbol.asyncDispose]();
      await rm(
        dir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion The stand-in and the world one case runs in

//region Running one command through a backend

/**
 Runs one command through a backend's ssh path, in the world a case gives it.

 @param backend - the backend the case exercises

 @param words - the words the caller gave

 @param standardInput - what the command's input is to be, when the case names it

 @throws Error when the backend refuses the words before ssh is started

 @example
 ```ts
 await callThrough({ backend, words: ['true'], world });
 ```
 */
async function callThrough({
  backend,
  standardInput,
  words,
}: {
  readonly backend: BackendCase;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<void> {
  if (backend.name === 'ovh') {
    await ovhSshExec({
      ip: IP,
      ...(standardInput === undefined ? {} : { standardInput, }),
      user: USER,
      words,
    },);
    return;
  }
  await hetznerSshExec({
    ip: IP,
    ...(standardInput === undefined ? {} : { standardInput, }),
    words,
  },);
}

/**
 Runs one command through a backend's ssh path.

 @param backend - the backend the case exercises

 @param words - the words the caller gave

 @param standardInput - what the command's input is to be, when the case names it

 @returns every report line the stand-in wrote during the run

 @example
 ```ts
 const reports = await runThrough({ backend: 'ovh', words: ['true'] });
 ```
 */
async function runThrough({
  backend,
  standardInput,
  words,
}: {
  readonly backend: BackendCase;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<readonly InputReport[]> {
  /**
   The world this call runs in, removed when the call answers or throws.
   */
  await using world = await worldOf({ backend, },);
  await callThrough({
    backend,
    ...(standardInput === undefined ? {} : { standardInput, }),
    words,
  },);
  return await world.reports();
}

/**
 Hands one backend this process's own input, from a child whose input is a pipe a
 case can end.

 The stand-in reads the same descriptor this child was started with, so what it
 reports is what that pipe held: a case cannot set its own standard input, and a
 child's is the one an input can be given to.

 @param backend - the backend the case exercises

 @returns every report line the stand-in wrote during the run

 @example
 ```ts
 const reports = await runForwarding({ backend: 'hetzner' });
 ```
 */
async function runForwarding({ backend, }: { readonly backend: BackendCase; },): Promise<
  readonly InputReport[]
> {
  /**
   The world this call runs in, removed when the call answers or throws.
   */
  await using world = await worldOf({ backend, },);
  /**
   The call the child makes, which is the one the test would make for itself.
   */
  const call = (backend.name === 'ovh')
    ? `ovhSshExec({ ip: ${JSON.stringify(IP,)}, standardInput: 'forward', user: ${JSON.stringify(USER,)}, words: ['true'] })`
    : `hetznerSshExec({ ip: ${JSON.stringify(IP,)}, standardInput: 'forward', words: ['true'] })`;
  /**
   The child's program: import the built package, then make the one call.
   */
  const body = [
    `import { ${backend.name === 'ovh' ? 'ovhSshExec' : 'hetznerSshExec'} } from ${
      JSON.stringify(INDEX_URL,)
    };`,
    `await ${call};`,
  ].join('\n',);
  /**
   The child, whose standard input is this case's pipe.
   */
  const child = spawn(
    process.execPath,
    [
      '--input-type=module',
      '--eval',
      body,
    ],
    {
      cwd: import.meta.dirname,
      env: process.env,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the child said on standard error, which names why it failed.
   */
  const complaints: string[] = [];
  child.stderr.on(
    'data',
    function remember(chunk: Buffer,) {
      complaints.push(String(chunk,),);
    },
  );
  child.stdin.end(FORWARDED_TEXT,);
  await once(
    child,
    'exit',
  );
  expect(complaints.join('',),).toBe('',);
  return await world.reports();
}

//endregion Running one command through a backend

await describe({
  name: 'the input a guest command reads over ssh',
  // Sequential: every case sets process-wide variables and `PATH` for its backend,
  // which the next case must not see.
  concurrency: 1,
  children: [
    ...BACKENDS.map(function mapBackend(backend,) {
      return describe({
        name: backend.name,
        children: [
          //region The input is at its end unless the caller hands one in

          it({
            name: 'gives the command an input that is already at its end',
            fn: async () => {
              /**
               Everything the stand-in wrote down for this one run.
               */
              const reports = await runThrough({
                backend,
                words: ['true',],
              },);
              expect(reports,).toHaveLength(1,);
              expect(reports[0]?.ended,).toBe(true,);
              expect(reports[0]?.text,).toBe('',);
            },
          },),

          it({
            name: 'hands the command this process\'s input when the caller asks for it',
            fn: async () => {
              /**
               Everything the stand-in wrote down for this one run.
               */
              const reports = await runForwarding({ backend, },);
              expect(reports,).toHaveLength(1,);
              expect(reports[0]?.ended,).toBe(true,);
              expect(reports[0]?.text,).toBe(FORWARDED_TEXT,);
            },
          },),

          //endregion The input is at its end unless the caller hands one in

          //region The words reach the remote shell

          it({
            name: 'hands the remote shell one word as the whole line',
            fn: async () => {
              /**
               The line the caller gave as its only word.
               */
              const line = 'grep MemTotal /proc/meminfo; nproc';
              /**
               Everything the stand-in wrote down for this one run.
               */
              const reports = await runThrough({
                backend,
                words: [line,],
              },);
              expect(reports[0]?.words.at(-1,),).toBe(line,);
            },
          },),

          it({
            name: 'hands the remote shell several words as words of their own',
            fn: async () => {
              /**
               Everything the stand-in wrote down for this one run.
               */
              const reports = await runThrough({
                backend,
                words: [
                  'sh',
                  '-c',
                  'grep MemTotal /proc/meminfo; nproc',
                ],
              },);
              expect(reports[0]?.words.at(-1,),).toBe(
                `'sh' '-c' 'grep MemTotal /proc/meminfo; nproc'`,
              );
            },
          },),

          //endregion The words reach the remote shell

          //region No words runs nothing

          it({
            name: 'refuses no words before ssh is started',
            fn: async () => {
              /**
               The world this case runs in, which says whether a stand-in ran.
               */
              await using world = await worldOf({ backend, },);
              /**
               The refusal, or `undefined` when the call answered instead.
               */
              let caught: unknown;
              try {
                await callThrough({
                  backend,
                  words: [],
                },);
              }
              catch (error: unknown) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain('one word',);
              expect(await world.reports(),).toHaveLength(0,);
            },
          },),

          //endregion No words runs nothing
        ],
      },);
    },),
  ],
},);
