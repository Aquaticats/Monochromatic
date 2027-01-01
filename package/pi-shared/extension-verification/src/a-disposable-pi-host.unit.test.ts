/**
 What starting one throwaway Pi host does: the installed CLI path, the child
 environment, the home it writes, the probe records it reads back, and running a
 child whose standard input is closed.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createDisposableHome,
  disposableHostEnvironment,
  piCliPath,
  readProbeSnapshots,
  removeDisposableHome,
  runDisposableHost,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Marker the fixture probe prefixes onto its records.
 */
const FIXTURE_MARKER = '"probe":"fixture"';

/**
 One fixture probe record.
 */
type FixtureSnapshot = {
  readonly phase: string;
  readonly value: number;
};

/**
 Whether a parsed value is one fixture probe record.

 @param value - parsed JSON line

 @returns whether the value carries the fields the fixture probe reports

 @example
 ```ts
 isFixtureSnapshot({ phase: 'before', value: 1 }); // false
 ```
 */
function isFixtureSnapshot(value: unknown,): value is FixtureSnapshot {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (Array.isArray(value,))
    return false;
  return (Reflect.get(
    value,
    'probe',
  ) === 'fixture')
    && ((typeof Reflect.get(
      value,
      'phase',
    )) === 'string')
    && ((typeof Reflect.get(
      value,
      'value',
    )) === 'number');
}

/**
 Child program that reports its working folder, one environment value, and that
 its standard input reached end of file.
 */
const CHILD_REPORTING_STDIN_END = [
  'process.stdin.resume();',
  'process.stdin.on("end", () => {',
  '  process.stdout.write(JSON.stringify({',
  '    cwd: process.cwd(),',
  '    value: process.env.FIXTURE_VALUE ?? null,',
  '    stdinClosed: true,',
  '  }));',
  '  process.stderr.write("fixture-stderr");',
  '});',
].join('\n',);

/**
 Characters of one line that fills any pipe: Linux lets a program without rights make one of a mebibyte at most.
 */
const LINE_LONGER_THAN_A_PIPE = 4 * 1_024 * 1_024;

/**
 Child program that writes one long line to each stream and exits at once, as a host does while its probe record waits.
 */
const CHILD_THAT_EXITS_WHILE_IT_WRITES = [
  `const line = 'x'.repeat(${String(LINE_LONGER_THAN_A_PIPE,)}) + '\\n';`,
  'process.stdout.write(line);',
  'process.stderr.write(line);',
  'process.exit(0);',
].join('\n',);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: piCliPath.name,
      children: [
        it({
          name: 'resolves the installed Pi CLI bundle beside the package entry',
          fn: async () => {
            /**
             Path of the installed Pi CLI bundle.
             */
            const cli = piCliPath();
            /**
             Folder the installed CLI bundle sits in.
             */
            const bundleFolder = dirname(cli,);
            expect(basename(cli,),).toBe('cli.js',);
            expect(basename(bundleFolder,),).toBe('bundle',);
            expect(existsSync(cli,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: disposableHostEnvironment.name,
      children: [
        it({
          name: 'keeps only the throwaway home, agent directory, offline flags and PATH',
          fn: async () => {
            /**
             Fixture home path for the child.
             */
            const home = '/fixture/home';
            /**
             Fixture agent directory path for the child.
             */
            const agentDir = '/fixture/agent';
            /**
             Environment the child receives.
             */
            const environment = disposableHostEnvironment({
              home,
              agentDir,
            },);
            expect(environment,).toEqual({
              PATH: process.env
                .PATH
                ?? '',
              HOME: home,
              PI_CODING_AGENT_DIR: agentDir,
              PI_OFFLINE: '1',
              PI_TELEMETRY: '0',
              PI_SKIP_VERSION_CHECK: '1',
            },);
          },
        },),
      ],
    },),
    describe({
      name: createDisposableHome.name,
      children: [
        it({
          name: 'creates a throwaway home whose agent directory holds the files given',
          fn: async () => {
            /**
             Prefix the throwaway root carries.
             */
            const prefix = 'extension-verification-disposable-host-test-';
            /**
             Files the fixture asks the agent directory to hold.
             */
            const files = {
              'models.json': '{"providers":{}}\n',
              'settings.json': '{"enabledModels":[]}\n',
            };
            /**
             Throwaway home created for this case.
             */
            const created = await createDisposableHome({
              prefix,
              files,
            },);
            await using cleanup = new AsyncDisposableStack();
            cleanup.defer(async function removeCreated(): Promise<void> {
              await removeDisposableHome({ root: created.root, },);
            },);
            expect(basename(created.root,)
              .startsWith(prefix,),).toBe(true,);
            expect(created.home,).toBe(join(
              created.root,
              'home',
            ),);
            expect(created.agentDir,).toBe(join(
              created.home,
              '.pi',
              'agent',
            ),);
            for (const [
              name,
              content,
            ] of Object.entries(files,)) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- two fixture files, each read against its own content.
              const written = await readFile(
                join(
                  created.agentDir,
                  name,
                ),
                'utf8',
              );
              expect(written,).toBe(content,);
            }
          },
        },),
      ],
    },),
    describe({
      name: removeDisposableHome.name,
      children: [
        it({
          name: 'removes the throwaway root and accepts a root that is already gone',
          fn: async () => {
            /**
             Throwaway home removed by this case.
             */
            const created = await createDisposableHome({
              prefix: 'extension-verification-remove-test-',
              files: {},
            },);
            await removeDisposableHome({ root: created.root, },);
            expect(existsSync(created.root,),).toBe(false,);
            await removeDisposableHome({ root: created.root, },);
            expect(existsSync(created.root,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: readProbeSnapshots.name,
      children: [
        it({
          name: 'keeps valid records carrying the marker in order and drops other lines',
          fn: async () => {
            /**
             First valid fixture record.
             */
            const before = JSON.stringify({
              probe: 'fixture',
              phase: 'before',
              value: 1,
            },);
            /**
             Second valid fixture record.
             */
            const after = JSON.stringify({
              probe: 'fixture',
              phase: 'after',
              value: 2,
            },);
            /**
             Marker line that is not JSON, as a host log line could be.
             */
            const malformed = `log ${before}`;
            /**
             Valid JSON line with another marker.
             */
            const anotherMarker = JSON.stringify({
              probe: 'other',
              phase: 'before',
              value: 3,
            },);
            /**
             Marker line whose record the guard refuses.
             */
            const wrongShape = JSON.stringify({
              probe: 'fixture',
              phase: 42,
            },);
            /**
             Snapshots read out of the mixed stderr.
             */
            const snapshots = readProbeSnapshots({
              stderr: [
                before,
                anotherMarker,
                malformed,
                wrongShape,
                after,
              ].join(
                '\n',
              ),
              marker: FIXTURE_MARKER,
              isSnapshot: isFixtureSnapshot,
            },);
            expect(snapshots,).toEqual([
              {
                probe: 'fixture',
                phase: 'before',
                value: 1,
              },
              {
                probe: 'fixture',
                phase: 'after',
                value: 2,
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: runDisposableHost.name,
      children: [
        it({
          name: 'runs the child in the folder and environment given and closes its standard input',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'extension-verification-run-test-', },);
            /**
             Environment value the child reports back.
             */
            const fixtureValue = 'environment-value';
            /**
             The child's finished run.
             */
            const run = await runDisposableHost({
              args: [
                '--input-type=module-typescript',
                '-e',
                CHILD_REPORTING_STDIN_END,
              ],
              cwd: folder.path,
              env: {
                FIXTURE_VALUE: fixtureValue,
              },
            },);
            expect(JSON.parse(run.stdout,),).toEqual({
              cwd: folder.path,
              value: fixtureValue,
              stdinClosed: true,
            },);
            expect(run.stderr,).toBe('fixture-stderr',);
          },
        },),
        it({
          name: 'keeps all output of a child that exits while it writes more than a pipe holds',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'extension-verification-run-test-', },);
            /**
             The child's finished run.
             */
            const run = await runDisposableHost({
              args: [
                '--input-type=module-typescript',
                '-e',
                CHILD_THAT_EXITS_WHILE_IT_WRITES,
              ],
              cwd: folder.path,
              env: {},
            },);
            expect(run.stdout
              .length,).toBe(LINE_LONGER_THAN_A_PIPE + '\n'.length,);
            expect(run.stderr
              .length,).toBe(LINE_LONGER_THAN_A_PIPE + '\n'.length,);
          },
        },),
      ],
    },),
  ],
},);

//endregion Tests
