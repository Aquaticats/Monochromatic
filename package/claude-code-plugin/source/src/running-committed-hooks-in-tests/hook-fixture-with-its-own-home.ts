/**
 The folders and the environment one test gives the hooks it starts.

 A hook process gets nothing of the account that runs the test:
 an environment built from nothing, with a `HOME`, a temporary folder and a work folder made for that one test.

 @module
 */

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  chmod,
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { ReadonlyDeep, } from 'type-fest';

/**
 Mode of a program a test writes: everyone may read and run it, its owner may also write it.
 */
const EXECUTABLE_MODE = 0o755;

//region Fixture -- folders and environment

/**
 What one test gives the hooks it starts, removed when the test's scope ends.
 */
export type HookFixture = AsyncDisposable & {
  /**
   `HOME` of the hook process.
   */
  readonly home: string;

  /**
   Folder the hook process works in, which events name as their `cwd`.
   */
  readonly workFolder: string;

  /**
   First folder of the hook process's `PATH`, holding `node` and whatever stand-in programs a test adds.
   */
  readonly programsFolder: string;

  /**
   Whole environment of a hook process, apart from what Claude Code adds for a plugin.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 Makes the folders and the environment one test gives its hooks.

 The bundle's `#!/usr/bin/env node` line finds the Node that runs the test, through a link in the programs folder.
 Only the system's own program folders follow it on `PATH`,
 so a hook finds no program this account installed.

 @returns the fixture, which removes its folders when disposed

 @example
 ```ts
 await using fixture = await makeHookFixture();
 ```
 */
export async function makeHookFixture(): Promise<HookFixture> {
  /**
   Folder that holds everything of this fixture, under the harness's scratch root.
   */
  const root = await usingTempDirectory({ prefix: 'claude-committed-hook-', },);
  /**
   `HOME` of the hook process.
   */
  const home = join(
    root.path,
    'home',
  );
  /**
   Folder the hook works in.
   */
  const workFolder = join(
    root.path,
    'work',
  );
  /**
   Folder of programs first on `PATH`.
   */
  const programsFolder = join(
    root.path,
    'programs',
  );
  /**
   Temporary folder of the hook process.
   */
  const temporaryFolder = join(
    root.path,
    'temporary',
  );
  await Promise.all(
    [
      home,
      workFolder,
      programsFolder,
      temporaryFolder,
    ]
      .map(async function make(folder,): Promise<void> {
        await mkdir(folder,);
      },),
  );
  await symlink(
    process.execPath,
    join(
      programsFolder,
      'node',
    ),
  );
  return {
    home,
    workFolder,
    programsFolder,
    environment: {
      HOME: home,
      PATH: `${programsFolder}:/usr/bin:/bin`,
      SHELL: '/bin/sh',
      TMPDIR: temporaryFolder,
    },
    [Symbol.asyncDispose]: async function removeFixture(): Promise<void> {
      await root[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes a program a hook can start by path or find on its `PATH`:
 a stand-in for a program the plugin starts, or the hook that does nothing which time is compared with.

 @param fixture - fixture whose programs folder takes the file

 @param name - file name of the program

 @param source - whole text of the program, its `#!` line included

 @returns path of the written program

 @example
 ```ts
 await writeFixtureProgram({ fixture, name: 'file-enforcer', source: '#!/bin/sh\nexit 0\n', });
 ```
 */
export async function writeFixtureProgram(
  {
    fixture,
    name,
    source,
  }: {
    readonly fixture: ReadonlyDeep<HookFixture>;
    readonly name: string;
    readonly source: string;
  },
): Promise<string> {
  /**
   Where the program goes.
   */
  const path = join(
    fixture.programsFolder,
    name,
  );
  await writeFile(
    path,
    source,
  );
  await chmod(
    path,
    EXECUTABLE_MODE,
  );
  return path;
}

//endregion Fixture

//region Events -- what every hook input carries

/**
 The fields every hook input carries, for one fixture's work folder.

 The events these tests build are stand-ins written by hand to the input shapes of
 `@monochromatic-dev/claude-code-plugin-hook-type`, not captures of a session.

 @param fixture - fixture whose work folder the event names

 @returns the common fields, which a test spreads into its event

 @example
 ```ts
 const event = { ...commonEventFields(fixture,), hook_event_name: 'UserPromptSubmit', prompt: 'hello', } as const;
 ```
 */
export function commonEventFields(fixture: ReadonlyDeep<HookFixture>,): {
  readonly session_id: string;
  readonly transcript_path: string;
  readonly cwd: string;
  readonly permission_mode: 'default';
} {
  return {
    session_id: 'fixture-session',
    transcript_path: join(
      fixture.workFolder,
      'transcript.jsonl',
    ),
    cwd: fixture.workFolder,
    permission_mode: 'default',
  };
}

//endregion Events
