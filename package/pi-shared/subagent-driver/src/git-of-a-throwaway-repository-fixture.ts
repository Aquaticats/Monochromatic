/**
 Git for the throwaway repository of a test in this package: the standing Git with the shared fixture environment, answering the way
 the package's own runner answers, and a folder that owns its own home, its own short runtime directory and every commit service a
 wrapper command in it started.

 The package's own runner adds to the environment it inherits, so a repository asked through it is handed this account's session
 and reaches the account's commit service. This one starts from the shared fixture environment, which leaves the session out.

 A fixture whose child runs the wrapper needs more than that: the wrapper starts its service in `XDG_RUNTIME_DIR` and writes the
 journal under `HOME`, so both are the fixture's own, the runtime directory is short enough for a socket path, and the service is
 asked to leave through the wrapper's own `service stop` before the folders are removed (`package/git-policy/cli`,
 `management_service_stop.rs`).

 @module
 */

import { execFile, } from 'node:child_process';
import type { Dirent, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  realpath,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  type CommandOutput,
  outputOfACommandThatThrew,
} from '../dist/final/node/index.mjs';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The variables git is asked with, so a fixture never waits for a prompt.
 */
const GIT_ENVIRONMENT: Readonly<Record<string, string>> = {
  GIT_ASKPASS: '',
  GIT_TERMINAL_PROMPT: '0',
};

/**
 The folders the search for a fixture's repositories does not enter: a Git directory belongs to the worktree that has it, and
 this package's fixtures never put a repository inside a dependency folder.
 */
const SKIPPED_FOLDER_NAMES: ReadonlySet<string> = new Set<string>([
  '.git',
  'node_modules',
]);

/**
 The command a wrapper runs to ask one worktree's commit service to leave, with `service stop` in the words as
 `management_service_stop.rs` names it.
 */
const SERVICE_STOP_WORDS: readonly string[] = [
  'monochromatic-git-policy-cli',
  'service',
  'stop',
];

/**
 One program run with a fixture's environment, answering the way the package's own runner answers a failure.
 */
async function runProgram({
  program,
  words,
  folder,
  environment,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment: NodeJS.ProcessEnv;
}): Promise<CommandOutput> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(
      program,
      [...words,],
      {
        cwd: folder,
        env: environment,
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    return outputOfACommandThatThrew(caught,);
  }
}

/**
 The Git runner a test hands the package: the standing Git with the shared fixture environment, answering every failure as a
 command that ended, so no throwaway repository reaches this account's commit service.

 @param words - git's own words

 @param folder - the folder git is asked from

 @param environment - variables set on top of the fixture's, such as `GIT_DIR`

 @returns what git printed and how it ended

 @example
 ```ts
 const made = await fixtureGit({ words: ['init', '-q', '-b', 'main',], folder: checkout, },);
 ```
 */
export async function fixtureGit({
  words,
  folder,
  environment = {},
}: {
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<CommandOutput> {
  return await runProgram({
    program: standingGitProgram,
    words,
    folder,
    environment: {
      ...fixtureGitEnvironment(),
      ...GIT_ENVIRONMENT,
      ...environment,
    },
  },);
}

/**
 What one Git question of a fixture asks: its words, the folder, and any variable on top of the fixture's own.
 */
export type FixtureGitRequest = {
  /**
   Git's own words.
   */
  readonly words: readonly string[];

  /**
   The folder git is asked from.
   */
  readonly folder: string;

  /**
   Variables set on top of the fixture's, such as `GIT_DIR`.
   */
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 A folder a test may make throwaway repositories in, with a home, a short runtime directory and a disposer that ends every commit
 service the wrapper started in it before removing the folders.
 */
export type ThrowawayGitFolder = {
  /**
   The folder every repository of the test lies in, whose symbolic links are resolved.
   */
  readonly path: string;

  /**
   The home folder the fixture's children are given, which holds the commit service's journal when a wrapper command starts one.
   */
  readonly home: string;

  /**
   The runtime folder the fixture's children are given, short enough for a socket path, which holds the commit service's socket and
   its note.
   */
  readonly runtimeDirectory: string;

  /**
   The variables a child of the fixture is given: its own home and runtime directory, and no session bus address.
   */
  readonly environment: NodeJS.ProcessEnv;

  /**
   Asks the standing Git a question with the fixture's own home, runtime directory and no session bus address.
   */
  readonly git: (request: FixtureGitRequest) => Promise<CommandOutput>;

  /**
   Asks the `git` on this process's `PATH`, which on this machine is the wrapper, with the fixture's own home, runtime directory
   and no session bus address.
   */
  readonly wrapperGit: (request: FixtureGitRequest) => Promise<CommandOutput>;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reads the entries of a folder, answering none for a folder that is not there.

 @param folder - the folder to read

 @returns its entries, or none when it is gone

 @example
 ```ts
 const entries = await entriesOrNothingIn('/fixture/home');
 ```
 */
async function entriesOrNothingIn({ folder, }: { readonly folder: string },): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (caught) {
    /**
     The code the operating system answered with.
     */
    const code = (caught as { readonly code?: unknown }).code;
    if (code === 'ENOENT') {
      return [];
    }
    throw caught;
  }
}

/**
 Finds every folder under a fixture root that is a working tree or a bare repository, without following a symbolic link.

 @param root - the fixture's folder

 @returns the repository folders, in sorted order

 @example
 ```ts
 const repositories = await repositoryFoldersIn({ root: '/fixture' });
 ```
 */
async function repositoryFoldersIn({ root, }: { readonly root: string },): Promise<readonly string[]> {
  /**
   The folders still to read, which this walks in one flat loop rather than recursively.
   */
  const pending: string[] = [root,];
  /**
   Every repository folder found so far.
   */
  const found: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each folder read decides which folders are read next, so the walk is one flat loop rather than a recursion */
  while (pending.length > 0) {
    /**
     The next folder to read.
     */
    const folder = pending.pop();
    if (folder === undefined) {
      break;
    }
    /**
     What the folder holds.
     */
    const entries = await entriesOrNothingIn({ folder, },);
    /**
     The names of its entries, which say whether it is a repository without running Git.
     */
    const names = new Set(entries.map(function nameOf(entry,) {
      return entry.name;
    },),);
    if (
      names.has('.git')
      || (names.has('HEAD') && names.has('objects') && names.has('refs'))
    ) {
      found.push(folder,);
    }
    for (const entry of entries) {
      if (entry.isDirectory() && (!SKIPPED_FOLDER_NAMES.has(entry.name))) {
        pending.push(join(
          folder,
          entry.name,
        ),);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  found.sort();
  return found;
}

/**
 Asks the wrapper to end the commit service of one repository folder, with the fixture's own home and runtime directory.

 @param request - the repository folder and the environment the service was started with

 @param request.folder - the repository folder the wrapper resolves the worktree from

 @param request.environment - the fixture's environment, with the wrapper's directory on `PATH`

 @throws Error when the wrapper refuses to stop a service, naming what it printed

 @example
 ```ts
 await stopCommitServiceOf({ folder: '/fixture/checkout', environment: fixture.environment, });
 ```
 */
async function stopCommitServiceOf({
  folder,
  environment,
}: {
  readonly folder: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<void> {
  try {
    await execFileAsync(
      'git',
      [...SERVICE_STOP_WORDS,],
      {
        cwd: folder,
        env: environment,
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
  }
  catch (caught) {
    /**
     What the wrapper printed when it refused, when the failure carries it.
     */
    const failure = caught as { readonly stderr?: unknown };
    throw new Error(
      `the wrapper could not stop the commit service of ${folder}: ${
        ((typeof failure.stderr) === 'string') ? failure.stderr : String(caught,)
      }`,
      { cause: caught, },
    );
  }
}

/**
 Makes one fixture folder of its own under the test harness's scratch root, with a home of its own, a short runtime directory
 under `${HOME}/temp/agent`, and a disposer that ends every commit service the wrapper started in it and removes both folders.

 The runtime directory is short because a unix socket's path holds about a hundred and eight bytes
 (`package/git-policy/cli`, `service_instance.rs`, `SOCKET_ADDRESS_BYTES`): a runtime directory under the test scratch root is
 longer than that, so the service would bind an abstract name with no socket file and no note beside it.

 @param prefix - the prefix of the fixture folder's name, so a reader of the scratch root knows what made it

 @returns the folder, its environment, its Git runners and its disposer

 @example
 ```ts
 await using fixture = await makeThrowawayGitFolder({ prefix: 'pi-git-layout-', });
 ```
 */
export async function makeThrowawayGitFolder({
  prefix,
}: {
  readonly prefix: string;
}): Promise<ThrowawayGitFolder> {
  /**
   The folder every repository of the test lies in, with symbolic links resolved so Git's answers and this package's compare equal.
   */
  const path = await realpath(
    await mkdtemp(join(scratchRoot(), prefix,),),
  );
  /**
   The fixture's own home, which holds the commit service's journal when a wrapper command starts one.
   */
  const home = join(
    path,
    'home',
  );
  /**
   The folder every short runtime directory is made in, which rule `ATH` names as `${HOME}/temp/agent`.
   */
  const agentScratch = join(
    process.env.HOME ?? homedir(),
    'temp',
    'agent',
  );
  await mkdir(
    agentScratch,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The fixture's own runtime directory, short enough for a socket path under it.
   */
  const runtimeDirectory = await mkdtemp(join(
    agentScratch,
    's',
  ),);
  await chmod(runtimeDirectory, 0o700,);
  await mkdir(
    home,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The variables a child of the fixture is given: its own home and runtime directory, and no session bus address.
   */
  const environment: NodeJS.ProcessEnv = {
    ...fixtureGitEnvironment({ runtimeDirectory, },),
    ...GIT_ENVIRONMENT,
    HOME: home,
    DBUS_SESSION_BUS_ADDRESS: undefined,
  };
  /**
   What runs the wrapper's `service stop`: the same home and runtime directory, with this process's `PATH` so plain `git` is the
   wrapper the fixture's commits ran through.
   */
  const serviceEnvironment: NodeJS.ProcessEnv = {
    ...environment,
    PATH: process.env.PATH ?? '',
  };
  return {
    path,
    home,
    runtimeDirectory,
    environment,
    async git(request,) {
      return await fixtureGit({
        ...request,
        environment: {
          // The shared fixture runner takes texts only, while a Node environment may hold undefined values it omits when it
          // spawns a child; the values here are all texts except the bus address, which a spawner leaves out.
          ...(environment as Readonly<Record<string, string>>),
          ...request.environment,
        },
      },);
    },
    async wrapperGit(request,) {
      return await runProgram({
        program: 'git',
        words: request.words,
        folder: request.folder,
        environment: {
          ...environment,
          ...request.environment,
          PATH: process.env.PATH ?? '',
        },
      },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       What the fixture's runtime directory holds, which says whether a wrapper command wrote anything there.
       */
      const entries = await entriesOrNothingIn({ folder: runtimeDirectory, },);
      if (entries.length > 0) {
        /**
         Every repository of the fixture, whose commit service may still run.
         */
        const repositories = await repositoryFoldersIn({ root: path, },);
        /* oxlint-disable eslint/no-await-in-loop -- one repository's stop runs after the last, so no two stops race over one service's runtime directory */
        for (const folder of repositories) {
          await stopCommitServiceOf({
            folder,
            environment: serviceEnvironment,
          },);
        }
        /* oxlint-enable eslint/no-await-in-loop */
      }
      // The service goes first: it writes into the fixture's home, so a removal that ran beside a running service would leave the
      // home standing again. The removal retries for the reason `makeFolder` in the Git folders test did: a notice can land while
      // the tree goes.
      await rm(
        path,
        {
          recursive: true,
          force: true,
          maxRetries: 5,
          retryDelay: 200,
        },
      );
      await rm(
        runtimeDirectory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
