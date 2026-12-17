/**
 The installed `task-run` launcher runs the checkout's own TypeScript source without a built file, and a checkout
 from before that source keeps the code of the checkout the launcher was installed in while running its own tasks.
 */

import { execFile, } from 'node:child_process';
import {
  access,
  cp,
  mkdir,
  mkdtempDisposable,
  stat,
  writeFile,
} from 'node:fs/promises';
import { constants, } from 'node:fs';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The package root holding the launcher and installer sources.
 */
const PACKAGE_ROOT = join(
  import.meta.dirname,
  '..',
);

/**
 The executable mode expected on the installed launcher.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Subprocess adapter for fixture commands.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one child process with its streams captured.
 */
const runExecFile = promisifyExecFile(execFile,);

/**
 Creates the checkout files a launcher test needs.

 @param root - Disposable checkout root

 @param taskFileSource - Root `task.ts` contents

 @param copyTaskCliSource - Whether to copy the package's current `src` into the checkout

 @returns fixture paths
 */
async function writeCheckout({
  root,
  taskFileSource,
  copyTaskCliSource,
}: {
  readonly root: string;
  readonly taskFileSource: string;
  readonly copyTaskCliSource: boolean;
},): Promise<{ readonly nestedFolder: string }> {
  const nestedFolder = join(
    root,
    'package',
    'nested',
  );
  await mkdir(
    nestedFolder,
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'pnpm-workspace.yaml',
    ),
    'packages: ["package/*/*"]\n',
  );
  await writeFile(
    join(
      root,
      'package.json',
    ),
    '{"type":"module"}\n',
  );
  await writeFile(
    join(
      root,
      'task.ts',
    ),
    taskFileSource,
  );
  if (copyTaskCliSource) {
    const destination = join(
      root,
      'package',
      'monorepo-task',
      'cli',
    );
    await mkdir(
      destination,
      { recursive: true, },
    );
    await cp(
      import.meta.dirname,
      join(
        destination,
        'src',
      ),
      { recursive: true, },
    );
  }
  return { nestedFolder, };
}

/**
 Runs one process and captures its outcome without throwing on a non-zero status.

 @param program - Executable path

 @param args - Argument words

 @param cwd - Working folder

 @param environment - Child environment

 @returns Exit status, stdout and stderr
 */
async function runCapture({
  program,
  args,
  cwd,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<{ readonly status: number; readonly stdout: string; readonly stderr: string }> {
  try {
    const result = await runExecFile(
      program,
      [
        ...args,
      ],
      {
        cwd,
        env: environment,
      },
    );
    return {
      status: 0,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  catch (error) {
    const failure = error as { readonly code?: number | string; readonly stdout?: string; readonly stderr?: string; };
    return {
      status: (typeof failure.code) === 'number' ? failure.code : 1,
      stdout: failure.stdout ?? '',
      stderr: failure.stderr ?? '',
    };
  }
}

/**
 Runs the installer into a fixture checkout's `.cache/toolchain-bin`.

 @param root - Fixture checkout root

 @returns installer status and both streams
 */
async function installLauncher(root: string,): Promise<{ readonly status: number; readonly stderr: string }> {
  const installer = join(
    root,
    'package',
    'monorepo-task',
    'cli',
    'src',
    'install-task-run.ts',
  );
  return await runCapture({
    program: process.execPath,
    args: [
      '--disable-warning=ExperimentalWarning',
      installer,
    ],
    cwd: root,
    environment: process.env,
  },);
}

await describe({
  name: 'task-run launcher',
  children: [
    it({
      name: 'installs an executable launcher that runs its checkout source without any built file',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'task-run-launcher-install-',
        ),);
        const { nestedFolder, } = await writeCheckout({
          root: directory.path,
          taskFileSource: `export default {
  templates: {},
  tasks: {
    where: { run: { shell: 'node --input-type=module-typescript -e', run: "console.log('fixture-task')" } },
  },
};
`,
          copyTaskCliSource: true,
        },);
        const builtFolder = join(
          directory.path,
          'package',
          'monorepo-task',
          'cli',
          'dist',
          'final',
          'node',
        );
        await mkdir(
          builtFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            builtFolder,
            'run.mjs',
          ),
          "throw new Error('old built file ran');\n",
        );
        const installed = await installLauncher(directory.path,);
        expect(installed.status,).toBe(0,);
        expect(installed.stderr,).toBe('',);
        const launcher = join(
          directory.path,
          '.cache',
          'toolchain-bin',
          'task-run',
        );
        const metadata = await stat(launcher,);
        expect(metadata.mode & EXECUTABLE_MODE,).toBe(EXECUTABLE_MODE,);
        await access(
          launcher,
          constants.X_OK,
        );
        const result = await runCapture({
          program: launcher,
          args: ['where',],
          cwd: nestedFolder,
          environment: process.env,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toContain('fixture-task',);
        expect(result.stderr,).not.toContain('old built file ran',);
      },
    },),
    it({
      name: 'keeps a checkout without the current source on the installed checkout code while using its own tasks',
      fn: async () => {
        await using installedDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'task-run-launcher-installed-',
        ),);
        await using oldDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'task-run-launcher-old-',
        ),);
        await writeCheckout({
          root: installedDirectory.path,
          taskFileSource: 'export default { templates: {}, tasks: {} };\n',
          copyTaskCliSource: true,
        },);
        const oldFixture = await writeCheckout({
          root: oldDirectory.path,
          taskFileSource: `export default {
  templates: {},
  tasks: {
    where: { run: { shell: 'node --input-type=module-typescript -e', run: "console.log('old-checkout-task')" } },
  },
};
`,
          copyTaskCliSource: false,
        },);
        const oldTaskCli = join(
          oldDirectory.path,
          'package',
          'monorepo-task',
          'cli',
          'src',
        );
        await mkdir(
          oldTaskCli,
          { recursive: true, },
        );
        await writeFile(
          join(
            oldTaskCli,
            'run.ts',
          ),
          "throw new Error('old checkout source ran');\n",
        );
        const installed = await installLauncher(installedDirectory.path,);
        expect(installed.status,).toBe(0,);
        const launcher = join(
          installedDirectory.path,
          '.cache',
          'toolchain-bin',
          'task-run',
        );
        const result = await runCapture({
          program: launcher,
          args: ['where',],
          cwd: oldFixture.nestedFolder,
          environment: process.env,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toContain('old-checkout-task',);
        expect(result.stderr,).not.toContain('old checkout source ran',);
      },
    },),
  ],
},);
