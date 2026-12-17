/**
 Checks that both `changeset:build` task bodies create their publish plan under `node_modules/.monochromatic`, never
 the system temporary directory.

 `mise.toml` is the local developer task, and the root `task.ts` is the same task under the mise-free CI task runner.
 Both used `os.tmpdir()`; one also called `tmpdir()` from a body whose shared prelude never defines it. The stand-in
 `changeset` writes no real publish plan: it records the `--output` path it was given and writes an empty plan, and
 no claim about the real changesets program rests on it.
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
  sep,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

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
import {
  oneLineVariable,
  rootConfig,
  variableSection,
} from './build-and-test-fixture-config.ts';

//region Fixtures: the stand-in changeset and the root task bodies

/**
 The repository root, which holds both task files and the task CLI.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A stand-in `changeset` and only a stand-in: it records the plan path, writes an empty publish plan there and exits 0.
 Node reads a file without an extension below `"type":"module"` as an ES module,
 and as CommonJS under `--permission-audit`,
 which this checkout sets and a runner does not.
 So the stand-in reaches `node:fs` in a way that works in both.
 */
const STAND_IN_CHANGESET = `#!/usr/bin/env node
const { writeFileSync, } = process.getBuiltinModule('node:fs');
const args = process.argv.slice(2,);
const flag = args.indexOf('--output',);
const output = flag === (-1) ? '' : args[flag + 1];
if ((output !== undefined) && (output !== '')) {
  writeFileSync(process.env.CHANGESET_PLAN_LOG, output,);
  writeFileSync(output, JSON.stringify({ plan: [], },),);
}
`;

/**
 The root `mise.toml`'s `changeset:build` section, copied verbatim into the disposable mise fixture.
 */
const CHANGESET_TASK_SECTION = ((): string => {
  /**
   Offset of the task section's header.
   */
  const start = rootConfig.indexOf('[tasks."changeset:build"]\n',);
  if (start === (-1))
    throw new Error('mise.toml holds no changeset:build section',);
  /**
   Offset of the comment that closes the Changesets region after the task.
   */
  const end = rootConfig.indexOf('\n#endregion Changesets', start,);
  return end === (-1) ? rootConfig.slice(start,) : rootConfig.slice(start, end,);
})();

/**
 Writes the stand-in `changeset` into a fixture folder and returns the folder that goes first on `PATH`.

 @param folder - disposable folder holding the stand-in
 @returns the stand-in's directory
 */
async function writeStandInChangeset(folder: string,): Promise<string> {
  /**
   Directory that holds the stand-in program.
   */
  const bin = join(folder, 'bin',);
  await mkdir(bin, { recursive: true, },);
  await writeFile(join(bin, 'changeset',), STAND_IN_CHANGESET,);
  await chmod(join(bin, 'changeset',), 0o755,);
  return bin;
}

/**
 Reads the plan path the stand-in recorded, removes its directory, and returns the path.

 @param logPath - file where the stand-in wrote the `--output` path
 @returns the recorded plan path
 */
async function takeRecordedPlanPath(logPath: string,): Promise<string> {
  /**
   The plan path the task handed the stand-in.
   */
  const planPath = await readFile(logPath, 'utf8',);
  await rm(dirname(planPath,), { recursive: true, force: true, },);
  return planPath;
}

//endregion

await describe({
  name: 'changeset:build scratch location',
  children: [
    it({
      name: 'the root task.ts body creates its plan below node_modules/.monochromatic',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'changeset-build-task-',),);
        /**
         Canonical fixture folder that holds the typical repository copy, stand-in and log.
         */
        const folder = await realpath(fixture.path,);
        /**
         Fixture folder standing in for the system temporary directory.
         */
        const temporary = join(folder, 'tmp',);
        await mkdir(temporary, { recursive: true, },);
        await writeFile(join(folder, 'pnpm-workspace.yaml',), 'packages: ["package/*/*"]\n',);
        await writeFile(join(folder, 'package.json',), '{"type":"module"}\n',);
        await cp(join(repositoryRoot, 'task.ts',), join(folder, 'task.ts',),);
        await cp(
          join(repositoryRoot, 'package', 'monorepo-task', 'cli', 'src',),
          join(folder, 'package', 'monorepo-task', 'cli', 'src',),
          { recursive: true, },
        );
        /**
         Folder holding the stand-in `changeset`.
         */
        const bin = await writeStandInChangeset(folder,);
        /**
         File where the stand-in records the plan path.
         */
        const logPath = join(folder, 'plan-path.txt',);
        /**
         The real task CLI running a copy of the real root task.ts body.
         */
        const result = spawnSync(process.execPath, [
          join(folder, 'package', 'monorepo-task', 'cli', 'src', 'run.ts',),
          'changeset:build',
        ], {
          cwd: folder,
          env: {
            ...process.env,
            PATH: [bin, dirname(process.execPath,), '/usr/bin', '/bin',].join(delimiter,),
            CHANGESET_PLAN_LOG: logPath,
            TMPDIR: temporary,
          },
          encoding: 'utf8',
          timeout: 60_000,
        },);
        expect({ status: result.status, stderr: result.status === 0 ? '' : result.stderr, },).toEqual({ status: 0, stderr: '', },);
        expect(result.stderr,).not.toContain('tmpdir is not defined',);
        /**
         The plan path the body handed to changeset.
         */
        const planPath = await takeRecordedPlanPath(logPath,);
        /**
         Where this fixture's task body must create its scratch directory.
         */
        const expected = join(folder, 'node_modules', '.monochromatic', 'task-scratch',);
        expect(planPath.startsWith(`${expected}${sep}`),).toBe(true,);
        expect(await readdir(temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'the mise.toml body creates its plan below node_modules/.monochromatic',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'changeset-build-mise-',),);
        /**
         Canonical fixture repository root holding the copied task and its stand-in.
         */
        const root = await realpath(fixture.path,);
        /**
         Folder holding the stand-in `changeset`.
         */
        const bin = await writeStandInChangeset(root,);
        /**
         The disposable mise configuration: the root's own forwarded-words check and changeset task section.
         */
        const configuration = `experimental_monorepo_root = true
[monorepo]
config_roots = ["package/*/*"]
[settings]
experimental = true
task.disable_spec_from_run_scripts = true
[vars]
${oneLineVariable('forwarded_arguments_marker',)}
${variableSection('refuse_forwarded_words_without_usage',)}
${CHANGESET_TASK_SECTION}
`;
        await writeFile(join(root, 'mise.toml',), configuration,);
        /**
         File where the stand-in records the plan path.
         */
        const logPath = join(root, 'plan-path.txt',);
        /**
         Resolved mise executable for the fixture.
         */
        const mise = await resolveMise();
        /**
         Isolated environment; its PATH puts the stand-in first.
         */
        const environment = {
          ...fixtureEnvironment({ root, mise, },),
          PATH: [bin, dirname(mise,), dirname(process.execPath,), '/usr/bin', '/bin',].join(delimiter,),
          CHANGESET_PLAN_LOG: logPath,
          MISE_MONOREPO_ROOT: root,
        };
        /**
         The real mise run of the copied changeset:build body.
         */
        const result = spawnSync(mise, ['run', 'changeset:build',], {
          cwd: root,
          env: environment,
          encoding: 'utf8',
          timeout: 60_000,
          maxBuffer: 8_000_000,
        },);
        expect({ status: result.status, stderr: result.status === 0 ? '' : result.stderr, },).toEqual({ status: 0, stderr: '', },);
        /**
         The plan path the body handed to changeset.
         */
        const planPath = await takeRecordedPlanPath(logPath,);
        /**
         Where this fixture's task body must create its scratch directory.
         */
        const expected = join(root, 'node_modules', '.monochromatic', 'task-scratch',);
        expect(planPath.startsWith(`${expected}${sep}`),).toBe(true,);
      },
    },),
  ],
},);
