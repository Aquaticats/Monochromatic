/**
 Guards that every `lint.types` task whose sources import a workspace package's built export by name runs that package's
 build first, and names the task, built path, source file and line to add when one does not.
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { typeCheckTasksWhoseBuiltImportsTheyDoNotBuild, } from './type-check-imports-of-built-packages-fixture.ts';
import { targetsOfBuildFiles, targetsOfCheckout, } from './pants-build-file-targets-fixture.ts';
import {
  checkoutOf,
  type Checkout,
} from './what-each-pants-target-writes-and-runs-fixture.ts';

/** Longest one reading of every committed BUILD and source file may take. */
const READING_TIMEOUT_MILLISECONDS = 120_000;

/**
 Find the repository root from a starting directory.

 @param start - directory inside the repository

 @returns absolute repository root
 */
function findMonorepoRoot(start: string,): string {
  /** Current directory while walking to the root. */
  let current = start;
  while (!existsSync(join(current, 'pants.toml',),)) {
    /** Parent directory, equal to current at the filesystem root. */
    const parent = dirname(current,);
    if (parent === current) return start;
    current = parent;
  }
  return current;
}

/**
 One `adhoc_tool` declaration in the committed layout.

 @param name - target name

 @param extra - further argument lines

 @returns declaration text
 */
function step({
  name,
  extra,
}: {
  readonly name: string;
  readonly extra: readonly string[];
},): string {
  return ['adhoc_tool(', `    name="${name}",`, ...extra.map(function indented(line,) {
    return `    ${line},`;
  },), ')', '',].join('\n',);
}

/** Lists every fixture package declares. */
const PACKAGE_LISTS = [
  'files(name="sources", sources=["**/*", "!dist/**"])',
  'files(name="build_outputs", sources=["dist/**"])',
  '',
].join('\n',);

/** One throwaway checkout with a writer package and a reader package. */
type Fixture = {
  readonly checkout: Checkout;
  readonly root: string;
};

/**
 Run a check on a throwaway two-package checkout whose reader imports the writer's built export by name.

 @param options - reader task dependencies and import specifier

 @param check - what to check while the fixture exists

 @returns the check's result
 */
async function withFixture<Result>({
  readerDependencies,
  specifier = '@scope/probe',
}: {
  readonly readerDependencies: readonly string[];
  readonly specifier?: string;
}, check: (fixture: Fixture,) => Promise<Result>,): Promise<Result> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-built-import-',),);
  /** Fixture checkout folder. */
  const root = directory.path;
  /** Writer package folder. */
  const writer = join(
    root,
    'package',
    'a',
    'b',
  );
  /** Reader package folder. */
  const reader = join(
    root,
    'package',
    'a',
    'c',
  );
  await mkdir(
    join(reader, 'src',),
    { recursive: true, },
  );
  await mkdir(
    writer,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(join(writer, 'BUILD',), [
      PACKAGE_LISTS,
      step({
        name: 'build',
        extra: [
          'runnable="//:node"',
          'args=["-e", ""]',
          'execution_dependencies=[":sources", ":build.js.node"]',
          'workdir="."',
          'environment="workspace"',
          'cache_scope="session"',
          'outputs_match_mode="allow_empty"',
        ],
      },),
      step({
        name: 'build.js.node',
        extra: [
          'runnable="//:rolldown"',
          'args=["--config", "rolldown.node.config.ts"]',
          'execution_dependencies=[":sources"]',
          'workdir="."',
          'environment="workspace"',
          'cache_scope="session"',
          'outputs_match_mode="allow_empty"',
        ],
      },),
    ].join('\n',),),
    writeFile(join(writer, 'rolldown.node.config.ts',), 'export { default, } from \'@scope/config-rolldown/.node.ts\';\n',),
    writeFile(join(writer, 'package.json',), '{"name":"@scope/probe","exports":{".":{"types":"./dist/final/node/index.d.mts"},"./ts":"./src/index.ts"}}\n',),
    writeFile(join(reader, 'BUILD',), [
      PACKAGE_LISTS,
      step({
        name: 'lint.types',
        extra: [
          'runnable="//:node"',
          'args=["-e", ""]',
          `execution_dependencies=[${[
            ':sources',
            ...readerDependencies,
          ].map(function quoted(address,) {
            return `"${address}"`;
          },)
            .join(', ')}]`,
          'workdir="."',
          'environment="workspace"',
          'cache_scope="success"',
          'outputs_match_mode="allow_empty"',
        ],
      },),
    ].join('\n',),),
    writeFile(join(reader, 'package.json',), '{"name":"@scope/reader"}\n',),
    writeFile(join(reader, 'src', 'probe.ts',), `import { probe, } from '${specifier}';\nprobe();\n`,),
  ],);
  return await check({
    checkout: await checkoutOf({
      targets: await targetsOfBuildFiles({
        root,
        buildFiles: [
          'package/a/b/BUILD',
          'package/a/c/BUILD',
        ],
      },),
      root,
    },),
    root,
  },);
}

/** The repository's checkout and tracked source files, read once for the committed case. */
const root = findMonorepoRoot(process.cwd(),);
const committed = await checkoutOf({
  targets: await targetsOfCheckout(root,),
  root,
},);
const committedSourceFiles = [...new Set(await listFilesWithGit({
  repositoryRoot: root,
  filesAskedFor: 'tracked',
  pathspecs: [':(glob)package/*/*/src/**/*.ts',],
},),),];

await describe({
  name: '',
  children: [
    describe({
      name: 'the committed lint.types tasks',
      children: [
        it({
          name: 'every task builds the built exports its sources import',
          fn: async () => {
            /** Findings from reading every committed BUILD and source file. */
            const findings = await typeCheckTasksWhoseBuiltImportsTheyDoNotBuild({
              checkout: committed,
              root,
              sourceFiles: committedSourceFiles,
            },);
            if (findings.length > 0) throw new Error(`${findings.length} type checks read an unbuilt package:\n${findings.join('\n',)}`,);
            expect(findings,).toStrictEqual([],);
          },
          timeout: READING_TIMEOUT_MILLISECONDS,
        },),
      ],
    },),
    describe({
      name: typeCheckTasksWhoseBuiltImportsTheyDoNotBuild.name,
      children: [
        it({
          name: 'names the task, built path, source file and build target to add',
          fn: async () => {
            expect(await withFixture({ readerDependencies: [], }, async function check(fixture,) {
              return await typeCheckTasksWhoseBuiltImportsTheyDoNotBuild({
                checkout: fixture.checkout,
                root: fixture.root,
                sourceFiles: ['package/a/c/src/probe.ts',],
              },);
            },),).toStrictEqual([
              'package/a/c:lint.types does not build package/a/b/dist/final/node/index.d.mts read by '
                + 'package/a/c/src/probe.ts; add "//package/a/b:build", to its execution_dependencies',
            ],);
          },
        },),
        it({
          name: 'passes a task that runs the other package build first',
          fn: async () => {
            expect(await withFixture({ readerDependencies: ['//package/a/b:build',], }, async function check(fixture,) {
              return await typeCheckTasksWhoseBuiltImportsTheyDoNotBuild({
                checkout: fixture.checkout,
                root: fixture.root,
                sourceFiles: ['package/a/c/src/probe.ts',],
              },);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'ignores an import that resolves to the package source',
          fn: async () => {
            expect(await withFixture({
              readerDependencies: [],
              specifier: '@scope/probe/ts',
            }, async function check(fixture,) {
              return await typeCheckTasksWhoseBuiltImportsTheyDoNotBuild({
                checkout: fixture.checkout,
                root: fixture.root,
                sourceFiles: ['package/a/c/src/probe.ts',],
              },);
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
