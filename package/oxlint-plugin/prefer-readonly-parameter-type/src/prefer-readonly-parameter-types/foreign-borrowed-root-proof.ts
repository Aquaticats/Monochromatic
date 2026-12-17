/**
 Memoized foreign-parameter proof for one callable root.

 Split out of `effect-demand-index.ts` because the proof walks the whole
 configured scope rather than expanding the reached effect graph.

 @module
 */

import type { SourceFile, } from 'typescript/ast';
import type { Project, } from 'typescript/sync';

import type { EffectAnalysisBudget, } from './effect-analysis-budget.ts';
import type { ParameterIndex, } from './effect-slot-identity.ts';
import type { EffectCallableDeclaration, } from './effect-summary-model.ts';
import { completeForeignBorrowedGraph, } from './foreign-borrowed-complete-graph.ts';
import { provenRootEntry, } from './foreign-borrowed-demand.ts';

/**
 Answers the foreign-parameter proof demand for one callable root.
 
 @param declaration - Callable declaration the proof is rooted at.
 
 @param key - Stable declaration identity shared across source wrappers.
 
 @param markerReachable - Whether any indexed source names an ownership marker.
 
 @param project - Configured project whose owned source scope is walked.
 
 @param indexedSourceFiles - Complete owned source scope the closure walks.
 
 @param analysisBudget - Budget bounding the backward closure walk.
 
 @param analysisRoot - External implementation root included in the scope.
 
 @param provenByRoot - Memo of each root's completed answer.
 
 @returns proven foreign parameters for this root.
 
 @throws SemanticBridgeError when the closure omits its own root.
 
 @example
 ```ts
 const foreign = provenRootForeignParameters({
   declaration,
   key,
   markerReachable,
   project,
   indexedSourceFiles,
   analysisBudget,
   analysisRoot,
   provenByRoot,
 });
 ```
 */
export function provenRootForeignParameters({
  declaration,
  key,
  markerReachable,
  project,
  indexedSourceFiles,
  analysisBudget,
  analysisRoot,
  provenByRoot,
}: {
  readonly declaration: EffectCallableDeclaration;
  readonly key: string;
  readonly markerReachable: boolean;
  readonly project: Project;
  readonly indexedSourceFiles: ReadonlyMap<string, SourceFile>;
  readonly analysisBudget: EffectAnalysisBudget;
  readonly analysisRoot?: string;
  readonly provenByRoot: Map<string, ReadonlySet<ParameterIndex>>;
},): ReadonlySet<ParameterIndex> {
  /**
   Answer from an earlier demand for this same callable.
   */
  const proven = provenByRoot.get(key,);
  if (proven !== undefined)
    return proven;
  /* The proof is complete or absent, never partial. The reached graph cannot narrow it: the
   * hint that used to gate it was recomputed after each expansion over whatever had been
   * reached, which made the answer a fact about which files the lint run happened to visit
   * first. Measured in one process with no threads: `stateMatches` in
   * `package/electron-infra/core/src/wayland-state.ts` read `foreign=[]` before its
   * siblings were expanded and `foreign=[0]` after, because `wayland-test.ts` declares the
   * marker and reaches it. Skipping is not the safe direction either, since foreign
   * ownership suppresses the readonly offer, so the unproven answer emits an offer the
   * proven one withholds.
   *
   * `completeForeignBorrowedGraph` is order-independent: it walks `indexedSourceFiles`, the
   * whole configured scope, however little has been reached.
   * `doc/troubleshooting/prefer-readonly-parameter-type-thread-nondeterminism.md` records
   * the measurement. Deferring which callables are asked about therefore cannot move an
   * answer, only how many are computed. */
  /**
   Foreign parameters proven for this root, empty when no marker exists to prove from.
   
   A scope whose sources name no marker anywhere can yield no foreign parameter for any
   callable, since the closure walks exactly those sources, so the walk would return
   nothing every time.
   */
  const rootForeign = markerReachable
    ? provenRootEntry({
      completeForeign: completeForeignBorrowedGraph({
        project,
        indexedSourceFiles,
        rootDeclaration: declaration,
        analysisBudget,
        ...(analysisRoot === undefined) ? {} : { analysisRoot, },
      },),
      key,
    },)
    : new Set<ParameterIndex>();
  provenByRoot.set(
    key,
    rootForeign,
  );
  return rootForeign;
}
