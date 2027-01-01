/**
 Controls for the Rust lint job's Clippy runs over code Linux does not compile: what a source holds for another system,
 the table of what each compiler target sets, which of a crate's files are its own, the commands a run is made of, what
 the job does about each system and how the plan reselects a crate whose excuse changed.

 The table of targets is held against what `rustc --print cfg` says, so it cannot drift from the compiler. The sources are
 planted and the job's cargo is a stand-in, except the one case that reads a disposable Git checkout.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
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
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  clippyCommandsFor,
  crateLintTargetsOf,
  crateSourcePathsOf,
  DEFAULT_CLIPPY_COMMAND,
  decideRustLintCheck,
  LINUX_FACTS,
  LINUX_TRIPLE,
  lintCrates,
  OTHER_SYSTEMS,
  otherSystemLintsOf,
  otherSystemLintsOfCrate,
  otherSystemPlacesOf,
  type CfgFacts,
  type OtherSystem,
  type OtherSystemLint,
} from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';

//region Fixtures

/**
 The systems a source holds code for that Linux does not compile.

 @param sourceText - the source

 @returns the systems' names

 @example
 ```ts
 systemsOf('#[cfg(windows)]\nfn a() {}'); // ['windows']
 ```
 */
function systemsOf(sourceText: string,): readonly string[] {
  return otherSystemPlacesOf({ sourceText, },)
    .map(function systemOf(place: { readonly system: string; },): string {
      return place.system;
    },);
}

/**
 The crate under test.
 */
const CRATE = 'package/a/core';

/**
 A crate's host Clippy target and nothing else, a stand-in for its `BUILD` file.
 */
const HOST_ONLY_BUILD = `adhoc_tool(
    name="lint.clippy",
    runnable="//:cargo",
    args=["clippy", "--all-targets", "--", "--deny", "warnings"],
    execution_dependencies=[":sources"],
)
`;

/**
 The same crate with its own Windows Clippy target.
 */
const WITH_WINDOWS_BUILD = `${HOST_ONLY_BUILD}
adhoc_tool(
    name="lint.clippy.windows",
    runnable="//:cargo",
    args=["clippy", "--target", "x86_64-pc-windows-gnu", "--", "--deny", "warnings"],
    execution_dependencies=[":sources"],
)
`;

/**
 A place that shows a crate has code for one system.

 @param system - the system

 @returns the place, a stand-in for one a source gives

 @example
 ```ts
 placeFor('macos');
 ```
 */
function placeFor(system: 'windows' | 'macos',) {
  return {
    system,
    path: 'src/lib.rs',
    line: 1,
    predicate: `cfg(${system})`,
  };
}

/**
 What the job does about a crate with code for both systems.

 @param buildText - the crate's `BUILD` text

 @param excuses - the entries of the list

 @returns each system with what is done

 @example
 ```ts
 doneFor({ buildText: HOST_ONLY_BUILD, excuses: [] });
 ```
 */
function doneFor({
  buildText,
  excuses,
}: {
  readonly buildText: string;
  readonly excuses: readonly {
    readonly folder: string;
    readonly kind: string;
    readonly name: string;
    readonly why: string;
  }[];
},): readonly string[] {
  return otherSystemLintsOf({
    folder: CRATE,
    places: [
      placeFor('windows',),
      placeFor('macos',),
    ],
    targets: crateLintTargetsOf({
      folder: CRATE,
      buildText,
    },),
    excuses,
  },)
    .map(function nameOf(lint: OtherSystemLint,): string {
      return `${lint.system
        .id} ${lint.kind}`;
    },);
}

/**
 A crate's outcome with its other-system runs, from a stand-in cargo.

 @param lints - what the job does about the crate's systems

 @param status - the status each cargo run ends with

 @param output - what each cargo run prints

 @returns the outcome, the runs and the lines printed

 @example
 ```ts
 await runWith({ lints: [], status: 0, output: '' });
 ```
 */
async function runWith({
  lints,
  status,
  output,
}: {
  readonly lints: readonly OtherSystemLint[];
  readonly status: number;
  readonly output: string;
},) {
  /**
   The cargo runs, each as its arguments.
   */
  const runs: string[] = [];
  /**
   The lines printed.
   */
  const printed: string[] = [];
  const [outcome,] = await lintCrates({
    folders: [CRATE,],
    cwd: '/checkout',
    buildTextOf: async function buildTextOf(): Promise<string> {
      return HOST_ONLY_BUILD;
    },
    fetch: async function fetch(): Promise<number> {
      return 0;
    },
    runTask: async function runTask() {
      return {
        status: 0,
        output: '',
      };
    },
    otherSystemLints: async function otherSystemLints() {
      return lints;
    },
    runCargo: async function runCargo({ args, }: { readonly args: readonly string[]; },) {
      runs.push(args.join(' ',),);
      return {
        status,
        output,
      };
    },
    print: function collect(line: string,): void {
      printed.push(line,);
    },
    printError: function ignore(): void {},
  },);
  return {
    outcome,
    runs,
    printed,
  };
}

/**
 The first of the systems, which the runs below are for.
 */
const [WINDOWS,] = OTHER_SYSTEMS as readonly [
  OtherSystem,
  OtherSystem,
];

/**
 A run for Windows, as the job plans it for a crate without its own target.
 */
const WINDOWS_RUN: OtherSystemLint = {
  kind: 'run',
  system: WINDOWS,
  place: placeFor('windows',),
  commands: [[
    'clippy',
    '--target',
    'x86_64-pc-windows-msvc',
  ],],
};

/**
 A disposable Git checkout that holds the files given, staged.

 @param files - each file's text by its path

 @returns the checkout's folder, removed when the scope ends

 @example
 ```ts
 await using checkout = await checkoutOf({ 'package/a/core/src/lib.rs': '' });
 ```
 */
async function checkoutOf(files: Readonly<Record<string, string>>,): Promise<AsyncDisposable & { readonly folder: string; }> {
  /**
   The fixture's folder.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'rust-lint-other-systems-',
  ),);
  await Promise.all(Object.entries(files,)
    .map(async function place([path, text,]: readonly [
      string,
      string,
    ],): Promise<void> {
      await mkdir(
        dirname(join(
          folder,
          path,
        ),),
        { recursive: true, },
      );
      await writeFile(
        join(
          folder,
          path,
        ),
        text,
      );
    },),);
  for (const args of [
    [
      'init',
      '--quiet',
    ],
    [
      'add',
      '--all',
    ],
  ]) {
    /**
     How Git ended.
     */
    const done = spawnSync(
      'git',
      args,
      {
        cwd: folder,
        env: fixtureGitEnvironment(),
      },
    );
    expect(done.status,).toBe(0,);
  }
  return {
    folder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 The plan's decision for a push that changed the excuse list.

 @param before - the list at the recorded commit

 @param after - the list at the head

 @returns the crates selected

 @example
 ```ts
 await selectedAfter({ before: '{}', after: '{}' });
 ```
 */
async function selectedAfter({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Promise<string> {
  /**
   The commit the record names.
   */
  const recorded = 'a'.repeat(40,);
  /**
   The commit the check chooser validates.
   */
  const head = 'f'.repeat(40,);
  /**
   The decision.
   */
  const decision = await decideRustLintCheck({
    record: {
      kind: 'found',
      commit: recorded,
      state: 'state=0',
      observedAt: new Date('2026-12-25T00:00:00Z',),
    },
    kind: 'push-main',
    requestChanged: {
      start: '',
      paths: new Set(),
    },
    changedPathsFrom: async function changed() {
      return {
        start: recorded,
        paths: new Set(['unit_test_exempt_packages.json',],),
      };
    },
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    cargoFolders: new Set([
      CRATE,
      'package/b/cli',
    ],),
    headCommit: head,
    textAt: async function textAt({ commit, }: { readonly commit: string; },): Promise<string> {
      return commit === head ? after : before;
    },
  },);
  return decision.packages;
}

/**
 What `rustc --print cfg` says one compiler target sets.

 @param triple - the compiler target

 @returns each line

 @example
 ```ts
 compilerSaysOf('aarch64-apple-darwin');
 ```
 */
function compilerSaysOf(triple: string,): readonly string[] {
  /**
   What the compiler printed.
   */
  const done = spawnSync(
    'rustc',
    [
      '--print',
      'cfg',
      '--target',
      triple,
    ],
    { encoding: 'utf8', },
  );
  expect(done.status,).toBe(0,);
  return done.stdout
    .split('\n',)
    .filter(function isLine(line,): boolean {
      return line !== '';
    },);
}

/**
 Each compiler target the reader knows, with what its table says of it.
 */
const TABLES: readonly {
  readonly triple: string;
  readonly facts: CfgFacts;
}[] = [
  {
    triple: LINUX_TRIPLE,
    facts: LINUX_FACTS,
  },
  ...OTHER_SYSTEMS.map(function factsOf(system: OtherSystem,): {
    readonly triple: string;
    readonly facts: CfgFacts;
  } {
    return {
      triple: system.triple,
      facts: system.facts,
    };
  },),
];

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'what a source holds for another system',
      children: [
        ...[
          [
            '#[cfg(windows)]\nfn a() {}',
            'windows',
          ],
          [
            '#[cfg(target_os = "macos")]\nfn a() {}',
            'macos',
          ],
          [
            '#[cfg(not(unix))]\nfn a() {}',
            'windows',
          ],
          [
            '#[cfg(target_family = "windows")]\nmod a;',
            'windows',
          ],
          [
            '#[cfg(target_vendor = "apple")]\nmod a;',
            'macos',
          ],
          [
            '#[cfg(not(target_os = "linux"))]\nfn a() {}',
            'windows,macos',
          ],
          [
            '#![cfg(any(windows, target_os = "macos"))]',
            'windows,macos',
          ],
          [
            '#[cfg(all(windows, feature = "a"))]\nfn a() {}',
            'windows',
          ],
          [
            '#[cfg_attr(windows, path = "w.rs")]\nmod a;',
            'windows',
          ],
          [
            '#[cfg_attr(unix, cfg(target_os = "macos"))]\nfn a() {}',
            'macos',
          ],
          [
            '#[cfg(all(unix, not(target_os = "linux")))]\nfn a() {}',
            'macos',
          ],
          [
            'cfg_if::cfg_if! { if #[cfg(windows)] { fn a() {} } }',
            'windows',
          ],
          [
            'cfg_select! { windows => {} _ => {} }',
            'windows,macos',
          ],
          [
            '#[cfg(target_arch = "aarch64")]\nfn a() {}',
            'macos',
          ],
          [
            '#![cfg(target_os = "linux")]\n#[cfg(target_arch = "aarch64")]\nfn a() {}',
            '',
          ],
          [
            '//! Linux alone.\n#![allow(dead_code)]\n#![cfg(target_os = "linux")]\n#[cfg(windows)]\nfn a() {}',
            '',
          ],
          [
            '#![cfg(unix)]\n#[cfg(windows)]\nfn a() {}\n#[cfg(target_arch = "aarch64")]\nfn b() {}',
            'macos',
          ],
          [
            'mod a { #![cfg(target_os = "linux")] }\n#[cfg(windows)]\nfn b() {}',
            'windows',
          ],
          [
            '#![cfg_attr(windows, cfg(target_os = "linux"))]\n#[cfg(target_os = "macos")]\nfn a() {}',
            'windows,macos',
          ],
          [
            '#[cfg(any(windows, test))]\nfn a() {}',
            '',
          ],
          [
            '#[cfg(unix)]\nfn a() {}',
            '',
          ],
          [
            '#[cfg(not(windows))]\nfn a() {}',
            '',
          ],
          [
            '#[cfg(feature = "a")]\nfn a() {}',
            '',
          ],
          [
            '#[cfg_attr(not(windows), allow(dead_code))]\nfn a() {}',
            '',
          ],
          [
            'fn a() -> bool { cfg!(windows) }',
            '',
          ],
          [
            '// #[cfg(windows)]\n/* #[cfg(windows)] */\nconst A: &str = "#[cfg(windows)]";\nconst B: &str = r#"#[cfg(windows)]"#;',
            '',
          ],
        ].map(function sourceCase([source, expected,]: readonly string[],) {
          return it({
            name: `reads ${JSON.stringify(source,)} as ${expected === '' ? 'nothing' : expected ?? ''}`,
            fn: async () => {
              expect(systemsOf(source ?? '',).join(',',),).toBe(expected,);
            },
          },);
        },),
        it({
          name: 'names the first place of each system with its predicate and line',
          fn: async () => {
            expect(otherSystemPlacesOf({
              sourceText: 'fn a() {}\n#[cfg(all(\n    windows,\n    test,\n))]\nfn b() {}\n#[cfg(windows)]\nfn c() {}\n',
            },),).toStrictEqual([{
              system: 'windows',
              predicate: 'cfg(all( windows, test, ))',
              line: 2,
            },],);
          },
        },),
        it({
          name: 'reads a predicate nested far deeper than a call stack holds in one pass',
          fn: async () => {
            /**
             How deep the predicate is nested.
             */
            const depth = 200_000;
            expect(systemsOf(`#[cfg(${'all('.repeat(depth,)}windows${')'.repeat(depth,)})]\nfn a() {}`,),)
              .toStrictEqual(['windows',],);
          },
        },),
      ],
    },),
    describe({
      name: 'the table of what a compiler target sets',
      children: TABLES.map(function tableCase({
        triple,
        facts,
      }: {
        readonly triple: string;
        readonly facts: CfgFacts;
      },) {
        return it({
          name: `says of ${triple} what rustc says`,
          fn: async () => {
              /**
               What the compiler says of the names the table decides.
               */
            const said = compilerSaysOf(triple,);
              /**
               The compiler's lines for the names the table holds.
               */
            const decided = said.filter(function isDecided(line,): boolean {
              return Object.hasOwn(
                facts,
                line.split('=',)[0] ?? '',
              );
            },);
            expect(decided.toSorted(),).toStrictEqual(Object.entries(facts,)
              .map(function asLine([name, value,]: readonly [
                string,
                string,
              ],): string {
                return `${name}="${value}"`;
              },)
              .toSorted(),);
              // The bare names follow the family, which is how the reader decides them.
            expect(said.includes(facts.target_family ?? '',),).toBe(true,);
          },
        },);
      },),
    },),
    describe({
      name: crateSourcePathsOf.name,
      children: [
        it({
          name: 'takes a crate\'s own sources, without its build script and the crates inside it',
          fn: async () => {
            expect(crateSourcePathsOf({
              folder: CRATE,
              paths: [
                `${CRATE}/Cargo.toml`,
                `${CRATE}/build.rs`,
                `${CRATE}/src/lib.rs`,
                `${CRATE}/tests/a.rs`,
                `${CRATE}/fixtures/inner/Cargo.toml`,
                `${CRATE}/fixtures/inner/src/lib.rs`,
                `${CRATE}/fixtures/planted/Cargo.toml.fixture`,
                `${CRATE}/fixtures/planted/src/lib.rs`,
                'package/a/other/src/lib.rs',
              ],
            },),).toStrictEqual([
              `${CRATE}/src/lib.rs`,
              `${CRATE}/tests/a.rs`,
            ],);
          },
        },),
      ],
    },),
    describe({
      name: clippyCommandsFor.name,
      children: [
        it({
          name: 'names the target before the words for the compiler, keeping the features and denials',
          fn: async () => {
            expect(clippyCommandsFor({
              commands: [
                [
                  'clippy',
                  '--all-targets',
                  '--features',
                  'a',
                  '--',
                  '-D',
                  'warnings',
                ],
                [
                  'clippy',
                  '--target',
                  'x86_64-pc-windows-gnu',
                ],
              ],
              triple: 'aarch64-apple-darwin',
            },),).toStrictEqual([[
              'clippy',
              '--all-targets',
              '--features',
              'a',
              '--target',
              'aarch64-apple-darwin',
              '--',
              '-D',
              'warnings',
            ],],);
          },
        },),
        it({
          name: 'replaces the target of a crate that only lints for one, and runs a plain Clippy where none is named',
          fn: async () => {
            expect(clippyCommandsFor({
              commands: [[
                'clippy',
                '--target=x86_64-pc-windows-gnu',
                '--all-targets',
              ],],
              triple: 'aarch64-apple-darwin',
            },),).toStrictEqual([[
              'clippy',
              '--all-targets',
              '--target',
              'aarch64-apple-darwin',
            ],],);
            expect(clippyCommandsFor({
              commands: [],
              triple: 'x86_64-pc-windows-msvc',
            },),).toStrictEqual([[
              ...DEFAULT_CLIPPY_COMMAND.slice(
                0,
                DEFAULT_CLIPPY_COMMAND.indexOf('--',),
              ),
              '--target',
              'x86_64-pc-windows-msvc',
              ...DEFAULT_CLIPPY_COMMAND.slice(DEFAULT_CLIPPY_COMMAND.indexOf('--',),),
            ],],);
          },
        },),
      ],
    },),
    describe({
      name: otherSystemLintsOf.name,
      children: [
        it({
          name: 'runs Clippy for each system a crate has code for and no target or entry of its own',
          fn: async () => {
            expect(doneFor({
              buildText: HOST_ONLY_BUILD,
              excuses: [],
            },),).toStrictEqual([
              'windows run',
              'macos run',
            ],);
          },
        },),
        it({
          name: 'leaves a system to the crate\'s own Clippy target, or to the entry that says why not',
          fn: async () => {
            expect(doneFor({
              buildText: WITH_WINDOWS_BUILD,
              excuses: [{
                folder: CRATE,
                kind: 'rust-macos-clippy',
                name: '',
                why: 'a planted reason',
              },],
            },),).toStrictEqual([
              'windows declared',
              'macos excused',
            ],);
          },
        },),
        it({
          name: 'reads the sources and the list of a checkout, so a crate is found by what it holds',
          fn: async () => {
            await using checkout = await checkoutOf({
              [`${CRATE}/Cargo.toml`]: '[package]\nname = "a"\n',
              [`${CRATE}/src/lib.rs`]: 'mod system;\n',
              [`${CRATE}/src/system.rs`]: '#[cfg(target_os = "macos")]\nfn a() {}\n',
              'unit_test_exempt_packages.json': '{}',
            },);
            const lints = await otherSystemLintsOfCrate({
              folder: CRATE,
              cwd: checkout.folder,
              targets: crateLintTargetsOf({
                folder: CRATE,
                buildText: HOST_ONLY_BUILD,
              },),
            },);
            expect(lints.map(function shownOf(lint: OtherSystemLint,): string {
              return `${lint.kind} ${lint.system
                .id} ${lint.place
                ?.path}:${String(lint.place
                ?.line,)}`;
            },),).toStrictEqual(['run macos src/system.rs:1',],);
          },
        },),
      ],
    },),
    describe({
      name: 'how the job runs them',
      children: [
        it({
          name: 'runs cargo for the system after the crate\'s own targets, and passes a clean run',
          fn: async () => {
            const {
              outcome,
              runs,
              printed,
            } = await runWith({
              lints: [WINDOWS_RUN,],
              status: 0,
              output: '',
            },);
            expect(runs,).toStrictEqual(['clippy --target x86_64-pc-windows-msvc',],);
            expect(outcome?.verdict,).toBe('passed',);
            expect(printed.some(function namesThePlace(line,): boolean {
              return line.includes('src/lib.rs:1 cfg(windows)',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reads a failing run as red, keeps its finding and the command to run it again',
          fn: async () => {
            const { outcome, } = await runWith({
              lints: [WINDOWS_RUN,],
              status: 101,
              // A stand-in in the shape of a Clippy diagnostic.
              output: 'error: unused variable: `a`\n  --> src/lib.rs:2:9\n',
            },);
            expect(outcome?.verdict,).toBe('failed',);
            expect(outcome?.problems,).toStrictEqual([
              'cargo clippy --target x86_64-pc-windows-msvc ended with exit status 101',
            ],);
            expect(outcome?.findings,).toStrictEqual(['error: unused variable: `a` --> src/lib.rs:2:9',],);
            expect(outcome?.failedCommands,).toStrictEqual([
              `cd -- ${CRATE} && cargo clippy --target x86_64-pc-windows-msvc`,
            ],);
          },
        },),
        it({
          name: 'says when a dependency\'s build script stopped the run, which is no finding of the crate',
          fn: async () => {
            const { outcome, } = await runWith({
              lints: [WINDOWS_RUN,],
              status: 101,
              // A stand-in for Cargo's words for a build script that failed.
              output: 'error: failed to run custom build command for `ring v0.17.14`\n',
            },);
            expect(outcome?.problems[0],).toContain('build script could not run for x86_64-pc-windows-msvc',);
          },
        },),
        it({
          name: 'runs nothing for a system the crate lints itself or leaves out with a reason',
          fn: async () => {
            const { runs, outcome, printed, } = await runWith({
              lints: [
                {
                  kind: 'declared',
                  system: WINDOWS,
                  place: placeFor('windows',),
                },
                {
                  kind: 'excused',
                  system: WINDOWS,
                  place: placeFor('windows',),
                  why: 'a planted reason',
                },
              ],
              status: 1,
              output: '',
            },);
            expect(runs,).toStrictEqual([],);
            expect(outcome?.verdict,).toBe('passed',);
            expect(printed.join('\n',),).toContain('a planted reason',);
          },
        },),
      ],
    },),
    describe({
      name: 'what a changed excuse list selects',
      children: [
        it({
          name: 'selects the crate whose entry for another system changed, and no other',
          fn: async () => {
            expect(await selectedAfter({
              before: `{"${CRATE}":{"rust-macos-clippy":"why"}}`,
              after: '{}',
            },),).toBe(CRATE,);
            expect(await selectedAfter({
              before: '{}',
              after: `{"${CRATE}":{"rust-windows-clippy":"why"}}`,
            },),).toBe(CRATE,);
          },
        },),
        it({
          name: 'selects no crate for an entry of another kind',
          fn: async () => {
            expect(await selectedAfter({
              before: '{}',
              after: `{"${CRATE}":{"rust-format-check":"why"}}`,
            },),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
