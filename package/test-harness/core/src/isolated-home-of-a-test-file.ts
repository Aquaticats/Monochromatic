/**
 Gives a unit test file of a package that sets `"emptyHomeForTests": true` in
 its `package.json` an empty home, its own XDG folders and temporary folder,
 and no session bus, before the rest of the file loads.

 `index.ts` calls it as the entry loads, before it marks the process as a test
 file and before the test file's later imports evaluate. A child process of a
 test file inherits the mark and skips this, so only the file's own process
 creates a fresh folder. The folder sits under the real home's `temp/agent`,
 where daily clean-up takes it if the process is killed before its exit hook
 removes it.

 @module
 */

import { TEST_FILE_PROCESS_VARIABLE, } from './mark-the-process-of-a-test-file.ts';

/**
 Manifest field by which a package takes part in empty-home isolation.
 */
const SETTING = 'emptyHomeForTests';

/**
 Ending of a unit test file's name, so child scripts and other files keep their
 inherited environment.
 */
const TEST_FILE_ENDING = '.unit.test.ts';

/**
 Beginning of the fresh folder's name under the real home's `temp/agent`.
 */
const FRESH_FOLDER_PREFIX = 'test-';

/**
 Permissions of the fresh folder and its subfolders: its owner alone reaches them.
 */
const PRIVATE_MODE = 0o700;

/**
 How often the exit hook tries again to remove a folder a late writer still fills.
 */
const REMOVAL_RETRIES = 10;

/**
 Milliseconds each further removal try waits longer than the one before it.
 */
const REMOVAL_RETRY_MS = 100;

/**
 Whether the nearest manifest above a test file opts its package in.

 @param fs - Node file system module
 @param path - Node path module
 @param script - test file the process was started on

 @returns true when the nearest `package.json` sets the field to true
 */
function packageOptedIn({
  fs,
  path,
  script,
}: {
  readonly fs: typeof import('node:fs');
  readonly path: typeof import('node:path');
  readonly script: string;
},): boolean {
  let folder = path.dirname(path.resolve(script,),);
  for (;;) {
    const manifest = path.join(folder, 'package.json',);
    if (fs.existsSync(manifest,)) {
      const parsed: unknown = JSON.parse(fs.readFileSync(manifest, 'utf8',),);
      return (typeof parsed === 'object')
        && (parsed !== null)
        && (SETTING in parsed)
        && (parsed[SETTING] === true);
    }
    const parent = path.dirname(folder,);
    if (parent === folder)
      return false;
    folder = parent;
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
  if (((typeof process) === 'undefined') || ((typeof process.getBuiltinModule) !== 'function'))
    return;
  const { env, } = process;
  if ((env === undefined) || (env[TEST_FILE_PROCESS_VARIABLE] !== undefined))
    return;
  const script = process.argv[1];
  if ((script === undefined) || (!script.endsWith(TEST_FILE_ENDING,)))
    return;
  const fs = process.getBuiltinModule('node:fs',);
  const path = process.getBuiltinModule('node:path',);
  const os = process.getBuiltinModule('node:os',);
  if (!packageOptedIn({
    fs,
    path,
    script,
  },)) return;
  const realHome = env.HOME ?? env.USERPROFILE ?? os.homedir();
  const parent = path.join(
    realHome,
    'temp',
    'agent',
  );
  fs.mkdirSync(parent, {
    mode: PRIVATE_MODE,
    recursive: true,
  },);
  const root = fs.mkdtempSync(path.join(parent, FRESH_FOLDER_PREFIX,),);
  const home = path.join(root, 'home',);
  const folders = {
    cache: path.join(root, 'cache',),
    config: path.join(root, 'config',),
    data: path.join(root, 'data',),
    run: path.join(root, 'run',),
    state: path.join(root, 'state',),
    temp: path.join(root, 'tmp',),
  };
  for (const directory of [
    path.join(home, 'temp', 'agent',),
    ...Object.values(folders,),
  ]) {
    fs.mkdirSync(directory, {
      mode: PRIVATE_MODE,
      recursive: true,
    },);
  }
  Object.assign(env, {
    HOME: home,
    MONOCHROMATIC_TEST_SCRATCH: path.join(root, 'scratch',),
    TEMP: folders.temp,
    TMP: folders.temp,
    TMPDIR: folders.temp,
    XDG_CACHE_HOME: folders.cache,
    XDG_CONFIG_HOME: folders.config,
    XDG_DATA_HOME: folders.data,
    XDG_RUNTIME_DIR: folders.run,
    XDG_STATE_HOME: folders.state,
  },);
  delete env.DBUS_SESSION_BUS_ADDRESS;
  process.once('exit', function removeFreshFolder(): void {
    fs.rmSync(root, {
      force: true,
      maxRetries: REMOVAL_RETRIES,
      recursive: true,
      retryDelay: REMOVAL_RETRY_MS,
    },);
  },);
}
