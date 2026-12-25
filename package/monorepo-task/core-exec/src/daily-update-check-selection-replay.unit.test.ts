/**
 Replays the daily update's package-check selection on real past update commits of this repository.

 Each night is read from Git's own history: the update's first and last commit of that local date, the changed paths
 between them, the workspace graph from the after commit's manifests, the changed Cargo locks, and the pnpm and toolchain
 locks. The recorded failed package list is empty and the last full Rust pass is one day before the night, so the
 selection is what a normal night selects from what that update moved.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import { join, resolve, } from 'node:path';

import {
  changedPathsBetweenCommits,
  type PackageCheck,
  pnpmImporterMoves,
  readManifestsAtCommit,
  selectChecksFromFacts,
  toolchainLockMoves,
} from '../dist/final/node/testing.mjs';

/**
 Milliseconds in one day, used to put the last full Rust pass one day before a replayed night.
 */
const MILLISECONDS_PER_DAY = 24 * 60 * 60 * 1_000;

/**
 The commit date prefix length of an ISO 8601 date, which is the local date Git wrote.
 */
const LOCAL_DATE_LENGTH = 'YYYY-MM-DD'.length;

/**
 The repository root, found by walking up from this package to the folder holding `pants.toml`.
 */
function repositoryRoot(): string {
  /**
   The folder being looked at.
   */
  let current = resolve(import.meta.dirname,);
  while (!existsSync(join(current, 'pants.toml',))) {
    /**
     The parent folder.
     */
    const parent = resolve(current, '..',);
    if (parent === current) return current;
    current = parent;
  }
  return current;
}

/**
 The repository root, read once.
 */
const ROOT = repositoryRoot();

/**
 Runs one read-only Git command in the repository.

 @param args - arguments after `git -C <root>`

 @returns standard output

 @throws Error when Git fails

 @example
 ```ts
 const log = git(['log', 'main', '--format=%H%x00%cI%x00%s']);
 ```
 */
function git(args: readonly string[],): string {
  /**
   What Git answered.
   */
  const answer = spawnSync(
    'git',
    ['-C', ROOT, ...args,],
    {
      encoding: 'utf8',
      maxBuffer: 1 << 28,
    },
  );
  if (answer.status !== 0)
    throw new Error(`git ${args.join(' ',)} failed: ${answer.stderr}`,);
  return answer.stdout;
}

/**
 One update commit as the history lists it.
 */
type UpdateCommit = {
  /**
   Commit identifier.
   */
  readonly hash: string;
  /**
   Committer date in ISO 8601.
   */
  readonly date: string;
  /**
   Subject line.
   */
  readonly subject: string;
};

/**
 Every update commit of `main`, newest first.

 @returns the update commits

 @example
 ```ts
 const commits = updateCommits();
 ```
 */
function updateCommits(): readonly UpdateCommit[] {
  return git([
    'log',
    'main',
    '--format=%H%x00%cI%x00%s',
  ],).split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      /**
       The three fields separated by NUL.
       */
      const [hash = '', date = '', subject = '',] = line.split('\0',);
      return {
        hash,
        date,
        subject,
      };
    },)
    .filter(function isUpdate(commit,) {
      return commit.subject.startsWith('chore(*): daily update of',)
        || commit.subject.startsWith('chore(toolchain): daily update of',);
    },);
}

/**
 Every update commit on one local date, oldest first.

 @param date - the local date `YYYY-MM-DD`

 @returns the commits in time order

@throws Error when the history holds no update commit on that date

 @example
 ```ts
 const commits = commitsOn('2026-12-20');
 ```
 */
function commitsOn(date: string,): readonly UpdateCommit[] {
  return updateCommits()
    .filter(function isOn(commit,) {
      return commit.date.slice(
        0,
        LOCAL_DATE_LENGTH,
      ) === date;
    },)
    .toSorted(function oldestFirst(left, right,) {
      return left.date.localeCompare(right.date,);
    },);
}

/**
 The parent commit of one commit.

 @param hash - the commit

 @returns its first parent, or itself when it has none

 @example
 ```ts
 const before = parentOf(commit);
 ```
 */
function parentOf(hash: string,): string {
  return git([
    'rev-list',
    '--parents',
    '-n',
    '1',
    hash,
  ],).trim()
    .split(' ',)[1] ?? hash;
}

/**
 One repository file's text at one commit, empty when the commit does not hold it.

 @param commit - the commit

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 const lock = fileAt('HEAD', 'pnpm-lock.yaml');
 ```
 */
function fileAt(commit: string, path: string,): string {
  /**
   What Git answered.
   */
  const answer = spawnSync(
    'git',
    ['-C', ROOT, 'show', `${commit}:${path}`,],
    {
      encoding: 'utf8',
      maxBuffer: 1 << 28,
    },
  );
  return answer.status === 0 ? answer.stdout : '';
}

/**
 Every check the manifests at one commit imply: a type check for each `package.json` and a Clippy check for each
 `Cargo.toml`, ordered by package and kind.

 @param manifests - the commit's manifests

 @returns the checks

 @example
 ```ts
 const checks = checksOfManifests(manifests);
 ```
 */
function checksOfManifests(manifests: readonly { readonly path: string; readonly text: string; }[],): readonly PackageCheck[] {
  /**
   Kinds each package folder holds.
   */
  const kinds = new Map<string, { typescript: boolean; rust: boolean }>();
  for (const manifest of manifests) {
    /**
     The manifest's path parts.
     */
    const parts = manifest.path.split('/',);
    if (parts.length !== 4) continue;
    /**
     The package folder.
     */
    const packageDirectory = parts.slice(
      0,
      3,
    )
      .join('/',);
    /**
     The kinds already seen for the package.
     */
    const entry = kinds.get(packageDirectory,) ?? {
      typescript: false,
      rust: false,
    };
    if (manifest.path.endsWith('/package.json',)) entry.typescript = true;
    if (manifest.path.endsWith('/Cargo.toml',)) entry.rust = true;
    kinds.set(
      packageDirectory,
      entry,
    );
  }
  /**
   The checks, ordered by package and kind.
   */
  const checks: PackageCheck[] = [];
  for (const [packageDirectory, entry,] of [...kinds,].toSorted(function byPath([left,], [right,],) {
    return left.localeCompare(right,);
  },)) {
    if (entry.typescript) {
      checks.push({
        package: packageDirectory,
        kind: 'typescript',
        task: 'lint:types',
        timeoutMs: 1,
      },);
    }
    if (entry.rust) {
      checks.push({
        package: packageDirectory,
        kind: 'rust',
        task: 'lint:clippy',
        timeoutMs: 1,
      },);
    }
  }
  return checks;
}

/**
 The selection of one past update night.

 @param date - the local date

 @returns the selected package folders, selected checks, skipped checks and root moves

 @example
 ```ts
 const night = await selectionOfNight('2026-12-20');
 ```
 */
async function selectionOfNight(date: string,) {
  /**
   Update commits of that local date.
   */
  const commits = commitsOn(date,);
  if (commits.length === 0) throw new Error(`no daily update commit on ${date}`,);
  /**
   The first update commit of the night.
   */
  const [first,] = commits;
  /**
   The last update commit of the night.
   */
  const last = commits.at(-1,);
  if ((first === undefined) || (last === undefined)) throw new Error(`no daily update commit on ${date}`,);
  /**
   The commit before the first update commit and the last update commit.
   */
  const before = parentOf(first.hash,);
  /**
   The last update commit.
   */
  const after = last.hash;
  /**
   The manifests, changed paths and commit time read from the history.
   */
  const [manifests, changedPaths,] = await Promise.all([
    readManifestsAtCommit({
      repository: ROOT,
      commit: after,
    },),
    changedPathsBetweenCommits({
      repository: ROOT,
      before,
      after,
    },),
  ],);
  /**
   Changed paths as a set, for deciding which locks changed.
   */
  const changed = new Set(changedPaths,);
  /**
   The pnpm lock before and after, empty when the update did not change it.
   */
  const pnpmLock = changed.has('pnpm-lock.yaml',)
    ? {
      before: fileAt(
        before,
        'pnpm-lock.yaml',
      ),
      after: fileAt(
        after,
        'pnpm-lock.yaml',
      ),
    }
    : {
      before: '',
      after: '',
    };
  /**
   The toolchain lock before and after, empty when the update did not change it.
   */
  const toolchainLock = changed.has('chromapm.lock.json',)
    ? {
      before: fileAt(
        before,
        'chromapm.lock.json',
      ),
      after: fileAt(
        after,
        'chromapm.lock.json',
      ),
    }
    : {
      before: '',
      after: '',
    };
  /**
   Each changed package `Cargo.lock` before and after.
   */
  const cargoLocks = new Map<string, { before: string; after: string }>();
  for (const path of changedPaths) {
    if (!path.endsWith('/Cargo.lock',)) continue;
    /**
     Package folder the lock belongs to.
     */
    const packageDirectory = path.slice(
      0,
      -'/Cargo.lock'.length,
    );
    if (packageDirectory.split('/',).length !== 3) continue;
    cargoLocks.set(
      packageDirectory,
      {
        before: fileAt(
          before,
          path,
        ),
        after: fileAt(
          after,
          path,
        ),
      },
    );
  }
  /**
   The commit's own time in milliseconds.
   */
  const nightMoment = Date.parse(last.date,);
  return selectChecksFromFacts({
    checks: checksOfManifests(manifests,),
    state: {
      kind: 'present',
      failedPackages: [],
      lastFullRustPassAt: new Date(nightMoment - MILLISECONDS_PER_DAY,).toISOString(),
    },
    nowIso: new Date(nightMoment,).toISOString(),
    changedPaths,
    pnpmLock,
    toolchainLock,
    manifests,
    cargoLocks,
  },);
}

/**
 One real past night and the package folders its selection must hold.

 Each date is a real night of this repository's daily update; the package list is what the selection chosen for it,
 written by the replay on 2026-12-20.
 */
const REPLAY_NIGHTS: readonly {
  readonly date: string;
  readonly selectedPackages: readonly string[];
  readonly selectedChecks: number;
  readonly skippedChecks: number;
}[] = [
  {
    date: '2026-12-14',
    selectedPackages: [
      'package/file-enforcer/cli',
      'package/file-enforcer/core-rust',
      'package/git-policy/cli',
      'package/git-policy/cli.fuzz',
      'package/music-player/desktop-app',
      'package/typeface/aquaticat',
    ],
    selectedChecks: 7,
    skippedChecks: 287,
  },
  {
    date: '2026-12-16',
    selectedPackages: [
      'package/browser-selector/desktop-app',
      'package/browserslist/core-rust',
      'package/cargo-shadow/cli',
      'package/chromapm/cli',
      'package/config/oxlint',
      'package/file-enforcer/cli',
      'package/file-enforcer/core-rust',
      'package/file-manager/app',
      'package/file-manager/variant-gtk-sticky',
      'package/file-manager/variant-qt',
      'package/fix-packages-after-copying-a-folder/core-rust',
      'package/forbidden-strings/cli',
      'package/forbidden-strings/cli.fuzz',
      'package/forbidden-strings/core',
      'package/forbidden-strings/core.bench',
      'package/forbidden-strings/core.fuzz',
      'package/git-policy/cli',
      'package/git-policy/cli.fuzz',
      'package/ide/app',
      'package/linter/monochromatic-lint',
      'package/linter/monochromatic-lint-closure',
      'package/linter/monochromatic-lint.fuzz',
      'package/llm/token-count',
      'package/music-player/desktop-app',
      'package/music-player/truepeak-core',
      'package/music-player/truepeak-core.bench',
      'package/nested-wayland-session/cli',
      'package/oxlint-plugin/no-restricted-syntax',
      'package/oxlint-plugin/prefer-readonly-parameter-type',
      'package/oxlint-plugin/stylistic',
      'package/oxlint-plugin/test-import',
      'package/oxlint-plugin/tsdoc',
      'package/parallel-work-within-a-budget/core-rust',
      'package/ssg/aquati.cat',
      'package/starting-and-watching-programs/core-rust',
      'package/terminal/app',
    ],
    selectedChecks: 43,
    skippedChecks: 217,
  },
  {
    date: '2026-12-19',
    selectedPackages: [],
    selectedChecks: 0,
    skippedChecks: 276,
  },
  {
    date: '2026-12-20',
    selectedPackages: [
      'package/before-enter/cli',
      'package/browser-selector/desktop-app',
      'package/browserslist/core-rust',
      'package/cargo-shadow/cli',
      'package/chromapm/cli',
      'package/dependency-catalog/core-native',
      'package/file-enforcer/cli',
      'package/file-enforcer/core-rust',
      'package/file-manager/app',
      'package/file-manager/variant-gtk-sticky',
      'package/file-manager/variant-qt',
      'package/forbidden-strings/cli',
      'package/forbidden-strings/cli.fuzz',
      'package/forbidden-strings/core.bench',
      'package/forbidden-strings/core.fuzz',
      'package/fy/cli-rust',
      'package/git-policy/cli',
      'package/git-policy/cli.fuzz',
      'package/ide/app',
      'package/jsonc-edit/core-rust.fuzz',
      'package/linter/monochromatic-lint',
      'package/linter/monochromatic-lint-closure',
      'package/linter/monochromatic-lint.fuzz',
      // Its Rust half, `rust/Cargo.toml`, uses `paired-text`, which that night moved.
      'package/music-player/android-app',
      'package/music-player/desktop-app',
      'package/music-player/paired-text',
      'package/music-player/truepeak-core.bench',
      'package/nested-wayland-session/cli',
      'package/terminal/app',
      'package/xml-edit/core-rust.fuzz',
      'package/zfs/request-to-openzfs-kernel-device.fuzz',
    ],
    selectedChecks: 38,
    skippedChecks: 240,
  },
];

await describe({
  name: '',
  children: [
    describe({
      name: 'the selection replayed on real past update commits',
      concurrency: 1,
      children: [
        ...REPLAY_NIGHTS.map(function entryOf(replay,) {
          return it({
            name: `selects for ${replay.date} the packages its moved locks reach, and nothing for a compiler move alone`,
            fn: async () => {
              /**
               The selection of that night.
               */
              const selection = await selectionOfNight(replay.date,);
              /**
               The selected package folders, ordered and distinct.
               */
              const selectedPackages = [...new Set(selection.selected.map(function packageOf(entry,) {
                return entry.package;
              },),),].toSorted();
              expect(selectedPackages,).toEqual([...replay.selectedPackages,],);
              expect(selection.selected.length,).toBe(replay.selectedChecks,);
              expect(selection.skipped.length,).toBe(replay.skippedChecks,);
              expect(selection.fullPass,).toBe(false,);
              expect(selection.rustFullPass,).toBe(false,);
            },
          },);
        },),
        it({
          name: 'selects every Rust check for a night with the weekly pass due, and records the rule would select all for the rust row alone never',
          fn: async () => {
            /**
             The last night's selection with a full Rust pass older than seven days.
             */
            const commits = commitsOn('2026-12-20',);
            /**
             The last update commit of that night.
             */
            const last = commits.at(-1,);
            if (last === undefined) throw new Error('expected an update commit on 2026-12-20',);
            /**
             The commit before the night's first update commit.
             */
            const before = parentOf(commits[0]?.hash ?? '',);
            /**
             Manifests, changed paths, pnpm lock, toolchain lock and changed Cargo locks of the night.
             */
            const [manifests, changedPaths,] = await Promise.all([
              readManifestsAtCommit({
                repository: ROOT,
                commit: last.hash,
              },),
              changedPathsBetweenCommits({
                repository: ROOT,
                before,
                after: last.hash,
              },),
            ],);
            /**
             Changed paths as a set.
             */
            const changed = new Set(changedPaths,);
            /**
             The pnpm lock pair of the night.
             */
            const pnpmLock = changed.has('pnpm-lock.yaml',)
              ? {
                before: fileAt(
                  before,
                  'pnpm-lock.yaml',
                ),
                after: fileAt(
                  last.hash,
                  'pnpm-lock.yaml',
                ),
              }
              : {
                before: '',
                after: '',
              };
            /**
             The toolchain lock pair of the night.
             */
            const toolchainLock = changed.has('chromapm.lock.json',)
              ? {
                before: fileAt(
                  before,
                  'chromapm.lock.json',
                ),
                after: fileAt(
                  last.hash,
                  'chromapm.lock.json',
                ),
              }
              : {
                before: '',
                after: '',
              };
            /**
             Changed Cargo locks of the night.
             */
            const cargoLocks = new Map<string, { before: string; after: string }>();
            for (const path of changedPaths) {
              if (!path.endsWith('/Cargo.lock',)) continue;
              /**
               Package folder of the lock.
               */
              const packageDirectory = path.slice(
                0,
                -'/Cargo.lock'.length,
              );
              if (packageDirectory.split('/',).length !== 3) continue;
              cargoLocks.set(
                packageDirectory,
                {
                  before: fileAt(
                    before,
                    path,
                  ),
                  after: fileAt(
                    last.hash,
                    path,
                  ),
                },
              );
            }
            /**
             The checks the manifests imply.
             */
            const checks = checksOfManifests(manifests,);
            /**
             The night's time in milliseconds.
             */
            const moment = Date.parse(last.date,);
            /**
             With the full Rust pass more than seven days old.
             */
            const weekly = selectChecksFromFacts({
              checks,
              state: {
                kind: 'present',
                failedPackages: [],
                lastFullRustPassAt: new Date(moment - (8 * MILLISECONDS_PER_DAY),).toISOString(),
              },
              nowIso: new Date(moment,).toISOString(),
              changedPaths,
              pnpmLock,
              toolchainLock,
              manifests,
              cargoLocks,
            },);
            expect(weekly.rustFullPass,).toBe(true,);
            /**
             The Rust checks the manifests imply.
             */
            const rustChecks = checks.filter(function isRust(check,) {
              return check.kind === 'rust';
            },);
            expect(weekly.selected.filter(function isRust(entry,) {
              return entry.kind === 'rust';
            },).length,).toBe(rustChecks.length,);
            expect(weekly.selected.some(function isWeekly(entry,) {
              return (entry.kind === 'rust') && entry.reasons.join(' ',)
                .includes('weekly full Rust pass is due');
            },),).toBe(true,);
            /**
             Root pnpm moves of the night, read to check the compiler and linter rule against history.
             */
            const rootMoves = pnpmLock.before === pnpmLock.after
              ? []
              : pnpmImporterMoves({
                before: pnpmLock.before,
                after: pnpmLock.after,
                importer: '.',
              },);
            expect(rootMoves.filter(function isTypeScriptCompiler(move,) {
              return (move.name === 'typescript') || (move.name === 'tsrs');
            },),).toEqual([],);
            expect(rootMoves.filter(function isLinter(move,) {
              return (move.name === 'oxlint') || move.name.startsWith('oxlint-',);
            },),).toEqual([],);
            /**
             The toolchain moves of the night.
             */
            const toolMoves = toolchainLockMoves({
              before: toolchainLock.before,
              after: toolchainLock.after,
            },);
            expect(toolMoves.some(function isRust(move,) {
              return move.name === 'rust';
            },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
