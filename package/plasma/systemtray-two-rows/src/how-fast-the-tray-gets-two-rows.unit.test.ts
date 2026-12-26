/**
 How long the helper takes from a hidden QML session starting with a panel and
 System Tray until the tray has two rows, against the same session without the
 helper, and that the helper does no more work while the panel stands still.

 The session runs the real `plasmoid/contents/ui/main.qml` in a hidden offscreen
 Qt QML runtime, with stand-in Plasma QML modules and a stand-in panel layout.
 Every HOME, temp and XDG folder belongs to a disposable fixture, so the owner's
 desktop, panel, configuration and widget folder are never touched.

 @module
 */

import { chmod, mkdir } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  timeAProgramRun,
  type TimedProgramRun,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';

//region Constants

/**
 Path of the Qt 6 QML runtime installed by the `qml-qt6` Ubuntu package.
 */
const QML_PROGRAM = '/usr/lib/qt6/bin/qml';

/**
 QML fixture that builds the stand-in panel and loads the helper.
 */
const FIXTURE_PATH = fileURLToPath(new URL('test-fixtures/panel.qml', import.meta.url));

/**
 Stand-in Plasma QML modules the helper imports.
 */
const MODULE_PATH = fileURLToPath(new URL('test-fixtures/qml-modules', import.meta.url));

/**
 Most the helper's fastest turn may take of the same panel without it, as a
 multiple of the control. The bound is one and a half times the highest ratio
 measured on unchanged code, rounded up to a half: five Google Cloud runs on
 2026-12-26 on a c3-highcpu-4 (4 vCPUs, 8 GiB) measured 1.03 to 1.07, the
 helper's fastest turn 25.3 to 28.4 ms against the control's 23.9 to 26.9 ms.
 */
const MOST_TIMES_CONTROL = 2;

/**
 Longest one hidden QML run may take before the test stops it.
 */
const RUN_DEADLINE_MS = 30_000;

/**
 Longest the stand-still case may take, including its deliberate wait.
 */
const TEST_TIMEOUT_MS = 120_000;

/**
 Why the tests are passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the hidden QML session uses Linux folders and the Qt 6 runtime';

//endregion Constants

//region Running the hidden session

/**
 Folders and environment of one hidden QML session, all disposable.
 */
async function hiddenSessionEnvironment(folder: string): Promise<Readonly<NodeJS.ProcessEnv>> {
  /**
   Every per-user folder the QML runtime may read or write.
   */
  const folders = {
    home: join(folder, 'home'),
    temporary: join(folder, 'tmp'),
    cache: join(folder, 'cache'),
    config: join(folder, 'config'),
    data: join(folder, 'data'),
    runtime: join(folder, 'runtime'),
    state: join(folder, 'state'),
  };
  await Promise.all(Object.values(folders).map(async function make(path: string) {
    return await mkdir(path, { recursive: true });
  },));
  await chmod(folders.runtime, 0o700);
  return {
    HOME: folders.home,
    TMPDIR: folders.temporary,
    TMP: folders.temporary,
    XDG_CACHE_HOME: folders.cache,
    XDG_CONFIG_HOME: folders.config,
    XDG_DATA_HOME: folders.data,
    XDG_RUNTIME_DIR: folders.runtime,
    XDG_STATE_HOME: folders.state,
    PATH: '/usr/bin:/bin',
    LANG: 'C.UTF-8',
    NO_COLOR: '1',
    QT_QPA_PLATFORM: 'offscreen',
    QT_ASSUME_STDERR_HAS_CONSOLE: '1',
  };
}

/**
 One run of the hidden QML fixture in the named mode.

 @param mode - `helper`, `control` or `still`

 @param env - disposable session environment

 @param cwd - disposable working folder

 @returns the finished run with its processor time

 @throws Error when the Qt runtime is missing or the run ended without a line
 */
async function runHiddenSession({
  mode,
  env,
  cwd,
}: {
  readonly mode: 'helper' | 'control' | 'still';
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly cwd: string;
}): Promise<TimedProgramRun & { readonly processorMs: number }> {
  if (!existsSync(QML_PROGRAM))
    throw new Error(`the Qt 6 QML runtime is missing at ${QML_PROGRAM}; install the qml-qt6 Ubuntu package`);
  /**
   The finished run.
   */
  const run = await timeAProgramRun({
    command: QML_PROGRAM,
    args: [
      '--apptype',
      'gui',
      '-I',
      MODULE_PATH,
      FIXTURE_PATH,
      '--',
      mode,
    ],
    env,
    cwd,
    answerLines: 1,
    answerStream: 'stderr',
    deadlineMs: RUN_DEADLINE_MS,
  });
  if (run.processorMs === undefined)
    throw new Error(`the processor time of the ${mode} QML run could not be read`);
  return { ...run, processorMs: run.processorMs };
}

//endregion Running the hidden session

await describe({
  name: 'how fast the tray gets its two rows',
  concurrency: 1,
  children: [
    it({
      name: `sets the tray to two rows within ${String(MOST_TIMES_CONTROL)} times the same panel without the helper`,
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'plasma-tray-two-rows-speed-', });
        /**
         Environment shared by every turn of both sides.
         */
        const env = await hiddenSessionEnvironment(folder.path);
        /**
         Checks the helper's output says the tray has two rows.
         */
        function checkHelper(run: TimedProgramRun): void {
          expect(run.errorText).toContain('TWO_ROWS');
        }
        // A run that answered nothing else proves it reached the two-row state.
        checkHelper(await runHiddenSession({ mode: 'helper', env, cwd: folder.path }));
        await expectWithinTimesOfControl({
          what: 'the helper setting the tray to two rows',
          mostTimes: MOST_TIMES_CONTROL,
          subject: async function withHelper() {
            const run = await runHiddenSession({ mode: 'helper', env, cwd: folder.path });
            checkHelper(run);
            return run.processorMs;
          },
          control: async function withoutHelper() {
            const run = await runHiddenSession({ mode: 'control', env, cwd: folder.path });
            expect(run.errorText).toContain('PANEL_READY');
            return run.processorMs;
          },
        });
      },
    }),
    it({
      name: 'runs no helper code again while the panel stands still',
      skip: LINUX_ONLY,
      timeout: TEST_TIMEOUT_MS,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'plasma-tray-two-rows-still-', });
        const env = await hiddenSessionEnvironment(folder.path);
        const run = await runHiddenSession({ mode: 'still', env, cwd: folder.path });
        expect(run.errorText).toContain('STANDING_STILL retryCount=0');
      },
    }),
  ],
});
