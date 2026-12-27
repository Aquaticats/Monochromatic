/**
 Controls for the push check that runs `rust/avoidable-closure` over the Rust packages a push changed: which packages
 the plan selects and names, how the lint step judges each package's output, and which Ubuntu package names a selection
 needs.

 Every case gives the plan or the lint step its own ranges and stand-in programs, so no case needs a checkout, a linter,
 Cargo or a network.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  type DependencyGraph,
  planOf,
  type PushCheck,
  type ChangedPaths,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS,
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
  CLOSURE_MEASURED_SETUP_MILLISECONDS,
  CLOSURE_SHARD_TARGET_MILLISECONDS,
  CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE,
  CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS,
  closureChangedPackages,
  closureFamiliesOf,
  closureFamilyOf,
  closurePackageMillisecondsOf,
  closureRunJudgementOf,
  closureRunProblemOf,
  closureShardCountOf,
  closureShardFoldersOf,
  CLOSURE_RULE_CODE,
  encodeClosureRecordState,
  isClosurePackageFolder,
  systemLibrariesFor,
  type ClosureProgramAnswer,
  type ClosureProgramRunner,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,
  RUST_UBUNTU_PACKAGES,
} from '../dist/final/node/rust-ubuntu-packages.mjs';
import {
  CLOSURE_ERROR_FINDING,
  CLOSURE_WARNING_FINDING,
  findingLineOf,
} from './ci-push-checks-lint-fixture.ts';

//region Fixtures

/**
 The commit a record names.
 */
const RECORDED = 'a'.repeat(40,);
/**
 The commit this plan validates.
 */
const HEAD = 'f'.repeat(40,);

/**
 A graph with no declarations, which the selection cases do not need.
 */
const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};

/**
 The three Rust packages the selection cases use.
 */
const CARGO_FOLDERS: ReadonlySet<string> = new Set([
  'package/a/core',
  'package/b/core',
  'package/c/core',
]);

/**
 Processors a GitHub hosted machine of 4 processors and 16 GiB has.
 */
const GITHUB_PROCESSORS = 4;

/**
 Bytes in the 16 GiB memory of a GitHub hosted machine.
 */
const GITHUB_MEMORY_BYTES = 16 * 1_024 * 1_024 * 1_024;

/**
 Processors a Namespace machine of 16 processors and 32 GiB has.
 */
const NAMESPACE_PROCESSORS = 16;

/**
 Bytes in the 32 GiB memory of a Namespace machine.
 */
const NAMESPACE_MEMORY_BYTES = 32 * 1_024 * 1_024 * 1_024;

/**
 How many unmeasured packages take twice the time one shard aims for, so a selection of them is past one shard.
 */
const PACKAGES_PAST_ONE_SHARD = Math.ceil(
  (2 * CLOSURE_SHARD_TARGET_MILLISECONDS) / CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
);

/**
 The closure rule check of the catalogue.
 */
function closureCheck(): PushCheck {
  const check = CHECK_CATALOGUE.find(function isClosure(candidate,): boolean {
    return candidate.id === 'closure-rust';
  },);
  if (check === undefined) throw new Error('the catalogue holds no closure-rust check',);
  return check;
}

/**
 One range of changed paths from the recorded commit.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 pushRangeOf({ paths: ['package/a/core/src/lib.rs'] });
 ```
 */
function pushRangeOf({ paths, }: { readonly paths: readonly string[]; },): ChangedPaths {
  return {
    start: RECORDED,
    paths: new Set(paths,),
  };
}

/**
 The plan's decision for the closure rule check after a push to main.

 @param paths - the paths the push changed since the recorded commit

 @param state - the state token the recorded run carried

 @returns the decision

 @example
 ```ts
 await closureDecisionAfter({ paths: ['doc/note.md'], state: 'state=0' });
 ```
 */
async function closureDecisionAfter({
  paths,
  state = 'state=0',
}: {
  readonly paths: readonly string[];
  readonly state?: string;
},) {
  /**
   Every check's answer for this plan.
   */
  const decisions = await planOf({
    kind: 'push-main',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: [closureCheck(),],
    graph: NO_DECLARATIONS,
    cargoFolders: CARGO_FOLDERS,
    recordOf: function recordOf() {
      return {
        kind: 'found',
        commit: RECORDED,
        state,
      };
    },
    changedPathsFrom: async function changed() {
      return pushRangeOf({ paths, },);
    },
  },);
  return decisions[0];
}

/**
 A stand-in program runner: it answers Cargo's fetch with success and each package's linter answer from a table.

 @param answers - package folder to the linter answer for it

 @returns the runner and each request it was given

 @example
 ```ts
 const { run, requests } = recordingRun({ answers: new Map([['package/a/core', cleanAnswer]]) });
 ```
 */
function recordingRun({
  answers,
  fetchStatus = 0,
}: {
  readonly answers: ReadonlyMap<string, ClosureProgramAnswer>;
  readonly fetchStatus?: number;
},): {
  readonly run: ClosureProgramRunner;
  readonly requests: readonly {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd: string;
    readonly environment?: Readonly<Record<string, string>>;
  }[]
} {
  /**
   The requests, in the order the check made them.
   */
  const requests: {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd: string;
    readonly environment?: Readonly<Record<string, string>>;
  }[] = [];
  return {
    requests,
    run: async function answer(request,) {
      requests.push(request,);
      if (request.file === 'cargo') {
        return {
          status: fetchStatus,
          stdout: '',
          stderr: '',
        };
      }
      /**
       The folder the linter was asked about, which is its last argument.
       */
      const folder = request.args.at(-1) ?? '';
      return answers.get(folder,)
        ?? {
          status: 2,
          stdout: '',
          stderr: 'no scripted answer',
        };
    },
  };
}

/**
 The answer a clean package's linter gives.
 */
const CLEAN_ANSWER: ClosureProgramAnswer = {
  status: 0,
  stdout: '',
  stderr: '',
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region The plan's selection
    describe({
      name: 'the closure rule plan',
      children: [
        it({
          name: 'starts no closure job for a push that changes no Rust package',
          fn: async () => {
            /**
             The decision for a push that changed only a document.
             */
            const decision = await closureDecisionAfter({ paths: ['doc/note.md',], },);
            expect(decision?.run,).toBe(false,);
            expect(decision?.packages,).toBe('',);
            expect(decision?.reason,).toContain('nothing the Rust packages\' closure check reads changed',);
          },
        },),
        it({
          name: 'names both packages when a push changes two Rust packages',
          fn: async () => {
            /**
             The decision for a push that changed one source file in each of two packages.
             */
            const decision = await closureDecisionAfter({
              paths: [
                'package/a/core/src/lib.rs',
                'package/b/core/src/lib.rs',
              ],
            },);
            expect(decision?.run,).toBe(true,);
            expect(decision?.packages,).toBe('package/a/core package/b/core',);
            expect(decision?.reason,).toContain('checks 2 changed Rust package(s)',);
          },
        },),
        it({
          name: 'leaves a Rust package alone when only a non-Rust file inside it changed',
          fn: async () => {
            /**
             The decision for a push that changed a package.json inside a Rust package folder.
             */
            const decision = await closureDecisionAfter({ paths: ['package/a/core/package.json',], },);
            expect(decision?.run,).toBe(false,);
          },
        },),
        it({
          name: 'checks every Rust package when a shared input or the rule library changed',
          fn: async () => {
            /**
             The decision for a push that changed the linter configuration.
             */
            const decision = await closureDecisionAfter({ paths: ['monochromatic-lint.config.jsonc',], },);
            expect(decision?.run,).toBe(true,);
            expect(decision?.packages,).toBe('package/a/core package/b/core package/c/core',);
            expect(decision?.reason,).toContain('shared input monochromatic-lint.config.jsonc changed',);
          },
        },),
        it({
          name: 'checks again a package that was red at the last run although nothing changed',
          fn: async () => {
            /**
             The decision for a push that changed a document while one package was still red.
             */
            const decision = await closureDecisionAfter({
              paths: ['doc/note.md',],
              state: encodeClosureRecordState(['package/c/core',],),
            },);
            expect(decision?.run,).toBe(true,);
            expect(decision?.packages,).toBe('package/c/core',);
            expect(decision?.reason,).toContain('1 still red',);
          },
        },),
        it({
          name: 'lets a red package go once the tree holds no crate there, which would otherwise fail for ever',
          fn: async () => {
            /**
             The decision for a push that changed a document while the record still named a removed crate.
             */
            const decision = await closureDecisionAfter({
              paths: ['doc/note.md',],
              state: encodeClosureRecordState(['package/gone/core',],),
            },);
            expect(decision?.run,).toBe(false,);
            expect(decision?.packages,).toBe('',);
          },
        },),
        it({
          name: 'checks every Rust package when the record carries no usable state token',
          fn: async () => {
            /**
             The decision for a record whose state token is not a package list.
             */
            const decision = await closureDecisionAfter({
              paths: ['doc/note.md',],
              state: 'state=1:not-a-package',
            },);
            expect(decision?.run,).toBe(true,);
            expect(decision?.packages,).toBe('package/a/core package/b/core package/c/core',);
            expect(decision?.reason,).toContain('so it checks every Rust package',);
          },
        },),
        it({
          name: 'keeps a small selection in one shard and splits a large one',
          fn: async () => {
            expect(closureShardCountOf({ packages: '', },),).toBe(1,);
            expect(closureShardCountOf({ packages: 'package/a/core package/b/core', },),).toBe(1,);
            /**
             A large selection of many small packages, which needs more than one shard.
             */
            const large = Array.from({ length: PACKAGES_PAST_ONE_SHARD, }, function folderOf(_, at) {
              return `package/p-${String(at,)}/core`;
            },)
              .join(' ',);
            expect(closureShardCountOf({ packages: large, },),).toBeGreaterThan(1,);
          },
        },),
        it({
          name: 'takes the machines that are free for a selection one machine would check for long, and no more',
          fn: async () => {
            /**
             So many unmeasured packages that they need more shards than are free to end in the shorter time, while one
             shard would do for the longer.
             */
            const count = Math.floor(
              (CLOSURE_SHARD_TARGET_MILLISECONDS - CLOSURE_MEASURED_SETUP_MILLISECONDS) / CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
            );
            /**
             The selection, each package a family of its own.
             */
            const packages = Array.from({ length: count, }, function folderOf(_, at) {
              return `package/p-${String(at,)}/core`;
            },)
              .join(' ',);
            /**
             The work one shard ends in the shorter time, beside its setup.
             */
            const workOfAShortShard = CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS - CLOSURE_MEASURED_SETUP_MILLISECONDS;
            expect(count * CLOSURE_MEASURED_PACKAGE_MILLISECONDS,)
              .toBeGreaterThan(CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE * workOfAShortShard,);
            expect(closureShardCountOf({ packages, },),).toBe(CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE,);
          },
        },),
        it({
          name: 'puts the family with the longest listed time first and keeps the order of its packages',
          fn: async () => {
            /**
             The package with the longest listed time.
             */
            const [longest = '',] = Object.keys(CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,)
              .toSorted(function longerFirst(
                left,
                right,
              ) {
                return closurePackageMillisecondsOf({ folder: right, },) - closurePackageMillisecondsOf({ folder: left, },);
              },);
            /**
             A second package of its family, which no run measured.
             */
            const beside = `${closureFamilyOf(longest,)}/unmeasured`;
            expect(closureFamiliesOf({
              folders: [
                'package/unmeasured/core',
                longest,
                beside,
              ],
            },),).toEqual([
              {
                family: closureFamilyOf(longest,),
                folders: [
                  longest,
                  beside,
                ],
              },
              {
                family: 'package/unmeasured',
                folders: ['package/unmeasured/core',],
              },
            ],);
          },
        },),
        it({
          name: 'starts no more shards than there are parts, so no leg is left without a package',
          fn: async () => {
            /**
             Packages of one family whose times together are past what one leg aims for, so the cut divides them.
             */
            const oneFamily = Array.from({ length: PACKAGES_PAST_ONE_SHARD, }, function folderOf(_, at) {
              return `package/one-family/crate-${String(at,)}`;
            },)
              .join(' ',);
            const shards = closureShardCountOf({ packages: oneFamily, },);
            expect(shards,).toBe(2,);
            for (let at = 1; at <= shards; at += 1) {
              expect(closureShardFoldersOf({ packages: oneFamily, shard: { index: at, total: shards, }, },)
                .length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'keeps a short family together, which compiles much the same dependencies',
          fn: async () => {
            /**
             The crates of one short family, among enough other packages that the selection needs several shards.
             */
            const family: readonly string[] = [
              'package/forbidden-strings/cli',
              'package/forbidden-strings/core',
            ];
            /**
             The whole selection.
             */
            const packages = [
              ...family,
              ...Array.from({ length: PACKAGES_PAST_ONE_SHARD, }, function folderOf(_, at) {
                return `package/p-${String(at,)}/core`;
              },),
            ].join(' ',);
            /**
             How many shards the selection gets.
             */
            const shards = closureShardCountOf({ packages, },);
            expect(shards,).toBeGreaterThan(1,);
            /**
             Each shard that holds a crate of the family.
             */
            const holding = Array.from({ length: shards, }, function partAt(_value: unknown, at: number,) {
              return closureShardFoldersOf({ packages, shard: { index: at + 1, total: shards, }, },);
            },)
              .filter(function holdsSome(part: readonly string[],) {
                return part.some(function ofFamily(folder: string,) {
                  return family.includes(folder,);
                },);
              },);
            expect(holding,).toHaveLength(1,);
            for (const folder of family) expect(holding[0],).toContain(folder,);
          },
        },),
        it({
          name: 'cuts a long family over two legs and places every crate once',
          fn: async () => {
            /**
             The crates of run 52077064578: one crate of another family and the four of `package/git-policy`.
             */
            const selection: readonly string[] = [
              'package/forbidden-strings/cli',
              'package/git-policy/cli',
              'package/git-policy/cli.container-tests',
              'package/git-policy/cli.e2e',
              'package/git-policy/cli.mutation',
            ];
            /**
             The crates of the long family.
             */
            const family = selection.filter(function isGitPolicy(folder: string,): boolean {
              return closureFamilyOf(folder,) === 'package/git-policy';
            },);
            const packages = selection.join(' ',);
            const shards = closureShardCountOf({ packages, },);
            expect(shards,).toBe(2,);
            const parts = Array.from({ length: shards, }, function partAt(_value: unknown, at: number,) {
              return closureShardFoldersOf({ packages, shard: { index: at + 1, total: shards, }, },);
            },);
            const placed = parts.flat();
            expect(placed.length,).toBe(selection.length,);
            expect([...placed,].toSorted(),).toStrictEqual([...selection,].toSorted(),);
            /**
             Each leg that holds a crate of the long family.
             */
            const holding = parts.filter(function holdsSome(part: readonly string[],) {
              return part.some(function ofFamily(folder: string,): boolean {
                return family.includes(folder,);
              },);
            },);
            expect(holding,).toHaveLength(2,);
            expect(holding.some(function isLargestAlone(part: readonly string[],): boolean {
              return (part.includes('package/git-policy/cli.mutation',))
                && (part.filter(function isFamily(folder: string,): boolean {
                  return family.includes(folder,);
                },).length === 1);
            },),).toBe(true,);
            /**
             Each leg's expected check time, with the shared build the cut repeats counted on the leg without the family's
             first crate.
             */
            const estimates = parts.map(function estimateOf(part: readonly string[],) {
              /**
               The listed time of this leg's crates.
               */
              const listed = part.reduce(function addFolder(sum: number, folder: string,): number {
                return sum + closurePackageMillisecondsOf({ folder, },);
              }, 0,);
              if ((!part.some(function isFamily(folder: string,): boolean {
                return family.includes(folder,);
              },))
                || part.includes('package/git-policy/cli',)) return listed;
              return listed + CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS;
            },);
            expect(Math.max(...estimates,) - Math.min(...estimates,),).toBeLessThanOrEqual(120_000,);
          },
        },),
        it({
          name: 'gives every part of the run 51378725186 selection at most a quarter more than the mean and places every package in exactly one part',
          fn: async () => {
            /**
             The package list the plan selected for the closure job of run 51378725186, read from its job log.
             */
            const selection: readonly string[] = [
              'package/async-prompt/cli',
              'package/before-enter/cli',
              'package/browser-selector/desktop-app',
              'package/browserslist/core-rust',
              'package/cargo-shadow/cli',
              'package/catalog-specifier/core-rust',
              'package/chromapm/cli',
              'package/codex-plugin/bash-limit',
              'package/cpu-temperature/cli',
              'package/dependency-catalog/core-native',
              'package/dependent-version-bump-check/core-rust',
              'package/disposable-test-folders/core-rust',
              'package/file-enforcer/cli',
              'package/file-enforcer/core-rust',
              'package/file-manager/app',
              'package/file-manager/variant-gtk-sticky',
              'package/file-manager/variant-qt',
              'package/fix-packages-after-copying-a-folder/core-rust',
              'package/forbidden-strings/cli',
              'package/forbidden-strings/core',
              'package/fs-id/c-library',
              'package/fs-id/cli',
              'package/fs-id/core-rust',
              'package/fy/cli-rust',
              'package/git-policy/cli',
              'package/git-policy/cli.container-tests',
              'package/git-policy/cli.e2e',
              'package/git-policy/cli.mutation',
              'package/ide/app',
              'package/jsonc-edit/core-rust',
              'package/linter/monochromatic-lint',
              'package/linter/monochromatic-lint-closure',
              'package/music-player/android-app/uniffi-bindgen',
              'package/music-player/desktop-app',
              'package/music-player/paired-text',
              'package/music-player/search-core',
              'package/music-player/truepeak-core',
              'package/mutation-test/cli-cargo-mutants',
              'package/nested-wayland-session/cli',
              'package/parallel-work-within-a-budget/core-rust',
              'package/pnpm-shadow/cli',
              'package/search-shadow/cli',
              'package/starting-and-watching-programs/core-rust',
              'package/terminal/app',
              'package/wg/cli-quicker-exempt',
              'package/windows-firewall/command-app',
              'package/windows-firewall/rule-core-rust',
              'package/windows-firewall/service-app',
              'package/xml-edit/core-rust',
              'package/zfs/request-to-openzfs-kernel-device',
            ];
            const packages = selection.join(' ',);
            const shards = closureShardCountOf({ packages, },);
            expect(shards,).toBeGreaterThan(1,);
            const parts = Array.from({ length: shards, }, function partAt(_value: unknown, at: number,) {
              return closureShardFoldersOf({ packages, shard: { index: at + 1, total: shards, }, },);
            },);
            const placed = parts.flat();
            expect(placed.length,).toBe(selection.length,);
            expect([...placed,].toSorted(),).toStrictEqual([...selection,].toSorted(),);
            const estimates = parts.map(function estimateOf(part: readonly string[],) {
              return part.reduce(function addFolder(sum: number, folder: string,) {
                return sum + closurePackageMillisecondsOf({ folder, },);
              }, 0,);
            },);
            const total = estimates.reduce(function add(sum: number, estimate: number,) {
              return sum + estimate;
            }, 0,);
            const mean = total / shards;
            for (const estimate of estimates) {
              expect(estimate,).toBeLessThanOrEqual(mean * 1.25,);
            }
          },
        },),
        it({
          name: 'keeps a selection whose heavy packages sort together within a quarter of the mean',
          fn: async () => {
            const selection: readonly string[] = [
              'package/codex-plugin/bash-limit',
              'package/dependency-catalog/core-native',
              'package/file-enforcer/cli',
              'package/forbidden-strings/cli',
              'package/fy/cli-rust',
              'package/git-policy/cli',
              'package/git-policy/cli.e2e',
              'package/ide/app',
              'package/linter/monochromatic-lint',
              'package/music-player/desktop-app',
              'package/mutation-test/cli-cargo-mutants',
              'package/parallel-work-within-a-budget/core-rust',
              'package/pnpm-shadow/cli',
              'package/search-shadow/cli',
              'package/windows-firewall/service-app',
              'package/zfs/request-to-openzfs-kernel-device',
            ];
            const packages = selection.join(' ',);
            const shards = closureShardCountOf({ packages, },);
            const parts = Array.from({ length: shards, }, function partAt(_value: unknown, at: number,) {
              return closureShardFoldersOf({ packages, shard: { index: at + 1, total: shards, }, },);
            },);
            const estimates = parts.map(function estimateOf(part: readonly string[],) {
              return part.reduce(function addFolder(sum: number, folder: string,) {
                return sum + closurePackageMillisecondsOf({ folder, },);
              }, 0,);
            },);
            const total = estimates.reduce(function add(sum: number, estimate: number,) {
              return sum + estimate;
            }, 0,);
            const mean = total / shards;
            for (const estimate of estimates) {
              expect(estimate,).toBeLessThanOrEqual(mean * 1.25,);
            }
          },
        },),
        it({
          name: 'estimates a measured folder from the measured table and any other folder at the small-package default',
          fn: async () => {
            expect(closurePackageMillisecondsOf({ folder: 'package/unmeasured/core', },),).toBe(
              CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
            );
            expect(closurePackageMillisecondsOf({ folder: 'package/git-policy/cli.mutation', },),).toBeGreaterThan(
              CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
            );
          },
        },),
      ],
    },),
    //endregion The plan's selection
    //region The lint step's judgement
    describe({
      name: closureChangedPackages.name,
      children: [
        it({
          name: 'fetches each package before checking it and passes when every package is clean',
          fn: async () => {
            /**
             The stand-in programs, with a clean answer for each package.
             */
            const { run, requests } = recordingRun({
              answers: new Map([
                ['package/a/core', CLEAN_ANSWER,],
                ['package/b/core', CLEAN_ANSWER,],
              ],),
            },);
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core package/b/core',
              cwd: '/checkout',
              processors: GITHUB_PROCESSORS,
              totalMemoryBytes: GITHUB_MEMORY_BYTES,
              reportMeasuredTime: function quiet() {
                // The measured-time lines go to the step's log in the job.
              },
              run,
              print: function quiet() {
                // The lines go to the step's log in the job.
              },
              printError: function quiet() {
                // The lines go to the step's log in the job.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(0,);
            expect(recorded,).toStrictEqual([[],],);
            expect(requests.map(function asked(request,) {
              return `${request.file} ${request.args.join(' ',)}`;
            },),).toStrictEqual([
              'cargo fetch --locked --manifest-path package/a/core/Cargo.toml',
              'monochromatic-lint package/a/core',
              'cargo fetch --locked --manifest-path package/b/core/Cargo.toml',
              'monochromatic-lint package/b/core',
            ],);
          },
        },),
        it({
          name: 'ends red and records nothing when the list names no package, so a lost list cannot clear the red packages',
          fn: async () => {
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            expect(await closureChangedPackages({
              packages: ' ',
              cwd: '/checkout',
              run: async function unexpected() {
                throw new Error('nothing is fetched or checked for an empty list',);
              },
              print: function quiet() {
                // The lines go to the step's log in the job.
              },
              printError: function quiet() {
                // The lines go to the step's log in the job.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },),).toBe(1,);
            expect(recorded,).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a package whose closure rule findings are only warnings and prints their count',
          fn: async () => {
            /**
             The stand-in linter's answer: two warning findings of the closure rule and status 0.
             */
            const warned: ClosureProgramAnswer = {
              status: 0,
              stdout: `${CLOSURE_WARNING_FINDING}${CLOSURE_WARNING_FINDING}`,
              stderr: '',
            };
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', warned,],],), },);
            /**
             The lines the step printed.
             */
            const printed: string[] = [];
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function record(line: string,) {
                printed.push(line,);
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function recordRed({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(0,);
            expect(recorded,).toStrictEqual([[],],);
            expect(printed.join('\n',),).toContain('Passed package/a/core: the closure rule reported 2 warning(s) and no error',);
            expect(closureRunJudgementOf({ answer: warned, },),).toStrictEqual({
              problem: '',
              warnings: 2,
            },);
          },
        },),
        it({
          name: 'turns red when the closure rule prints an error finding',
          fn: async () => {
            /**
             The stand-in linter's answer: one error finding of the closure rule and status 1.
             */
            const errored: ClosureProgramAnswer = {
              status: 1,
              stdout: CLOSURE_ERROR_FINDING,
              stderr: '',
            };
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', errored,],],), },);
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/core',],],);
            expect(closureRunProblemOf({ answer: errored, },),).toContain('rust/avoidable-closure error finding',);
          },
        },),
        it({
          name: 'passes a package whose linter printed an error finding of another rule',
          fn: async () => {
            /**
             The stand-in linter's answer: an error finding of another rule and status 1.
             */
            const otherRule: ClosureProgramAnswer = {
              status: 1,
              stdout: findingLineOf({
                code: 'rust/require-rustdoc',
                severity: 'error',
                filename: 'package/a/core/src/lib.rs',
                message: 'missing documentation for a public item',
              },),
              stderr: '',
            };
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', otherRule,],],), },);
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(0,);
            expect(recorded,).toStrictEqual([[],],);
          },
        },),
        it({
          name: 'turns red when the rule reports a skipped package although the linter ended with 0',
          fn: async () => {
            /**
             The stand-in linter's answer: a skip finding of the rule and status 0.
             */
            const skipped: ClosureProgramAnswer = {
              status: 0,
              stdout: findingLineOf({
                code: CLOSURE_RULE_CODE,
                severity: 'warn',
                filename: 'package/a/core/Cargo.toml',
                message: 'rust/avoidable-closure skipped package/a/core: the toolchain selected in the library lint-closure is not installed',
              },),
              stderr: '',
            };
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', skipped,],],), },);
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/core',],],);
          },
        },),
        it({
          name: 'turns red when the rule says it could not run although the linter ended with 0',
          fn: async () => {
            /**
             The stand-in linter's answer: the closing line on standard error and status 0.
             */
            const gap: ClosureProgramAnswer = {
              status: 0,
              stdout: '',
              stderr: 'monochromatic-lint: rust/avoidable-closure could not run: the driver is missing\n',
            };
            expect(closureRunProblemOf({ answer: gap, },),).toContain('the closure rule reported a gap',);
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', gap,],],), },);
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
            },);
            expect(status,).toBe(1,);
          },
        },),
        it({
          name: 'turns red when the linter prints an error finding for a package that cannot be built',
          fn: async () => {
            /**
             The stand-in linter's answer: a processing failure error finding.
             */
            const failure: ClosureProgramAnswer = {
              status: 2,
              stdout: findingLineOf({
                code: 'core/processing-failure',
                severity: 'error',
                filename: 'package/a/core/Cargo.toml',
                message: 'rust/avoidable-closure could not check this package: `cargo dylint` exited with 1',
              },),
              stderr: '',
            };
            expect(closureRunProblemOf({ answer: failure, },),).toContain('processing failure',);
            /**
             The stand-in programs.
             */
            const { run } = recordingRun({ answers: new Map([['package/a/core', failure,],],), },);
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/core',],],);
          },
        },),
        it({
          name: 'turns red without running the linter when a package\'s Cargo fetch fails',
          fn: async () => {
            /**
             The stand-in programs, whose fetch ends with status 101.
             */
            const { run, requests } = recordingRun({
              answers: new Map([['package/a/core', CLEAN_ANSWER,],],),
              fetchStatus: 101,
            },);
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The step's status.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core',
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/core',],],);
            expect(requests.some(function isLinter(request,) {
              return request.file === 'monochromatic-lint';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'checks only the packages of the matrix shard it is given',
          fn: async () => {
            /**
             The stand-in programs, clean for every package.
             */
            const { run, requests } = recordingRun({
              answers: new Map([
                ['package/a/core', CLEAN_ANSWER,],
                ['package/b/core', CLEAN_ANSWER,],
                ['package/c/core', CLEAN_ANSWER,],
              ],),
            },);
            /**
             The step's status for the second of two shards.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core package/b/core package/c/core',
              shard: {
                index: 2,
                total: 2,
              },
              cwd: '/checkout',
              run,
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
            },);
            expect(status,).toBe(0,);
            expect(requests.filter(function isLinter(request,) {
              return request.file === 'monochromatic-lint';
            },)
              .map(function folderOf(request,) {
                return request.args.at(-1);
              },),).toStrictEqual(['package/b/core',],);
          },
        },),
        it({
          name: 'runs families beside each other and the packages of one family one after another in the family\'s own target folder',
          fn: async () => {
            /**
             The packages, two in each of two families.
             */
            const folders = [
              'package/a/core',
              'package/a/other',
              'package/b/core',
              'package/b/other',
            ];
            /**
             How many packages of each family run now.
             */
            const activeInFamily = new Map<string, number>();
            /**
             The families running now.
             */
            const activeFamilies = new Set<string>();
            /**
             The most families that ran beside each other.
             */
            let mostActiveFamilies = 0;
            /**
             The target folder each family was given.
             */
            const targetOfFamily = new Map<string, string>();
            /**
             The measured times reported, which stay empty while families run beside each other.
             */
            const reported: unknown[] = [];
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            /**
             Resolves when the first package of each family has started its linter.
             */
            const bothStarted = Promise.withResolvers<void>();
            /**
             The status the step ended with.
             */
            const status = await closureChangedPackages({
              packages: folders.join(' ',),
              cwd: '/checkout',
              processors: NAMESPACE_PROCESSORS,
              totalMemoryBytes: NAMESPACE_MEMORY_BYTES,
              progressIntervalMilliseconds: 60_000,
              buildEnvironmentOf: function targetOf(family: string,) {
                return { CARGO_TARGET_DIR: `/targets/${family}`, };
              },
              reportMeasuredTime: function report(request,) {
                reported.push(request,);
              },
              run: async function answer(request,) {
                if (request.file === 'cargo') return CLEAN_ANSWER;
                /**
                 The folder the linter was asked about.
                 */
                const folder = request.args.at(-1,) ?? '';
                /**
                 The family the folder belongs to.
                 */
                const family = closureFamilyOf(folder,);
                /**
                 The target folder the request was given.
                 */
                const target = request.environment?.CARGO_TARGET_DIR ?? '';
                /**
                 The target earlier packages of the family were given, absent for the first.
                 */
                const earlier = targetOfFamily.get(family,);
                if (earlier === undefined) targetOfFamily.set(family, target,);
                else expect(target,).toBe(earlier,);
                /**
                 How many packages of the family run now, which is one because they run one after another.
                 */
                const active = (activeInFamily.get(family,) ?? 0) + 1;
                expect(active,).toBe(1,);
                activeInFamily.set(family, active,);
                activeFamilies.add(family,);
                mostActiveFamilies = Math.max(mostActiveFamilies, activeFamilies.size,);
                if (activeFamilies.size === 2) bothStarted.resolve();
                await Promise.race([
                  bothStarted.promise,
                  new Promise<void>(function afterWait(resolve,) {
                    setTimeout(resolve, 500,);
                  },),
                ],);
                activeFamilies.delete(family,);
                activeInFamily.set(family, active - 1,);
                return CLEAN_ANSWER;
              },
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(0,);
            expect(mostActiveFamilies,).toBe(2,);
            expect(targetOfFamily.get('package/a',),).toBe('/targets/package/a',);
            expect(targetOfFamily.get('package/b',),).toBe('/targets/package/b',);
            expect(reported,).toStrictEqual([],);
            expect(recorded,).toStrictEqual([[],],);
          },
        },),
        it({
          name: 'turns one family red beside a green one and records only the red packages, sorted',
          fn: async () => {
            /**
             The stand-in linter's error finding.
             */
            const errored: ClosureProgramAnswer = {
              status: 1,
              stdout: CLOSURE_ERROR_FINDING,
              stderr: '',
            };
            /**
             The stand-in programs.
             */
            const {
              run,
              requests,
            } = recordingRun({
              answers: new Map([
                ['package/a/broken', errored,],
                ['package/a/core', CLEAN_ANSWER,],
                ['package/b/core', CLEAN_ANSWER,],
                ['package/z/broken', errored,],
              ],),
            },);
            /**
             The lines the step printed to standard output.
             */
            const printed: string[] = [];
            /**
             The lines the step printed to standard error.
             */
            const errors: string[] = [];
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The folders the check ran over.
             */
            const folders = [
              'package/a/broken',
              'package/a/core',
              'package/b/core',
              'package/z/broken',
            ];
            /**
             The status the step ended with.
             */
            const status = await closureChangedPackages({
              packages: folders.join(' ',),
              cwd: '/checkout',
              processors: NAMESPACE_PROCESSORS,
              totalMemoryBytes: NAMESPACE_MEMORY_BYTES,
              progressIntervalMilliseconds: 60_000,
              reportMeasuredTime: function quiet() {
                // The measured-time lines go to the step's log in the job.
              },
              run,
              print: function record(line: string,) {
                printed.push(line,);
              },
              printError: function recordError(line: string,) {
                errors.push(line,);
              },
              onRecord: async function recordRed({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/broken', 'package/z/broken',],],);
            expect(requests.filter(function isLinter(request,) {
              return request.file === 'monochromatic-lint';
            },)
              .map(function folderOf(request,) {
                return request.args.at(-1,) ?? '';
              },)
              .toSorted(function byPath(left: string, right: string,): number {
                return left.localeCompare(right,);
              },),).toStrictEqual(folders.toSorted(function byPath(left: string, right: string,): number {
                return left.localeCompare(right,);
              },),);
            expect(printed.join('\n',),).toContain('Passed package/a/core: the closure rule reported 0 warning(s) and no error',);
            expect(printed.join('\n',),).toContain('Passed package/b/core: the closure rule reported 0 warning(s) and no error',);
            for (const folder of folders) {
              expect(printed,).toContain(`::group::${folder}: closure rule (${String(folders.indexOf(folder,) + 1,)} of ${String(folders.length,)})`,);
            }
            expect(printed.filter(function isEndGroup(line: string,): boolean {
              return line === '::endgroup::';
            },),).toHaveLength(folders.length,);
            expect(errors.join('\n',),).toContain('::error::package/a/broken failed the closure rule check',);
            expect(errors.join('\n',),).toContain('::error::package/z/broken failed the closure rule check',);
          },
        },),
        it({
          name: 'starts no package once the time limit passes while two families are still running',
          fn: async () => {
            /**
             The moment the test reads as now.
             */
            let clock = 0;
            /**
             How many packages run their linter now.
             */
            let active = 0;
            /**
             Resolves when both families have started their first package.
             */
            const bothStarted = Promise.withResolvers<void>();
            /**
             The packages fetched, in order.
             */
            const fetched: string[] = [];
            /**
             The packages whose linter ran, in order.
             */
            const linted: string[] = [];
            /**
             The error lines printed.
             */
            const errors: string[] = [];
            /**
             The packages that ended red.
             */
            const recorded: (readonly string[])[] = [];
            /**
             The status the step ended with.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core package/a/other package/b/core package/c/core',
              cwd: '/checkout',
              deadline: 10,
              now: function moment(): number {
                return clock;
              },
              processors: 5,
              totalMemoryBytes: GITHUB_MEMORY_BYTES,
              progressIntervalMilliseconds: 60_000,
              reportMeasuredTime: function quiet() {
                // The measured-time lines go to the step's log in the job.
              },
              run: async function answer(request,) {
                if (request.file === 'cargo') {
                  fetched.push((request.args[3] ?? '').replace('/Cargo.toml', '',),);
                  return CLEAN_ANSWER;
                }
                linted.push(request.args.at(-1,) ?? '',);
                active += 1;
                if (active === 2) {
                  // Time moves past the deadline while both families still run.
                  clock = 100;
                  bothStarted.resolve();
                }
                await bothStarted.promise;
                active -= 1;
                return CLEAN_ANSWER;
              },
              print: function quiet() {
                // Nothing read.
              },
              printError: function recordError(line: string,) {
                errors.push(line,);
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },);
            expect(status,).toBe(1,);
            expect(fetched.toSorted(),).toStrictEqual(['package/a/core', 'package/b/core',],);
            expect(linted.toSorted(),).toStrictEqual(['package/a/core', 'package/b/core',],);
            expect(recorded,).toStrictEqual([['package/a/other', 'package/c/core',],],);
            expect(errors.toSorted(),).toStrictEqual([
              '::error::package/a/other was not looked at: the shard\'s time ran out before it started',
              '::error::package/c/core was not looked at: the shard\'s time ran out before it started',
            ].toSorted(),);
          },
        },),
        it({
          name: 'runs one family at a time on a small machine and reports each package\'s measured time',
          fn: async () => {
            /**
             How many packages run their linter now.
             */
            let active = 0;
            /**
             The most packages that ran beside each other.
             */
            let mostActive = 0;
            /**
             The packages whose linter ran, in order.
             */
            const linted: string[] = [];
            /**
             The measured times reported, with each package and whether it passed.
             */
            const reported: { readonly item: string; readonly passed: boolean }[] = [];
            /**
             The stand-in programs, clean for every package.
             */
            const { run, } = recordingRun({
              answers: new Map([
                ['package/a/core', CLEAN_ANSWER,],
                ['package/b/core', CLEAN_ANSWER,],
              ],),
            },);
            /**
             The status the step ended with.
             */
            const status = await closureChangedPackages({
              packages: 'package/a/core package/b/core',
              cwd: '/checkout',
              processors: GITHUB_PROCESSORS,
              totalMemoryBytes: GITHUB_MEMORY_BYTES,
              progressIntervalMilliseconds: 60_000,
              reportMeasuredTime: function report(request,) {
                reported.push({
                  item: request.item,
                  passed: request.passed,
                },);
              },
              run: async function answer(request,) {
                if (request.file === 'cargo') return CLEAN_ANSWER;
                active += 1;
                mostActive = Math.max(mostActive, active,);
                linted.push(request.args.at(-1,) ?? '',);
                await new Promise<void>(function wait(resolve,) {
                  setTimeout(resolve, 5,);
                },);
                active -= 1;
                return CLEAN_ANSWER;
              },
              print: function quiet() {
                // Nothing read.
              },
              printError: function quiet() {
                // Nothing read.
              },
            },);
            expect(status,).toBe(0,);
            expect(mostActive,).toBe(1,);
            expect(linted,).toStrictEqual(['package/a/core', 'package/b/core',],);
            expect(reported,).toStrictEqual([
              {
                item: 'package/a/core',
                passed: true,
              },
              {
                item: 'package/b/core',
                passed: true,
              },
            ],);
          },
        },),
      ],
    },),
    //endregion The lint step's judgement
    //region The system libraries
    describe({
      name: isClosurePackageFolder.name,
      children: [
        it({
          name: 'leaves out every package Linux cannot build and keeps the ones that need libraries',
          fn: async () => {
            for (const folder of Object.keys(RUST_CLOSURE_PACKAGES_NOT_CHECKED_ON_LINUX,)) {
              expect([folder, isClosurePackageFolder(folder,),],).toStrictEqual([folder, false,],);
            }
            for (const folder of Object.keys(RUST_UBUNTU_PACKAGES,)) {
              expect([folder, isClosurePackageFolder(folder,),],).toStrictEqual([folder, true,],);
            }
          },
        },),
      ],
    },),
    describe({
      name: systemLibrariesFor.name,
      children: [
        it({
          name: 'names the Ubuntu packages the music player desktop app needs, sorted and without repeats',
          fn: async () => {
            /**
             The Ubuntu packages for the music player's desktop app.
             */
            const names = systemLibrariesFor({ packages: ['package/music-player/desktop-app',], },);
            expect(names,).toStrictEqual(
              (RUST_UBUNTU_PACKAGES['package/music-player/desktop-app'] ?? []).toSorted(),
            );
            expect(names,).toContain('cmake',);
          },
        },),
        it({
          name: 'names for each matrix leg only what its own packages need, and for all legs together everything',
          fn: async () => {
            const packages = Object.keys(RUST_UBUNTU_PACKAGES,).join(' ',);
            const total = 3;
            // How many packages a leg gets follows the measured times, so the test asks what each library is there for.
            const legFolders = Array.from({ length: total, }, function foldersAt(_value: unknown, at: number,) {
              return closureShardFoldersOf({ packages, shard: { index: at + 1, total, }, },);
            },);
            const legs = legFolders.map(function librariesOf(folders,) {
              return systemLibrariesFor({ packages: folders, },);
            },);
            const everything = systemLibrariesFor({ packages: Object.keys(RUST_UBUNTU_PACKAGES,), },);
            expect([...new Set(legs.flat(),),].toSorted(),).toStrictEqual([...everything,].toSorted(),);
            for (const [at, leg,] of legs.entries()) {
              const needed = new Set((legFolders[at] ?? []).flatMap(function needsOf(folder: string,) {
                return RUST_UBUNTU_PACKAGES[folder] ?? [];
              },),);
              expect(leg.filter(function isNotNeeded(library: string,) {
                return !needed.has(library,);
              },),).toStrictEqual([],);
            }
          },
        },),
        it({
          name: 'reads the map it is given and answers no package for an unknown folder',
          fn: async () => {
            expect(systemLibrariesFor({
              packages: ['package/x/core',],
              packageLibraries: {
                'package/x/core': [
                  'zlib1g-dev',
                  'cmake',
                  'zlib1g-dev',
                ],
              },
            },),).toStrictEqual(['cmake', 'zlib1g-dev',],);
            expect(systemLibrariesFor({
              packages: ['package/unknown/core',],
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion The system libraries
  ],
},);
