/** Exercise the shared test:unit template's empty discovery failure and named-file behavior. @module */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  fixtureEnvironment,
  resolveMise,
} from './build-and-test-fixture.ts';
import { fixtureConfiguration, } from './root-test-aggregate-fixture-config.ts';

/**
 A test script that records one event, so discovery and execution are told apart.
 */
const RECORDING_TEST = `import { appendFileSync } from 'node:fs';
if (!process.env.FIXTURE_EVENTS) throw new Error('Missing FIXTURE_EVENTS');
appendFileSync(process.env.FIXTURE_EVENTS, 'test-ran\\n');
`;

/**
 One disposable run of the root test:unit template in a package.

 Contains the package, its files, the explicit invocation arguments, the exit status, both streams and the event trace.
 */
type TemplateRun = {
  readonly packagePath: string;
  readonly packageFiles: Readonly<Record<string, string>>;
  readonly args: readonly string[];
  readonly exitCode: number | null;
  readonly output: string;
  readonly events: readonly string[];
};

/**
 Run the shared test:unit template in one disposable package and report what mise did.

 @param options - package path, files to write inside it, and explicit invocation arguments

 @returns exit status, both streams and the file-backed execution trace

 @throws Error when mise is unavailable or the fixture cannot be written
 */
async function runUnitTemplate({
  packagePath,
  packageFiles,
  args,
}: {
  readonly packagePath: string;
  readonly packageFiles: Readonly<Record<string, string>>;
  readonly args: readonly string[];
},): Promise<TemplateRun> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'mise-test-unit-template-',),);
  const root = await realpath(directory.path,);
  const mise = await resolveMise();
  const eventsPath = join(root, 'events',);
  await writeFile(eventsPath, '',);
  await writeFile(join(root, 'mise.toml',), fixtureConfiguration(),);
  const packageRoot = join(root, packagePath,);
  await mkdir(packageRoot, { recursive: true, },);
  await writeFile(
    join(packageRoot, 'mise.toml',),
    '[tasks."test:unit"]\nextends = "test:unit"\n',
  );
  await Promise.all(Object.entries(packageFiles,)
    .map(([name, content]) => writeFile(join(packageRoot, name,), content,),),);
  const result = spawnSync(
    mise,
    [
      'run',
      `//${packagePath}:test:unit`,
      ...(args.length === 0 ? [] : ['--', ...args,]),
    ],
    {
      cwd: root,
      env: fixtureEnvironment({ root, mise, },),
      encoding: 'utf8',
      timeout: 60_000,
      maxBuffer: 8_000_000,
    },
  );
  const events = (await readFile(eventsPath, 'utf8',))
    .split('\n',)
    .filter((line) => line !== '',);
  return {
    packagePath,
    packageFiles,
    args,
    exitCode: result.status,
    output: `${result.stdout}\n${result.stderr}`,
    events,
  };
}

await describe({
  name: 'shared test:unit template',
  concurrency: 1,
  timeout: 180_000,
  children: [
    it({
      name: 'fails when the pattern finds no file, naming the package and what to do',
      fn: async (): Promise<void> => {
        const run = await runUnitTemplate({
          packagePath: 'package/fixture/empty',
          packageFiles: {},
          args: [],
        },);
        expect(run.exitCode,).not.toBe(0,);
        expect(run.output,).toContain(run.packagePath,);
        expect(run.output,).toContain('add a *.unit.test.ts file',);
        expect(run.output,).toContain('remove',);
        expect(run.events,).toEqual([],);
      },
    },),
    it({
      name: 'runs a matching unit test file',
      fn: async (): Promise<void> => {
        const run = await runUnitTemplate({
          packagePath: 'package/fixture/covered',
          packageFiles: { 'covered.unit.test.ts': RECORDING_TEST, },
          args: [],
        },);
        expect(run.exitCode,).toBe(0,);
        expect(run.events,).toEqual(['test-ran',],);
      },
    },),
    it({
      name: 'keeps the meaning of a request for named files when no file matches the pattern',
      fn: async (): Promise<void> => {
        const run = await runUnitTemplate({
          packagePath: 'package/fixture/named',
          packageFiles: { 'named.test.ts': RECORDING_TEST, },
          args: ['package/fixture/named/named.test.ts',],
        },);
        expect(run.exitCode,).toBe(0,);
        expect(run.events,).toEqual(['test-ran',],);
      },
    },),
  ],
},);
