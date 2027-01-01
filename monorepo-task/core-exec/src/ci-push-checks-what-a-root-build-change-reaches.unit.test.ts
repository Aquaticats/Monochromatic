/**
 The plan's reading of the root `BUILD` by its content: what a change of it reaches, for each check that reads it so, and
 that a change no reading can answer reaches everything.

 A wrong answer of "nobody" is the costly one, because the check then passes without looking, so each way a change can
 reach a package is a case here, on a small invented file and on this repository's own.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  lstatSync,
  readFileSync,
  readlinkSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';

import { selectClosurePackages, } from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  buildDeclarationsOf,
  folderAddressesIn,
  packageInputsOf,
  packageTestStartsOf,
  rootBuildImpactOf,
  rootBuildOfRange,
  rootImpactReadersOf,
  selectTestedPackages,
  testedPackagesOf,
  type RootBuildImpact,
  type RootBuildJob,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  manifestGraphOf,
  planOf,
  runProgram,
  selectOxlintPackages,
  type ChangedPaths,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 A commit the ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);

/**
 One declaration of a target that runs something.

 @param name - the target's name

 @param runnable - what runs it

 @param dependencies - what it runs after

 @returns the declaration's text

 @example
 ```ts
 task({ name: 'test.unit', runnable: '//:node' });
 ```
 */
function task({
  name,
  runnable,
  dependencies = [],
}: {
  readonly name: string;
  readonly runnable: string;
  readonly dependencies?: readonly string[];
},): string {
  return `adhoc_tool(
    name="${name}",
    runnable="${runnable}",
    args=["-e", "\\nrun('a:b')\\n"],
    execution_dependencies=[${dependencies.map(function quoted(address: string,): string {
      return `"${address}"`;
    },)
      .join(', ',)}],
    environment="workspace",
)
`;
}

/**
 An invented root `BUILD`, whose lines a case changes one at a time.
 */
const ROOT = [
  'experimental_workspace_environment(name="workspace")',
  'files(name="sandbox_root_inputs", sources=["pants.toml"])',
  'system_binary(name="node", binary_name="node")',
  'system_binary(name="cargo", binary_name="cargo")',
  'system_binary(name="pnpm", binary_name="pnpm")',
  'adhoc_tool(name="prepare", runnable="//:pnpm")',
  'files(name="workspace_sources_package_a_core", sources=["package/a/core/**"])',
  'files(name="external_inputs_package_b_core", sources=["doc/b.md"])',
  'run_shell_command(name="by-hand", command="true")',
  '',
].join('\n',);

/**
 The invented packages: `a` tests with Node and reads its own list, `b` builds with Cargo, `c` runs `b`'s build before its
 test, and `d` has a `BUILD` file that cannot be followed.
 */
const BUILDS: ReadonlyMap<string, string> = new Map([
  [
    'package/a/core',
    task({
      name: 'test.unit',
      runnable: '//:node',
      dependencies: ['//:workspace_sources_package_a_core',],
    },),
  ],
  [
    'package/b/core',
    task({
      name: 'build',
      runnable: '//:cargo',
    },),
  ],
  [
    'package/c/core',
    task({
      name: 'test.unit',
      runnable: '//:node',
      dependencies: ['//package/b/core:build',],
    },),
  ],
],);

/**
 A job that runs Pants, runs the preparation itself and, for each package, its unit tests and its build.
 */
const JOB: RootBuildJob = {
  ownTexts: ['        run: pants --no-pantsd export-codegen //:prepare',],
  startsOf: function startsOf(folder: string,): readonly string[] {
    return [
      `//${folder}:test.unit`,
      `//${folder}:build`,
    ];
  },
};

/**
 The text of one invented folder's `BUILD` file.

 @param folder - the folder

 @returns the text

 @example
 ```ts
 buildTextOf('package/a/core');
 ```
 */
function buildTextOf(folder: string,): string {
  return BUILDS.get(folder,) ?? '';
}

/**
 What a change of the invented root reaches.

 @param after - the file under test

 @param before - the file at the start of the range

 @param job - what the job runs

 @param folders - the package folders

 @returns the impact

 @example
 ```ts
 impactOf({ after: ROOT });
 ```
 */
function impactOf({
  after,
  before = ROOT,
  job = JOB,
  folders = [...BUILDS.keys(),],
}: {
  readonly after: string;
  readonly before?: string;
  readonly job?: RootBuildJob;
  readonly folders?: readonly string[];
},): RootBuildImpact {
  return rootBuildImpactOf({
    before,
    after,
    job,
    folders,
    buildTextOf,
  },);
}

/**
 The invented root with one text replaced.

 @param from - the text to replace

 @param to - what replaces it

 @returns the changed file

 @throws When the root does not hold the text, so a case can never test an unchanged file

 @example
 ```ts
 changedRoot({ from: 'binary_name="node"', to: 'binary_name="node26"' });
 ```
 */
function changedRoot({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): string {
  if (!ROOT.includes(from,)) throw new Error(`the invented root holds no ${from}`,);
  return ROOT.replace(
    from,
    to,
  );
}

/**
 What reaching nothing looks like.
 */
const NOTHING: RootBuildImpact = {
  all: false,
  reason: '',
  reached: [],
  listed: [],
};

//endregion Fixtures

//region The plan

/**
 Whether the plan of a push that changed the root `BUILD` alone starts one check's job.

 @param id - the check's id

 @param withReader - whether the plan is given a reader for it, which says nothing is reached

 @returns whether the job starts

 @throws When the catalogue holds no such check

 @example
 ```ts
 await plannedRun({ id: 'closure-rust', withReader: true });
 ```
 */
async function plannedRun({
  id,
  withReader,
}: {
  readonly id: string;
  readonly withReader: boolean;
},): Promise<boolean> {
  const [decision,] = await planOf({
    kind: 'push-main',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: CHECK_CATALOGUE.filter(function isThis(candidate: PushCheck,): boolean {
      return candidate.id === id;
    },),
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    cargoFolders: new Set(['package/a/core',],),
    testablePackages: testedPackagesOf({
      buildFiles: new Map([
        [
          'package/a/core',
          'adhoc_tool(\n    name="test.unit",\n)\n',
        ],
      ],),
      tsconfigTexts: new Map(),
      rootBuildText: '',
      otherChecksTasks: [],
      exemptions: [],
    },),
    browserSuites: testedPackagesOf({
      buildFiles: new Map([
        [
          'package/a/core',
          'adhoc_tool(\n    name="test.unit",\n)\n',
        ],
      ],),
      tsconfigTexts: new Map(),
      rootBuildText: '',
      otherChecksTasks: [],
      exemptions: [],
    },),
    recordOf: function recordOf() {
      return {
        kind: 'found',
        commit: BASE,
        state: 'state=0',
        observedAt: new Date(0,),
      };
    },
    changedPathsFrom: async function changed() {
      return {
        start: BASE,
        paths: new Set(['BUILD',],),
      };
    },
    ...(withReader
      ? {
        rootImpactReaders: new Map([
          [
            id,
            async function nothingReached() {
              return NOTHING;
            },
          ],
        ],),
      }
      : {}),
  },);
  if (decision === undefined) throw new Error(`the catalogue holds no ${id}`,);
  return decision.run;
}

//endregion The plan

//region This checkout

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 What Git holds for one path of this checkout: a link's own target, any other file's text, or nothing.

 @param path - the repository-relative path

 @returns that text

 @example
 ```ts
 blobOf('BUILD');
 ```
 */
function blobOf(path: string,): string {
  /**
   Where the path is on disk.
   */
  const onDisk = join(
    REPOSITORY_ROOT,
    path,
  );
  /**
   What stands there, without following a link.
   */
  const stands = lstatSync(
    onDisk,
    { throwIfNoEntry: false, },
  );
  if (stands === undefined) return '';
  return stands.isSymbolicLink() ? readlinkSync(onDisk,) : readFileSync(
    onDisk,
    'utf8',
  );
}

// The check chooser runs at the checkout's root, and reads a file a clean checkout holds from the disk, by its path
// from there. A test runs from its package folder, where those paths name nothing and the check chooser would read no
// package at all.
process.chdir(REPOSITORY_ROOT,);

/**
 Every path Git tracks in this checkout.
 */
const TRACKED: readonly string[] = spawnSync(
  'git',
  [
    'ls-files',
    '-z',
    '--',
    EXCLUDE_GAMES,
  ],
  {
    cwd: REPOSITORY_ROOT,
    encoding: 'utf8',
    maxBuffer: Number.MAX_SAFE_INTEGER,
  },
).stdout
  .split('\0',);

/**
 Every package folder that holds a `BUILD` file.
 */
const PACKAGE_FOLDERS: readonly string[] = TRACKED.filter(function isPackageBuild(path: string,): boolean {
  return path.startsWith('package/',) && path.endsWith('/BUILD',)
    && (path.split('/',)
      .length === 4);
},)
  .map(function folderOfBuild(path: string,): string {
    return path.slice(
      0,
      -'/BUILD'.length,
    );
  },);

/**
 This checkout's root `BUILD`.
 */
const REAL_ROOT = blobOf('BUILD',);

/**
 What can be tested in this checkout.
 */
const TESTABLE = testedPackagesOf({
  buildFiles: new Map(PACKAGE_FOLDERS.map(function entryOf(folder: string,) {
    return [
      folder,
      blobOf(`${folder}/BUILD`,),
    ] as const;
  },),),
  tsconfigTexts: new Map(),
  rootBuildText: REAL_ROOT,
  otherChecksTasks: [],
  exemptions: [],
},);

/**
 What a change of this checkout's root `BUILD` reaches for one check, read as the check chooser reads it.

 @param check - the check's id

 @param name - the root target whose declaration the change alters

 @returns the impact

 @throws When the root declares no such target or the check has no reader, so a case can never test nothing

 @example
 ```ts
 await realImpactOf({ check: 'package-tests', name: 'node' });
 ```
 */
async function realImpactOf({
  check,
  name,
}: {
  readonly check: string;
  readonly name: string;
},): Promise<RootBuildImpact> {
  /**
   The declaration's own opening, which the change adds an argument to.
   */
  const opening = `name="${name}"`;
  if (!REAL_ROOT.includes(opening,)) throw new Error(`the root BUILD declares no ${name}`,);
  /**
   The reader the check chooser would use for the check, over a range whose start holds a different root.
   */
  const read = rootImpactReadersOf({
    testable: TESTABLE,
    folders: PACKAGE_FOLDERS,
    buildTextOf: function textOfBuild(folder: string,): string {
      return folder === '' ? REAL_ROOT : blobOf(`${folder}/BUILD`,);
    },
    textsOf: async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
      return new Map(paths.map(function entryOf(path: string,) {
        return [
          path,
          blobOf(path,),
        ] as const;
      },)
        .filter(function holdsText(entry,): boolean {
          return entry[1] !== '';
        },),);
    },
    textAt: async function textAt(): Promise<string> {
      return REAL_ROOT.replace(
        opening,
        `${opening}, description="changed"`,
      );
    },
    folderOfName: manifestGraphOf(PACKAGE_FOLDERS.map(function manifestOfFolder(folder: string,) {
      return {
        path: `${folder}/package.json`,
        text: blobOf(`${folder}/package.json`,),
      };
    },)
      .filter(function holdsText(file,): boolean {
        return file.text !== '';
      },),)
      .folderOfName,
  },)
    .get(check,);
  if (read === undefined) throw new Error(`no reader for ${check}`,);
  return await read(BASE,);
}

//endregion This checkout

await describe({
  name: '',
  children: [
    describe({
      name: buildDeclarationsOf.name,
      children: [
        it({
          name: 'reads a script of many lines that calls functions as one declaration, comments and layout aside',
          fn: async () => {
            /**
             A target whose script holds a call at the start of a line, a bracket, a hash and quotes.
             */
            const text = [
              '# a comment before',
              'adhoc_tool(',
              '    name="a",',
              '    args=["""',
              'run(")")  # not a comment',
              String.raw`""", '\''],`,
              '    runnable="//:node",  # why',
              ')',
              'files(name="b", sources=[":a"])',
            ].join('\n',);
            const read = buildDeclarationsOf(text,);
            expect(buildDeclarationsOf(text,),).toBe(read,);
            expect(read.present,).toBe(true,);
            if (!read.present) return;
            expect(read.value
              .map(function nameOf(declaration,): string {
                return declaration.name;
              },),).toStrictEqual([
                'a',
                'b',
              ],);
            expect(read.value[0]?.text,).toContain('# not a comment',);
            expect(read.value[0]?.text,).not.toContain('why',);
            expect(read.value[0]?.references,).toStrictEqual(['//:node',],);
            expect(read.value[1]?.references,).toStrictEqual([':a',],);
          },
        },),
        it({
          name: 'keeps the comma that makes a tuple of one apart from no comma',
          fn: async () => {
            /**
             The declaration's text as read.

             @param text - a file of one declaration

             @returns the text, or an empty one

             @example
             ```ts
             textOf('files(name="a")');
             ```
             */
            function textOf(text: string,): string {
              const read = buildDeclarationsOf(text,);
              return read.present ? read.value[0]?.text ?? '' : '';
            }
            expect(textOf('files(name="a", x=("y",))',),).not.toBe(textOf('files(name="a", x=("y"))',),);
            expect(textOf('files(name="a", x=["y",], z={"k": 1,},)',),)
              .toBe(textOf('files(name="a", x=["y"], z={"k": 1})',),);
          },
        },),
        it({
          name: 'gives the addresses with a folder that any text holds, and the environment as a target of the root',
          fn: async () => {
            expect(folderAddressesIn('run: pants run //:a.b and //package/c/d:e, not https://host/path or // f',),)
              .toStrictEqual([
                '//:a.b',
                '//package/c/d:e',
              ],);
            const read = buildDeclarationsOf('adhoc_tool(name="a", environment="workspace")',);
            expect(read.present && (read.value[0]?.references.join(' ',) === '//:workspace'),).toBe(true,);
          },
        },),
        it({
          name: 'answers nothing for a text it cannot follow',
          fn: async () => {
            for (const text of [
              'for x in y:',
              'files(name="a"',
              'files(name="a)',
              'files(name="""a")',
              'files',
              'files(name="a"))',
            ]) expect(buildDeclarationsOf(text,).present,).toBe(false,);
          },
        },),
        it({
          name: 'reads a variable whose value is a list, a dictionary, a string, a number or another name',
          fn: async () => {
            const read = buildDeclarationsOf([
              '_list = ["a", "b"]',
              '_dict = {"k": 1}',
              '_text = "hello"',
              '_number = 900',
              '_same = _list',
              'adhoc_tool(name="t", args=_list, tags=_dict, note=_text, timeout=_number, extra=_same)',
            ].join('\n',),);
            expect(read.present,).toBe(true,);
            if (!read.present) return;
            const text = read.value[0]?.text ?? '';
            expect(text,).toContain('args = [ "a" , "b" ]',);
            expect(text,).toContain('tags = { "k" : 1 }',);
            expect(text,).toContain('note = "hello"',);
            expect(text,).toContain('timeout = 900',);
            expect(text,).toContain('extra = [ "a" , "b" ]',);
          },
        },),
        it({
          name: 'reads a variable whose value names another variable',
          fn: async () => {
            const read = buildDeclarationsOf([
              '_base = ["run"]',
              '_container = _base + ["--rm"]',
              '_env = "work" + "space"',
              'adhoc_tool(name="t", args=_container, environment=_env)',
            ].join('\n',),);
            expect(read.present,).toBe(true,);
            if (!read.present) return;
            const [declaration,] = read.value;
            expect(declaration?.text,).toContain('"run"',);
            expect(declaration?.text,).toContain('"--rm"',);
            expect(declaration?.references,).toStrictEqual(['//:workspace',],);
          },
        },),
        it({
          name: 'changes exactly the declarations that use a changed variable',
          fn: async () => {
            const before = buildDeclarationsOf([
              '_value = ["a"]',
              '_dep = ":a"',
              'files(name="uses", sources=_value + [_dep])',
              'files(name="other", sources=["b"])',
            ].join('\n',),);
            const after = buildDeclarationsOf([
              '_value = ["z"]',
              '_dep = ":b"',
              'files(name="uses", sources=_value + [_dep])',
              'files(name="other", sources=["b"])',
            ].join('\n',),);
            expect(before.present && after.present,).toBe(true,);
            if ((!before.present) || (!after.present)) return;
            expect(before.value[0]?.text,).not.toBe(after.value[0]?.text,);
            expect(before.value[0]?.references,).toStrictEqual([':a',],);
            expect(after.value[0]?.references,).toStrictEqual([':b',],);
            expect(before.value[1]?.text,).toBe(after.value[1]?.text,);
            expect(before.value[1]?.references,).toStrictEqual(after.value[1]?.references,);
          },
        },),
        it({
          name: 'does not read a variable name inside a string or as an argument name',
          fn: async () => {
            const read = buildDeclarationsOf([
              '_tool = "//:node"',
              'args = ["v"]',
              'adhoc_tool(name="_tool", description="_tool", args=["_tool"], runnable="//:cargo")',
              'files(name="b", args=args)',
            ].join('\n',),);
            expect(read.present,).toBe(true,);
            if (!read.present) return;
            expect(read.value[0]?.name,).toBe('_tool',);
            expect(read.value[0]?.text,).toContain('"_tool"',);
            expect(read.value[0]?.references,).toStrictEqual(['//:cargo',],);
            expect(read.value[1]?.text,).toContain('args = [ "v" ]',);
            expect(read.value[1]?.text,).not.toContain('[ "v" ] =',);
          },
        },),
        it({
          name: 'answers the line and word of an unreadable statement, and leaves a comprehension unread',
          fn: async () => {
            for (const [text, line, word,] of [
              ['# comment\nfiles(name="a")\nfor name in names:\n    pass\n', 3, 'for',],
              ['files(name="a")\nif True:\n    pass\n', 2, 'if',],
              ['files(name="a")\nif (True):\n    pass\n', 2, 'if',],
              ['files(name="a")\n\ndef helper():\n    pass\n', 3, 'def',],
              ['files(name="a")\nvalues = [name for name in names]\n', 2, 'for',],
            ] as const) {
              const read = buildDeclarationsOf(text,);
              expect(read.present,).toBe(false,);
              if (read.present) continue;
              expect({
                line: read.line,
                word: read.word,
              },).toStrictEqual({
                line,
                word,
              },);
            }
            expect(buildDeclarationsOf('files(name="a")\n[name for name in names]\n',).present,).toBe(false,);
          },
        },),
        it({
          name: 'keeps quotes, brackets and hashes inside strings from ending a value, and rejects an unclosed bracket',
          fn: async () => {
            const read = buildDeclarationsOf([
              String.raw`_value = "a ] # \" b ("`,
              String.raw`adhoc_tool(name="t", args=[_value, "(", "[", "{", "]", "}", "#", "'"])`,
            ].join('\n',),);
            expect(read.present,).toBe(true,);
            if (!read.present) return;
            const text = read.value[0]?.text ?? '';
            expect(text,).toContain('a ] #',);
            expect(text,).toContain('"["',);
            expect(text,).toContain('"{"',);
            expect(text,).toContain('"}"',);
            expect(buildDeclarationsOf('_value = ["a"',).present,).toBe(false,);
            expect(buildDeclarationsOf('_value = ["a"\nadhoc_tool(name="t")',).present,).toBe(false,);
          },
        },),
        it({
          name: 'reads every BUILD file of this repository, none of them naming a target twice',
          fn: async () => {
            /**
             Each file that the reader cannot follow, with its line and word, or that names a target twice.
             */
            const unread = TRACKED.filter(function isBuild(path: string,): boolean {
              return (path === 'BUILD') || path.endsWith('/BUILD',);
            },)
              .flatMap(function fails(path: string,): readonly string[] {
                const read = buildDeclarationsOf(blobOf(path,),);
                if (!read.present) return [`${path}:${String(read.line,)}: ${read.word}`,];
                /**
                 The names the file gives.
                 */
                const names = read.value
                  .map(function nameOf(declaration,): string {
                    return declaration.name;
                  },)
                  .filter(function isNamed(name: string,): boolean {
                    return name !== '';
                  },);
                return new Set(names,).size !== names.length ? [`${path}: a target name stands twice`,] : [];
              },);
            expect(unread,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: rootBuildImpactOf.name,
      children: [
        it({
          name: 'reaches every package when a target the job itself runs changes, or one that target names',
          fn: async () => {
            for (const after of [
              changedRoot({
                from: 'runnable="//:pnpm"',
                to: 'runnable="//:node"',
              },),
              changedRoot({
                from: 'binary_name="pnpm"',
                to: 'binary_name="pnpm11"',
              },),
              changedRoot({
                from: 'sources=["pants.toml"]',
                to: 'sources=["pants.toml", "new.json"]',
              },),
            ]) {
              expect(impactOf({ after, },).all,).toBe(true,);
              expect(impactOf({ after, },).reason,).toContain('which the job itself runs',);
            }
            expect(impactOf({
              after: changedRoot({
                from: 'experimental_workspace_environment(name="workspace")',
                to: 'experimental_workspace_environment(name="workspace", description="changed")',
              },),
              job: {
                ...JOB,
                ownTexts: ['workspace = "//:workspace"',],
              },
            },).all,).toBe(true,);
          },
        },),
        it({
          name: 'reaches the packages whose run names a changed tool, through their own targets or another package\'s',
          fn: async () => {
            expect(impactOf({
              after: changedRoot({
                from: 'binary_name="cargo"',
                to: 'binary_name="cargo-nightly"',
              },),
            },),).toStrictEqual({
              all: false,
              reason: '',
              reached: [
                'package/b/core',
                'package/c/core',
              ],
              listed: [],
            },);
            expect(impactOf({
              after: changedRoot({
                from: 'binary_name="node"',
                to: 'binary_name="node26"',
              },),
            },).reached,).toStrictEqual([
              'package/a/core',
              'package/c/core',
            ],);
          },
        },),
        it({
          name: 'keeps reaching the packages that name a removed target',
          fn: async () => {
            expect(impactOf({
              after: changedRoot({
                from: 'system_binary(name="cargo", binary_name="cargo")\n',
                to: '',
              },),
            },).reached,).toStrictEqual([
              'package/b/core',
              'package/c/core',
            ],);
          },
        },),
        it({
          name: 'gives a changed list of files to the package it is for, whether or not a target names the list',
          fn: async () => {
            expect(impactOf({
              after: changedRoot({
                from: '["package/a/core/**"]',
                to: '["package/a/core/**", "doc/a.md"]',
              },),
            },),).toStrictEqual({
              ...NOTHING,
              listed: ['package/a/core',],
            },);
            expect(impactOf({
              after: changedRoot({
                from: '["doc/b.md"]',
                to: '["doc/other.md"]',
              },),
            },),).toStrictEqual({
              ...NOTHING,
              listed: ['package/b/core',],
            },);
          },
        },),
        it({
          name: 'reaches nothing when no run names what changed: a task run by hand, a new target, a comment, a layout',
          fn: async () => {
            for (const after of [
              ROOT,
              changedRoot({
                from: 'command="true"',
                to: 'command="false"',
              },),
              `${ROOT}files(name="new", sources=["x"])\n`,
              `# why\n${ROOT}`,
              changedRoot({
                from: 'name="node", ',
                to: 'name="node",\n    ',
              },),
              // One item to a line, as a formatter writes a list and a call, with the commas that brings.
              changedRoot({
                from: 'files(name="sandbox_root_inputs", sources=["pants.toml"])',
                to: 'files(\n    name="sandbox_root_inputs",\n    sources=[\n        "pants.toml",\n    ],\n)',
              },),
              changedRoot({
                from: 'name="prepare", runnable',
                to: 'name="prepare",runnable',
              },),
            ]) expect(impactOf({ after, },),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'leaves the lists every test is given alone for a job that runs no Pants',
          fn: async () => {
            expect(impactOf({
              after: changedRoot({
                from: 'sources=["pants.toml"]',
                to: 'sources=["pants.toml", "new.json"]',
              },),
              job: {
                ownTexts: [],
                startsOf: function noTargets(): readonly string[] {
                  return [];
                },
              },
            },),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'reaches a package whose own BUILD file cannot be followed on any change of a target',
          fn: async () => {
            expect(rootBuildImpactOf({
              before: ROOT,
              after: changedRoot({
                from: 'command="true"',
                to: 'command="false"',
              },),
              job: JOB,
              folders: ['package/d/core',],
              buildTextOf: function broken(): string {
                return 'adhoc_tool(name="test.unit"';
              },
            },),).toStrictEqual({
              ...NOTHING,
              reached: ['package/d/core',],
            },);
          },
        },),
        it({
          name: 'reaches every package when either file cannot be read as targets',
          fn: async () => {
            for (const [before, after,] of [
              [
                '',
                ROOT,
              ],
              [
                ROOT,
                '',
              ],
              [
                ROOT,
                `${ROOT}for x in y:\n`,
              ],
              [
                ROOT,
                `${ROOT}system_binary(name="node", binary_name="node")\n`,
              ],
              [
                ROOT,
                '# only a comment\n',
              ],
            ] as const) {
              expect(impactOf({
                before,
                after,
              },).reason,).toBe('BUILD cannot be read as targets',);
            }
            expect(impactOf({ after: `${ROOT}__defaults__({"timeout": 1})\n`, },).reason,)
              .toBe('BUILD changed a declaration with no name',);
          },
        },),
      ],
    },),
    describe({
      name: rootBuildOfRange.name,
      children: [
        it({
          name: 'asks the reader only for a range from a commit that changed the root BUILD',
          fn: async () => {
            /**
             The commits the reader was asked about.
             */
            const asked: string[] = [];
            /**
             A reader that notes what it was asked.

             @param start - the commit asked about

             @returns nothing reached

             @example
             ```ts
             await impactFrom(BASE);
             ```
             */
            async function impactFrom(start: string,): Promise<RootBuildImpact> {
              asked.push(start,);
              return NOTHING;
            }
            /**
             A range of some paths.

             @param paths - the paths

             @param start - where it starts

             @returns the range

             @example
             ```ts
             rangeOf({ paths: ['BUILD'] });
             ```
             */
            function rangeOf({
              paths,
              start = BASE,
            }: {
              readonly paths: readonly string[];
              readonly start?: string;
            },): ChangedPaths {
              return {
                start,
                paths: new Set(paths,),
              };
            }
            expect(await rootBuildOfRange({
              changed: rangeOf({ paths: ['pants.toml',], },),
              impactFrom,
            },),).toStrictEqual({},);
            expect(await rootBuildOfRange({
              changed: rangeOf({
                paths: ['BUILD',],
                start: 'whole-tree',
              },),
              impactFrom,
            },),).toStrictEqual({},);
            expect(await rootBuildOfRange({ changed: rangeOf({ paths: ['BUILD',], },), },),).toStrictEqual({},);
            expect(await rootBuildOfRange({
              changed: rangeOf({ paths: ['BUILD',], },),
              impactFrom,
            },),).toStrictEqual({ rootBuild: NOTHING, },);
            expect(asked,).toStrictEqual([BASE,],);
          },
        },),
      ],
    },),
    describe({
      name: 'each check\'s selection with the root BUILD read by content',
      children: [
        it({
          name: 'tests what the change reaches and what depends on it, everything when the reading says so or is missing',
          fn: async () => {
            /**
             Three packages, the third depending on the second.
             */
            const testable = testedPackagesOf({
              buildFiles: new Map([...BUILDS.keys(),].map(function entryOf(folder: string,) {
                return [
                  folder,
                  'adhoc_tool(\n    name="test.unit",\n)\n',
                ] as const;
              },),),
              tsconfigTexts: new Map(),
              rootBuildText: '',
              otherChecksTasks: [],
              exemptions: [],
            },);
            /**
             What one reading selects for a change of the root BUILD alone.

             @param rootBuild - the reading, or nothing

             @returns the selection

             @example
             ```ts
             await selected(NOTHING);
             ```
             */
            async function selected(rootBuild?: RootBuildImpact,) {
              return await selectTestedPackages({
                changed: {
                  start: BASE,
                  paths: new Set(['BUILD',],),
                },
                redPackages: [],
                graph: {
                  folderOfName: new Map(),
                  declares: new Map([
                    [
                      'package/c/core',
                      ['package/b/core',],
                    ],
                  ],),
                },
                testable,
                headCommit: HEAD,
                textAt: async function nothing() {
                  return '';
                },
                ...(rootBuild === undefined ? {} : { rootBuild, }),
              },);
            }
            expect((await selected(NOTHING,)).packages,).toStrictEqual([],);
            expect((await selected({
              ...NOTHING,
              reached: ['package/b/core',],
            },)).packages,).toStrictEqual([
              'package/b/core',
              'package/c/core',
            ],);
            expect((await selected({
              ...NOTHING,
              listed: ['package/b/core',],
            },)).packages,).toStrictEqual(['package/b/core',],);
            expect((await selected({
              ...NOTHING,
              all: true,
              reason: 'why',
            },)),).toStrictEqual({
              all: true,
              packages: [],
              reason: 'why, so it tests every package',
            },);
            expect((await selected()).all,).toBe(true,);
          },
        },),
        it({
          name: 'lints what the change reaches and what depends on it, only folders with the task',
          fn: async () => {
            /**
             What one reading selects for a change of the root BUILD alone.

             @param rootBuild - the reading, or nothing

             @returns the selection

             @example
             ```ts
             selected(NOTHING);
             ```
             */
            function selected(rootBuild?: RootBuildImpact,) {
              return selectOxlintPackages({
                changed: {
                  start: BASE,
                  paths: new Set(['BUILD',],),
                },
                graph: {
                  folderOfName: new Map(),
                  declares: new Map([
                    [
                      'package/c/core',
                      ['package/b/core',],
                    ],
                  ],),
                },
                redPackages: [],
                lintable: {
                  linted: new Set([
                    'package/a/core',
                    'package/c/core',
                  ],),
                  present: new Set(BUILDS.keys(),),
                },
                ...(rootBuild === undefined ? {} : { rootBuild, }),
              },);
            }
            expect(selected(NOTHING,),).toStrictEqual({
              all: false,
              packages: [],
            },);
            expect(selected({
              ...NOTHING,
              reached: ['package/b/core',],
              listed: ['package/a/core',],
            },).packages,).toStrictEqual([
              'package/a/core',
              'package/c/core',
            ],);
            expect(selected({
              ...NOTHING,
              all: true,
              reason: 'why',
            },),).toStrictEqual({
              all: true,
              packages: [],
              reason: 'why, so it lints every package',
            },);
            expect(selected().all,).toBe(true,);
          },
        },),
        it({
          name: 'checks the crates the change reaches or lists, and every crate when the reading says so or is missing',
          fn: async () => {
            /**
             What one reading selects for a change of the root BUILD alone.

             @param rootBuild - the reading, or nothing

             @returns the selection

             @example
             ```ts
             selected(NOTHING);
             ```
             */
            function selected(rootBuild?: RootBuildImpact,) {
              return selectClosurePackages({
                changed: {
                  start: BASE,
                  paths: new Set(['BUILD',],),
                },
                graph: {
                  folderOfName: new Map(),
                  declares: new Map([
                    [
                      'package/c/core',
                      ['package/b/core',],
                    ],
                  ],),
                },
                cargoFolders: new Set([
                  'package/a/core',
                  'package/b/core',
                  'package/c/core',
                ],),
                redPackages: [],
                ...(rootBuild === undefined ? {} : { rootBuild, }),
              },);
            }
            expect(selected(NOTHING,),).toStrictEqual({
              all: false,
              packages: [],
            },);
            expect(selected({
              ...NOTHING,
              reached: ['package/b/core',],
              listed: [
                'package/a/core',
                'package/no/crate',
              ],
            },).packages,).toStrictEqual([
              'package/a/core',
              'package/b/core',
              'package/c/core',
            ],);
            expect(selected({
              ...NOTHING,
              all: true,
              reason: 'why',
            },).reason,).toBe('why, so it checks every Rust package',);
            expect(selected().all,).toBe(true,);
          },
        },),
        it({
          name: 'hands each check its own reader through the plan',
          fn: async () => {
            for (const id of [
              'package-tests',
              'browser-tests',
              'oxlint-packages',
              'closure-rust',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each check is its own case, and one at a time keeps a failure readable
              expect((await plannedRun({
                id,
                withReader: true,
              },)),).toBe(false,);
              // oxlint-disable-next-line eslint/no-await-in-loop -- the same check without a reader, right after it
              expect((await plannedRun({
                id,
                withReader: false,
              },)),).toBe(true,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'this repository\'s own root BUILD',
      children: [
        it({
          name: 'counts a package\'s other test tasks and other lint tasks among what its run reaches',
          fn: async () => {
            const [first,] = TESTABLE.tested
              .values();
            if (first === undefined) throw new Error('the repository holds no package the check tests',);
            const starts = packageTestStartsOf({
              folder: 'package/demo/one',
              testable: {
                ...TESTABLE,
                tested: new Map([[
                  'package/demo/one',
                  {
                    ...first,
                    testTasks: ['//package/demo/one:test:scripts',],
                    lintTasks: ['//package/demo/one:lint:cover',],
                  },
                ],],),
              },
            },);
            expect(starts,).toContain('//package/demo/one:test.scripts',);
            expect(starts,).toContain('//package/demo/one:lint.cover',);
          },
        },),
        it({
          name: 'tests every package when what every run uses changes, and only a package when its list does',
          fn: async () => {
            for (const name of [
              'node',
              'pnpm',
              'workspace',
              'sandbox_root_inputs',
              'prepare.pnpm',
              'gitignore',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each target is its own case, and one at a time keeps a failure readable
              expect((await realImpactOf({
                check: 'package-tests',
                name,
              },)).all,).toBe(true,);
            }
            expect(await realImpactOf({
              check: 'package-tests',
              name: 'workspace_sources_package_or-throw_core',
            },),).toStrictEqual({
              ...NOTHING,
              listed: ['package/or-throw/core',],
            },);
            expect(await realImpactOf({
              check: 'package-tests',
              name: 'check.files',
            },),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'lints every package when what every lint uses changes, and nobody for a task no lint runs',
          fn: async () => {
            for (const name of [
              'node',
              'prepare.pnpm',
              'gitignore',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each target is its own case, and one at a time keeps a failure readable
              expect((await realImpactOf({
                check: 'oxlint-packages',
                name,
              },)).all,).toBe(true,);
            }
            expect(await realImpactOf({
              check: 'oxlint-packages',
              name: 'check.files',
            },),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'runs every browser suite when what starts them changes, and only a package\'s when its list does',
          fn: async () => {
            for (const name of [
              'test.browser',
              'prepare.pnpm',
              'node',
              'sandbox_root_inputs',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each target is its own case, and one at a time keeps a failure readable
              expect((await realImpactOf({
                check: 'browser-tests',
                name,
              },)).all,).toBe(true,);
            }
            expect(await realImpactOf({
              check: 'browser-tests',
              name: 'workspace_sources_package_or-throw_core',
            },),).toStrictEqual({
              ...NOTHING,
              listed: ['package/or-throw/core',],
            },);
            expect(await realImpactOf({
              check: 'browser-tests',
              name: 'check.files',
            },),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'checks no crate for the closure rule on a change of a target, because its job runs no Pants',
          fn: async () => {
            for (const name of [
              'cargo',
              'node',
              'gitignore',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each target is its own case, and one at a time keeps a failure readable
              expect(await realImpactOf({
                check: 'closure-rust',
                name,
              },),).toStrictEqual(NOTHING,);
            }
          },
        },),
        it({
          name: 'is read by the plan for the commit under test, and a range from that commit reaches nothing',
          fn: async () => {
            /**
             The commit the checkout stands at.
             */
            const head = spawnSync(
              'git',
              [
                'rev-parse',
                'HEAD',
              ],
              {
                cwd: REPOSITORY_ROOT,
                encoding: 'utf8',
              },
            ).stdout
              .trim();
            /**
             What the check chooser reads of that commit, with Git run in this checkout.
             */
            const inputs = await packageInputsOf({
              commit: head,
              runner: async function inCheckout(request,) {
                return await runProgram({
                  ...request,
                  args: [
                    '-C',
                    REPOSITORY_ROOT,
                    ...request.args,
                  ],
                },);
              },
              namedChecks: '',
              manifests: [],
            },);
            // A plan that read no package would answer every reader with nothing reached.
            expect(inputs.testablePackages
              .tested
              .size,).toBeGreaterThan(0,);
            for (const id of [
              'package-tests',
              'browser-tests',
              'oxlint-packages',
              'closure-rust',
              'build-p-map',
              'fs-id-linux',
            ]) expect([...inputs.rootImpactReaders
              .keys(),],).toContain(id,);
            expect([...inputs.rootImpactReaders
              .keys(),],).not.toContain('rust-lint',);
            expect(await inputs.rootImpactReaders
              .get('package-tests',)
              ?.(head,),).toStrictEqual(NOTHING,);
          },
        },),
        it({
          name: 'is compared within a minute, which a comparison that reads the files once stays far under',
          fn: async () => {
            /**
             When the comparison started.
             */
            const started = performance.now();
            await realImpactOf({
              check: 'package-tests',
              name: 'check.files',
            },);
            expect(performance.now() - started,).toBeLessThan(60_000,);
          },
        },),
      ],
    },),
  ],
},);
