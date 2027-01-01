/**
 Controls for the check that a path crate a released Mac program reaches is linted for the Mac: which programs the
 release registry names for the Mac, which path crates each reaches in `cargo metadata` without test-only edges, what
 the Rust lint job does about a reached crate, and which crates a manifest or lock change selects.

 Most cases hand the graph in, so they need no Cargo and no checkout.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { posix, } from 'node:path';

import {
  crateLintTargetsOf,
  lintCrates,
  otherSystemLintsOf,
  releasedMacClosureOfManifests,
  releasedMacReachOf,
  releasedProgramFoldersOf,
  RELEASE_REGISTRY_PATH,
  selectRustLintCrates,
  type OtherSystemLint,
  type ReleasedMacReach,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';

//region Fixtures

/**
 The registry of releases, with one program released for the Mac and one only for Linux.
 */
const REGISTRY = JSON.stringify({
  'mac-program': {
    crateDir: 'package/prog/cli',
    githubRelease: { builds: { 'aarch64-apple-darwin': 'mac-runner', 'x86_64-unknown-linux-gnu': 'linux-runner', }, },
  },
  'linux-program': {
    crateDir: 'package/only-linux/cli',
    githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'linux-runner', }, },
  },
},);

/**
 The folder of the reachable crate.
 */
const LIBRARY = 'package/lib/a';

/**
 The folder of the crate beyond it.
 */
const DEEP = 'package/lib/b';

/**
 The folder of an unreachable crate.
 */
const OTHER = 'package/other/core';

/**
 The folder of the released Mac program.
 */
const PROGRAM = 'package/prog/cli';

/**
 A crate's host Clippy target, a stand-in for its `BUILD` file.
 */
const HOST_ONLY_BUILD = `adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources"],
)
`;

/**
 The same crate with a Clippy command naming the Mac's compiler target.
 */
const MAC_DECLARING_BUILD = `adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--target", "aarch64-apple-darwin", "--", "--deny", "warnings"],
    execution_dependencies=[":sources"],
)
`;

/**
 One path crate reached for the Mac.
 */
const REACH: ReleasedMacReach = new Map([[
  LIBRARY,
  {
    program: PROGRAM,
    way: [PROGRAM, LIBRARY,],
  },
],]);

/**
 A `cargo metadata` answer for a chain of local packages, with edges that name whether each is a test dependency.

 @param edges - each dependency and its Cargo kind (`dev` for a test-only one, `normal` for a runtime one)

 @returns the metadata document

 @example
 ```ts
 metadataOf({ edges: { 'package/prog/cli': [{ to: 'package/lib/a', kind: 'normal' }] } });
 ```
 */
function metadataOf({ edges, }: {
  readonly edges: Readonly<Record<string, readonly { readonly to: string; readonly kind: 'dev' | 'normal'; }[]>>;
},) {
  /**
   Every folder in the fixture.
   */
  const folders = [PROGRAM, LIBRARY, DEEP, OTHER,];
  return {
    packages: folders.map(function packageOf(folder: string,) {
      return {
        id: folder,
        name: folder.replaceAll('/', '-',),
        manifest_path: `/repo/${folder}/Cargo.toml`,
      };
    },),
    resolve: {
      nodes: folders.map(function nodeOf(folder: string,) {
        return {
          id: folder,
          deps: (edges[folder] ?? []).map(function depOf({ to, kind, },) {
            return {
              pkg: to,
              dep_kinds: [{ kind: kind === 'dev' ? 'dev' : null, target: null, },],
            };
          },),
        };
      },),
    },
  };
}

/**
 The decision for a range that changed the paths named.

 @param paths - the changed paths

 @param declares - each crate's path dependencies in the manifest graph

 @returns the selected crates, ordered

 @example
 ```ts
 await selectedAfter({ paths: ['package/prog/cli/Cargo.toml'] });
 ```
 */
async function selectedAfter({
  paths,
  declares,
}: {
  readonly paths: readonly string[];
  readonly declares: Readonly<Record<string, readonly string[]>>;
},): Promise<readonly string[]> {
  /**
   The crates of the fixture tree.
   */
  const cargoFolders = new Set([PROGRAM, LIBRARY, DEEP, OTHER,],);
  /**
   The plan's selection.
   */
  const selection = await selectRustLintCrates({
    changed: {
      start: 'a'.repeat(40,),
      paths: new Set(paths,),
    },
    redPackages: [],
    graph: {
      folderOfName: new Map(),
      declares: new Map(Object.entries(declares,),),
    },
    cargoFolders,
    headCommit: 'f'.repeat(40,),
    textAt: async function textAt({ path, }: { readonly path: string; },): Promise<string> {
      if (path === RELEASE_REGISTRY_PATH) return REGISTRY;
      if (!path.endsWith('/Cargo.toml',)) return '';
      /**
       The crate folder the manifest belongs to.
       */
      const folder = path.slice(0, -'/Cargo.toml'.length,);
      /**
       Its declared path dependencies, as a manifest writes them.
       */
      const lines = (declares[folder] ?? []).map(function lineOf(dependency: string,) {
        return `dep = { path = "${posix.relative(folder, dependency,)}" }`;
      },);
      return `[dependencies]\n${lines.join('\n',)}`;
    },
  },);
  return selection.packages;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: releasedProgramFoldersOf.name,
      children: [
        it({
          name: 'names only the programs the registry releases for the Mac, never a list in the code',
          fn: async () => {
            expect(releasedProgramFoldersOf({ text: REGISTRY, },),).toStrictEqual([PROGRAM,],);
            expect(releasedProgramFoldersOf({
              text: JSON.stringify({
                one: {
                  crateDir: OTHER,
                  githubRelease: { builds: { 'aarch64-apple-darwin': 'mac-runner', }, },
                },
              },),
            },),).toStrictEqual([OTHER,],);
          },
        },),
      ],
    },),
    describe({
      name: releasedMacReachOf.name,
      children: [
        it({
          name: 'walks non-test edges from each released program to every local path crate, and names the way',
          fn: async () => {
            const metadata = metadataOf({
              edges: {
                [PROGRAM]: [
                  { to: LIBRARY, kind: 'normal', },
                  { to: OTHER, kind: 'dev', },
                ],
                [LIBRARY]: [{ to: DEEP, kind: 'normal', },],
              },
            },);
            const reach = releasedMacReachOf({
              registryText: REGISTRY,
              metadataByProgram: new Map([[PROGRAM, metadata,],],),
              repoRoot: '/repo',
            },);
            expect([...reach.keys(),].toSorted(),).toStrictEqual([
              LIBRARY,
              DEEP,
              PROGRAM,
            ].toSorted(),);
            expect(reach.get(DEEP,),).toStrictEqual({
              program: PROGRAM,
              way: [PROGRAM, LIBRARY, DEEP,],
            },);
            expect(reach.has(OTHER,),).toBe(false,);
            expect(reach.get(PROGRAM,),).toStrictEqual({
              program: PROGRAM,
              way: [PROGRAM,],
            },);
          },
        },),
        it({
          name: 'keeps an edge that is both a test and a runtime dependency, and ignores a package outside the checkout',
          fn: async () => {
            const metadata = metadataOf({
              edges: {
                [PROGRAM]: [{ to: LIBRARY, kind: 'normal', },],
              },
            },);
            /**
             The metadata with a second edge kind and an outside package.
             */
            const mixed = {
              ...metadata,
              packages: [
                ...metadata.packages,
                { id: 'outside', name: 'outside', manifest_path: '/elsewhere/Cargo.toml', },
              ],
              resolve: {
                nodes: metadata.resolve.nodes.map(function withMixed(node,) {
                  return node.id === LIBRARY
                    ? {
                      ...node,
                      deps: [{
                        pkg: DEEP,
                        dep_kinds: [
                          { kind: 'dev', target: null, },
                          { kind: null, target: null, },
                        ],
                      },],
                    }
                    : node;
                },),
              },
            };
            const reach = releasedMacReachOf({
              registryText: REGISTRY,
              metadataByProgram: new Map([[PROGRAM, mixed,],],),
              repoRoot: '/repo',
            },);
            expect(reach.has(DEEP,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: releasedMacClosureOfManifests.name,
      children: [
        it({
          name: 'follows runtime and build dependencies active for the Mac, and leaves out test-only, Linux-only and optional ones',
          fn: async () => {
            const manifests = [
              {
                path: `${PROGRAM}/Cargo.toml`,
                text: `[dependencies]
lib = { path = "../../lib/a" }
`,},
              {
                path: `${LIBRARY}/Cargo.toml`,
                text: `[dependencies]
deep = { path = "../b" }
[dev-dependencies]
testonly = { path = "../../other/core" }
[target.'cfg(target_os = "linux")'.dependencies]
linuxonly = { path = "../../linux/core" }
[target.'cfg(unix)'.build-dependencies]
unixbuild = { path = "../../unix/core" }
[build-dependencies]
optionalone = { path = "../../optional/core", optional = true }
`,},
              { path: `${DEEP}/Cargo.toml`, text: '[package]\nname = "deep"\n', },
              { path: `${OTHER}/Cargo.toml`, text: '[package]\nname = "other"\n', },
              { path: 'package/linux/core/Cargo.toml', text: '[package]\nname = "linux"\n', },
              { path: 'package/unix/core/Cargo.toml', text: '[package]\nname = "unix"\n', },
              { path: 'package/optional/core/Cargo.toml', text: '[package]\nname = "optional"\n', },
            ];
            const reach = releasedMacClosureOfManifests({ registryText: REGISTRY, manifests, },);
            expect([...reach.keys(),].toSorted(),).toStrictEqual([
              DEEP,
              LIBRARY,
              PROGRAM,
              'package/unix/core',
            ].toSorted(),);
          },
        },),
      ],
    },),
    describe({
      name: otherSystemLintsOf.name,
      children: [
        it({
          name: 'runs Clippy for macOS over a crate a released Mac program reaches, though its sources hold no cfg',
          fn: async () => {
            const lints = otherSystemLintsOf({
              folder: LIBRARY,
              places: [],
              targets: crateLintTargetsOf({
                folder: LIBRARY,
                buildText: HOST_ONLY_BUILD,
              },),
              excuses: [],
              macReach: REACH,
            },);
            expect(lints,).toHaveLength(1,);
            expect(lints[0]?.kind,).toBe('run',);
            expect(lints[0]?.system.id,).toBe('macos',);
            expect(lints[0]?.reach,).toStrictEqual(REACH.get(LIBRARY,),);
            if (lints[0]?.kind !== 'run') throw new Error('expected a run',);
            expect(lints[0].commands,).toStrictEqual([[
              'clippy',
              '--all-targets',
              '--target',
              'aarch64-apple-darwin',
              '--',
              '--deny',
              'warnings',
            ],],);
          },
        },),
        it({
          name: 'lints a reached crate once when its own sources also hold code for macOS',
          fn: async () => {
            const lints = otherSystemLintsOf({
              folder: LIBRARY,
              places: [{
                system: 'macos',
                path: 'src/lib.rs',
                line: 1,
                predicate: 'cfg(target_os = "macos")',
              },],
              targets: crateLintTargetsOf({
                folder: LIBRARY,
                buildText: HOST_ONLY_BUILD,
              },),
              excuses: [],
              macReach: REACH,
            },);
            expect(lints,).toHaveLength(1,);
            expect(lints[0]?.kind,).toBe('run',);
            expect(lints[0]?.place?.path,).toBe('src/lib.rs',);
            expect(lints[0]?.reach,).toStrictEqual(REACH.get(LIBRARY,),);
          },
        },),
        it({
          name: 'keeps a C library cannot be built excuse, also on the released program itself',
          fn: async () => {
            const why = 'aws-lc-sys compiles C with Apple\'s compiler, so Clippy for macOS takes a macOS runner';
            for (const [folder, macReach,] of [
              [LIBRARY, REACH,],
              [PROGRAM, new Map([[PROGRAM, { program: PROGRAM, way: [PROGRAM,], },],]),],
            ] as const) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one case at a time.
              const lints = otherSystemLintsOf({
                folder,
                places: [],
                targets: crateLintTargetsOf({
                  folder,
                  buildText: HOST_ONLY_BUILD,
                },),
                excuses: [{
                  folder,
                  kind: 'rust-macos-clippy',
                  name: '',
                  why,
                },],
                macReach,
              },);
              expect(lints[0]?.kind,).toBe('excused',);
            }
          },
        },),
        it({
          name: 'refuses an excuse that no program uses a reached crate, naming the program, the way and both ways out',
          fn: async () => {
            const lints = otherSystemLintsOf({
              folder: LIBRARY,
              places: [],
              targets: crateLintTargetsOf({
                folder: LIBRARY,
                buildText: HOST_ONLY_BUILD,
              },),
              excuses: [{
                folder: LIBRARY,
                kind: 'rust-macos-clippy',
                name: '',
                why: 'no program for macOS uses it',
              },],
              macReach: REACH,
            },);
            expect(lints[0]?.kind,).toBe('refused',);
            if (lints[0]?.kind !== 'refused') throw new Error('expected a refusal',);
            expect(lints[0].problem,).toContain(PROGRAM,);
            expect(lints[0].problem,).toContain(`${PROGRAM} -> ${LIBRARY}`,);
            expect(lints[0].problem,).toContain('[target.\'cfg(target_os = "linux")\'.dependencies]',);
            expect(lints[0].problem,).toContain('make the crate compile for the Mac',);
          },
        },),
        it({
          name: 'leaves a reached crate to its own macOS Clippy target',
          fn: async () => {
            const lints = otherSystemLintsOf({
              folder: LIBRARY,
              places: [],
              targets: crateLintTargetsOf({
                folder: LIBRARY,
                buildText: MAC_DECLARING_BUILD,
              },),
              excuses: [],
              macReach: REACH,
            },);
            expect(lints[0]?.kind,).toBe('declared',);
          },
        },),
        it({
          name: 'leaves an unreached crate with no code for macOS alone',
          fn: async () => {
            expect(otherSystemLintsOf({
              folder: OTHER,
              places: [],
              targets: crateLintTargetsOf({
                folder: OTHER,
                buildText: HOST_ONLY_BUILD,
              },),
              excuses: [],
              macReach: REACH,
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'the lint job with a refused crate',
      children: [
        it({
          name: 'makes the crate red with the refusal as its problem',
          fn: async () => {
            const refused: OtherSystemLint = {
              kind: 'refused',
              system: {
                id: 'macos',
                triple: 'aarch64-apple-darwin',
                tripleMarker: '-apple-darwin',
                excuseKind: 'rust-macos-clippy',
                facts: {
                  target_abi: '',
                  target_arch: 'aarch64',
                  target_endian: 'little',
                  target_env: '',
                  target_family: 'unix',
                  target_os: 'macos',
                  target_pointer_width: '64',
                  target_vendor: 'apple',
                },
              },
              reach: {
                program: PROGRAM,
                way: [PROGRAM, LIBRARY,],
              },
              problem: `macOS refusal naming ${PROGRAM}`,
            };
            const [outcome,] = await lintCrates({
              folders: [LIBRARY,],
              cwd: '/checkout',
              buildTextOf: async function buildTextOf(): Promise<string> {
                return HOST_ONLY_BUILD;
              },
              fetch: async function fetch(): Promise<number> {
                return 0;
              },
              runTask: async function runTask() {
                return { status: 0, output: '', };
              },
              otherSystemLints: async function otherSystemLints() {
                return [refused,];
              },
              runCargo: async function runCargo() {
                return { status: 0, output: '', };
              },
              print: function ignore(): void {},
              printError: function ignore(): void {},
            },);
            expect(outcome?.verdict,).toBe('failed',);
            expect(outcome?.problems,).toStrictEqual([`macOS refusal naming ${PROGRAM}`,],);
          },
        },),
      ],
    },),
    describe({
      name: selectRustLintCrates.name,
      children: [
        it({
          name: 'selects every crate a released Mac program reaches when a manifest that changed can change that reach',
          fn: async () => {
            const declares = {
              [PROGRAM]: [LIBRARY,],
              [LIBRARY]: [DEEP,],
            };
            for (const path of [
              `${PROGRAM}/Cargo.toml`,
              `${PROGRAM}/Cargo.lock`,
              `${LIBRARY}/Cargo.toml`,
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one changed path at a time.
              expect(await selectedAfter({ paths: [path,], declares, },),).toContain(DEEP,);
            }
          },
        },),
        it({
          name: 'does not select the Mac program\'s closure when nothing the check reads changed',
          fn: async () => {
            const declares = {
              [PROGRAM]: [LIBRARY,],
              [LIBRARY]: [DEEP,],
            };
            expect(await selectedAfter({
              paths: ['doc/note.md',],
              declares,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'selects each reached crate once when it is also changed',
          fn: async () => {
            const declares = {
              [PROGRAM]: [LIBRARY,],
              [LIBRARY]: [DEEP,],
            };
            const selected = await selectedAfter({
              paths: [`${DEEP}/src/lib.rs`,],
              declares,
            },);
            expect(selected.filter(function isDeep(folder: string,): boolean {
              return folder === DEEP;
            },),).toStrictEqual([DEEP,],);
          },
        },),
      ],
    },),
  ],
},);
