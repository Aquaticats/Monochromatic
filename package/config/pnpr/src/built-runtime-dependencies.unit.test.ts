/**
 Unit tests for finding the workspace packages a package's built files load, which must be built before its tests run.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  dependenciesLoadedByBuild,
  testIfDeclared,
  type WorkspaceEntry,
  workspaceDependencyNames,
} from '../dist/final/node/index.mjs';

import {
  BUILD_WITH_UNIT_TEST,
  fixtureRepository,
} from './package-test-fixtures.ts';

//region Fixtures

/**
 Workspace entry of one fixture package.

 @param id - Short name, used for the package name and directory.

 @param manifest - Manifest fields beside the name.

 @returns The entry.

 @example
 ```ts
 entryOf({ id: 'a', manifest: { dependencies: {} } });
 ```
 */
function entryOf(
  {
    id,
    manifest = {},
  }: {
    readonly id: string;
    readonly manifest?: Readonly<Record<string, unknown>>;
  },
): WorkspaceEntry {
  return {
    name: `@monochromatic-dev/${id}`,
    directory: `package/example/${id}`,
    manifest: {
      name: `@monochromatic-dev/${id}`,
      ...manifest,
    },
  };
}

/**
 A package whose build loads `loaded` but not `inlined`, both runtime dependencies, and `tool`, a development one.
 */
const APP: WorkspaceEntry = entryOf({
  id: 'app',
  manifest: {
    dependencies: {
      '@monochromatic-dev/loaded': 'workspace:*',
      '@monochromatic-dev/inlined': 'workspace:*',
      'left-pad': '1.0.0',
    },
    devDependencies: { '@monochromatic-dev/tool': 'workspace:*', },
  },
},);

/**
 The dependency `app` loads, which loads one of its own.
 */
const LOADED: WorkspaceEntry = entryOf({
  id: 'loaded',
  manifest: { peerDependencies: { '@monochromatic-dev/deeper': 'workspace:*', }, },
},);

/**
 Every package of the cases by name.
 */
const WORKSPACE: ReadonlyMap<string, WorkspaceEntry> = new Map([
  APP,
  LOADED,
  entryOf({ id: 'inlined', },),
  entryOf({ id: 'tool', },),
  entryOf({ id: 'deeper', },),
].map(function toPair(entry,) {
  return [
    entry.name,
    entry,
  ] as const;
},),);

/**
 Built files of the cases: `app` imports a subpath of `loaded` and only mentions `inlined`,
 and `loaded` imports `deeper`.
 */
const BUILT: Readonly<Record<string, string>> = {
  'package/example/app/dist/final/node/index.mjs':
    'import { a } from "@monochromatic-dev/loaded/sub";\nimport { t } from "@monochromatic-dev/tool";\n// @monochromatic-dev/inlined is bundled here\n',
  'package/example/loaded/dist/final/node/index.mjs': "import { d } from '@monochromatic-dev/deeper';\n",
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: dependenciesLoadedByBuild.name,
      children: [
        it({
          name: 'lists the runtime dependencies the built files load, and theirs in turn, and no other',
          fn: async () => {
            await using repository = await fixtureRepository(BUILT,);
            const needed = await dependenciesLoadedByBuild({
              entry: APP,
              repositoryRoot: repository.root,
              workspace: WORKSPACE,
            },);
            expect(needed.map(function toName(entry,) {
              return entry.name;
            },),).toEqual([
              '@monochromatic-dev/loaded',
              '@monochromatic-dev/deeper',
            ],);
          },
        },),
        it({
          name: 'lists nothing for a package with no built files',
          fn: async () => {
            await using repository = await fixtureRepository({},);
            expect(await dependenciesLoadedByBuild({
              entry: APP,
              repositoryRoot: repository.root,
              workspace: WORKSPACE,
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: workspaceDependencyNames.name,
      children: [
        it({
          name: 'names workspace packages of the runtime dependency fields only',
          fn: async () => {
            expect(workspaceDependencyNames({
              entry: APP,
              workspace: WORKSPACE,
            },),).toEqual([
              '@monochromatic-dev/loaded',
              '@monochromatic-dev/inlined',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: testIfDeclared.name,
      children: [
        it({
          name: 'builds what the built files load before it runs the test task',
          fn: async () => {
            await using repository = await fixtureRepository({
              ...BUILT,
              'package/example/app/BUILD': BUILD_WITH_UNIT_TEST,
              'package/example/app/package.json': JSON.stringify(APP.manifest,),
              'package/example/loaded/package.json': JSON.stringify(LOADED.manifest,),
              'package/example/deeper/package.json': JSON.stringify({ name: '@monochromatic-dev/deeper', },),
              'package/example/inlined/package.json': JSON.stringify({ name: '@monochromatic-dev/inlined', },),
            },);
            const steps: string[] = [];
            await testIfDeclared({
              entry: APP,
              repositoryRoot: repository.root,
              build: async function build({ entry, },) {
                steps.push(`build ${entry.name}`,);
              },
              run: async function run({ args, },) {
                steps.push(`run ${args.at(-1,)}`,);
                return {
                  succeeded: true,
                  lines: [],
                };
              },
            },);
            expect(steps,).toEqual([
              'build @monochromatic-dev/loaded',
              'build @monochromatic-dev/deeper',
              'run //package/example/app:test.unit',
            ],);
          },
        },),
      ],
    },),
  ],
},);
