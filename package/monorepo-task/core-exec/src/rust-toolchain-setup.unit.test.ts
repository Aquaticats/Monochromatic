/**
 Exercises the deployed `rust-toolchain-setup.ts` step through a subprocess, as `.github/actions/rust-toolchain-setup`
 starts it.

 The source file is run, not a built copy of it: the action runs it right after checkout with the runner's Node and no
 installed dependencies, so the checked-in TypeScript is the artifact that ships. `rustup` is a stand-in that records what
 it is asked, so no toolchain is installed on the machine that runs these tests.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: the program, a lock, and a stand-in rustup

/**
 The program under test, which the action runs as `node package/monorepo-task/core-exec/src/rust-toolchain-setup.ts`.
 */
const PROGRAM = join(import.meta.dirname, 'rust-toolchain-setup.ts',);

/**
 Toolchain the lock of these tests records: a dated nightly, the form `chromapm update rust` resolves `rust@nightly` to.
 */
const LOCKED_TOOLCHAIN = 'nightly-2026-11-30';

/**
 File in the record folder holding one JSON line per `rustup` run, so a test reads what the step asked for.
 */
const RUSTUP_CALLS_FILE = 'rustup-calls.jsonl';

/**
 Stand-in `rustup`: records its arguments, one JSON line per run, and answers a compiler's version line for `rustc
 --version`. It installs nothing and reaches no network, so a test of this step cannot pick up the machine's toolchains.

 Built the way the stand-in `curl` and `podman` of the fixture are: a Node script written into the folder that comes first
 on `PATH`, which reads the record folder from the fixture's own variable.
 */
const FAKE_RUSTUP_SOURCE = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
const args = process.argv.slice(2);
const records = process.env.FAKE_RECORD_DIRECTORY ?? '';
appendFileSync(join(records, '${RUSTUP_CALLS_FILE}'), JSON.stringify(args) + '\\n');
if (args[0] === 'run') console.log('rustc 1.99.1-nightly (stand-in commit 2026-11-30)');
`;

/**
 A lock as `chromapm.lock.json` holds it, with the Rust row a test names.

 @param version - What `tools.rust.version` records, of any JSON type

 @param components - What `tools.rust.options.rustComponents` records, or nothing when the row is left out

 @returns A lock with one Rust row

 @example
 ```ts
 await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
 ```
 */
function lockWithRustVersion(
  {
    version,
    components,
  }: {
    readonly version: unknown;
    readonly components?: unknown;
  },
): unknown {
  /**
   The lock's row for the Rust toolchain, built field by field so a test can leave the options out.
   */
  const rustTool: {
    readonly request: string;
    readonly version: unknown;
    readonly manager: string;
    readonly packageId: unknown;
    readonly options?: { readonly rustComponents: unknown };
  } = {
    request: 'rust@nightly',
    version,
    manager: 'rustup',
    packageId: version,
  };
  return {
    tools: {
      rust: components === undefined
        ? rustTool
        : {
          ...rustTool,
          options: {
            rustComponents: components,
          },
        },
    },
  };
}

/**
 Runs the step in a checkout that holds the lock, with the stand-in `rustup` first on `PATH`.

 @param fixture - Disposable runner

 @param components - What the action's `components` input hands the step, or nothing when the job asks for none

 @param onRunner - Whether the step runs on a GitHub Actions runner

 @returns What the step printed and what it appended to the runner's files

 @example
 ```ts
 const run = await runStep(fixture,);
 ```
 */
async function runStep(
  fixture: StepFixture,
  components?: string,
  onRunner = false,
): Promise<StepRun> {
  await fixture.writeProgram({
    name: 'rustup',
    source: FAKE_RUSTUP_SOURCE,
  },);
  return fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      // Named either way, so the test says the same on a runner, which sets it, and on a developer's machine.
      GITHUB_ACTIONS: String(onRunner,),
      ...(components === undefined ? {} : { RUST_COMPONENTS: components, }),
    },
  },);
}

/**
 The arguments of every `rustup` run the step made, in order.

 @param fixture - Runner that holds the stand-in's records

 @returns One list of arguments per run

 @example
 ```ts
 const calls = await rustupCalls(fixture,);
 ```
 */
async function rustupCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  return (await readFile(join(
    fixture.records,
    RUSTUP_CALLS_FILE,
  ), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

//endregion

//region The step

await describe({
  name: 'rust-toolchain-setup',
  children: [
    it({
      name: 'installs the dated nightly chromapm.lock.json records, and hands it to the job through GITHUB_ENV',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture,);
        expect(run.status,).toBe(0,);
        expect(run.githubEnv,).toBe(`RUSTUP_TOOLCHAIN=${LOCKED_TOOLCHAIN}\n`,);
        expect(await rustupCalls(fixture,),).toEqual([
          [
            'toolchain',
            'install',
            LOCKED_TOOLCHAIN,
            '--profile',
            'minimal',
            '--no-self-update',
          ],
          [
            'run',
            LOCKED_TOOLCHAIN,
            'rustc',
            '--version',
            '--verbose',
          ],
        ],);
      },
    }),
    it({
      name: 'makes the toolchain rustup\'s default on a runner, where a Pants task gets no RUSTUP_TOOLCHAIN',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture, undefined, true,);
        expect(run.status,).toBe(0,);
        expect((await rustupCalls(fixture,)).slice(0, 2,),).toEqual([
          [
            'toolchain',
            'install',
            LOCKED_TOOLCHAIN,
            '--profile',
            'minimal',
            '--no-self-update',
          ],
          [
            'default',
            LOCKED_TOOLCHAIN,
          ],
        ],);
      },
    }),
    it({
      name: 'prints the compiler it got, so the log of a job names the compiler it built with',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture,);
        expect(run.stdout,).toContain(`rust-toolchain-setup: .tools.rust.version names ${LOCKED_TOOLCHAIN}`,);
        expect(run.stdout,).toContain('stand-in commit 2026-11-30',);
      },
    }),
    it({
      name: 'ends without installing anything when the lock records no toolchain, naming the row and the remedy',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: null, },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture,);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('.tools.rust.version',);
        expect(run.stderr,).toContain('pants --no-pantsd run //:chromapm.update',);
        expect(run.githubEnv,).toBe('',);
        expect(run.stdout,).toBe('',);
      },
    }),
    it({
      name: 'ends with the runner\'s own status when rustup cannot install the toolchain, and writes no toolchain to the job',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
        await fixture.writeProgram({
          name: 'rustup',
          source: 'process.exit(3);',
        },);
        /**
         What the step left.
         */
        const run = await fixture.run({
          command: [
            process.execPath,
            PROGRAM,
          ],
          env: {},
        },);
        expect(run.status,).toBe(3,);
        expect(run.githubEnv,).toBe('',);
      },
    }),
    it({
      name: 'adds every component the job asks for to the toolchain the lock records, in the order the input gave them',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({
          version: LOCKED_TOOLCHAIN,
          components: [
            'clippy',
            'rust-src',
          ],
        },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture, '  rust-src\nclippy ',);
        expect(run.status,).toBe(0,);
        expect(await rustupCalls(fixture,),).toEqual([
          [
            'toolchain',
            'install',
            LOCKED_TOOLCHAIN,
            '--profile',
            'minimal',
            '--no-self-update',
          ],
          [
            'component',
            'add',
            'rust-src',
            'clippy',
            '--toolchain',
            LOCKED_TOOLCHAIN,
          ],
          [
            'run',
            LOCKED_TOOLCHAIN,
            'rustc',
            '--version',
            '--verbose',
          ],
        ],);
        expect(run.stdout,).toContain(`added the components rust-src clippy to ${LOCKED_TOOLCHAIN}`,);
      },
    }),
    it({
      name: 'names the lock row and installs no component when a job asks for one the lock does not declare',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({
          version: LOCKED_TOOLCHAIN,
          components: ['clippy'],
        },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture, 'rust-src',);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('.tools.rust.options.rustComponents',);
        expect(run.stderr,).toContain('pants --no-pantsd run //:chromapm.update',);
        expect(await rustupCalls(fixture,),).toEqual([
          [
            'toolchain',
            'install',
            LOCKED_TOOLCHAIN,
            '--profile',
            'minimal',
            '--no-self-update',
          ],
        ],);
      },
    }),
    it({
      name: 'refuses an asked component when the lock records no components row at all',
      fn: async () => {
        await using fixture = await createStepFixture();
        await fixture.writeLock(lockWithRustVersion({ version: LOCKED_TOOLCHAIN, },),);
        /**
         What the step left.
         */
        const run = await runStep(fixture, 'rust-src',);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('declares nothing',);
        expect(await rustupCalls(fixture,),).toEqual([
          [
            'toolchain',
            'install',
            LOCKED_TOOLCHAIN,
            '--profile',
            'minimal',
            '--no-self-update',
          ],
        ],);
      },
    }),
  ],
},);

//endregion
