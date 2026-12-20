/**
 The shapes and small shared helpers of the daily update's check selection.

 @module
 */

import type {
  DependencyGraph,
  ManifestFile,
} from './ci-push-checks-manifests.ts';
import type { CheckState, } from './daily-update-check-state.ts';
import type {
  LockMove,
  PackageCheck,
  SelectedCheckReport,
  SkippedCheckReport,
} from './daily-update-package-check-types.ts';

/**
 The root importer's TypeScript compiler package names.
 */
const TYPESCRIPT_COMPILER_NAMES: ReadonlySet<string> = new Set([
  'typescript',
  'tsrs',
  '@typescript/native-preview',
],);

/**
 Whether a root importer package is the TypeScript compiler.

 @param name - the locked package name

 @returns whether a move of this package changes what every TypeScript check runs

 @example
 ```ts
 isTypeScriptCompilerName('tsrs'); // true
 ```
 */
export function isTypeScriptCompilerName(name: string,): boolean {
  return TYPESCRIPT_COMPILER_NAMES.has(name,)
    || name.startsWith('@typescript/native-preview-',);
}

/**
 One lock's text before and after the update.
 */
export type LockPair = {
  /**
   Text before the update.
   */
  readonly before: string;
  /**
   Text after the update.
   */
  readonly after: string;
};

/**
 The facts the selection is made from, all already read.
 */
export type SelectionFacts = {
  /**
   Every check the task listing discovered.
   */
  readonly checks: readonly PackageCheck[];
  /**
   The state read before the update.
   */
  readonly state: CheckState;
  /**
   ISO 8601 wall-clock time of this run.
   */
  readonly nowIso: string;
  /**
   Repository-relative paths the update's own commits changed.
   */
  readonly changedPaths: readonly string[];
  /**
   `pnpm-lock.yaml` before and after the update, empty texts when the update did not change it.
   */
  readonly pnpmLock: LockPair;
  /**
   `chromapm.lock.json` before and after the update, empty texts when the update did not change it.
   */
  readonly toolchainLock: LockPair;
  /**
   The workspace and crate manifests of the update's after commit.
   */
  readonly manifests: readonly ManifestFile[];
  /**
   Each changed package `Cargo.lock` before and after, keyed by package directory.
   */
  readonly cargoLocks: ReadonlyMap<string, LockPair>;
};

/**
 One moved package and the plain reasons it moved.
 */
export type MovedPackage = {
  /**
   Package directory.
   */
  readonly package: string;
  /**
   Plain reasons it moved.
   */
  readonly reasons: readonly string[];
};

/**
 The selection result: what runs, what is skipped, and why.
 */
export type CheckSelection = {
  /**
   Checks to run, in discovery order, each with its reasons.
   */
  readonly selected: readonly SelectedCheckReport[];
  /**
   Checks to skip, in discovery order, each with its reason.
   */
  readonly skipped: readonly SkippedCheckReport[];
  /**
   The checks to run.
   */
  readonly selectedChecks: readonly PackageCheck[];
  /**
   Whether every check runs to rebuild a missing or unreadable state.
   */
  readonly fullPass: boolean;
  /**
   Why every check runs, empty when this is not a full pass.
   */
  readonly fullPassReason: string;
  /**
   Whether every Rust check runs because the weekly full Rust pass is due or this is a full pass.
   */
  readonly rustFullPass: boolean;
  /**
   ISO 8601 time of the last full Rust pass before this run, empty when none was recorded.
   */
  readonly lastFullRustPassAtBefore: string;
  /**
   ISO 8601 time of the last full Rust pass kept with the state after this run.
   */
  readonly lastFullRustPassAt: string;
  /**
   TypeScript compiler moves found in the root importer.
   */
  readonly compilerMoves: readonly LockMove[];
  /**
   Linter moves found in the root importer.
   */
  readonly linterMoves: readonly LockMove[];
  /**
   Whether the Rust compiler row moved.
   */
  readonly rustCompilerMoved: boolean;
  /**
   Each moved package and why it moved.
   */
  readonly movedPackages: readonly MovedPackage[];
};

/**
 Writes lock moves in plain words.

 @param moves - moves of one lock

 @returns their names and versions, joined by semicolons

 @example
 ```ts
 movesWords([{ name: 'zbus', from: '5.19.0', to: '6.2.1', },]); // 'zbus 5.19.0 to 6.2.1'
 ```
 */
export function movesWords(moves: readonly LockMove[],): string {
  return moves.map(function one(move,) {
    if (move.from === '') return `${move.name} added at ${move.to}`;
    if (move.to === '') return `${move.name} removed (was ${move.from})`;
    return `${move.name} ${move.from} to ${move.to}`;
  },)
    .join('; ',);
}

/**
 Every package folder in the graph, plus every package a check belongs to.

 @param graph - the workspace dependency graph

 @param checks - every discovered check

 @returns the package folders, ordered

 @example
 ```ts
 allPackageFolders({ graph, checks, });
 ```
 */
export function allPackageFolders({
  graph,
  checks,
}: {
  readonly graph: DependencyGraph;
  readonly checks: readonly PackageCheck[];
},): readonly string[] {
  /**
   Every folder the graph or the checks name.
   */
  const folders = new Set<string>(checks.map(function packageOf(check,) {
    return check.package;
  },),);
  for (const folder of graph.declares
    .keys()) folders.add(folder,);
  for (const folder of graph.folderOfName
    .values()) folders.add(folder,);
  return Array.from(folders,)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 Every folder that declares a dependency on another, directly or through other packages.

 @param graph - the workspace dependency graph

 @returns reverse edges from a folder to the folders that depend on it

 @example
 ```ts
 reverseDependenciesOf(graph).get('package/logger/core');
 ```
 */
export function reverseDependenciesOf(graph: DependencyGraph,): ReadonlyMap<string, readonly string[]> {
  /**
   Dependents seen so far per dependency.
   */
  const dependents = new Map<string, string[]>();
  for (const [folder, declares,] of graph.declares) {
    for (const dependency of declares) {
      /**
       The dependents list already held for this dependency.
       */
      const held = dependents.get(dependency,);
      if (held === undefined) {
        dependents.set(
          dependency,
          [folder,],
        );
      }
      else if (!held.includes(folder,)) {
        held.push(folder,);
      }
    }
  }
  return dependents;
}

/**
 A moved package and every package that depends on it, directly or through others.

 @param folder - the moved package

 @param dependents - reverse dependency map

 @returns every affected folder, the moved one included

 @example
 ```ts
 withDependentsOf({ folder: 'package/logger/core', dependents: reverseDependenciesOf(graph), });
 ```
 */
export function withDependentsOf({
  folder,
  dependents,
}: {
  readonly folder: string;
  readonly dependents: ReadonlyMap<string, readonly string[]>;
},): readonly string[] {
  /**
   Folders reached so far.
   */
  const reached = new Set<string>([folder,],);
  /**
   Folders still to follow.
   */
  const stack = [folder,];
  while (stack.length > 0) {
    /**
     The folder taken off the stack, followed once.
     */
    const current = stack.pop() ?? '';
    for (const dependent of dependents.get(current,) ?? []) {
      if (reached.has(dependent,)) continue;
      reached.add(dependent,);
      stack.push(dependent,);
    }
  }
  return [...reached,];
}

/**
 The selection of every check, used when the state is missing or unreadable or the facts could not be read.

 @param checks - every discovered check

 @param fullPassReason - plain words saying why every check runs

 @param nowIso - wall-clock time of this run

 @param lastBefore - last full Rust pass time known before, empty when none

 @returns a full-pass selection

 @example
 ```ts
 fullPassSelection({ checks, fullPassReason: 'missing state', nowIso, lastBefore: '', });
 ```
 */
export function fullPassSelection({
  checks,
  fullPassReason,
  nowIso,
  lastBefore,
}: {
  readonly checks: readonly PackageCheck[];
  readonly fullPassReason: string;
  readonly nowIso: string;
  readonly lastBefore: string;
},): CheckSelection {
  return {
    selected: checks.map(function selected(check,): SelectedCheckReport {
      return {
        package: check.package,
        task: check.task,
        kind: check.kind,
        reasons: [fullPassReason,],
      };
    },),
    skipped: [],
    selectedChecks: [...checks,],
    fullPass: true,
    fullPassReason,
    rustFullPass: true,
    lastFullRustPassAtBefore: lastBefore,
    lastFullRustPassAt: nowIso,
    compilerMoves: [],
    linterMoves: [],
    rustCompilerMoved: false,
    movedPackages: [],
  };
}
