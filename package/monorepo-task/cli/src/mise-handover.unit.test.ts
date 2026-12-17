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
import { join, } from 'node:path';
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
 Subprocess adapter keeping Node's declared exit-code and stderr contract.
 */
const runExecFile = promisify(execFile,);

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
}): Promise<HandoverFixture> {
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
      '#!/bin/sh\n'
      + 'if [ -n "${STAND_IN_MISE_RECORD:-}" ]; then printf \'%s\\n\' "$@" > "$STAND_IN_MISE_RECORD"; fi\n'
      + 'if [ -n "${STAND_IN_MISE_FOLDER_RECORD:-}" ]; then printf \'%s\\n\' "$PWD" > "$STAND_IN_MISE_FOLDER_RECORD"; fi\n'
      + 'exit "${STAND_IN_MISE_EXIT:-0}"\n',
      { mode: 0o755, },
    );
    await chmod(
      mise,
      0o755,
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

 @param request - fixture, task name, argv, cwd and environment additions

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
    const failure = error as { code?: number | string; stdout?: string; stderr?: string; };
    return {
      status: typeof failure.code === 'number' ? failure.code : 1,
      stdout: failure.stdout ?? '',
      stderr: failure.stderr ?? '',
    };
  }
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
        const recorded = (await readFile(
          fixture.callsFile,
          'utf8',
        )).replace(
          /\n$/u,
          '',
        ).split('\n',);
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
      name: 'does not hand over a package that has task.ts but no such task',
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
          },
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('task-cli: no task build in package/fixture/missing',);
        let recorded = '';
        try {
          recorded = await readFile(
            fixture.callsFile,
            'utf8',
          );
        }
        catch {
          // The stand-in mise never ran, so it wrote no record.
        }
        expect(recorded,).toBe('',);
      },
    },),
  ],
},);
