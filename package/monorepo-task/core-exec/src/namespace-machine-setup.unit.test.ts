/**
 Exercises the deployed `namespace-machine-setup.ts` step through a subprocess, as
 `.github/actions/namespace-machine-setup` starts it.

 The source file is run, not a built copy of it: the action runs it right after checkout with the runner's Node and no
 installed dependencies, so the checked-in TypeScript is the artifact that ships. Stand-in programs for `sudo` and the
 privileged commands it runs (`mkdir`, `chown`, `mount`, `install`, `apt-get`, `test`, `mknod` and `chmod`), and one for
 `df`, record what the step asks and answer as a test says, so no mount, account or package is touched on the machine that
 runs these tests.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  readdir,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { userInfo, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: the program, its stand-in programs and calls

/**
 The program under test, which the action runs as
 `node package/monorepo-task/core-exec/src/namespace-machine-setup.ts`.
 */
const PROGRAM = join(import.meta.dirname, 'namespace-machine-setup.ts',);

/**
 Toolchain the lock of these tests records: a dated nightly, the form `chromapm update rust` resolves `rust@nightly` to.
 */
const LOCKED_TOOLCHAIN = 'nightly-2026-12-26';

/**
 Toolchain the old build cache marker records in the test that replaces it.
 */
const OLD_TOOLCHAIN = 'nightly-2026-12-25';

/**
 Bytes free the stand-in `df` reports when the volume has plenty of room: 1 TiB, far above any cache threshold.
 */
const PLENTY_OF_CACHE_BYTES = '1099511627776';

/**
 Bytes free the stand-in `df` reports when the volume has no room left.
 */
const NO_CACHE_ROOM = '0';

/**
 Record file in the fixture's record folder holding one JSON line per privileged command call.
 */
const COMMAND_CALLS_FILE = 'command-calls.jsonl';

/**
 Record file in the fixture's record folder holding one JSON line per `sudo` run.
 */
const SUDO_CALLS_FILE = 'sudo-calls.jsonl';

/**
 One privileged command the stand-in `sudo` ran, with its arguments.
 */
type CommandCall = {
  /**
   Program the step asked for, such as `mount` or `apt-get`.
   */
  readonly program: string;
  /**
   Arguments after the program name.
   */
  readonly args: readonly string[];
};

/**
 Name of the `test` command a container setup runs, standing for the shell's character-device test.
 */
const TEST_PROGRAM = 'test';

/**
 The privileged commands the stand-in `sudo` dispatches to, besides `sudo` itself.
 */
const PRIVILEGED_COMMANDS = [
  'mkdir',
  'chown',
  'mount',
  'touch',
  'install',
  'apt-get',
  TEST_PROGRAM,
  'mknod',
  'chmod',
] as const;

/**
 Source of the stand-in `sudo`: records its arguments and runs the named command from the stand-ins on `PATH`, so each
 command is a stand-in of its own.
 */
const FAKE_SUDO_SOURCE = `
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, '${SUDO_CALLS_FILE}'), JSON.stringify(args) + '\\n');
const result = spawnSync(args[0], args.slice(1), { stdio: 'inherit', env: process.env });
if (result.error) { console.error(String(result.error)); process.exit(1); }
process.exit(result.status ?? 1);
`;

/**
 Source of one stand-in privileged command: records its own program name and arguments, answers `test -c` with
 `FAKE_TEST_STATUS` (1, not a character device, unless set), and fails when `FAKE_FAIL_PROGRAM` names it.
 */
function privilegedCommandSource(name: string,): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, '${COMMAND_CALLS_FILE}'), JSON.stringify({ program: ${JSON.stringify(name,)}, args }) + '\\n');
if (${JSON.stringify(name,)} === '${TEST_PROGRAM}') process.exit(Number(process.env.FAKE_TEST_STATUS ?? 1));
if (process.env.FAKE_FAIL_PROGRAM === ${JSON.stringify(name,)}) process.exit(Number(process.env.FAKE_FAIL_STATUS ?? 1));
process.exit(0);
`;
}

/**
 Source of the stand-in `df`: answers `FAKE_DF_STATUS` (0 unless set), and prints `FAKE_DF_AVAIL` as the available bytes.
 */
const FAKE_DF_SOURCE = `
const status = Number(process.env.FAKE_DF_STATUS ?? 0);
if (status !== 0) {
  process.stderr.write('df: /cache: No such file or directory\\n');
  process.exit(status);
}
process.stdout.write('Avail\\n' + (process.env.FAKE_DF_AVAIL ?? '${PLENTY_OF_CACHE_BYTES}') + '\\n');
`;

/**
 Writes every stand-in program of this step into the fixture's programs folder.

 @param fixture - Disposable runner
 */
async function writeStandIns(fixture: StepFixture,): Promise<void> {
  await Promise.all([
    fixture.writeProgram({
      name: 'sudo',
      source: FAKE_SUDO_SOURCE,
    },),
    fixture.writeProgram({
      name: 'df',
      source: FAKE_DF_SOURCE,
    },),
    ...PRIVILEGED_COMMANDS.map(function writeCommand(name: string,) {
      return fixture.writeProgram({
        name,
        source: privilegedCommandSource(name,),
      },);
    },),
  ],);
}

/**
 A lock as `chromapm.lock.json` holds it, with the Rust row a test names.

 @param version - What `tools.rust.version` records, of any JSON type

 @returns A lock with one Rust row

 @example
 ```ts
 await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
 ```
 */
function lockWithRustVersion(version: unknown,): unknown {
  return {
    tools: {
      rust: {
        request: 'rust@nightly',
        version,
        manager: 'rustup',
        packageId: version,
      },
    },
  };
}

/**
 The folder above the fixture's checkout, where the step writes Cargo's configuration.

 @param fixture - Disposable runner

 @returns Absolute path of `RUNNER_WORKSPACE`

 @example
 ```ts
 const workspace = runnerWorkspaceOf(fixture,);
 ```
 */
function runnerWorkspaceOf(fixture: StepFixture,): string {
  return join(
    fixture.root,
    'workspace',
  );
}

/**
 Runs the step on a runner of the given name, with the stand-in programs first on `PATH`.

 @param fixture - Disposable runner

 @param runnerName - Value of `RUNNER_NAME`

 @param caches - Value of the action's `caches` input

 @param containers - Value of the action's `containers` input

 @param extra - More environment variables

 @returns What the step left

 @example
 ```ts
 const run = await runSetup({ fixture, runnerName: 'nsc-test', caches: 'true', containers: 'false', },);
 ```
 */
async function runSetup({
  fixture,
  runnerName = 'nsc-test-runner',
  caches = 'true',
  containers = 'false',
  extra = {},
}: {
  readonly fixture: StepFixture;
  readonly runnerName?: string;
  readonly caches?: string;
  readonly containers?: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Promise<StepRun> {
  await writeStandIns(fixture,);
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      RUNNER_NAME: runnerName,
      RUNNER_WORKSPACE: runnerWorkspaceOf(fixture,),
      CACHES: caches,
      CONTAINERS: containers,
      ...extra,
    },
  },);
}

/**
 Reads one call record file, answering no calls when the stand-ins wrote none.

 @param fixture - Disposable runner

 @param name - Record file name

 @returns One parsed line per call

 @example
 ```ts
 const calls = await callsFrom({ fixture, name: COMMAND_CALLS_FILE, },);
 ```
 */
async function callsFrom<Call>({
  fixture,
  name,
}: {
  readonly fixture: StepFixture;
  readonly name: string;
},): Promise<readonly Call[]> {
  if (!(await readdir(fixture.records,)).includes(name,)) return [];
  return (await readFile(
    join(
      fixture.records,
      name,
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): Call {
      return JSON.parse(line,) as Call;
    },);
}

/**
 The privileged commands the stand-in `sudo` ran, in order.

 @param fixture - Disposable runner

 @returns One call per privileged command

 @example
 ```ts
 const calls = await commandCalls(fixture,);
 ```
 */
async function commandCalls(fixture: StepFixture,): Promise<readonly CommandCall[]> {
  return await callsFrom<CommandCall>({
    fixture,
    name: COMMAND_CALLS_FILE,
  },);
}

/**
 Whether the privileged commands include this exact call.

 @param calls - Recorded calls

 @param program - Program name

 @param args - Exact arguments

 @returns Whether one call matches

 @example
 ```ts
 const called = hasCall({ calls, program: 'mount', args: ['--bind', '/cache/.cargo/registry', '/home/runner/.cargo/registry'], },);
 ```
 */
function hasCall({
  calls,
  program,
  args,
}: {
  readonly calls: readonly CommandCall[];
  readonly program: string;
  readonly args: readonly string[];
},): boolean {
  return calls.some(function matches(call: CommandCall,): boolean {
    return (call.program === program)
      && (call.args.length === args.length)
      && call.args.every(function same(argument: string, index: number,): boolean {
        return argument === args[index];
      },);
  },);
}

/**
 The Cargo configuration the step writes, as the test expects it for a runner home and workspace.

 @param fixture - Disposable runner

 @returns Exact file text

 @example
 ```ts
 const expected = expectedCargoConfig(fixture,);
 ```
 */
function expectedCargoConfig(fixture: StepFixture,): string {
  /**
   The build folder template under the fixture's home folder.
   */
  const buildDir = `${join(
    fixture.root,
    '.cargo',
    'build',
  )}/{workspace-path-hash}`;
  return `[build]\nbuild-dir = ${JSON.stringify(buildDir,)}\nfingerprint = "content"\n[unstable]\nchecksum-freshness = true\n`;
}

/**
 One tracked file as the stand-in `git ls-files --stage -z` answers it.
 */
type StagedFile = {
  /**
   Checkout-relative path.
   */
  readonly path: string;
  /**
   Content id of its staged blob.
   */
  readonly id: string;
};

/**
 Path of the content-time list below the fixture's home folder.

 @param fixture - Disposable runner

 @returns Absolute path of the list file
 */
function fileTimesPathOf(fixture: StepFixture,): string {
  return join(
    fixture.root,
    '.cargo',
    'file-times.json',
  );
}

/**
 Reads the content-time list the step wrote.

 @param fixture - Disposable runner

 @returns Path to content id and first-seen time
 */
async function readFileTimesList(fixture: StepFixture,): Promise<Record<string, { readonly id: string; readonly time: number }>> {
  return JSON.parse(await readFile(fileTimesPathOf(fixture,), 'utf8',),) as Record<string, { readonly id: string; readonly time: number }>;
}

/**
 Writes a file in the checkout, making its folders first.

 @param fixture - Disposable runner

 @param path - Checkout-relative path

 @param content - File text
 */
async function writeTrackedFile({
  fixture,
  path,
  content,
}: {
  readonly fixture: StepFixture;
  readonly path: string;
  readonly content: string;
},): Promise<void> {
  /**
   Absolute path of the file.
   */
  const absolute = join(
    fixture.checkout,
    path,
  );
  await mkdir(dirname(absolute,), { recursive: true, },);
  await writeFile(absolute, content, 'utf8',);
}

/**
 Writes the stand-in `git` whose `ls-files --stage -z` answers these files, and marks the checkout as a Git checkout.

 @param fixture - Disposable runner

 @param files - Staged files the stand-in lists
 */
async function writeStandInGit(fixture: StepFixture, files: readonly StagedFile[],): Promise<void> {
  await mkdir(join(fixture.checkout, '.git',), { recursive: true, },);
  await writeFile(
    join(fixture.records, 'git-stage.txt',),
    files.map(function stageLine(file: StagedFile,): string {
      return `100644 ${file.id} 0\t${file.path}\0`;
    },).join('',),
    'utf8',
  );
  await fixture.writeProgram({
    name: 'git',
    source: `
const fs = require('node:fs');
const path = require('node:path');
process.stdout.write(fs.readFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, 'git-stage.txt'), 'utf8'));
`,
  },);
}

/**
 The modified time of one checkout file, in milliseconds since the Unix epoch.

 @param fixture - Disposable runner

 @param path - Checkout-relative path

 @returns Modified time in milliseconds
 */
async function modifiedTimeOf(fixture: StepFixture, path: string,): Promise<number> {
  return (await stat(join(fixture.checkout, path,),)).mtimeMs;
}

/**
 Two distinct blob ids for content changes in the file-time tests.
 */
const FIRST_BLOB = '1111111111111111111111111111111111111111';

/**
 The second blob id for content changes in the file-time tests.
 */
const SECOND_BLOB = '2222222222222222222222222222222222222222';

//endregion

//region The step

await describe({
  name: 'namespace-machine-setup',
  children: [
    it({
      name: 'does nothing and says so on a machine whose runner name does not start with nsc-',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await runSetup({
          fixture,
          runnerName: 'GitHub Actions 100',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('GitHub Actions 100 is not a Namespace machine',);
        expect(run.stdout,).toContain('so this step does nothing',);
        expect(run.stderr,).toBe('',);
        expect(run.githubEnv,).toBe('',);
        expect(await callsFrom({ fixture, name: SUDO_CALLS_FILE, },),).toStrictEqual([],);
        expect(await callsFrom({ fixture, name: COMMAND_CALLS_FILE, },),).toStrictEqual([],);
      },
    }),
    it({
      name: 'binds the four cache folders, keeps the locked toolchain generation, writes Cargo config, gives a runtime folder and installs the base package',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        /**
         The runner's account, which owns the cache folders and runtime folder.
         */
        const identity = userInfo();
        /**
         The runner's numeric user and group.
         */
        const owner = `${String(identity.uid,)}:${String(identity.gid,)}`;
        const calls = await commandCalls(fixture,);
        for (const folder of [
          '.cargo/registry',
          '.cargo/git',
          '.cargo/build',
          '.local/share/pnpm',
        ]) {
          expect(hasCall({
            calls,
            program: 'mkdir',
            args: [
              '--parents',
              join(
                '/cache',
                folder,
              ),
            ],
          },),).toBe(true,);
          expect(hasCall({
            calls,
            program: 'chown',
            args: [
              owner,
              join(
                '/cache',
                folder,
              ),
            ],
          },),).toBe(true,);
          expect(hasCall({
            calls,
            program: 'mount',
            args: [
              '--bind',
              join(
                '/cache',
                folder,
              ),
              join(
                fixture.root,
                folder,
              ),
            ],
          },),).toBe(true,);
        }
        for (const folder of ['package/ide/app/target',]) {
          expect(hasCall({
            calls,
            program: 'mkdir',
            args: [
              '--parents',
              join(
                '/cache',
                'workspace',
                folder,
              ),
            ],
          },),).toBe(true,);
          expect(hasCall({
            calls,
            program: 'chown',
            args: [
              owner,
              join(
                '/cache',
                'workspace',
                folder,
              ),
            ],
          },),).toBe(true,);
          expect(hasCall({
            calls,
            program: 'mount',
            args: [
              '--bind',
              join(
                '/cache',
                'workspace',
                folder,
              ),
              join(
                fixture.checkout,
                folder,
              ),
            ],
          },),).toBe(true,);
        }
        expect(hasCall({
          calls,
          program: 'touch',
          args: [join('/cache', '.cargo', 'file-times.json',),],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'chown',
          args: [owner, join('/cache', '.cargo', 'file-times.json',),],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'mount',
          args: [
            '--bind',
            join('/cache', '.cargo', 'file-times.json',),
            join(fixture.root, '.cargo', 'file-times.json',),
          ],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'apt-get',
          args: ['update',],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'apt-get',
          args: [
            'install',
            '--yes',
            '--no-install-recommends',
            'ninja-build',
            'strace',
          ],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'install',
          args: [
            '--directory',
            `--owner=${String(identity.uid,)}`,
            `--group=${String(identity.gid,)}`,
            '--mode=0700',
            `/run/user/${String(identity.uid,)}`,
          ],
        },),).toBe(true,);
        expect(calls.filter(function isContainerProgram(call: CommandCall,): boolean {
          return (call.program === 'mknod')
            || (call.program === 'chmod')
            || (call.program === TEST_PROGRAM);
        },),).toStrictEqual([],);
        expect(await readFile(
          join(
            fixture.root,
            '.cargo',
            'build',
            '.namespace-toolchain',
          ),
          'utf8',
        ),).toBe(`${LOCKED_TOOLCHAIN}\n`,);
        expect(await readFile(
          join(
            runnerWorkspaceOf(fixture,),
            '.cargo',
            'config.toml',
          ),
          'utf8',
        ),).toBe(expectedCargoConfig(fixture,),);
        expect(run.githubEnv,).toBe(`XDG_RUNTIME_DIR=/run/user/${String(identity.uid,)}\n`,);
        expect(run.stdout,).toContain('now keeps this job\'s caches',);
        expect(run.stdout,).toContain('set XDG_RUNTIME_DIR=',);
        expect(run.stdout,).toContain('installed Ubuntu packages ninja-build strace',);
      },
    }),
    it({
      name: 'removes the build folder contents when its marker names another toolchain, then writes the locked one',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        /**
         The build folder root under the fixture's home folder.
         */
        const buildRoot = join(
          fixture.root,
          '.cargo',
          'build',
        );
        await mkdir(join(
          buildRoot,
          'old-workspace-hash',
        ), { recursive: true, },);
        await writeFile(
          join(
            buildRoot,
            'old-workspace-hash',
            'artifact',
          ),
          'old',
        );
        await writeFile(
          join(
            buildRoot,
            '.namespace-toolchain',
          ),
          `${OLD_TOOLCHAIN}\n`,
        );
        /**
         The IDE package target folder the cache volume also keeps, with an old toolchain artifact.
         */
        const workspaceTarget = join(
          fixture.checkout,
          'package',
          'ide',
          'app',
          'target',
        );
        await mkdir(workspaceTarget, { recursive: true, },);
        await writeFile(
          join(
            workspaceTarget,
            'artifact',
          ),
          'old',
        );
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`removed the Cargo build cache of toolchain ${OLD_TOOLCHAIN} and will keep only ${LOCKED_TOOLCHAIN}`,);
        expect((await readdir(buildRoot,)).toSorted(),).toEqual(['.namespace-toolchain',],);
        expect(await readdir(workspaceTarget,),).toStrictEqual([],);
        expect(await readFile(
          join(
            buildRoot,
            '.namespace-toolchain',
          ),
          'utf8',
        ),).toBe(`${LOCKED_TOOLCHAIN}\n`,);
      },
    }),
    it({
      name: 'keeps the build folder contents when its marker names the locked toolchain',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        /**
         The build folder root under the fixture's home folder.
         */
        const buildRoot = join(
          fixture.root,
          '.cargo',
          'build',
        );
        await mkdir(join(
          buildRoot,
          'kept-workspace-hash',
        ), { recursive: true, },);
        await writeFile(
          join(
            buildRoot,
            'kept-workspace-hash',
            'artifact',
          ),
          'kept',
        );
        await writeFile(
          join(
            buildRoot,
            '.namespace-toolchain',
          ),
          `${LOCKED_TOOLCHAIN}\n`,
        );
        /**
         The IDE package target folder the cache volume also keeps, with an artifact of the locked toolchain.
         */
        const workspaceTarget = join(
          fixture.checkout,
          'package',
          'ide',
          'app',
          'target',
        );
        await mkdir(workspaceTarget, { recursive: true, },);
        await writeFile(
          join(
            workspaceTarget,
            'artifact',
          ),
          'kept',
        );
        await mkdir(
          dirname(fileTimesPathOf(fixture,),),
          { recursive: true, },
        );
        await writeFile(fileTimesPathOf(fixture,), '{}\n', 'utf8',);
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`kept the Cargo build cache of the locked toolchain ${LOCKED_TOOLCHAIN}`,);
        expect((await readdir(buildRoot,)).toSorted(),).toEqual([
          '.namespace-toolchain',
          'kept-workspace-hash',
        ],);
        expect(await readFile(
          join(
            workspaceTarget,
            'artifact',
          ),
          'utf8',
        ),).toBe('kept',);
      },
    }),
    it({
      name: 'prints one line and continues without the cache when no volume is mounted at /cache',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          extra: { FAKE_DF_STATUS: '1', },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(run.stdout,).toContain('::warning::namespace-machine-setup: no cache volume is mounted at /cache',);
        expect(run.stdout,).toContain('runs without the kept cargo registry',);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isCacheCommand(call: CommandCall,): boolean {
          return (call.program === 'mount')
            || (call.program === 'chown');
        },),).toStrictEqual([],);
        expect(hasCall({
          calls,
          program: 'apt-get',
          args: ['update',],
        },),).toBe(true,);
        expect(await readFile(
          join(
            runnerWorkspaceOf(fixture,),
            '.cargo',
            'config.toml',
          ),
          'utf8',
        ),).toBe(expectedCargoConfig(fixture,),);
      },
    }),
    it({
      name: 'prints one line and continues without the cache when the volume has too little free room',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          extra: { FAKE_DF_AVAIL: NO_CACHE_ROOM, },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(run.stdout,).toContain('::warning::namespace-machine-setup: /cache has 0 bytes free, less than',);
        expect(run.stdout,).toContain('runs without the kept cache',);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isMount(call: CommandCall,): boolean {
          return call.program === 'mount';
        },),).toStrictEqual([],);
      },
    }),
    it({
      name: 'skips the cache volume and the lock when caches is false, and still writes Cargo config and installs the base package',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await runSetup({
          fixture,
          caches: 'false',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isCacheCommand(call: CommandCall,): boolean {
          return (call.program === 'mount')
            || (call.program === 'chown');
        },),).toStrictEqual([],);
        expect(hasCall({
          calls,
          program: 'apt-get',
          args: [
            'install',
            '--yes',
            '--no-install-recommends',
            'ninja-build',
            'strace',
          ],
        },),).toBe(true,);
        expect(await readFile(
          join(
            runnerWorkspaceOf(fixture,),
            '.cargo',
            'config.toml',
          ),
          'utf8',
        ),).toBe(expectedCargoConfig(fixture,),);
      },
    }),
    it({
      name: 'asks for containers: installs the container packages, creates /dev/net/tun and makes it writable',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          containers: 'true',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(run.stdout,).toContain('installed Ubuntu packages ninja-build strace podman crun fuse-overlayfs uidmap passt slirp4netns',);
        expect(run.stdout,).toContain('/dev/net/tun is ready for containers',);
        expect(run.stdout,).not.toContain('container.privileged=true',);
        const calls = await commandCalls(fixture,);
        expect(hasCall({
          calls,
          program: 'mkdir',
          args: [
            '--parents',
            '/dev/net',
          ],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: TEST_PROGRAM,
          args: [
            '-c',
            '/dev/net/tun',
          ],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'mknod',
          args: [
            '--mode=0666',
            '/dev/net/tun',
            'c',
            '10',
            '200',
          ],
        },),).toBe(true,);
        expect(hasCall({
          calls,
          program: 'chmod',
          args: [
            '0666',
            '/dev/net/tun',
          ],
        },),).toBe(true,);
      },
    }),
    it({
      name: 'leaves an existing character device in place and only makes it writable',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          containers: 'true',
          extra: { FAKE_TEST_STATUS: '0', },
        },);
        expect(run.status,).toBe(0,);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isMknod(call: CommandCall,): boolean {
          return call.program === 'mknod';
        },),).toStrictEqual([],);
        expect(hasCall({
          calls,
          program: 'chmod',
          args: [
            '0666',
            '/dev/net/tun',
          ],
        },),).toBe(true,);
      },
    }),
    it({
      name: 'says in one line which label a job that asks for containers lacks when /dev/net/tun cannot be made',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          containers: 'true',
          extra: { FAKE_FAIL_PROGRAM: 'mknod', },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        /**
         Lines that name the feature label.
         */
        const labelLines = run.stdout
          .split('\n',)
          .filter(function namesLabel(line: string,): boolean {
            return line.includes('namespace-features:container.privileged=true',);
          },);
        expect(labelLines,).toHaveLength(1,);
        expect(labelLines[0],).toContain('this job asks for containers',);
        expect(labelLines[0],).toContain('bwrap and podman build cannot work',);
        expect(run.stdout,).not.toContain('/dev/net/tun is ready for containers',);
      },
    }),
    it({
      name: 'leaves XDG_RUNTIME_DIR and GITHUB_ENV alone when the job already has a runtime folder',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const run = await runSetup({
          fixture,
          extra: { XDG_RUNTIME_DIR: '/run/user/1234', },
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubEnv,).toBe('',);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isInstall(call: CommandCall,): boolean {
          return call.program === 'install';
        },),).toStrictEqual([],);
        expect(run.stdout,).not.toContain('set XDG_RUNTIME_DIR=');
      },
    }),
    it({
      name: 'ends with a message naming the input when caches or containers is neither true nor false',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await runSetup({
          fixture,
          caches: 'yes',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('CACHES must be true or false, not "yes"',);
        expect(await callsFrom({ fixture, name: COMMAND_CALLS_FILE, },),).toStrictEqual([],);
      },
    }),
    it({
      name: 'ends with a message naming the lock row when the lock records no toolchain to keep the cache for',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(null,),);
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('.tools.rust.version',);
        expect(run.stderr,).toContain('names no toolchain',);
        const calls = await commandCalls(fixture,);
        expect(calls.filter(function isMount(call: CommandCall,): boolean {
          return call.program === 'mount';
        },),).toStrictEqual([],);
      },
    }),
    it({
      name: 'gives a tracked file whose content is in the list the listed time after a fresh checkout changed its time',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'same content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        const first = await runSetup({ fixture, },);
        expect(first.status,).toBe(0,);
        expect(first.stderr,).toBe('',);
        const listed = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(listed?.id,).toBe(FIRST_BLOB,);
        expect(listed?.time,).toBeGreaterThan(0,);
        await utimes(
          join(fixture.checkout, 'src', 'lib.rs',),
          new Date(1_000_000_000_000,),
          new Date(1_000_000_000_000,),
        );
        const second = await runSetup({ fixture, },);
        expect(second.status,).toBe(0,);
        expect(second.stderr,).toBe('',);
        expect(await modifiedTimeOf(fixture, 'src/lib.rs',),).toBeCloseTo(listed?.time ?? 0, 0,);
        expect((await readFileTimesList(fixture,))['src/lib.rs']?.time,).toBe(listed?.time,);
      },
    }),
    it({
      name: 'gives changed content the present time and records its new content id',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'first content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const oldTime = 1_600_000_000_000;
        await writeFile(
          fileTimesPathOf(fixture,),
          JSON.stringify({ 'src/lib.rs': { id: FIRST_BLOB, time: oldTime, }, },),
          'utf8',
        );
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'changed content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: SECOND_BLOB, },],);
        const started = Date.now();
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        const changed = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(changed?.id,).toBe(SECOND_BLOB,);
        expect(changed?.time,).toBeGreaterThan(oldTime,);
        expect(changed?.time,).toBeGreaterThanOrEqual(started,);
        expect(await modifiedTimeOf(fixture, 'src/lib.rs',),).toBeCloseTo(changed?.time ?? 0, 0,);
      },
    }),
    it({
      name: 'keeps the present time of a changed file across a run that did not build its crate, so it is newer than the older build',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'first content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        await writeFile(
          fileTimesPathOf(fixture,),
          JSON.stringify({ 'src/lib.rs': { id: FIRST_BLOB, time: 1_600_000_000_000, }, },),
          'utf8',
        );
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'changed content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: SECOND_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const changed = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(changed?.time,).toBeGreaterThan(1_600_000_000_000,);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const nextRun = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(nextRun?.id,).toBe(SECOND_BLOB,);
        expect(nextRun?.time,).toBe(changed?.time,);
        expect(nextRun?.time,).toBeGreaterThan(1_600_000_000_000,);
      },
    }),
    it({
      name: 'adds a new tracked file with the present time while unchanged files keep their listed time',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/old.rs',
          content: 'old',
        },);
        await writeStandInGit(fixture, [{ path: 'src/old.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const oldTime = 1_600_000_000_000;
        await writeFile(
          fileTimesPathOf(fixture,),
          JSON.stringify({ 'src/old.rs': { id: FIRST_BLOB, time: oldTime, }, },),
          'utf8',
        );
        await writeTrackedFile({
          fixture,
          path: 'src/new.rs',
          content: 'new',
        },);
        await writeStandInGit(fixture, [
          { path: 'src/old.rs', id: FIRST_BLOB, },
          { path: 'src/new.rs', id: SECOND_BLOB, },
        ],);
        const started = Date.now();
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const list = await readFileTimesList(fixture,);
        expect(list['src/old.rs']?.time,).toBe(oldTime,);
        expect(list['src/new.rs']?.id,).toBe(SECOND_BLOB,);
        expect(list['src/new.rs']?.time,).toBeGreaterThanOrEqual(started,);
      },
    }),
    it({
      name: 'removes a file that is gone from tracked files from the list',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/kept.rs',
          content: 'kept',
        },);
        await writeTrackedFile({
          fixture,
          path: 'src/gone.rs',
          content: 'gone',
        },);
        await writeStandInGit(fixture, [
          { path: 'src/kept.rs', id: FIRST_BLOB, },
          { path: 'src/gone.rs', id: SECOND_BLOB, },
        ],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const oldTime = 1_600_000_000_000;
        await writeFile(
          fileTimesPathOf(fixture,),
          JSON.stringify({
            'src/kept.rs': { id: FIRST_BLOB, time: oldTime, },
            'src/gone.rs': { id: SECOND_BLOB, time: oldTime, },
          },),
          'utf8',
        );
        await writeStandInGit(fixture, [{ path: 'src/kept.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const list = await readFileTimesList(fixture,);
        expect(list['src/kept.rs']?.time,).toBe(oldTime,);
        expect(list['src/gone.rs'],).toBeUndefined();
      },
    }),
    it({
      name: 'gives content that returns in an older commit the present time, newer than a newer build',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'older content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const olderTime = 1_600_000_000_000;
        await writeFile(
          fileTimesPathOf(fixture,),
          JSON.stringify({ 'src/lib.rs': { id: FIRST_BLOB, time: olderTime, }, },),
          'utf8',
        );
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'newer content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: SECOND_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const newer = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(newer?.time,).toBeGreaterThan(olderTime,);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'older content',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        expect((await runSetup({ fixture, },)).status,).toBe(0,);
        const returned = (await readFileTimesList(fixture,))['src/lib.rs'];
        expect(returned?.id,).toBe(FIRST_BLOB,);
        expect(returned?.time,).toBeGreaterThan(newer?.time ?? 0,);
        expect(returned?.time,).toBeGreaterThan(olderTime,);
      },
    }),
    it({
      name: 'treats a volume that has builds and no list as empty, removing the builds and starting a fresh list',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const buildRoot = join(fixture.root, '.cargo', 'build',);
        await mkdir(join(buildRoot, 'old-build',), { recursive: true, },);
        await writeFile(join(buildRoot, 'old-build', 'artifact',), 'old',);
        await writeFile(join(buildRoot, '.namespace-toolchain',), `${LOCKED_TOOLCHAIN}\n`,);
        const workspaceTarget = join(fixture.checkout, 'package', 'ide', 'app', 'target',);
        await mkdir(workspaceTarget, { recursive: true, },);
        await writeFile(join(workspaceTarget, 'artifact',), 'old',);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'present',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('missing file-time list',);
        expect((await readdir(buildRoot,)).toSorted(),).toEqual(['.namespace-toolchain',],);
        expect(await readdir(workspaceTarget,),).toStrictEqual([],);
        expect((await readFileTimesList(fixture,))['src/lib.rs']?.id,).toBe(FIRST_BLOB,);
      },
    }),
    it({
      name: 'treats a broken list as empty, removing the builds and writing a fresh list',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion(LOCKED_TOOLCHAIN,),);
        const buildRoot = join(fixture.root, '.cargo', 'build',);
        await mkdir(join(buildRoot, 'old-build',), { recursive: true, },);
        await writeFile(join(buildRoot, 'old-build', 'artifact',), 'old',);
        await writeFile(join(buildRoot, '.namespace-toolchain',), `${LOCKED_TOOLCHAIN}\n`,);
        const workspaceTarget = join(fixture.checkout, 'package', 'ide', 'app', 'target',);
        await mkdir(workspaceTarget, { recursive: true, },);
        await writeFile(join(workspaceTarget, 'artifact',), 'old',);
        await mkdir(dirname(fileTimesPathOf(fixture,),), { recursive: true, },);
        await writeFile(fileTimesPathOf(fixture,), '{not-json', 'utf8',);
        await writeTrackedFile({
          fixture,
          path: 'src/lib.rs',
          content: 'present',
        },);
        await writeStandInGit(fixture, [{ path: 'src/lib.rs', id: FIRST_BLOB, },],);
        const run = await runSetup({ fixture, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('broken file-time list',);
        expect((await readdir(buildRoot,)).toSorted(),).toEqual(['.namespace-toolchain',],);
        expect(await readdir(workspaceTarget,),).toStrictEqual([],);
        expect((await readFileTimesList(fixture,))['src/lib.rs']?.id,).toBe(FIRST_BLOB,);
      },
    }),
  ],
},);

//endregion
