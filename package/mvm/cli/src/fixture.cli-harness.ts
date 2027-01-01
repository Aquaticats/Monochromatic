/**
 Test helpers that run the built `mvm` executable against stand-in host tools.

 Each helper works in a fresh temporary directory, so tests using them touch
 neither the real home directory nor real VMs and can run side by side.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { pathToFileURL, } from 'node:url';

import spawn, { SubprocessError, } from 'nano-spawn';

import {
  SESSION_DAEMON_UNIT,
  userCacheHome,
} from '../dist/final/node/index.mjs';
import { writeFixturePriceLists, } from './backend/price-lists/fixture.price-lists.ts';
import {
  SYSTEMD_RUN_CALLS_FILE,
  SYSTEMD_RUN_OUTCOMES_FILE,
  type SystemdRunOutcome,
  systemdRunBody,
} from './fixture.fake-systemd-run.ts';
import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  fixtureSocketListing,
  fixtureUnitProperties,
  listenForFixtureGuest,
} from './fixture.session-listener.ts';
import {
  STAND_IN_PAUSE_PRELUDE,
  standInPauseEnvironment,
} from './fixture.stand-in-pause.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Paths

/**
 Built `mvm` executable under test.
 */
export const CLI_PATH: string = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'cli.mjs',
);

/**
 Variable naming another program the tests start as `mvm`: the Rust one while it takes
 over, or anything else that answers the same command lines.
 */
export const MVM_PROGRAM_UNDER_TEST_ENV = 'MVM_PROGRAM_UNDER_TEST';

/**
 Program a test starts as `mvm`, and the words that come before the command line.
 */
export type MvmUnderTest = {
  readonly program: string;
  readonly words: readonly string[];
};

/**
 Reads which program the tests start as `mvm`.

 @param named - value of {@link MVM_PROGRAM_UNDER_TEST_ENV}, or nothing when it is not set

 @returns the named program by itself, or this Node with the built `mvm`

 @example
 ```ts
 mvmUnderTest({ named: '/work/target/debug/mvm' }); // { program: '/work/target/debug/mvm', words: [] }
 ```
 */
export function mvmUnderTest({ named = '', }: { readonly named?: string; },): MvmUnderTest {
  return (named === '')
    ? {
      program: process.execPath,
      words: [CLI_PATH,],
    }
    : {
      program: named,
      words: [],
    };
}

/**
 Program every test of this package starts as `mvm`.
 */
export const MVM_UNDER_TEST: MvmUnderTest = mvmUnderTest({
  named: process.env[MVM_PROGRAM_UNDER_TEST_ENV] ?? '',
},);

/**
 Node processes one started `mvm` is by itself: one for the built program, none for a named program that needs no Node.
 */
export const NODE_PROCESSES_OF_MVM_ITSELF: number = (MVM_UNDER_TEST.program === process.execPath) ? 1 : 0;

/**
 Source of the stand-in `virsh`.
 */
export const FAKE_VIRSH_PATH: string = join(
  import.meta.dirname,
  'fixture.fake-virsh.ts',
);

/**
 Node's compiled-code cache shared by the built command and the stand-ins a test
 starts. Each start compiles the same TypeScript modules again without it.
 */
export const NODE_COMPILE_CACHE_DIR: string = join(
  scratchRoot(),
  '.node-compile-cache',
);

/**
 Variable naming the file a child's every Node process appends one line to, so a
 test can count the processes started.
 */
export const STARTED_PROCESS_FILE_ENV = 'MVM_TEST_STARTED_PROCESS_FILE';

//endregion Paths

//region A bus nobody listens on

/**
 Session bus address that leads nowhere. A case's child inherits this process's
 environment, and the notification library finds the person's own bus by itself
 when it is given no address, so a child that could post a desktop notification
 gets this one and reaches nobody's screen.
 */
export const UNREACHABLE_BUS_ADDRESS = 'unix:path=/nonexistent/mvm-test-bus';

//endregion A bus nobody listens on

//region Sandbox

/**
 How often the removal of a sandbox is tried again while something in it is still
 written. Node waits longer before each try, so these reach half a minute, far
 beyond the second or two a background worker needs for its last file.
 */
const SANDBOX_REMOVAL_RETRIES = 10;

/**
 Milliseconds each further try of a sandbox's removal waits longer than the one
 before it.
 */
const SANDBOX_REMOVAL_RETRY_MS = 500;

/**
 Arguments of every fake virsh invocation so far, oldest first.
 */
export type SandboxCalls = readonly (readonly string[])[];

/**
 One test's private world: a home directory, a directory for stand-in
 executables, and the fake virsh's state directory.
 */
export type Sandbox = AsyncDisposable & {
  /**
   Directory for stand-in executables; the only entry of the child's `PATH` unless a test adds more.
   */
  readonly bin: string;
  /**
   Arguments of every fake virsh invocation so far, oldest first.
   */
  readonly calls: () => Promise<SandboxCalls>;
  /**
   Home directory handed to the child, so mvm's data directory is disposable.
   */
  readonly home: string;
  /**
   State directory of the fake virsh; holds `scenario.json`, `state.json` and `calls.jsonl`.
   */
  readonly state: string;
  /**
   Directory mvm keeps VM data in, inside the disposable home.
   */
  readonly vms: string;
};

/**
 Writes a stand-in executable into the sandbox's `bin` directory.
 The file starts with a line naming this Node executable, so it runs without `env` or `node` on `PATH`.

 @param body - JavaScript the executable runs

 @param name - File name, the command name tests invoke

 @param sandbox - Sandbox receiving the executable

 @example
 ```ts
 await writeExecutable({ body: 'process.exitCode = 3;', name: 'qemu-img', sandbox });
 ```
 */
export async function writeExecutable({
  body,
  name,
  sandbox,
}: {
  readonly body: string;
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Path of the new executable.
   */
  const path = join(
    sandbox.bin,
    name,
  );
  await writeFile(
    path,
    `#!${process.execPath}\n${STAND_IN_PAUSE_PRELUDE}\n${body}\n`,
  );
  await chmod(
    path,
    0o700,
  );
}

/**
 Keep the socket beside a disposable home when that home already contains
 the process's cache. Nesting a second test root can exceed Unix socket limits.

 @param parent - original test scratch directory

 @param scenario - answers for the fake virsh

 @returns isolated host tools and state
 */
async function sandboxUnder({
  parent,
  scenario,
}: {
  readonly parent: string;
  readonly scenario: Readonly<Record<string, unknown>>;
},): Promise<Sandbox> {
  /**
   Root of everything this sandbox creates.
   */
  const root = await mkdtemp(join(
    parent,
    'mvm-cli-test-',
  ),);
  /**
   Directory for stand-in executables.
   */
  const bin = join(
    root,
    'bin',
  );
  /**
   Disposable home directory.
   */
  const home = join(
    root,
    'home',
  );
  /**
   State directory of the fake virsh.
   */
  const state = join(
    root,
    'virsh-state',
  );
  /**
   mvm's VM directory inside the disposable home.
   */
  const vms = join(
    home,
    '.local',
    'share',
    'mvm',
    'vms',
  );
  await Promise.all([
    mkdir(bin,),
    mkdir(
      vms,
      { recursive: true, },
    ),
    mkdir(state,),
    mkdir(
      join(
        home,
        '.fake-podman',
      ),
      { recursive: true, },
    ),
    writeFixturePriceLists({ dir: join(
      home,
      '.cache',
      'mvm',
      'price-lists',
    ), },),
  ],);
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify(scenario,),
  );
  /**
   Listener closed with the rest of the sandbox.
   */
  const listener = await listenForFixtureGuest(home,);
  /**
   All state shared by this test's stand-in commands.
   */
  const sandbox: Sandbox = {
    bin,
    async calls(): Promise<SandboxCalls> {
      /**
       Call log written by the fake virsh, one JSON array per line.
       */
      const log = await readFile(
        join(
          state,
          'calls.jsonl',
        ),
        'utf8',
      );
      return log
        .split('\n',)
        .filter(function isCall(line,) {
          return line !== '';
        },)
        .map(function parseCall(line,): readonly string[] {
          /**
           One logged invocation, typed as unknown until its elements are checked.
           */
          const parsed: unknown = JSON.parse(line,);
          return Array.isArray(parsed,)
            ? parsed.filter(function isText(element: unknown,): element is string {
              return (typeof element) === 'string';
            },)
            : [];
        },);
    },
    home,
    state,
    vms,
    async [Symbol.asyncDispose](): Promise<void> {
      await listener[Symbol.asyncDispose]();
      // A background worker of the mvm command a case ran may still write its last file here, so the removal is
      // tried again until the folder stays empty.
      await rm(
        root,
        {
          force: true,
          maxRetries: SANDBOX_REMOVAL_RETRIES,
          recursive: true,
          retryDelay: SANDBOX_REMOVAL_RETRY_MS,
        },
      );
    },
  };
  await Promise.all([
    writeExecutable({
      body: fixtureSocketListing,
      name: 'ss',
      sandbox,
    },),
    writeExecutable({
      body: fixtureUnitProperties,
      name: 'systemctl',
      sandbox,
    },),
  ],);
  return sandbox;
}

/**
 Creates a sandbox and writes the fake virsh's scenario into it.

 @param scenario - What the fake virsh is asked to do; see `fixture.fake-virsh.ts`

 @returns Sandbox removed when its scope ends

 @example
 ```ts
 await using sandbox = await createSandbox({ domains: [{ name: 'mvm-dev', state: 'running' }] });
 ```
 */
export async function createSandbox(
  scenario: Readonly<Record<string, unknown>>,
): Promise<Sandbox> {
  return await sandboxUnder({
    parent: scratchRoot(),
    scenario,
  },);
}

/**
 Give a template test running in this process the same listener and manager as a CLI test.
 The test keeps its own home, disk and fake virsh state.

 @param home - home created directly under the original scratch directory

 @returns disposable tools and listener for this test process

 @example
 ```ts
 await using host = await templateSession(home,);
 ```
 */
export async function templateSession(home: string,): Promise<Sandbox> {
  /**
   Session tools isolated from the caller's actual user manager.
   */
  const tools = await sandboxUnder({
    parent: dirname(home,),
    scenario: {},
  },);
  /**
   This process runs a template bake directly from the built library.
   */
  const { env, } = process;
  env.NODE_COMPILE_CACHE = NODE_COMPILE_CACHE_DIR;
  env.XDG_RUNTIME_DIR = tools.home;
  env.PATH = [
    tools.bin,
    env.PATH,
  ].join(delimiter,);
  return tools;
}

/**
 Environment that points mvm at the fake virsh through its command variable.

 @param sandbox - Sandbox whose state directory the fake uses

 @returns Variables to pass to the child

 @example
 ```ts
 await runCli({ args: ['list'], env: fakeVirshEnv(sandbox), sandbox });
 ```
 */
export function fakeVirshEnv(sandbox: Sandbox,): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_VIRSH_DIR: sandbox.state,
    XDG_RUNTIME_DIR: sandbox.home,
    MVM_VIRSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      FAKE_VIRSH_PATH,
    ],),
  };
}

/**
 Installs a stand-in `flatpak` that knows one application and runs its `virsh` as the fake virsh.
 Every invocation is appended to `flatpak-calls.jsonl` in the fake virsh's state directory.

 @param sandbox - Sandbox receiving the executable

 @example
 ```ts
 await installFakeFlatpak(sandbox);
 ```
 */
export async function installFakeFlatpak(sandbox: Sandbox,): Promise<void> {
  await writeExecutable({
    body: [
      'const { appendFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      `appendFileSync(${
        JSON.stringify(join(
          sandbox.state,
          'flatpak-calls.jsonl',
        ),)
      }, JSON.stringify(args) + '\\n');`,
      'if (args[0] === \'info\') {',
      '  process.exitCode = args.at(-1) === \'org.virt_manager.virt-manager\' ? 0 : 1;',
      '}',
      'else if (args[0] === \'run\' && args[1] === \'--command=virsh\' && args[2] === \'org.virt_manager.virt-manager\') {',
      `  process.env.MVM_FAKE_VIRSH_DIR = ${JSON.stringify(sandbox.state,)};`,
      '  process.argv = [process.argv[0], process.argv[1], ...args.slice(3)];',
      `  import(${JSON.stringify(pathToFileURL(FAKE_VIRSH_PATH,)
        .href,)});`,
      '}',
      'else {',
      String.raw`  process.stderr.write('fake flatpak: unsupported invocation\n');`,
      '  process.exitCode = 1;',
      '}',
    ].join('\n',),
    name: 'flatpak',
    sandbox,
  },);
}

/**
 Installs a stand-in `systemd-run` that starts nothing: it records its arguments
 and leaves the marker that makes the fake virsh answer as a started session
 daemon unit would.

 @param sandbox - Sandbox receiving the executable

 @param outcomes - Answers the stand-in gives its first starts, in order; the
 default start succeeds unless the unit marker already exists

 @example
 ```ts
 await installFakeSystemdRun({ outcomes: ['refused', 'accepted'], sandbox });
 ```
 */
export async function installFakeSystemdRun({
  outcomes = [],
  sandbox,
}: {
  readonly outcomes?: readonly SystemdRunOutcome[];
  readonly sandbox: Sandbox;
},): Promise<void> {
  if (outcomes.length > 0) {
    await writeFile(
      join(
        sandbox.state,
        SYSTEMD_RUN_OUTCOMES_FILE,
      ),
      JSON.stringify(outcomes,),
    );
  }
  await writeExecutable({
    body: systemdRunBody({ sessionDaemonUnit: SESSION_DAEMON_UNIT, },),
    name: 'systemd-run',
    sandbox,
  },);
}

/**
 One invocation of the stand-in `systemd-run`.
 */
export type SystemdRunCall = {
  /**
   Whether the stand-in claimed the unit name; false when systemd's "already loaded" answer was given.
   */
  readonly accepted: boolean;
  /**
   Arguments after the executable name.
   */
  readonly args: readonly string[];
};

/**
 Reads the invocations of the stand-in `systemd-run`, oldest first.

 @param sandbox - Sandbox whose stand-in recorded them

 @returns One entry per invocation; empty when the stand-in never ran

 @example
 ```ts
 const starts = await systemdRunCalls(sandbox);
 ```
 */
export async function systemdRunCalls(sandbox: Sandbox,): Promise<readonly SystemdRunCall[]> {
  if (!(await readdir(sandbox.state,)).includes(SYSTEMD_RUN_CALLS_FILE,))
    return [];

  /**
   The stand-in's log, one JSON object per line.
   */
  const log = await readFile(
    join(
      sandbox.state,
      SYSTEMD_RUN_CALLS_FILE,
    ),
    'utf8',
  );
  return log
    .split('\n',)
    .filter(function isCall(line,) {
      return line !== '';
    },)
    .map(function parseCall(line,): SystemdRunCall {
      /**
       One logged invocation, typed as unknown until its fields are checked.
       */
      const parsed: unknown = JSON.parse(line,);
      if (((typeof parsed) !== 'object')
        || (parsed === null)
        || (!('args' in parsed)))
        throw new Error(`the stand-in systemd-run wrote a line this harness cannot read: ${line}`,);

      /**
       Logged arguments; anything that is not text is dropped.
       */
      const args = Array.isArray(parsed.args,)
        ? parsed.args
          .filter(function isText(argument: unknown,): argument is string {
            return (typeof argument) === 'string';
          },)
        : [];
      return {
        accepted: ('accepted' in parsed) && (parsed.accepted === true),
        args,
      };
    },);
}

//endregion Sandbox

//region Running the CLI

/**
 The backend every run this harness starts names: the local one, whose stand-in tools the
 sandbox prepares.
 
 `mvm` refuses a command that names no backend, and a command that names none here would be
 refused rather than driven, so the harness names it for every run instead of leaving the word
 to fifty call sites. A case about an unnamed backend passes its own words.
 */
export const LOCAL_BACKEND_WORDS: readonly string[] = [
  '--backend',
  'libvirt',
];

/**
 What one run of the built `mvm` produced.
 */
export type CliResult = {
  readonly exitCode: number;
  readonly stderr: string;
  readonly stdout: string;
};

/**
 Builds a child environment whose mvm folders all sit inside a sandbox home,
 refusing an override that moves one outside.

 @param env - variables a case adds; HOME or XDG values here must stay inside the home

 @param home - sandbox's disposable home

 @returns the home and XDG defaults with `env` applied on top

 @throws Error naming the first mvm folder an override moves outside the home

 @example
 ```ts
 const env = checkedSandboxEnvironment({ env: { MVM_VIRSH_COMMAND: '' }, home: sandbox.home });
 ```
 */
export function checkedSandboxEnvironment({
  env = {},
  home,
}: {
  readonly env?: Readonly<Record<string, string>>;
  readonly home: string;
},): Readonly<Record<string, string>> {
  /**
   Variables the child receives, its home and XDG folders inside the sandbox's
   disposable home unless the case names its own, and no way to the person's
   session bus unless the case names one.
   */
  const childEnv: Readonly<Record<string, string>> = {
    DBUS_SESSION_BUS_ADDRESS: UNREACHABLE_BUS_ADDRESS,
    HOME: home,
    NODE_COMPILE_CACHE: NODE_COMPILE_CACHE_DIR,
    XDG_CACHE_HOME: join(
      home,
      '.cache',
    ),
    XDG_CONFIG_HOME: join(
      home,
      '.config',
    ),
    XDG_DATA_HOME: join(
      home,
      '.local',
      'share',
    ),
    XDG_RUNTIME_DIR: home,
    XDG_STATE_HOME: join(
      home,
      '.local',
      'state',
    ),
    ...standInPauseEnvironment(),
    ...env,
  };
  /**
   Home the child's mvm computes its data folder under.
   */
  const childHome = childEnv.HOME ?? home;
  /**
   Cache home the child's mvm computes its images folder under.
   */
  const childCacheHome = userCacheHome({
    home: childHome,
    xdgCacheHome: childEnv.XDG_CACHE_HOME ?? '',
  },);
  assertMvmFoldersInsideHome({
    home,
    mvmFolders: {
      CACHE_DIR: join(
        childCacheHome,
        'mvm',
      ),
      IMAGES_DIR: join(
        childCacheHome,
        'mvm',
        'images',
      ),
      VMS_DIR: join(
        childHome,
        '.local',
        'share',
        'mvm',
        'vms',
      ),
    },
  },);
  return childEnv;
}

/**
 Variables one CLI child receives, its home and XDG folders all inside the sandbox
 unless the case names its own.

 @param env - extra variables the case names

 @param sandbox - sandbox supplying the home directory and PATH

 @returns the child environment

 @example
 ```ts
 const env = cliEnvironment({ env: gcloudEnv({ state }), sandbox });
 ```
 */
export function cliEnvironment({
  env = {},
  sandbox,
}: {
  readonly env?: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},): Readonly<Record<string, string>> {
  return {
    MVM_DEV_TOOLS_LOCK_ROOT: sandbox.home,
    MVM_FAKE_PODMAN_DIR: join(
      sandbox.home,
      '.fake-podman',
    ),
    MVM_QEMU_IMG_COMMAND: '',
    MVM_PODMAN_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      join(
        import.meta.dirname,
        'fixture.fake-podman.ts',
      ),
    ],),
    MVM_VIRSH_COMMAND: '',
    PATH: sandbox.bin,
    ...checkedSandboxEnvironment({
      env,
      home: sandbox.home,
    },),
  };
}

/**
 Runs the built `mvm` with a private home and a `PATH` holding only the sandbox's stand-ins.

 @param args - Arguments after `mvm`

 @param backendWords - Words that name the backend, prepended to `args`; empty text names none

 @param env - Extra variables for the child, such as the fake virsh's

 @param cwd - Folder the child runs in

 @param sandbox - Sandbox supplying the home directory and `PATH`

 @returns Exit status and both output streams

 @example
 ```ts
 const result = await runCli({ args: ['list'], sandbox });
 const refused = await runCli({ args: ['list'], backendWords: [], sandbox });
 ```
 */
export async function runCli({
  args,
  backendWords = LOCAL_BACKEND_WORDS,
  env = {},
  cwd,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly backendWords?: readonly string[];
  readonly env?: Readonly<Record<string, string>>;
  readonly cwd?: string;
  readonly sandbox: Sandbox;
},): Promise<CliResult> {
  /**
   Variables the child receives, its home and XDG folders all inside the sandbox's disposable home.
   */
  const childEnv = cliEnvironment({
    env,
    sandbox,
  },);
  try {
    /**
     Completed run with exit status 0.
     */
    const result = await finishedInTime({
      running: spawn(
        MVM_UNDER_TEST.program,
        [
          ...MVM_UNDER_TEST.words,
          ...backendWords,
          ...args,
        ],
        {
          ...(cwd === undefined ? {} : { cwd, }),
          env: childEnv,
        },
      ),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;

    return {
      exitCode: error.exitCode ?? 1,
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

//endregion Running the CLI
