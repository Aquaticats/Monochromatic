/**
 Which quick checks one change calls for, read through the push-checks plan's own catalogue, path matcher and dependency
 graph wherever a catalogue check already says what it reads.

 A check the catalogue has no entry for states its own reads and is judged through the same pattern matcher and graph
 closure, so a change to a dependency folder still selects the check that consumes it.

 @module
 */

import {
  CHECK_CATALOGUE,
} from './ci-push-checks-catalogue.ts';
import {
  patternsOfCheck,
} from './ci-push-checks-coverage.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import { anyPathMatches, } from './ci-push-checks-paths.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import type {
  ChangeView,
  QuickCheck,
  QuickCheckSelector,
} from './quick-checks-types.ts';
import { rustToolchainChannelFromLock, } from './rust-toolchain-file.ts';

//region The patterns that choose one check

/**
 One push-checks catalogue entry by its id.

 @param id - the check id the quick-checks table names

 @returns the catalogue entry

 @throws {@link SelectionError} when the catalogue has no entry with this id

 @example
 ```ts
 catalogueCheckOf('lint');
 ```
 */
function catalogueCheckOf(id: string,): PushCheck {
  /**
   The catalogue entry with this id, when one names it.
   */
  const found = CHECK_CATALOGUE.find(function hasId(check: PushCheck,): boolean {
    return check.id === id;
  },);
  if (found === undefined) {
    throw new SelectionError(`the quick checks name a push-checks check this repository does not have: ${id}`,);
  }
  return found;
}

/**
 The push-checks shape a check without a catalogue entry is judged through, so the plan's own coverage rule reads it.

 @param check - the quick check

 @param selector - its changed-paths selector

 @returns the shape the coverage rule reads

 @example
 ```ts
 syntheticPushCheckOf({
   check: { id: 'a', name: 'a', calledBy: { kind: 'changed-paths', reads: ['package/a/b/'] }, runs: [] },
   selector: { kind: 'changed-paths', reads: ['package/a/b/'] },
 });
 ```
 */
function syntheticPushCheckOf({
  check,
  selector,
}: {
  readonly check: QuickCheck;
  readonly selector: Extract<QuickCheckSelector, { readonly kind: 'changed-paths'; }>;
},): PushCheck {
  return {
    id: check.id,
    title: check.name,
    tier: 'quick',
    platform: 'linux',
    job: 'quick',
    marker: '',
    reads: selector.reads ?? [],
    wholeTree: selector.wholeTree ?? false,
    alwaysRun: false,
    ...(selector.sharedInputs === undefined ? {} : { sharedInputs: selector.sharedInputs, }),
  };
}

/**
 The path patterns and whole-tree flag that choose one changed-paths check.

 @param check - the quick check

 @param selector - its changed-paths selector

 @param graph - the dependency graph the coverage closes over

 @returns the patterns to match and whether every path selects it

 @throws {@link SelectionError} when the selector names a catalogue check the catalogue lacks

 @example
 ```ts
 changedPathsSelectionOf({
   check,
   selector: { kind: 'changed-paths', catalogueCheckId: 'lint' },
   graph,
 });
 ```
 */
function changedPathsSelectionOf({
  check,
  selector,
  graph,
}: {
  readonly check: QuickCheck;
  readonly selector: Extract<QuickCheckSelector, { readonly kind: 'changed-paths'; }>;
  readonly graph: DependencyGraph;
},): {
  readonly patterns: readonly string[];
  readonly wholeTree: boolean;
} {
  if (selector.catalogueCheckId !== undefined) {
    /**
     The catalogue entry whose own reads and shared inputs choose this check.
     */
    const entry = catalogueCheckOf(selector.catalogueCheckId,);
    return {
      patterns: patternsOfCheck({
        check: entry,
        graph,
      },),
      wholeTree: entry.wholeTree,
    };
  }
  /**
   The check's own shape, judged through the same rule.
   */
  const synthetic = syntheticPushCheckOf({
    check,
    selector,
  },);
  return {
    patterns: patternsOfCheck({
      check: synthetic,
      graph,
    },),
    wholeTree: synthetic.wholeTree,
  };
}

//endregion The patterns that choose one check

//region Choosing the checks a change calls for

/**
 Whether one change calls for one check.

 @param check - the quick check

 @param change - what the change touches and holds

 @param graph - the dependency graph the path coverage closes over

 @returns whether the check should run

 @throws {@link SelectionError} when a changed-paths selector names a catalogue check the catalogue lacks

 @example
 ```ts
 checkIsCalledFor({ check, change, graph }); // true
 ```
 */
export function checkIsCalledFor({
  check,
  change,
  graph,
}: {
  readonly check: QuickCheck;
  readonly change: ChangeView;
  readonly graph: DependencyGraph;
},): boolean {
  /**
   The selector that says what calls for this check.
   */
  const selector = check.calledBy;
  if (selector.kind === 'rust-toolchain-version-changed') return change.rustToolchainVersionChanged;
  if (selector.kind === 'changed-files-name-a-program') {
    /**
     The changed paths that name a program the selector asks for.
     */
    const naming = change.pathsNamingPrograms;
    for (const path of change.changedPaths) {
      if (naming.has(path,)) return true;
    }
    return false;
  }
  /**
   The patterns and whole-tree flag that choose this check.
   */
  const selection = changedPathsSelectionOf({
    check,
    selector,
    graph,
  },);
  if (selection.wholeTree) return true;
  for (const path of change.changedPaths) {
    if (anyPathMatches({
      path,
      patterns: selection.patterns,
    },)) return true;
  }
  return false;
}

/**
 Every quick check one change calls for, in the order the table lists them.

 @param checks - the quick-checks table

 @param change - what the change touches and holds

 @param graph - the dependency graph the path coverage closes over

 @returns the checks that run

 @throws {@link SelectionError} when a changed-paths selector names a catalogue check the catalogue lacks

 @example
 ```ts
 selectQuickChecks({ checks: QUICK_CHECKS, change, graph });
 ```
 */
export function selectQuickChecks({
  checks,
  change,
  graph,
}: {
  readonly checks: readonly QuickCheck[];
  readonly change: ChangeView;
  readonly graph: DependencyGraph;
},): readonly QuickCheck[] {
  return checks.filter(function isCalledFor(check: QuickCheck,): boolean {
    return checkIsCalledFor({
      check,
      change,
      graph,
    },);
  },);
}

//endregion Choosing the checks a change calls for

//region Reading the Rust version out of the lock

/**
 Whether the Rust version in `chromapm.lock.json` differs between the base and the head.

 A lock that cannot be read on either side counts as a changed Rust version, so the check that reads it runs and names
 what is wrong rather than being skipped quietly.

 @param baseLockText - the lock's text at the base, or an empty string when the base holds none

 @param headLockText - the lock's text at the head, or an empty string when the head holds none

 @returns whether the check should run

 @example
 ```ts
 rustToolchainVersionChangedOf({
   baseLockText: '{"tools":{"rust":{"version":"nightly-2026-12-29"}}}',
   headLockText: '{"tools":{"rust":{"version":"nightly-2026-12-30"}}}',
 }); // true
 ```
 */
export function rustToolchainVersionChangedOf({
  baseLockText,
  headLockText,
}: {
  readonly baseLockText: string;
  readonly headLockText: string;
},): boolean {
  if (baseLockText === headLockText) return false;
  try {
    return rustToolchainChannelFromLock(baseLockText,) !== rustToolchainChannelFromLock(headLockText,);
  }
  catch (error) {
    // A lock whose Rust row cannot be read is judged by the check that reads the lock, not skipped here.
    void String(error,);
    return true;
  }
}

//endregion Reading the Rust version out of the lock
