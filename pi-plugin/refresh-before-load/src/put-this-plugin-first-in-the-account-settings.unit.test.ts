/**
 Tests the Pants install target a person runs to put this plugin first in the account's Pi settings.

 Every case uses one disposable home with its own settings file, so the real account settings are neither read nor written.
 The target itself is run, not the entry script directly: a task that ran in the Pants sandbox compared the sandbox's path with the
 settings entry and refused the checkout path the account settings name.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 The plugin's source folder, from which the checkout and the plugin folder are located.
 */
const SOURCE_FOLDER = resolve(import.meta.dirname,);

/**
 The plugin's folder, which is the path the settings entry has to name.
 */
const PLUGIN_FOLDER = resolve(SOURCE_FOLDER, '..',);

/**
 The checkout that holds this package, which is the folder the task runs in.
 */
const THE_CHECKOUT = resolve(PLUGIN_FOLDER, '..', '..', '..',);

/**
 The Pants target that installs this plugin first.
 */
const INSTALL_TARGET = '//package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings';

/**
 The words that run the install target through Pants without the daemon.
 */
const PANTS_WORDS = [
  '--no-pantsd',
  'export-codegen',
  INSTALL_TARGET,
] as const;

/**
 Another extension entry in the fixture settings, standing for a plugin listed before or after this one.
 */
const ANOTHER_PLUGIN = '/fixture/homedir/Monochromatic/package/pi-plugin/rate-limit-fallback';

/**
 The indentation the settings writer and the fixture both write with.
 */
const SETTINGS_INDENT = 2;

/**
 How long one run of the task through Pants may take.
 */
const RUN_TIMEOUT_MS = 120_000;

/**
 The status a process that ended without a status is answered with, which no successful run has.
 */
const NO_EXIT_STATUS = -1;

//endregion Constants

//region Fixtures

/**
 The disposable home every case of this file uses, created before the cases run.
 */
const FIXTURE_HOME = await mkdtemp(join(scratchRoot(), 'refresh-before-load-install-task-',),);

/**
 The settings folder inside the disposable home.
 */
const AGENT_DIR = join(FIXTURE_HOME, '.pi', 'agent',);

/**
 The settings file inside the disposable home.
 */
const SETTINGS_PATH = join(AGENT_DIR, 'settings.json',);

await mkdir(AGENT_DIR, { recursive: true, },);

/**
 What one run of the install target answered.
 */
type TaskAnswer = {
  /**
   The status the task exited with, or a sentinel when the process ended without one.
   */
  readonly status: number;

  /**
   What the task printed on standard output.
   */
  readonly stdout: string;

  /**
   What the task printed on standard error.
   */
  readonly stderr: string;
};

/**
 Writes one settings object into the disposable home in the layout the package writes.

 @param settings - the settings to write

 @example
 ```ts
 await writeSettings({ settings: { extensions: [PLUGIN_FOLDER], theme: 'dark' }, });
 ```
 */
async function writeSettings({
  settings,
}: {
  readonly settings: Readonly<Record<string, unknown>>;
},): Promise<void> {
  await writeFile(
    SETTINGS_PATH,
    `${JSON.stringify(settings, null, SETTINGS_INDENT,)}\n`,
    { encoding: 'utf8', },
  );
}

/**
 Runs the install target through Pants with the disposable home the task reads.

 @returns what the task exited with and printed

 @example
 ```ts
 const answer = await runTheInstallTask();
 ```
 */
async function runTheInstallTask(): Promise<TaskAnswer> {
  /**
   The Pants process, whose output is collected without a shell.
   */
  const child = spawn(
    'pants',
    [...PANTS_WORDS,],
    {
      cwd: THE_CHECKOUT,
      env: {
        ...process.env,
        HOME: FIXTURE_HOME,
        PI_CODING_AGENT_DIR: AGENT_DIR,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The chunks the task printed on standard output.
   */
  const stdoutChunks: string[] = [];
  /**
   The chunks the task printed on standard error.
   */
  const stderrChunks: string[] = [];
  /**
   The status the process exits with, resolved when it ends.
   */
  const exit = Promise.withResolvers<number>();
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on('data', function appendStdout(chunk: string,): void {
    stdoutChunks.push(chunk,);
  },);
  child.stderr.on('data', function appendStderr(chunk: string,): void {
    stderrChunks.push(chunk,);
  },);
  child.once('exit', function resolveExit(code,): void {
    exit.resolve((typeof code) === 'number' ? code : NO_EXIT_STATUS,);
  },);
  return {
    status: await exit.promise,
    stdout: stdoutChunks.join('',),
    stderr: stderrChunks.join('',),
  };
}

/**
 Reads the settings file of the disposable home as an object.

 @returns the settings the file holds

 @example
 ```ts
 const settings = await readSettings();
 ```
 */
async function readSettings(): Promise<Readonly<Record<string, unknown>>> {
  return JSON.parse(
    await readFile(SETTINGS_PATH, { encoding: 'utf8', },),
  ) as Readonly<Record<string, unknown>>;
}

//endregion Fixtures

//region The cases

/**
 One state of the settings file and what the install target leaves there.
 */
type InstallCase = {
  /**
   The case's name in the suite.
   */
  readonly name: string;

  /**
   What the disposable settings file holds before the task runs.
   */
  readonly before: Readonly<Record<string, unknown>>;

  /**
   What the settings file has to hold after the task runs.
   */
  readonly after: Readonly<Record<string, unknown>>;

  /**
   Whether the file must be byte for byte what it was before the task ran.
   */
  readonly unchanged: boolean;
};

/**
 The states the install target has to handle, with unrelated settings carried through each one.
 */
const INSTALL_CASES: readonly InstallCase[] = [
  {
    name: 'adds the checkout plugin first when the settings name no copy of it',
    before: {
      defaultProvider: 'fixture-provider',
      extensions: [ANOTHER_PLUGIN,],
      theme: 'dark',
    },
    after: {
      defaultProvider: 'fixture-provider',
      extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,],
      theme: 'dark',
    },
    unchanged: false,
  },
  {
    name: 'moves the checkout plugin first when another extension is listed before it',
    before: {
      extensions: [ANOTHER_PLUGIN, PLUGIN_FOLDER,],
      nested: { keep: true, },
      theme: 'light',
    },
    after: {
      extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,],
      nested: { keep: true, },
      theme: 'light',
    },
    unchanged: false,
  },
  {
    name: 'leaves the settings untouched and exits zero when the checkout plugin is already first',
    before: {
      defaultProvider: 'fixture-provider',
      extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,],
      theme: 'dark',
    },
    after: {
      defaultProvider: 'fixture-provider',
      extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,],
      theme: 'dark',
    },
    unchanged: true,
  },
];

//endregion The cases

await describe({
  name: 'put-this-plugin-first-in-the-account-settings',
  concurrency: 1,
  children: INSTALL_CASES.map(function mapInstallCase(installCase: InstallCase,) {
    return it({
      name: installCase.name,
      timeout: RUN_TIMEOUT_MS,
      fn: async function runOneCase() {
        await writeSettings({ settings: installCase.before, },);
        /**
         The settings text before the task runs.
         */
        const beforeText = await readFile(SETTINGS_PATH, { encoding: 'utf8', },);

        /**
         What the task answered.
         */
        const answer = await runTheInstallTask();
        if (answer.status !== 0) {
          throw new Error([
            `the install target exited ${String(answer.status,)}`,
            'stdout:',
            answer.stdout,
            'stderr:',
            answer.stderr,
          ].join('\n',),);
        }

        expect(answer.status,).toBe(0,);
        expect(await readSettings(),).toEqual(installCase.after,);
        if (installCase.unchanged) {
          expect(await readFile(SETTINGS_PATH, { encoding: 'utf8', },),).toBe(beforeText,);
        }
      },
    },);
  },),
},);
