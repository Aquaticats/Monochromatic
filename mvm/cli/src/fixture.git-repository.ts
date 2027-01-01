/**
 One pushed Git checkout made once per test process and copied into each case's
 own folder, so a case pays file copies instead of eleven Git process starts.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 A promisified `execFile` typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Starts one program and answers with what it printed once it ended.
 */
const execute = promisifyExecFile(execFile,);

/**
 Commit every copied fixture holds.
 */
export const FIXTURE_COMMIT_MESSAGE = 'first';

/**
 HTTPS-shaped remote URL the fixture checkout configures, rewritten to its own
 bare repository.
 */
export const FIXTURE_REMOTE_URL = 'https://example.invalid/owner/repo.git';

/**
 The pushed commit of the process's shared fixture repository.
 */
type BaseRepository = {
  readonly commit: string;
  readonly root: string;
};

/**
 Shared fixture repositories, held by the key of the process's one template.
 */
const baseRepositories = new Map<string, Promise<BaseRepository>>();

/**
 Key under which the process's one shared fixture repository is held.
 */
const SHARED_REPOSITORY_KEY = 'shared';

/**
 Runs one Git command in the shared fixture repository.

 @param env - environment that reads no configuration of this computer

 @param words - words after `git`

 @returns what the command printed
 */
async function gitIn({
  env,
  words,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly words: readonly string[];
},): Promise<string> {
  /**
   What Git printed.
   */
  const { stdout, } = await execute(
    standingGitProgram,
    [...words,],
    { env, },
  );
  return stdout;
}

/**
 Creates the one pushed checkout a test process copies for its cases.

 @returns its folder and pushed commit hash
 */
async function makeBaseRepository(): Promise<BaseRepository> {
  /**
   Folder holding the bare remote and the checkout.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-git-repository-template-',
  ),);
  /**
   Repository the commit is pushed to.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Checkout the commit is made in.
   */
  const work = join(
    root,
    'work',
  );
  /**
   Environment in which Git reads no configuration of this computer.
   */
  const env: Readonly<Record<string, string>> = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: root,
  };
  /**
   HTTPS-shaped remote URL rewritten to the copied bare repository.
   */
  const remote = FIXTURE_REMOTE_URL;
  for (const words of [
    [
      'init',
      '--bare',
      '--quiet',
      bare,
    ],
    [
      '-C',
      bare,
      'config',
      'uploadpack.allowFilter',
      'true',
    ],
    [
      'init',
      '--quiet',
      '--initial-branch=main',
      work,
    ],
    [
      '-C',
      work,
      'config',
      'user.email',
      'test@example.invalid',
    ],
    [
      '-C',
      work,
      'config',
      'user.name',
      'Test',
    ],
    [
      '-C',
      work,
      'remote',
      'add',
      'origin',
      remote,
    ],
    [
      '-C',
      work,
      'config',
      `url.${bare}.insteadOf`,
      remote,
    ],
  ] as const) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command builds on the one before it
    await gitIn({
      env,
      words,
    },);
  }
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  for (const words of [
    [
      '-C',
      work,
      'add',
      'file.txt',
    ],
    [
      '-C',
      work,
      'commit',
      '--quiet',
      '--message',
      FIXTURE_COMMIT_MESSAGE,
      '--',
      'file.txt',
    ],
    [
      '-C',
      work,
      'push',
      '--quiet',
      'origin',
      'main',
    ],
  ] as const) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command builds on the one before it
    await gitIn({
      env,
      words,
    },);
  }
  /**
   The pushed commit hash, with the line end Git prints removed.
   */
  const commit = (await gitIn({
    env,
    words: [
      '-C',
      work,
      'rev-parse',
      'HEAD',
    ],
  },)).trim();
  return {
    commit,
    root,
  };
}

/**
 The process's shared fixture repository, made when first asked for.

 @returns its folder and pushed commit hash
 */
async function baseRepository(): Promise<BaseRepository> {
  /**
   Promise of the shared repository this process started making, when one was asked for.
   */
  const existing = baseRepositories.get(SHARED_REPOSITORY_KEY,);
  if (existing !== undefined)
    return await existing;
  /**
   Promise of the shared repository this call starts making.
   */
  const created = makeBaseRepository();
  baseRepositories.set(
    SHARED_REPOSITORY_KEY,
    created,
  );
  return await created;
}

/**
 Copies the shared pushed repository into one case's folder, rewriting the
 checkout's remote replacement to that folder's bare repository.

 @param root - folder that receives `bare.git` and `work`

 @returns the pushed commit hash and the checkout and bare remote paths

 @example
 ```ts
 const { work, } = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), });
 ```
 */
export async function copyGitRepository({
  root,
}: {
  readonly root: string;
},): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly work: string;
}> {
  /**
   Shared template repository.
   */
  const base = await baseRepository();
  /**
   Bare remote the copied checkout pushes to.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Copied checkout.
   */
  const work = join(
    root,
    'work',
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  await cp(
    join(
      base.root,
      'bare.git',
    ),
    bare,
    { recursive: true, },
  );
  await cp(
    join(
      base.root,
      'work',
    ),
    work,
    { recursive: true, },
  );
  /**
   Path of the copied checkout's Git configuration.
   */
  const configPath = join(
    work,
    '.git',
    'config',
  );
  /**
   The copied configuration, whose remote replacement points at the template.
   */
  const config = await readFile(
    configPath,
    'utf8',
  );
  await writeFile(
    configPath,
    config.replaceAll(
      base.root,
      root,
    ),
  );
  return {
    bare,
    commit: base.commit,
    work,
  };
}
