/**
 What the task that builds this crate's one executable leaves at the path it names.

 The defect these cases are about is Cargo's own rule, and the first case shows it with the real Cargo: a unit whose
 recorded state was written after its sources were last modified is fresh, so `cargo build` prints `Finished` without
 compiling anything and uplifts the state's program over the path. A worktree, or a build directory, can bring that
 state and another checkout's program with it
 (`doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`).

 The cases beside it ask the task's step for the program of these sources from that same state, and for its refusals;
 the last region holds the tasks of this package to the step they must run. Every case that starts Cargo builds a crate
 of three lines that this file writes, never this package's crate: the task's own build of this crate belongs to the
 checks a round runs on a rented machine.
 */
import {
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildFresh,
  NativeBuildFreshError,
  profileOfWords,
} from './native-build-fresh-steps.ts';
import {
  memberOf,
  workspaceOf,
} from './native-build-fresh-workspace.ts';
import { runCommand, } from './native-verification-process.ts';

//region Fixtures

/**
 What the ordinary crate of these cases prints, which is what a program compiled from that crate's sources says.
 */
const theseSources = 'FROM_THESE_SOURCES';

/**
 What the earlier build's crate printed, which no source file of the ordinary crate holds.
 */
const anEarlierBuild = 'FROM_THE_STATE_AN_EARLIER_BUILD_MADE';

/**
 The time this file writes over a planted crate's source. It is the date the issue records for the program a run found
 at the path, and it is always earlier than the state a case builds now.
 */
const plantedSourcesWriteTime = new Date('2026-11-11T19:00:00Z',);

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Milliseconds one Cargo run of these cases is given: a crate of three lines with no dependency compiles in under a
 second here, so half a minute covers a host under load and still ends a case that would otherwise wait.
 */
const cargoDeadlineMilliseconds = 30_000;

/**
 The name the crate these cases write publishes as both its package and its program.
 */
const probeName = 'probe';

/**
 Scratch parent of every fixture directory, resolved so a path Cargo names back is the same text as the fixture's own;
 never the system temporary directory, whose backing device is unknowable (`AGENTS.md` rule `XTD`).
 */
const scratchParent = join(
  await realpath(join(
    homedir(),
    'temp',
    'agent',
  ),),
);

/**
 This package's own `mise.toml`, whose `run` lines are what the tasks of this package execute.
 */
const miseTomlPath = join(
  import.meta.dirname,
  '..',
  'mise.toml',
);

/**
 A fixture directory of this file's own, removed when the case ends.

 @returns the directory and what removes it

 @example
 ```ts
 await using scratch = await scratchDirectory();
 ```
 */
async function scratchDirectory(): Promise<AsyncDisposable & { readonly path: string; }> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The directory itself, named for what it holds so a leftover needs no context.
   */
  const path = await mkdtemp(join(
    scratchParent,
    'git-policy-build-fresh-case-',
  ));
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The environment a case's Cargo runs with: this process's own, without a target directory a person's environment could
 move, so every program a case plants and reads stands where the crate itself says.

 @returns the environment, with `CARGO_TARGET_DIR` left out

 @example
 ```ts
 const environment = cargoEnvironment();
 ```
 */
function cargoEnvironment(): NodeJS.ProcessEnv {
  /**
   A copy of this process's environment, which a case may edit without changing anything process-wide.
   */
  const environment: NodeJS.ProcessEnv = { ...process.env, };
  delete environment.CARGO_TARGET_DIR;
  return environment;
}

/**
 Writes a crate whose program prints one word, and the lock file a `--locked` run needs.

 The lock is asked of Cargo itself rather than written here, because the words of a lock file are Cargo's to write.

 @param directory - the crate directory to write

 @param word - what the program prints

 @param environment - the environment Cargo runs with

 @example
 ```ts
 await writeCrate({ directory: '/w', word: 'FROM_THESE_SOURCES', environment: cargoEnvironment() });
 ```
 */
async function writeCrate({
  directory,
  word,
  environment,
}: {
  readonly directory: string;
  readonly word: string;
  readonly environment: NodeJS.ProcessEnv;
}): Promise<void> {
  await mkdir(
    join(directory, 'src',),
    { recursive: true },
  );
  await writeFile(
    join(directory, 'Cargo.toml',),
    `[package]\nname = "${probeName}"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n`,
  );
  await writeFile(
    join(directory, 'src/main.rs',),
    `fn main() {\n    println!("${word}");\n}\n`,
  );
  await runCommand({
    command: 'cargo',
    args: [
      'generate-lockfile',
      '--offline',
    ],
    capture: true,
    cwd: directory,
    env: environment,
    deadlineMilliseconds: cargoDeadlineMilliseconds,
  },);
}

/**
 The path a crate's own program of one profile stands at.

 @param crate - the crate directory

 @param profileDirectory - the profile's directory under `target`, which is `debug` or `release`

 @returns the program's path

 @example
 ```ts
 const artifact = artifactOf({ crate: '/w', profileDirectory: 'debug' });
 ```
 */
function artifactOf({
  crate,
  profileDirectory,
}: {
  readonly crate: string;
  readonly profileDirectory: string;
}): string {
  return join(
    crate,
    'target',
    profileDirectory,
    probeName,
  );
}

/**
 The line a program prints when it is started.

 @param program - its path

 @returns what it wrote on standard output, trimmed

 @example
 ```ts
 const word = await printedBy({ program: '/w/target/debug/probe' });
 ```
 */
async function printedBy({ program, }: { readonly program: string; }): Promise<string> {
  /**
   What the program printed, which is the word its sources held.
   */
  const done = await runCommand({
    command: program,
    args: [],
    capture: true,
  },);
  return done.stdout.trim();
}

/**
 Plants the state a build leaves when its sources were modified after it: a crate built from the earlier word, its
 sources then rewritten with this case's own word, and those sources given a modification time earlier than the state.

 @param crate - the crate directory to write and build twice

 @param profileDirectory - the profile's directory under `target` that the state is planted in

 @param environment - the environment Cargo runs with

 @example
 ```ts
 await plantABuildStateNewerThanTheSources({ crate: '/w', profileDirectory: 'debug', environment: cargoEnvironment() });
 ```
 */
async function plantABuildStateNewerThanTheSources({
  crate,
  profileDirectory,
  environment,
}: {
  readonly crate: string;
  readonly profileDirectory: string;
  readonly environment: NodeJS.ProcessEnv;
}): Promise<void> {
  await writeCrate({
    directory: crate,
    word: anEarlierBuild,
    environment,
  });
  await runCommand({
    command: 'cargo',
    args: [
      'build',
      '--offline',
      ...(profileDirectory === 'release' ? ['--release',] : []),
    ],
    capture: true,
    cwd: crate,
    env: environment,
    deadlineMilliseconds: cargoDeadlineMilliseconds,
  },);
  await writeCrate({
    directory: crate,
    word: theseSources,
    environment,
  });
  await utimes(
    join(crate, 'src/main.rs',),
    plantedSourcesWriteTime,
    plantedSourcesWriteTime,
  );
}

/**
 Builds a crate through the step the tasks of this package run, which is what a case reads a program of.

 @param crate - the crate directory to build

 @param profileDirectory - the profile's directory under `target`

 @param environment - the environment Cargo runs with

 @returns what the step came to

 @example
 ```ts
 await builtThroughTheStep({ crate: '/w', profileDirectory: 'debug', environment: cargoEnvironment() });
 ```
 */
async function builtThroughTheStep({
  crate,
  profileDirectory,
  environment,
}: {
  readonly crate: string;
  readonly profileDirectory: string;
  readonly environment: NodeJS.ProcessEnv;
}) {
  return await buildFresh({
    packageDirectory: crate,
    cargoProgram: 'cargo',
    binName: probeName,
    profile: (profileDirectory === 'release') ? 'release' : 'dev',
    environment,
  },);
}

/**
 What a case caught or did not.

 @param attempted - the call that may refuse

 @returns what it threw, or nothing when it returned

 @example
 ```ts
 const caught = await orNothing(async () => await buildFresh(request));
 ```
 */
async function orNothing(attempted: () => Promise<unknown>,): Promise<unknown> {
  try {
    await attempted();
    return undefined;
  }
  catch (caught) {
    return caught;
  }
}

/**
 The words the `run` line of one task of this package holds, read out of `mise.toml` as text.

 The file is read rather than parsed, because one task's `run` line is what this asks for; a task whose line is not one
 double-quoted basic string fails here rather than passing.

 @param task - the task's own name, without `tasks.`

 @returns the words the task's `run` line holds

 @throws Error when the file holds no such task, or when its `run` is not one double-quoted string

 @example
 ```ts
 await taskRunWordsOf({ task: 'native:build' }); // ['node', 'bin/native-build-fresh.ts']
 ```
 */
async function taskRunWordsOf({ task, }: { readonly task: string; }): Promise<readonly string[]> {
  /**
   What the task's `run` line holds, after the assignment.
   */
  const written = await taskRunLineOf({ task, });
  if (!(written.startsWith('"',) && written.endsWith('"',)))
    throw new Error(`the ${task} task's run is not one double-quoted string: ${written}`);
  /**
   The string's own text, which JSON reads the way TOML reads the same escapes.
   */
  const unquoted: unknown = JSON.parse(written,);
  if ((typeof unquoted) !== 'string')
    throw new Error(`the ${task} task's run did not read as one string: ${written}`);
  return unquoted.split(' ',);
}

/**
 What one task's `run` line holds, after the assignment, read out of `mise.toml` as text.

 @param task - the task's own name, without `tasks.`

 @returns the text after `run = ` on the task's own line

 @throws Error when the file holds no such task, or when it holds no `run` line

 @example
 ```ts
 await taskRunLineOf({ task: 'native:build' }); // '"node bin/native-build-fresh.ts"'
 ```
 */
async function taskRunLineOf({ task, }: { readonly task: string; }): Promise<string> {
  /**
   The file's own text.
   */
  const written = await readFile(
    miseTomlPath,
    { encoding: 'utf8', },
  );
  /**
   The two spellings a task table's header takes here: a quoted key for a name with a colon, a bare one for a single word.
   */
  const headers = [
    `[tasks."${task}"]`,
    `[tasks.${task}]`,
  ];
  /**
   The header this file writes for the task, which is the one that stands in it.
   */
  const header = headers.find(function standsInTheFile(candidate: string,): boolean {
    return written.includes(candidate,);
  },);
  /**
   Where the task's table starts, which is no place at all for a task the file does not hold.
   */
  const start = (header === undefined) ? (-1) : written.indexOf(header,);
  if ((start === (-1)) || (header === undefined))
    throw new Error(`mise.toml holds no ${headers[0]} table`,);
  /**
   The text after the header, cut at the next task table.
   */
  const rest = written.slice(start + header.length,);
  /**
   Where the next task table begins, which is the end of this task's block.
   */
  const next = rest.indexOf('\n[tasks.',);
  /**
   This task's own block.
   */
  const block = (next === (-1)) ? rest : rest.slice(
    0,
    next,
  );
  /**
   The task's `run` line, which this file writes as one basic string.
   */
  const runLine = block.split('\n',)
    .find(function isTheRunLine(line: string,): boolean {
      return line.startsWith('run = ',);
    },);
  if (runLine === undefined)
    throw new Error(`the ${task} task holds no run = line`,);
  return runLine.slice('run = '.length,);
}

/**
 Writes a `cargo` that answers `metadata` with the text it is given and says a build finished without writing anything.

 This is a stand-in for Cargo, written by hand for one case: no claim about Cargo's own behaviour rests on it. What it
 exists for is the step's own refusal, which needs a build that ends successfully with no program at the path.

 @param directory - the directory to write the stand-in in

 @param described - the `cargo metadata` answer to print back, captured from the real Cargo in the same case

 @returns the stand-in's path

 @example
 ```ts
 const standIn = await writeCargoThatWritesNoProgram({ directory: '/w', described: '{"packages":[]}' });
 ```
 */
async function writeCargoThatWritesNoProgram({
  directory,
  described,
}: {
  readonly directory: string;
  readonly described: string;
}): Promise<string> {
  await mkdir(
    directory,
    { recursive: true },
  );
  /**
   Where the stand-in keeps the answer it prints, beside itself.
   */
  const answerPath = join(
    directory,
    'metadata.json',
  );
  await writeFile(
    answerPath,
    described,
  );
  /**
   The stand-in's own path.
   */
  const path = join(
    directory,
    'cargo',
  );
  await writeFile(
    path,
    [
      '#!/bin/sh',
      `if [ "$1" = metadata ]; then cat '${answerPath}'; exit 0; fi`,
      'echo "    Finished dev profile target(s) in 0.00s" >&2',
      'exit 0',
      '',
    ].join('\n',),
    { mode: ownerOnlyMode },
  );
  return path;
}

/**
 One case per task of this package that hands a person, or a differential run, a program to start by path.

 @param declared - the task's name and the profile its program is built in

 @returns the case

 @example
 ```ts
 const cases = [{ task: 'native:build', profileDirectory: 'debug' }].map(buildsThroughTheStep);
 ```
 */
function buildsThroughTheStep(declared: {
  readonly task: string;
  readonly profileDirectory: string;
},) {
  return it({
    name: `the ${declared.task} task runs the step that leaves this crate's own program, and never a bare Cargo build`,
    fn: async () => {
      /**
       The words the task's `run` line holds.
       */
      const words = await taskRunWordsOf({ task: declared.task, });
      expect(words,).toEqual([
        'node',
        'bin/native-build-fresh.ts',
        ...(declared.profileDirectory === 'release' ? ['--release',] : []),
      ],);
    },
  },);
}

/**
 One case per task of this package that runs a proof with the program it builds first.

 @param declared - the task's name and the proof its list runs after the build

 @returns the case

 @example
 ```ts
 const cases = [{ task: 'test:service-manager', proof: 'bin/service-manager-proof.ts' }].map(startsWithTheStep);
 ```
 */
function startsWithTheStep(declared: {
  readonly task: string;
  readonly proof: string;
},) {
  return it({
    name: `the ${declared.task} task builds the program its proof starts through the step, and keeps its proof`,
    fn: async () => {
      /**
       The list of steps the task's `run` line holds.
       */
      const stepsLine = await taskRunLineOf({ task: declared.task, });
      /**
       The steps the line holds, each one string.
       */
      const steps: unknown = JSON.parse(stepsLine,);
      expect(Array.isArray(steps,),).toBe(true,);
      if (!Array.isArray(steps,)) return;
      // A proof of this package never starts a program another checkout compiled: its build is the step, and no step of
      //  the list is a bare Cargo build.
      expect(steps,).toContain('node bin/native-build-fresh.ts',);
      expect(steps,).toContain(`node ${declared.proof}`,);
      expect(steps.filter(function isABareBuild(step: unknown,): boolean {
        return ((typeof step) === 'string') && step.includes('cargo build',);
      },),).toEqual([],);
    },
  },);
}

//endregion Fixtures

await describe({
  name: 'the build this package\'s tasks run',
  // Cargo's own package cache and every case's fixture are shared by the cases of this file, and a case that waits on
  //  another's build measures the wait rather than the step.
  concurrency: 1,
  children: [
    //region The word this step takes

    it({
      name: 'builds the unoptimised profile when the command line names nothing',
      fn: async () => {
        expect(profileOfWords({ words: [], }),).toBe('dev',);
      },
    },),
    it({
      name: 'builds the optimised profile when the command line names --release',
      fn: async () => {
        expect(profileOfWords({ words: ['--release',], }),).toBe('release',);
      },
    },),
    it({
      name: 'refuses a word it does not know, and names the one it takes',
      fn: async () => {
        /**
         What was thrown.
         */
        const caught = await orNothing(async () => await Promise.resolve(profileOfWords({ words: ['--bins',], })),);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('--release',);
      },
    },),

    //endregion The word this step takes

    //region What Cargo answers about its own directories

    it({
      name: 'reads the workspace root, the target directory and the members out of Cargo\'s own answer',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         A crate of a case's own, whose answer stands for the workspace this step reads.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment,
        },);
        /**
         What `cargo metadata` printed, which is the producer's own text and not a stand-in.
         */
        const described = await runCommand({
          command: 'cargo',
          args: [
            'metadata',
            '--locked',
            '--offline',
            '--no-deps',
            '--format-version',
            '1',
          ],
          capture: true,
          cwd: crate,
          env: environment,
          deadlineMilliseconds: cargoDeadlineMilliseconds,
        },);
        /**
         What this step reads out of it.
         */
        const workspace = workspaceOf(described.stdout,);
        expect(workspace.workspaceRoot,).toBe(crate,);
        expect(workspace.targetDirectory,).toBe(join(crate, 'target',),);
        expect(memberOf({
          workspace,
          packageDirectory: crate,
        },),).toBe(probeName,);
      },
    },),
    it({
      name: 'reads an answer that names no build directory, so a Cargo that predates one reads the same',
      fn: async () => {
        /**
         An answer of the shape Cargo writes, without the field a newer Cargo adds.
         */
        const workspace = workspaceOf(JSON.stringify({
          workspace_root: '/w',
          target_directory: '/w/target',
          packages: [
            {
              name: 'probe',
              manifest_path: '/w/Cargo.toml',
            },
          ],
        },),);
        expect(workspace.buildDirectory,).toBeUndefined();
        expect(workspace.members,).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses an answer that is not one object, naming what it could not say',
      fn: async () => {
        /**
         What was thrown, for each answer that is no workspace.
         */
        const refusals = [
          'null',
          '[]',
          '{}',
          '{"workspace_root":"/w","target_directory":"/w/target"}',
        ].map(function refuses(answer: string,): unknown {
          try {
            workspaceOf(answer,);
            return undefined;
          }
          catch (caught) {
            return caught;
          }
        },);
        for (const caught of refusals) {
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain('cargo metadata',);
        }
      },
    },),
    it({
      name: 'refuses a workspace that holds no member of this directory, naming the manifest it looked for',
      fn: async () => {
        /**
         A workspace of one member, whose manifest is another directory's.
         */
        const workspace = workspaceOf(JSON.stringify({
          workspace_root: '/w',
          target_directory: '/w/target',
          packages: [
            {
              name: 'probe',
              manifest_path: '/w/Cargo.toml',
            },
          ],
        },),);
        /**
         What was thrown.
         */
        const caught = await orNothing(async () => await Promise.resolve(memberOf({
          workspace,
          packageDirectory: '/elsewhere',
        },)),);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('/elsewhere/Cargo.toml',);
      },
    },),

    //endregion What Cargo answers about its own directories

    //region Cargo's own rule, and the state a worktree can bring

    it({
      name: 'a bare cargo build leaves the program of the state it calls fresh, and says Finished without compiling',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         The crate whose state is newer than its sources.
         */
        const crate = join(scratch.path, 'crate',);
        await plantABuildStateNewerThanTheSources({
          crate,
          profileDirectory: 'debug',
          environment,
        },);
        /**
         What the bare build said, whose own word this case asserts on.
         */
        const built = await runCommand({
          command: 'cargo',
          args: [
            'build',
            '--locked',
            '--offline',
            '--bins',
          ],
          capture: true,
          cwd: crate,
          env: environment,
          deadlineMilliseconds: cargoDeadlineMilliseconds,
        },);
        expect(built.stderr,).toContain('Finished',);
        expect(await printedBy({ program: artifactOf({
          crate,
          profileDirectory: 'debug',
        }), }),).toBe(anEarlierBuild,);
      },
    },),

    //endregion Cargo's own rule, and the state a worktree can bring

    //region What this step leaves at the path

    ...[
      {
        profileDirectory: 'debug',
      },
      {
        profileDirectory: 'release',
      },
    ].map(function leavesTheseSources(planted: { readonly profileDirectory: string; },): ReturnType<typeof it> {
      return it({
        name: `leaves the program of these sources in the ${planted.profileDirectory} directory even when the build state there was written after they were`,
        fn: async () => {
          await using scratch = await scratchDirectory();
          /**
           The environment Cargo runs with.
           */
          const environment = cargoEnvironment();
          /**
           The crate whose state is newer than its sources.
           */
          const crate = join(scratch.path, 'crate',);
          await plantABuildStateNewerThanTheSources({
            crate,
            profileDirectory: planted.profileDirectory,
            environment,
          },);
          /**
           What the step came to.
           */
          const built = await builtThroughTheStep({
            crate,
            profileDirectory: planted.profileDirectory,
            environment,
          },);
          expect(built.artifactPath,).toBe(artifactOf({
            crate,
            profileDirectory: planted.profileDirectory,
          }),);
          expect(await printedBy({ program: built.artifactPath, }),).toBe(theseSources,);
        },
      },);
    },),
    it({
      name: 'leaves this crate\'s own program at the path when nothing was built there before',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         A crate no build has touched.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment,
        },);
        /**
         What the step came to.
         */
        const built = await builtThroughTheStep({
          crate,
          profileDirectory: 'debug',
          environment,
        },);
        expect(await printedBy({ program: built.artifactPath, }),).toBe(theseSources,);
      },
    },),
    it({
      name: 'builds the release profile into its own directory when it is asked for',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         A crate no build has touched.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment,
        },);
        /**
         What the step came to.
         */
        const built = await builtThroughTheStep({
          crate,
          profileDirectory: 'release',
          environment,
        },);
        expect(built.artifactPath,).toBe(artifactOf({
          crate,
          profileDirectory: 'release',
        }),);
        expect(await printedBy({ program: built.artifactPath, }),).toBe(theseSources,);
      },
    },),

    //endregion What this step leaves at the path

    //region What this step refuses

    it({
      name: 'refuses a target directory Cargo resolves elsewhere, naming the path this package\'s tasks name and the directory Cargo used',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         A crate this case builds through a target directory it moves itself.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment: cargoEnvironment(),
        },);
        /**
         Where this case tells Cargo to put the program instead, which is not the path the task names.
         */
        const moved = join(scratch.path, 'moved-target',);
        /**
         What was thrown.
         */
        const caught = await orNothing(async () => await builtThroughTheStep({
          crate,
          profileDirectory: 'debug',
          environment: {
            ...cargoEnvironment(),
            CARGO_TARGET_DIR: moved,
          },
        }),);
        expect(caught,).toBeInstanceOf(NativeBuildFreshError,);
        expect((caught as Error).message,).toContain(join(crate, 'target',),);
        expect((caught as Error).message,).toContain(moved,);
        expect((caught as Error).message,).toContain('CARGO_TARGET_DIR',);
      },
    },),
    it({
      name: 'refuses a build that ended successfully with no program at the path, naming the path and Cargo\'s directories',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         The crate whose real Cargo answer this case's stand-in repeats.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment,
        },);
        /**
         What the real Cargo says about that crate, which the stand-in prints back.
         */
        const described = await runCommand({
          command: 'cargo',
          args: [
            'metadata',
            '--locked',
            '--offline',
            '--no-deps',
            '--format-version',
            '1',
          ],
          capture: true,
          cwd: crate,
          env: environment,
          deadlineMilliseconds: cargoDeadlineMilliseconds,
        },);
        /**
         A `cargo` that answers every question and writes no program, which is a stand-in for Cargo and is no claim
         about what Cargo does.
         */
        const standIn = await writeCargoThatWritesNoProgram({
          directory: join(scratch.path, 'stand-in',),
          described: described.stdout,
        },);
        /**
         What was thrown.
         */
        const caught = await orNothing(async () => await buildFresh({
          packageDirectory: crate,
          cargoProgram: standIn,
          binName: probeName,
          profile: 'dev',
          environment,
        }),);
        expect(caught,).toBeInstanceOf(NativeBuildFreshError,);
        expect((caught as Error).message,).toContain(artifactOf({
          crate,
          profileDirectory: 'debug',
        }),);
        expect((caught as Error).message,).toContain(join(crate, 'target',),);
      },
    },),
    it({
      name: 'refuses a build Cargo failed, names the command, and leaves no earlier program at the path',
      fn: async () => {
        await using scratch = await scratchDirectory();
        /**
         The environment Cargo runs with.
         */
        const environment = cargoEnvironment();
        /**
         A crate whose sources a case breaks after one program of its own stands at the path.
         */
        const crate = join(scratch.path, 'crate',);
        await writeCrate({
          directory: crate,
          word: theseSources,
          environment,
        },);
        /**
         What the step came to before the sources were broken.
         */
        const built = await builtThroughTheStep({
          crate,
          profileDirectory: 'debug',
          environment,
        },);
        await writeFile(
          join(crate, 'src/main.rs',),
          'fn main() {\n    let = ;\n}\n',
        );
        /**
         What was thrown.
         */
        const caught = await orNothing(async () => await builtThroughTheStep({
          crate,
          profileDirectory: 'debug',
          environment,
        }),);
        expect(caught,).toBeInstanceOf(Error,);
        // Cargo's own words reach the person's terminal as it compiles, and this is the step's line about them.
        expect((caught as Error).message,).toContain('cargo build',);
        expect((caught as Error).message,).toContain('failed',);
        /**
         What stands at the path now, which is no program this build compiled.
         */
        const standing = await orNothing(async () => await stat(built.artifactPath,),);
        expect(standing,).toBeInstanceOf(Error,);
      },
    },),

    //endregion What this step refuses

    //region What the tasks of this package declare

    ...[
      {
        task: 'native:build',
        profileDirectory: 'debug',
      },
      {
        task: 'native:build:release',
        profileDirectory: 'release',
      },
      {
        task: 'build',
        profileDirectory: 'release',
      },
    ].map(buildsThroughTheStep,),
    ...[
      {
        task: 'test:service-manager',
        proof: 'bin/service-manager-proof.ts',
      },
      {
        task: 'test:service-manager:install',
        proof: 'bin/service-manager-install-proof.ts',
      },
    ].map(startsWithTheStep,),

    //endregion What the tasks of this package declare
  ],
},);
