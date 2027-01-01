/**
 The plan's decision for the Rust lint check: which crates a push or a request can have changed, so their Clippy and
 rustfmt targets run again, and which of them are still red.

 A crate is selected by a change to its own sources, manifest, lock, `BUILD` file or lint settings, by a change to the
 sources or manifest of a crate it depends on, and by a change to its entry that leaves code for another system unlinted
 in the excuse list. A change to the settings every crate reads or to the toolchain the lock pins selects every crate;
 a change to the job's own programs, a composite action it uses or its workflow lines selects the crate sample. The
 closure rule check beside it selects in the same way and walks the same graph (`ci-push-checks-rust-crates.ts`).

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackageListChanges, } from './ci-push-checks-package-list-changes.ts';
import {
  sharedPathsAmong,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  namedListOf,
  sharedInputsChangedOf,
} from './ci-push-checks-reason-lists.ts';
import {
  isRustCrateFolder,
  orderedCrateFoldersOf,
  reachedCratesOf,
  type CrateReach,
} from './ci-push-checks-rust-crates.ts';
import { RUST_LINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-rust-lint-inputs.data.ts';
import { rustLintSampleOf, } from './ci-push-checks-rust-sample.ts';
import {
  changedJobFilesOf,
  selectionWithSampleOf,
  type SampleProfile,
} from './ci-push-checks-package-tests-sample.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
import {
  toolLockChangeMovesRows,
  toolLockChangesOf,
} from './ci-push-checks-tool-lock-rows.ts';
import {
  EXCUSE_LIST,
  excuseListOf,
} from './package-test-kinds-excuses.ts';
import { OTHER_SYSTEMS, } from './rust-code-for-other-systems.ts';
import { releasedMacClosureOfManifests, } from './rust-released-mac-manifests.ts';
import { RELEASE_REGISTRY_PATH, } from './rust-released-mac-programs.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The id of the Rust lint check in the catalogue.
 */
export const RUST_LINT_CHECK_ID = 'rust-lint';

/**
 The marker the Rust lint check's record step carries.
 */
export const RUST_LINT_MARKER = 'ci-push-checks-rust-lint-v1';

/**
 The lock of the repository's tools.
 */
const TOOL_LOCK_PATH = 'chromapm.lock.json';

/**
 The rows of the tool lock that decide what a lint says: the Rust toolchain, whose Clippy and rustfmt change with it, and
 the Zig that builds a crate's native library before Clippy reads it.
 */
const TOOLS_THAT_LINT_RUST: readonly string[] = [
  'rust',
  'zig',
];

/**
 The crates this check leaves to another check, with the reason for each. A crate that only fails is never here: it stays
 and reads red.
 */
export const RUST_LINT_LEFT_OUT_CRATES: Readonly<Record<string, string>> = {
  'package/music-player/android-app/rust':
    'the music-player-android-app check runs its lint.clippy with the Android NDK and cargo-ndk no other job has',
};

/**
 The manifest and lock of a crate, whose change reaches the crates depending on it, as a change to its sources does.
 */
const SOURCE_AND_MANIFEST_NAMES: ReadonlySet<string> = new Set([
  'Cargo.toml',
  'Cargo.lock',
],);

/**
 The files that configure how a crate's own lint reads it and reach no other crate.
 */
const CRATE_SETTING_NAMES: ReadonlySet<string> = new Set([
  'BUILD',
  'clippy.toml',
  '.clippy.toml',
  'rustfmt.toml',
  '.rustfmt.toml',
  'rust-toolchain',
  'rust-toolchain.toml',
],);

//endregion Constants

//region The crates of the check

/**
 Whether one folder is a crate this check lints.

 @param folder - the candidate folder

 @returns whether it is a crate of a package that no other check lints

 @example
 ```ts
 isRustLintCrateFolder('package/logger/core'); // true
 ```
 */
export function isRustLintCrateFolder(folder: string,): boolean {
  return isRustCrateFolder(folder,) && (!Object.hasOwn(
    RUST_LINT_LEFT_OUT_CRATES,
    folder,
  ));
}

/**
 Every crate the check lints, ordered.

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @returns the crate folders

 @example
 ```ts
 rustLintCratesOf({ cargoFolders: new Set(['package/a/core']) }); // ['package/a/core']
 ```
 */
export function rustLintCratesOf({ cargoFolders, }: {
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  return orderedCrateFoldersOf([...cargoFolders,].filter(isRustLintCrateFolder,),);
}

/**
 How far one changed path reaches for a lint: a source, manifest or lock reaches the crates depending on its crate, a
 lint setting or a UI file only its own crate, and anything else nowhere.

 @param path - repository-relative changed path

 @returns how far it reaches

 @example
 ```ts
 rustLintReachOf('package/logger/core/src/lib.rs'); // 'crate-and-dependents'
 rustLintReachOf('package/logger/core/BUILD'); // 'crate'
 rustLintReachOf('package/logger/core/README.md'); // 'none'
 ```
 */
export function rustLintReachOf(path: string,): CrateReach {
  /**
   The path's own last part.
   */
  const name = path.slice(path.lastIndexOf('/',) + 1,);
  if (SOURCE_AND_MANIFEST_NAMES.has(name,)) return 'crate-and-dependents';
  if (path.endsWith('.rs',)) return 'crate-and-dependents';
  if (CRATE_SETTING_NAMES.has(name,)) return 'crate';
  if (path.endsWith('.slint',)) return 'crate';
  return path.endsWith('/.cargo/config.toml',) ? 'crate' : 'none';
}

//endregion The crates of the check

//region Selecting the crates one range lints

/**
 Reads one file's text at one commit, or an empty string when the commit holds no such file.
 */
export type ToolLockReader = (request: {
  readonly commit: string;
  readonly path: string;
},) => Promise<string>;

/**
 Each crate's entries that leave code for another system unlinted, as one text a crate.

 @param text - the excuse list, or an empty string for a commit without one

 @returns the entries by crate folder

 @throws SyntaxError when the text is not JSON

 @example
 ```ts
 clippyExcusesByFolder('{"package/a/b":{"rust-macos-clippy":"why"}}');
 ```
 */
function clippyExcusesByFolder(text: string,): ReadonlyMap<string, string> {
  /**
   The entries read so far.
   */
  const entries = new Map<string, string>();
  if (text === '') return entries;
  for (const excuse of excuseListOf({ text, },)
    .excuses) {
    if (!OTHER_SYSTEMS.some(function isKind(system,): boolean {
      return system.excuseKind === excuse.kind;
    },)) continue;
    entries.set(
      excuse.folder,
      `${entries.get(excuse.folder,) ?? ''}${excuse.kind}: ${excuse.why}\n`,
    );
  }
  return entries;
}

/**
 The crate folders whose entries for another system's Clippy differ between the excuse list at two commits, which lints
 them again: an entry that is gone leaves code to lint that was never linted.

 @param before - the list at the start of the range

 @param after - the list at its end

 @returns the folders

 @throws SyntaxError when a text is not JSON

 @example
 ```ts
 foldersWithChangedClippyExcuses({ before: '{}', after: '{"package/a/b":{"rust-macos-clippy":"why"}}' });
 // ['package/a/b']
 ```
 */
function foldersWithChangedClippyExcuses({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): readonly string[] {
  /**
   The entries at the start.
   */
  const old = clippyExcusesByFolder(before,);
  /**
   The entries at the end.
   */
  const current = clippyExcusesByFolder(after,);
  return [...new Set([
    ...old.keys(),
    ...current.keys(),
  ],),].filter(function differs(folder,): boolean {
    return old.get(folder,) !== current.get(folder,);
  },);
}

/**
 The crates one range lints: those its paths reach, the red ones and those whose entry for another system's Clippy
 changed, or every crate.

 @param changed - the check's range, or `start: whole-tree` for every crate

 @param redPackages - crates the last record said were red

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files' texts at one commit in one answer, when it was given

 @param listChanges - the changed list modules read by their entries, when they were read

 @param jobFiles - the files the job runs, when they were read

 @param workflowJobChanged - whether the workflow's part for this job changed

 @param sampleProfile - the check's sample profile

 @returns every crate, or the selected crate folders ordered

 @example
 ```ts
 await selectRustLintCrates({ changed, redPackages: [], graph, cargoFolders, headCommit, textAt });
 ```
 */
export async function selectRustLintCrates({
  changed,
  redPackages,
  graph,
  cargoFolders,
  headCommit,
  textAt,
  textsAt,
  listChanges,
  jobFiles,
  workflowJobChanged,
  sampleProfile,
}: {
  readonly changed: ChangedPaths;
  readonly redPackages: readonly string[];
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly headCommit: string;
  readonly textAt: ToolLockReader;
  readonly textsAt?: (request: { readonly commit: string; readonly paths: readonly string[]; },) => Promise<ReadonlyMap<string, string>>;
  readonly listChanges?: PackageListChanges;
  readonly jobFiles?: readonly string[];
  readonly workflowJobChanged?: boolean;
  readonly sampleProfile?: SampleProfile;
},): Promise<PackageSelection> {
  if (changed.start === WHOLE_TREE_START) return {
    all: true,
    packages: [],
  };
  /**
   The changed paths this check ignores, version-only manifests and changelogs.
   */
  const ignored = await ignoredPathsOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The changed paths, in the order the range listed them.
   */
  const paths = [...changed.paths,].filter(function isRead(path: string,): boolean {
    return !ignored.has(path,);
  },);
  /**
   The changed paths that matched the shared inputs of every crate's lint.
   */
  const sharedChanged = sharedPathsAmong({
    paths,
    patterns: RUST_LINT_SHARED_INPUT_PATTERNS,
  },)
    .filter(function isStillShared(path: string,): boolean {
      // A list that was read by its entries no longer selects every crate.
      return !(listChanges?.readPaths
        .has(path,)
        ?? false);
    },);
  if (sharedChanged.length > 0) {
    return {
      all: true,
      packages: [],
      reason: `${sharedInputsChangedOf(sharedChanged)}, so it lints every crate`,
    };
  }
  if (paths.includes(TOOL_LOCK_PATH,)) {
    /**
     The lock at each end of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: changed.start,
        path: TOOL_LOCK_PATH,
      },),
      textAt({
        commit: headCommit,
        path: TOOL_LOCK_PATH,
      },),
    ],);
    /**
     What the lock change did to the rows that lint Rust.
     */
    const toolChange = toolLockChangesOf({
      before,
      after,
      names: TOOLS_THAT_LINT_RUST,
    },);
    if (toolLockChangeMovesRows(toolChange,)) {
      return {
        all: true,
        packages: [],
        reason: toolChange.readable
          ? `${TOOL_LOCK_PATH} changed the row(s) ${namedListOf(toolChange.rows)} that lint Rust, so it lints every crate`
          : `${TOOL_LOCK_PATH} could not be read as a tool lock, so it lints every crate`,
      };
    }
  }
  /**
   The excuse list at each end of a range that changed it.
   */
  const lists = paths.includes(EXCUSE_LIST,)
    ? await Promise.all([
      changed.start,
      headCommit,
    ].map(async function listAt(commit,): Promise<string> {
      return await textAt({
        commit,
        path: EXCUSE_LIST,
      },);
    },),)
    : [];
  /**
   The crates whose entry for another system's Clippy changed.
   */
  const reExcused = foldersWithChangedClippyExcuses({
    before: lists[0] ?? '',
    after: lists[1] ?? '',
  },);
  /**
   The crates a changed list of the range is for.
   */
  const listed = (listChanges?.listed ?? []).filter(function isOwnCrate(folder: string,): boolean {
    return cargoFolders.has(folder,) && isRustLintCrateFolder(folder,);
  },);
  /**
   The crates selected before the sample.
   */
  const selectedFolders = new Set([
    ...reachedCratesOf({
      changed: {
        start: changed.start,
        paths: new Set(paths,),
      },
      graph,
      cargoFolders,
      // A red or re-excused crate the tree no longer holds is let go: its step finds no target and Cargo no manifest,
      // so it could only fail on it for ever.
      redPackages: [
        ...redPackages,
        ...reExcused,
      ].filter(function holdsACrate(folder: string,): boolean {
        return cargoFolders.has(folder,);
      },),
      isOwnCrate: isRustLintCrateFolder,
      reachOf: rustLintReachOf,
    },),
    ...listed,
  ],);
  /**
   Whether a manifest or lock changed, which can make a released Mac program reach a crate no other change selects.
   */
  const manifestOrLockChanged = paths.some(function isManifestOrLock(path: string,): boolean {
    /**
     The path's last part.
     */
    const name = path.slice(path.lastIndexOf('/',) + 1,);
    return (name === 'Cargo.toml') || (name === 'Cargo.lock');
  },);
  if ((selectedFolders.size > 0) || manifestOrLockChanged) {
    /**
     Every crate's manifest path at the head commit.
     */
    const manifestPaths = [...cargoFolders,].map(function manifestOf(folder: string,): string {
      return `${folder}/Cargo.toml`;
    },);
    /**
     Each manifest's text at the head commit.
     */
    const manifestTexts = textsAt === undefined
      ? new Map(await Promise.all(manifestPaths.map(async function readManifest(path: string,): Promise<readonly [string, string]> {
        return [path, await textAt({
          commit: headCommit,
          path,
        },),];
      },),))
      : await textsAt({
        commit: headCommit,
        paths: manifestPaths,
      },);
    /**
     The release registry's text at the head commit.
     */
    const registryText = await textAt({
      commit: headCommit,
      path: RELEASE_REGISTRY_PATH,
    },);
    for (const folder of releasedMacClosureOfManifests({
      registryText,
      manifests: manifestPaths.map(function manifestOf(path: string,) {
        return {
          path,
          text: manifestTexts.get(path,) ?? '',
        };
      },),
    },).keys()) {
      if (cargoFolders.has(folder,) && isRustLintCrateFolder(folder,)) selectedFolders.add(folder,);
    }
  }
  /**
   The crates selected before the sample.
   */
  const selected = orderedCrateFoldersOf(selectedFolders,);
  /**
   The changed job files that are no list read by its entries.
   */
  const changedJobFiles = changedJobFilesOf({
    paths,
    ...(jobFiles === undefined ? {} : { jobFiles, }),
    ...(workflowJobChanged === undefined ? {} : { workflowJobChanged, }),
  },)
    .filter(function isNoList(path: string,): boolean {
      return !(listChanges?.readPaths
        .has(path,)
        ?? false);
    },);
  return selectionWithSampleOf({
    reachedPackages: selected,
    changedJobFiles,
    profile: sampleProfile ?? rustLintSampleOf({ folders: rustLintCratesOf({ cargoFolders, },), },),
  },);
}

//endregion Selecting the crates one range lints
