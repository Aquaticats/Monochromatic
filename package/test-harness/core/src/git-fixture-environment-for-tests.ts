/**
 The environment a fixture's `git` runs with: the standing Git, no session place of this account, and a runtime directory
 of the fixture's own where the fixture has one to name.

 On this machine the `git` on a run's own `PATH` is the wrapper, which hands a commit to the commit service of the
 checkout it runs in and has this account's user manager start one for that checkout, and which points the shared program
 link at itself as it does. Measured 2026-11-27 (issue 6620): a run of `package/git-policy/cli`'s TypeScript unit tests
 committed in four fixture checkouts through the wrapper, the manager started four
 `monochromatic-git-policy-cli@<instance>` services for them, and the link named another release afterwards.

 A released wrapper cannot be kept on that `PATH` and still make a fixture's commits: with no bus address and a runtime
 directory of a fixture it refuses the commit outright ("This computer cannot start the commit service on demand, so this
 commit was not made", measured 2026-11-27 with release `0.6.1-alpha.44`), because the service is the only writer of a
 commit. So a fixture that commits starts the standing Git, which reads neither session place, and it is given neither of
 them either: a wrapper that found its way back onto a fixture's `PATH` would then have no route to this account's
 manager, and would refuse the commit in the open instead of handing it to a service.

 `environmentACheckChildIsGiven` is the same answer for the child of a check rather than of a `git` command: the home, the
 four `XDG_` folders and the `TMPDIR` of a folder of the check's own, and no session place of this account. It is one
 function here because this file is the one place that answers what a fixture's child is given; the folders it names are
 made by `package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts`.

 Import it by its own subpath, `@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts`. It is not re-exported
 from `index.ts`, because the platform-neutral build must load in browsers, where `node:path` does not exist.

 `package/git-policy/cli/bin/fixture-git-environment-for-tests.ts` re-exports this module, so that package's fixtures and
 every other package's tests read one definition of what the environment must hold.
 */
import {
  dirname,
  join,
} from 'node:path';

/**
 The standing Git, by its own path rather than as a word a search order is asked for.

 A fixture names this and never `'git'`: a search order is what a wrapper install changes, and this repository puts its
 wrapper first on the run's `PATH` (`git --version` answers `<release>, shadowing git at /usr/bin/git`), so a fixture that
 looked its program up would run whatever a person's install put there and, where that is the wrapper, would hand a
 throwaway checkout's commit to a service of this account's manager.
 */
export const standingGitProgram = '/usr/bin/git';

/**
 The directories a fixture's `git` is found in when the fixture names none: the standing Git, and never a folder that
 holds this repository's wrapper.

 These are the programs Git itself starts, since the program is named by `standingGitProgram` and no lookup of the
 fixture's own names a directory this repository installs into.
 */
export const standingGitSearchPath = '/usr/bin:/bin';

/**
 The two variables that name this session's runtime directory and its session-bus address, which no fixture child
 inherits.

 They are the two facts a commit's route to its service is chosen from
 (`package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`),
 and an inherited pair names this account's manager whatever `HOME` or `TMPDIR` a fixture hands its child.
 */
export const sessionPlaceNames: readonly string[] = [
  'DBUS_SESSION_BUS_ADDRESS',
  'XDG_RUNTIME_DIR',
];

/**
 The part of this process's environment a fixture child may inherit: everything but the two places that name this session.

 A fixture hands a child this and never `process.env`, because a child handed the whole environment is handed this
 account's bus address and its runtime directory along with it.

 @returns this process's variables without `DBUS_SESSION_BUS_ADDRESS` or `XDG_RUNTIME_DIR`

 @example
 ```ts
 environmentAFixtureChildMayInherit();
 ```
 */
export function environmentAFixtureChildMayInherit(): NodeJS.ProcessEnv {
  /**
   The variables a fixture child may inherit, gathered as they are read.
   */
  const kept: NodeJS.ProcessEnv = {};
  for (const name of Object.keys(process.env))
    if (!sessionPlaceNames.includes(name))
      kept[name] = process.env[name];
  return kept;
}

/**
 The environment a fixture's child is given when the fixture is a check of a guest driver: the home and the four `XDG_`
 folders of the check's own, and the check's own `TMPDIR`, with no session place of this account among them.

 A check that starts a guest driver hands it this rather than this process's own environment, because a local `mvm create`
 makes a machine's folder and the folder its share is mounted from under `homedir()`
 (`package/mvm/cli/src/create.ts`, `mkdir(vmDir)` and `mkdir(sharedDir)`), so a driver handed the account's home makes the
 account's store (issue 6716). The four `XDG_` folders are here as well as the home because a program keeps its cache, its
 settings and its sockets under them, and a check that names only a home still lets those reach the account's.

 The folders are made by the caller, which is the one place that decides where a check may write
 (`package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts`); this function only names them.

 @param folder - the folder holding every other one, which is the whole of what a child may write to

 @param home - the folder the child is given as `HOME`

 @param runtime - the folder the child is given as `XDG_RUNTIME_DIR`, which must belong to the account alone

 @param temporary - the folder the child is given as `TMPDIR`

 @returns the variables of the child, with no session place of this account among them

 @example
 ```ts
 environmentACheckChildIsGiven({ folder: '/a/check', home: '/a/check/home', runtime: '/a/check/runtime', temporary: '/a/check/tmp' });
 ```
 */
export function environmentACheckChildIsGiven({
  folder,
  home,
  runtime,
  temporary,
}: {
  readonly folder: string;
  readonly home: string;
  readonly runtime: string;
  readonly temporary: string;
},): NodeJS.ProcessEnv {
  return {
    ...environmentAFixtureChildMayInherit(),
    // Set to absent on purpose, so a spawner that merges this over `process.env` still leaves the account's bus out.
    DBUS_SESSION_BUS_ADDRESS: undefined,
    HOME: home,
    TMPDIR: temporary,
    TMP: temporary,
    XDG_CACHE_HOME: join(
      folder,
      'cache',
    ),
    XDG_CONFIG_HOME: join(
      folder,
      'config',
    ),
    XDG_DATA_HOME: join(
      folder,
      'data',
    ),
    XDG_RUNTIME_DIR: runtime,
    XDG_STATE_HOME: join(
      folder,
      'state',
    ),
  };
}

/**
 The environment one git command of a fixture runs with.

 A caller that names no runtime directory gives its child none at all, which is the stricter of the two: nothing under a
 runtime directory can be reached, so no service socket and no program link of this account is either.

 The session place names are present with an undefined value rather than left out, so a spawner that merges this over
 `process.env` (`nano-spawn`) still removes the account's two places instead of restoring them. Node's child process
 leaves an undefined variable out of the child's environment.

 @param runtimeDirectory - the fixture's own runtime directory, which the fixture makes; absent when the fixture names none

 @param leadingSearchDirectories - directories to look in before the standing Git's, such as a stand-in program's own

 @returns the variables of the child, with no session place of this account among them

 @example
 ```ts
 fixtureGitEnvironment({ runtimeDirectory: join(fixture, 'runtime') });
 ```
 */
export function fixtureGitEnvironment({
  runtimeDirectory,
  leadingSearchDirectories = [],
}: {
  readonly runtimeDirectory?: string;
  readonly leadingSearchDirectories?: readonly string[];
} = {}): NodeJS.ProcessEnv {
  return {
    ...environmentAFixtureChildMayInherit(),
    // The running Node's own folder is on the path because a stand-in program is a Node program, and the run's own path
    // may name a Node that is not the system's.
    PATH: [
      ...leadingSearchDirectories,
      dirname(process.execPath),
      standingGitSearchPath,
    ].join(':'),
    // No user configuration decides what a fixture's commit does, so a fixture never reads this machine's settings.
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    DBUS_SESSION_BUS_ADDRESS: undefined,
    XDG_RUNTIME_DIR: runtimeDirectory,
  };
}
