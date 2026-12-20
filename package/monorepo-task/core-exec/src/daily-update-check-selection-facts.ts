/**
 Selecting the daily update's checks from facts already read: the moved packages, the workspace dependency graph, the
 recorded failed package list and the weekly full Rust pass.

 @module
 */

import {
  type DependencyGraph,
  manifestGraphOf,
  type ManifestFile,
} from './ci-push-checks-manifests.ts';
import { isPackageFolder, } from './ci-push-checks-oxlint-record-state.ts';
import {
  RUST_FULL_PASS_INTERVAL_MS,
} from './daily-update-check-state.ts';
import {
  allPackageFolders,
  type CheckSelection,
  fullPassSelection,
  isTypeScriptCompilerName,
  movesWords,
  type MovedPackage,
  reverseDependenciesOf,
  type SelectionFacts,
  withDependentsOf,
} from './daily-update-check-selection-types.ts';
import {
  cargoLockMoves,
  pnpmImporterMoves,
  toolchainLockMoves,
} from './daily-update-lock-moves.ts';
import { isLinterName, } from './daily-update-linter-move.ts';
import type {
  PackageCheck,
  SelectedCheckReport,
  SkippedCheckReport,
} from './daily-update-package-check-types.ts';

/**
 The repository's root importer key in `pnpm-lock.yaml`, whose dependencies include the TypeScript compiler and linter.
 */
const ROOT_IMPORTER = '.';

/**
 The Rust compiler's tool row in `chromapm.lock.json`.
 */
const RUST_TOOL_NAME = 'rust';

/**
 A dependency graph, or the reason the manifests could not be read as one.
 */
type GraphAnswer =
  | {
    /**
     The graph the manifests declare.
     */
    readonly graph: DependencyGraph;
  }
    | {
      /**
       Why no graph could be read.
       */
      readonly reason: string;
    };

/**
 Reads the workspace dependency graph from the manifests, or says why it could not.

 @param manifests - the commit's manifests

 @returns the graph, or the reason it could not be read

 @example
 ```ts
 const answer = graphOfManifests(manifests);
 ```
 */
function graphOfManifests(manifests: readonly ManifestFile[],): GraphAnswer {
  try {
    return { graph: manifestGraphOf(manifests,), };
  }
  catch (error) {
    return { reason: String(error,), };
  }
}

/**
 The selection from facts already read.

 @param facts - the checks, state, lock texts, changed paths, manifests and time

 @returns the selection

 @example
 ```ts
 const selection = selectChecksFromFacts({ checks, state, nowIso, changedPaths, pnpmLock, toolchainLock, manifests, cargoLocks, });
 ```
 */
export function selectChecksFromFacts(facts: SelectionFacts,): CheckSelection {
  /**
   The facts' parts, read once.
   */
  const {
    checks,
    state,
    nowIso,
    changedPaths,
    pnpmLock,
    toolchainLock,
    manifests,
    cargoLocks,
  } = facts;
  if (state.kind !== 'present') {
    /**
     Why every check runs once.
     */
    const reason = state.kind === 'missing'
      ? 'there is no list of failed packages yet, so every package check runs once to build it'
      : `the list of failed packages could not be read (${state.reason}), so every package check runs once to rebuild it`;
    return fullPassSelection({
      checks,
      fullPassReason: reason,
      nowIso,
      lastBefore: '',
    },);
  }
  /**
   The graph answer from the manifests.
   */
  const graphAnswer = graphOfManifests(manifests,);
  if ('reason' in graphAnswer) {
    return fullPassSelection({
      checks,
      fullPassReason: `the workspace dependency graph could not be read (${graphAnswer.reason}), so every package check runs once`,
      nowIso,
      lastBefore: state.lastFullRustPassAt,
    },);
  }
  /**
   The workspace dependency graph the dependents are followed through.
   */
  const { graph, } = graphAnswer;
  /**
   Packages on the list of failed packages from earlier runs.
   */
  const failedPackages = new Set(state.failedPackages,);
  /**
   Whether the weekly full Rust pass is due.
   */
  const rustFullPass = (Date.parse(nowIso,) - Date.parse(state.lastFullRustPassAt,)) >= RUST_FULL_PASS_INTERVAL_MS;
  /**
   Package folders the update moved, mapped to the plain reasons they moved.
   */
  const moved = new Map<string, Set<string>>();
  /**
   Adds one reason to a package folder.

   @param packageDirectory - the package folder

   @param reason - the plain reason

   @example
   ```ts
   addMoveReason({ packageDirectory: 'package/a/b', reason: 'its lock moved', });
   ```
   */
  function addMoveReason({
    packageDirectory,
    reason,
  }: {
    readonly packageDirectory: string;
    readonly reason: string;
  },): void {
    /**
     Reasons already held for the package.
     */
    const held = moved.get(packageDirectory,);
    if (held === undefined) {
      moved.set(
        packageDirectory,
        new Set([reason,],),
      );
    }
    else {
      held.add(reason,);
    }
  }
  for (const [packageDirectory, locks,] of cargoLocks) {
    /**
     Crates whose locked versions moved in this package's own lock.
     */
    const moves = cargoLockMoves({
      before: locks.before,
      after: locks.after,
    },);
    if (moves.length > 0) {
      addMoveReason({
        packageDirectory,
        reason: `its Cargo.lock moved (${movesWords(moves,)})`,
      },);
    }
  }
  for (const path of changedPaths) {
    if (!path.endsWith('/Cargo.toml',)) continue;
    /**
     Package folder the changed manifest sits in.
     */
    const packageDirectory = path.slice(
      0,
      -'/Cargo.toml'.length,
    );
    if (isPackageFolder(packageDirectory,)) {
      addMoveReason({
        packageDirectory,
        reason: `the update changed ${path}`,
      },);
    }
  }
  if (pnpmLock.before !== pnpmLock.after) {
    for (const packageDirectory of allPackageFolders({
      graph,
      checks,
    },)) {
      /**
       Dependencies whose locked versions moved in this package's importer block.
       */
      const moves = pnpmImporterMoves({
        before: pnpmLock.before,
        after: pnpmLock.after,
        importer: packageDirectory,
      },);
      if (moves.length === 0) continue;
      addMoveReason({
        packageDirectory,
        reason: `its pnpm importer block moved (${movesWords(moves,)})`,
      },);
    }
  }
  /**
   Root importer moves, where the TypeScript compiler and the linter rows live.
   */
  const rootMoves = pnpmLock.before === pnpmLock.after
    ? []
    : pnpmImporterMoves({
      before: pnpmLock.before,
      after: pnpmLock.after,
      importer: ROOT_IMPORTER,
    },);
  /**
   Moves of the TypeScript compiler.
   */
  const compilerMoves = rootMoves.filter(function isCompiler(move,) {
    return isTypeScriptCompilerName(move.name,);
  },);
  /**
   Moves of the linter.
   */
  const linterMoves = rootMoves.filter(function isLinter(move,) {
    return isLinterName(move.name,);
  },);
  /**
   Tool rows that moved in the repository's toolchain lock.
   */
  const toolMoves = toolchainLockMoves({
    before: toolchainLock.before,
    after: toolchainLock.after,
  },);
  /**
   Whether the Rust compiler row moved.
   */
  const rustCompilerMoved = toolMoves.some(function isRust(move,) {
    return move.name === RUST_TOOL_NAME;
  },);
  /**
   Reverse dependency map built once.
   */
  const dependents = reverseDependenciesOf(graph,);
  /**
   The packages that moved before their dependents are added.
   */
  const seeds = Array.from(moved.keys(),);
  for (const packageDirectory of seeds) {
    /**
     Every package whose check reads the moved package, directly or through others.
     */
    const affected = withDependentsOf({
      folder: packageDirectory,
      dependents,
    },);
    for (const dependent of affected) {
      if (dependent === packageDirectory) continue;
      addMoveReason({
        packageDirectory: dependent,
        reason: `it depends on ${packageDirectory}, which the update moved`,
      },);
    }
  }
  for (const packageDirectory of failedPackages) {
    addMoveReason({
      packageDirectory,
      reason: 'it is on the list of failed packages from an earlier run',
    },);
  }
  /**
   TypeScript compiler reason, empty when the compiler did not move.
   */
  const compilerReason = compilerMoves.length === 0
    ? ''
    : `the update moved the TypeScript compiler (${movesWords(compilerMoves,)}), which every TypeScript check runs`;
  /**
   The reason a Rust check runs on the weekly night, empty when the weekly pass is not due.
   */
  const weeklyReason = rustFullPass
    ? `the weekly full Rust pass is due: the last one ran ${state.lastFullRustPassAt}`
    : '';
  /**
   Checks selected and skipped, in discovery order.
   */
  const selected: SelectedCheckReport[] = [];
  /**
   Checks skipped, in discovery order.
   */
  const skipped: SkippedCheckReport[] = [];
  /**
   The checks to run.
   */
  const selectedChecks: PackageCheck[] = [];
  for (const check of checks) {
    /**
     Reasons this package moved or is on the failed list.
     */
    const packageReasons = [...(moved.get(check.package,) ?? []),];
    if (
      (packageReasons.length === 0) && (check.kind === 'typescript')
        && (compilerReason !== '')
    ) {
      packageReasons.push(compilerReason,);
    }
    if (
      (packageReasons.length === 0) && (check.kind === 'rust')
        && (weeklyReason !== '')
    ) {
      packageReasons.push(weeklyReason,);
    }
    if (packageReasons.length > 0) {
      selected.push({
        package: check.package,
        task: check.task,
        kind: check.kind,
        reasons: packageReasons,
      },);
      selectedChecks.push(check,);
      continue;
    }
    /**
     The plain reason this check is skipped.
     */
    const reason = (check.kind === 'rust') && rustCompilerMoved
      ? `the Rust compiler moved, but a Rust compiler move alone selects no Rust check; its package is not moved and not on the failed list, and the weekly full Rust pass is not due (last ran ${state.lastFullRustPassAt})`
      : 'the update did not move its package or anything its package depends on, it is not on the list of failed packages, and no weekly full Rust pass is due';
    skipped.push({
      package: check.package,
      task: check.task,
      reason,
    },);
  }
  /**
   Moved packages with their reasons, ordered by package.
   */
  const movedEntries = [...moved,];
  /**
   Moved packages with their reasons.
   */
  const movedPackages: readonly MovedPackage[] = movedEntries.map(function entryOf([packageDirectory, reasons,],): MovedPackage {
    return {
      package: packageDirectory,
      reasons: [...reasons,],
    };
  },);
  /**
   The moved packages in package order.
   */
  const orderedMovedPackages = movedPackages.toSorted(function byPackage(
    left: MovedPackage,
    right: MovedPackage,
  ): number {
    /**
     The left package folder.
     */
    const leftPackage = left.package;
    /**
     The right package folder.
     */
    const rightPackage = right.package;
    return leftPackage.localeCompare(rightPackage,);
  },);
  return {
    selected,
    skipped,
    selectedChecks,
    fullPass: false,
    fullPassReason: '',
    rustFullPass,
    lastFullRustPassAtBefore: state.lastFullRustPassAt,
    lastFullRustPassAt: rustFullPass ? nowIso : state.lastFullRustPassAt,
    compilerMoves,
    linterMoves,
    rustCompilerMoved,
    movedPackages: orderedMovedPackages,
  };
}
