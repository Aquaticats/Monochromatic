/**
 Gives a unit test file of a package that sets `"emptyHomeForTests": true` in
 its `package.json` an empty home, its own XDG folders and temporary folder,
 and no session bus, before the rest of the file loads.

 @module
 */

import { TEST_FILE_PROCESS_VARIABLE, } from './mark-the-process-of-a-test-file.ts';

/**
 Permissions of the fresh folder and its subfolders.
 */
const PRIVATE_MODE = 0o700;

/**
 How often the exit hook tries again to remove a folder a late writer fills.
 */
const REMOVAL_RETRIES = 10;

/**
 Milliseconds each further removal try waits longer than the one before it.
 */
const REMOVAL_RETRY_MS = 100;

/**
 Real home before isolation.
 */
const ORIGINAL_HOME = {
  path: '',
};

/**
 Real runtime folder before isolation, empty when nothing named one.
 */
const ORIGINAL_RUNTIME = {
  path: '',
};

/**
 Where a folder in the real home stands for a test that names it as a need.

 @param relativePath - folder path relative to the real home

 @returns absolute path of that folder in the real home

 @example
 ```ts
 const toolFolder = realHomePath('.cache/chromapm-bin');
 ```
 */
export function realHomePath(relativePath: string,): string {
  /**
   Live environment of this process.
   */
  const { env, } = process;
  /**
   Real home of this process before isolation, or the current home.
   */
  const recorded = (ORIGINAL_HOME.path === '' ? undefined : ORIGINAL_HOME.path)
    ?? env.HOME
    ?? env.USERPROFILE;
  if (recorded === undefined)
    throw new Error('realHomePath needs a home directory',);
  return `${recorded}/${relativePath}`;
}

/**
 Where the real runtime folder of the person stands, for a test that has to reach their service manager or another
 program of their session. Set `XDG_RUNTIME_DIR` to it in that test.

 @returns the folder this process was started with, or systemd's own place for it when nothing named one

 @example
 ```ts
 process.env.XDG_RUNTIME_DIR = realRuntimeDirectory();
 ```
 */
export function realRuntimeDirectory(): string {
  /**
   What named the folder before isolation, or what names it now in a file without isolation.
   */
  const recorded = ORIGINAL_HOME.path === ''
    ? process.env
      .XDG_RUNTIME_DIR
      ?? ''
    : ORIGINAL_RUNTIME.path;
  if (recorded !== '')
    return recorded;
  /**
   Account this process runs as.
   */
  const { uid, } = process.getBuiltinModule('node:os',)
    .userInfo();
  return `/run/user/${String(uid,)}`;
}

/**
 Whether the nearest manifest above a test file opts its package in.

 @param script - test file the process was started on

 @returns true when the nearest `package.json` sets the field to true
 */
function packageOptedIn(script: string,): boolean {
  /**
   Node file system module.
   */
  const fs = process.getBuiltinModule('node:fs',);
  /**
   Node path module.
   */
  const path = process.getBuiltinModule('node:path',);
  for (
    let folder = path.dirname(path.resolve(script,),);
    ;
    folder = path.dirname(folder,)
  ) {
    /**
     Manifest of this folder.
     */
    const manifest = path.join(
      folder,
      'package.json',
    );
    /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: the package manifest is read before the test file's later imports evaluate; see DECISION.sync-scratch-root-and-native-then.md. */
    /**
     Whether this folder holds a manifest.
     */
    const exists = fs.existsSync(manifest,);
    /* oxlint-enable no-restricted-syntax/no-sync */
    if (exists) {
      /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: the package manifest is read before the test file's later imports evaluate; see DECISION.sync-scratch-root-and-native-then.md. */
      /**
       Raw manifest bytes.
       */
      const bytes = fs.readFileSync(manifest,);
      /* oxlint-enable no-restricted-syntax/no-sync */
      /**
       Parsed manifest value.
       */
      const parsed: unknown = JSON.parse(bytes.toString(),);
      return ((typeof parsed) === 'object')
        && (parsed !== null)
        && ('emptyHomeForTests' in parsed)
        && (parsed.emptyHomeForTests === true);
    }
    /**
     Folder above this one.
     */
    const parent = path.dirname(folder,);
    if (parent === folder)
      return false;
  }
}

/**
 Isolates this test file's environment when its package opted in.

 @example
 ```ts
 isolateTestFileEnvironment();
 ```
 */
export function isolateTestFileEnvironment(): void {
  if (((typeof process) === 'undefined')
    || ((typeof process.getBuiltinModule) !== 'function')) {
    return;
  }
  /**
   Live environment the test file and its children read.
   */
  const { env, } = process;
  if ((env === undefined) || (env[TEST_FILE_PROCESS_VARIABLE] !== undefined))
    return;
  /**
   Test file the process was started on.
   */
  const [, script,] = process.argv;
  if ((script === undefined) || (!script.endsWith('.unit.test.ts',)))
    return;
  if (!packageOptedIn(script,))
    return;
  /**
   Node file system module.
   */
  const fs = process.getBuiltinModule('node:fs',);
  /**
   Node operating-system module.
   */
  const os = process.getBuiltinModule('node:os',);
  /**
   Home the process had before isolation.
   */
  const realHome = env.HOME
    ?? env.USERPROFILE
    ?? os.homedir();
  ORIGINAL_HOME.path = realHome;
  ORIGINAL_RUNTIME.path = env.XDG_RUNTIME_DIR ?? '';
  /**
   Folder under the real home where fresh test folders live.
   */
  const parent = `${realHome}/temp/agent`;
  /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: the test file's environment must exist before its later imports evaluate, and the exit hook has no asynchronous turn; see DECISION.sync-scratch-root-and-native-then.md. */
  fs.mkdirSync(
    parent,
    {
      mode: PRIVATE_MODE,
      recursive: true,
    },
  );
  /**
   Fresh folder that holds this file's whole environment.
   */
  const root = fs.mkdtempSync(`${parent}/`,);
  /* oxlint-enable no-restricted-syntax/no-sync */
  /**
   XDG and temporary folders inside the fresh folder.
   */
  const paths = {
    agent: `${root}/temp/agent`,
    cache: `${root}/cache`,
    config: `${root}/config`,
    data: `${root}/data`,
    run: `${root}/run`,
    state: `${root}/state`,
    temp: `${root}/tmp`,
  };
  /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: the test file's environment must exist before its later imports evaluate; see DECISION.sync-scratch-root-and-native-then.md. */
  for (const directory of Object.values(paths,)) {
    fs.mkdirSync(
      directory,
      {
        mode: PRIVATE_MODE,
        recursive: true,
      },
    );
  }
  /* oxlint-enable no-restricted-syntax/no-sync */
  env.HOME = root;
  env.MONOCHROMATIC_TEST_SCRATCH = `${root}/scratch`;
  env.TMPDIR = paths.temp;
  env.XDG_CACHE_HOME = paths.cache;
  env.XDG_CONFIG_HOME = paths.config;
  env.XDG_DATA_HOME = paths.data;
  env.XDG_RUNTIME_DIR = paths.run;
  env.XDG_STATE_HOME = paths.state;
  // Cargo and rustup find the toolchain and the fetched crates in two folders of the home.
  // They hold tools of the machine and nothing of the person, so every test keeps them, as the Rust crate monochromatic-empty-home does.
  env.CARGO_HOME ??= `${realHome}/.cargo`;
  env.RUSTUP_HOME ??= `${realHome}/.rustup`;
  delete env.DBUS_SESSION_BUS_ADDRESS;
  process.once(
    'exit',
    function removeFreshFolder(): void {
      /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous boundary: Node's exit event cannot drain an asynchronous removal; see DECISION.sync-scratch-root-and-native-then.md. */
      fs.rmSync(
        root,
        {
          force: true,
          maxRetries: REMOVAL_RETRIES,
          recursive: true,
          retryDelay: REMOVAL_RETRY_MS,
        },
      );
    },
  );
}
