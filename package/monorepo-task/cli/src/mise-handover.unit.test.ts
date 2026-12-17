/**
 The CLI hands a package without `task.ts` to `mise run` with the caller's words and exit status, and keeps its
 ordinary refusal where no `mise` is on `PATH`.

 The fixture is a disposable repository with a package manifest and no task file; the stand-in `mise` records its
 arguments and working folder, and exits with the status the test gives it.
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The built command every case starts.
 */
const CLI_ENTRY = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'run.mjs',
);

/**
 The mode of a fixture executable.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Subprocess adapter for the fixture command.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Subprocess adapter keeping Node's declared exit-code and stderr contract.
 */
const runExecFile = promisifyExecFile(execFile,);

/**
 The shell script of the stand-in `mise`, which records its arguments and caller folder and exits with its variable.
 */
const STAND_IN_MISE = `#!/bin/sh
if [ -n "$STAND_IN_MISE_RECORD" ]; then printf '%s\\n' "$@" > "$STAND_IN_MISE_RECORD"; fi
if [ -n "$STAND_IN_MISE_FOLDER_RECORD" ]; then printf '%s\\n' "$PWD" > "$STAND_IN_MISE_FOLDER_RECORD"; fi
if [ -n "$STAND_IN_MISE_EXIT" ]; then exit "$STAND_IN_MISE_EXIT"; fi
exit 0
`;

/**
 One disposable checkout with a package named `fixture/missing`.
 */
type HandoverFixture = {
  readonly root: string;
  readonly packageFolder: string;
  readonly bin: string;
  readonly callsFile: string;
  readonly folderFile: string;
};

/**
 Creates a repository whose fixture package has a manifest and no `task.ts`.

 @param name - Scratch folder label

 @param taskSource - Optional task source for a package that has one

 @param withMise - Whether the fixture's PATH holds a stand-in `mise`

 @returns fixture paths
 */
async function makeFixture({
  name,
  taskSource,
  withMise = true,
}: {
  readonly name: string;
  readonly taskSource?: string;
  readonly withMise?: boolean;
},): Promise<HandoverFixture> {
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    `task-run-handover-${name}-`,
  ),);
  const root = directory.path;
  const packageFolder = join(
    root,
    'package',
    'fixture',
    'missing',
  );
  const bin = join(
    root,
    'bin',
  );
  const callsFile = join(
    root,
    'calls',
  );
  const folderFile = join(
    root,
    'folder',
  );
  await mkdir(
    packageFolder,
    { recursive: true, },
  );
  await mkdir(
    bin,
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
    'export default { templates: {}, tasks: {} };\n',
  );
  await writeFile(
    join(
      packageFolder,
      'package.json',
    ),
    '{"name":"fixture-missing","type":"module"}\n',
  );
  if (taskSource !== undefined)
    await writeFile(
      join(
        packageFolder,
        'task.ts',
      ),
      taskSource,
    );
  if (withMise) {
    const mise = join(
      bin,
      'mise',
    );
    await writeFile(
      mise,
      STAND_IN_MISE,
      { mode: EXECUTABLE_MODE, },
    );
    await chmod(
      mise,
      EXECUTABLE_MODE,
    );
  }
  return {
    root,
    packageFolder,
    bin,
    callsFile,
    folderFile,
  };
}

/**
 Runs the built CLI in a fixture, returning its exit status and both streams.

 @param fixture - Fixture repository

 @param taskName - Task name passed to the CLI

 @param argv - Words following the task name

 @param cwd - Folder the CLI starts in

 @param environment - Environment additions for the child

 @returns exit status, stdout and stderr
 */
async function runCli({
  fixture,
  taskName,
  argv = [],
  cwd = fixture.root,
  environment = {},
}: {
  readonly fixture: HandoverFixture;
  readonly taskName: string;
  readonly argv?: readonly string[];
  readonly cwd?: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<{ readonly status: number; readonly stdout: string; readonly stderr: string }> {
  try {
    const result = await runExecFile(
      process.execPath,
      [
        CLI_ENTRY,
        taskName,
        ...argv,
      ],
      {
        cwd,
        env: {
          ...process.env,
          PATH: fixture.bin,
          ...environment,
        },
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
 Splits recorded argument lines, dropping the empty element after the final newline.

 @param text - Recorded file text

 @returns Recorded lines
 */
function recordedLines(text: string,): string[] {
  const lines = text.split('\n',);
  return lines.at(-1,) === '' ? lines.slice(0, -1,) : lines;
}

await describe({
  name: 'mise handover',
  children: [
    it({
      name: 'runs mise with the same words, the caller folder and its exit status, and says so in one line',
      fn: async () => {
        const fixture = await makeFixture({ name: 'same-words', },);
        const inner = join(
          fixture.packageFolder,
          'inner',
        );
        await mkdir(
          inner,
          { recursive: true, },
        );
        const argv = [
          '--',
          'path/with space',
          '',
          'two words',
        ];
        const result = await runCli({
          fixture,
          taskName: '//package/fixture/missing:build',
          argv,
          cwd: inner,
          environment: {
            STAND_IN_MISE_RECORD: fixture.callsFile,
            STAND_IN_MISE_FOLDER_RECORD: fixture.folderFile,
            STAND_IN_MISE_EXIT: '7',
          },
        },);
        expect(result.status,).toBe(7,);
        const recorded = recordedLines(await readFile(
          fixture.callsFile,
          'utf8',
        ),);
        expect(recorded,).toEqual([
          'run',
          '//package/fixture/missing:build',
          '--',
          'path/with space',
          '',
          'two words',
        ],);
        expect((await readFile(
          fixture.folderFile,
          'utf8',
        )).trim(),).toBe(inner,);
        const lines = result.stderr.trim()
          .split('\n',);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('package/fixture/missing',);
        expect(lines[0],).toContain('mise run',);
      },
    },),
    it({
      name: 'refuses as before when no mise is on PATH',
      fn: async () => {
        const fixture = await makeFixture({
          name: 'no-mise',
          withMise: false,
        },);
        const result = await runCli({
          fixture,
          taskName: '//package/fixture/missing:build',
          argv: ['--', 'a b',],
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('task-cli: missing task file:',);
        expect(result.stderr,).not.toContain('mise run',);
      },
    },),
    it({
      name: 'hands over a task that the task.ts of its package does not name',
      fn: async () => {
        const fixture = await makeFixture({
          name: 'has-task-file',
          taskSource: 'export default {};\n',
        },);
        const result = await runCli({
          fixture,
          taskName: '//package/fixture/missing:build',
          environment: {
            STAND_IN_MISE_RECORD: fixture.callsFile,
            STAND_IN_MISE_EXIT: '7',
          },
        },);
        expect(result.status,).toBe(7,);
        const recorded = recordedLines(await readFile(
          fixture.callsFile,
          'utf8',
        ),);
        expect(recorded,).toEqual([
          'run',
          '//package/fixture/missing:build',
        ],);
        expect(result.stderr,).toContain('package/fixture/missing has no task build in its task.ts',);
      },
    },),
    it({
      name: 'runs a task that task.ts names itself and starts no mise',
      fn: async () => {
        const fixture = await makeFixture({
          name: 'names-the-task',
          taskSource: "export default { build: { run: { shell: 'node --input-type=module-typescript -e', run: 'process.exitCode = 0' } } };\n",
        },);
        const result = await runCli({
          fixture,
          taskName: '//package/fixture/missing:build',
          environment: {
            PATH: [
              fixture.bin,
              dirname(process.execPath,),
            ].join(delimiter,),
            STAND_IN_MISE_RECORD: fixture.callsFile,
            STAND_IN_MISE_EXIT: '7',
          },
        },);
        expect(result.stderr,).not.toContain('mise run',);
        expect(result.status,).toBe(0,);
      },
    },),
    it({
      name: 'refuses a task that task.ts does not name when no mise is on PATH',
      fn: async () => {
        const fixture = await makeFixture({
          name: 'has-task-file-no-mise',
          taskSource: 'export default {};\n',
          withMise: false,
        },);
        const result = await runCli({
          fixture,
          taskName: '//package/fixture/missing:build',
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('task-cli: no task build in package/fixture/missing',);
      },
    },),
  ],
},);
