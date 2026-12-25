/**
 What a release of one product needs the push checks to have passed, whether a run at another commit tested the same
 inputs, and what one run's records say of them.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { coverageOf, } from './ci-push-checks-coverage.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  committedAtOf,
} from './ci-push-checks-git.ts';
import { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
import {
  coveredFoldersOf,
  manifestGraphOf,
  type DependencyGraph,
} from './ci-push-checks-manifests.ts';
import {
  verdictOfCheck,
  type PushVerdict,
} from './ci-push-checks-passed-packages-verdicts.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import { packageInputsOf, } from './ci-push-checks-plan-package-inputs.ts';
import type { RecordMark, } from './ci-push-checks-records-marks.ts';
import {
  RUST_TESTS_CHECK_ID,
  selectTestedCrates,
} from './ci-push-checks-rust-tests-check.ts';
import type { TestableCrates, } from './ci-push-checks-rust-tests-targets.ts';
import type {
  ProgramRunner,
  PushCheck,
} from './ci-push-checks-types.ts';
import type { RunFailures, } from './product-release-proof-failures-in-a-run.ts';
import type { ReleasedProduct, } from './product-release-proof-products.data.ts';

//region What one release needs

/**
 What one release needs passed, with what the released commit says about its crates and checks.
 */
export type ProductNeeds = {
  /**
   The released commit.
   */
  readonly commit: string;
  /**
   When it was committed, in milliseconds, or 0 when Git cannot say. A run made before then tested an earlier commit.
   */
  readonly committedAt: number;
  /**
   The crates the Rust tests check must have passed, ordered.
   */
  readonly crates: readonly string[];
  /**
   The other checks that must have passed.
   */
  readonly checks: readonly PushCheck[];
  /**
   What the Rust tests check can test at the released commit.
   */
  readonly testable: TestableCrates;
  /**
   The released commit's dependency graph, which a check's coverage closes over.
   */
  readonly graph: DependencyGraph;
  /**
   Reads one file at one commit.
   */
  readonly textAt: CommitTextReader;
};

/**
 The catalogue's check of one id.

 @param id - the check's id

 @returns the check

 @throws {@link SelectionError} when the catalogue has none, so a renamed check cannot silently stop being asked for

 @example
 ```ts
 catalogueCheck('music-player-android-app');
 ```
 */
function catalogueCheck(id: string,): PushCheck {
  /**
   The entry, when the catalogue has one.
   */
  const check = CHECK_CATALOGUE.find(function isNamed(candidate: PushCheck,): boolean {
    return candidate.id === id;
  },);
  if (check === undefined)
    throw new SelectionError(`the push checks have no check ${id}, so a release cannot ask whether it passed`,);
  return check;
}

/**
 What a release of one product needs passed, read from the released commit.

 @param product - the released product

 @param commit - the released commit, which this repository holds

 @param runner - the program every read goes through

 @returns the crates and checks, with what deciding about another commit reads

 @throws {@link SelectionError} when a named crate is not one the Rust tests check tests, or a named check is gone

 @example
 ```ts
 await productNeedsOf({ product, commit, runner });
 ```
 */
export async function productNeedsOf({
  product,
  commit,
  runner,
}: {
  readonly product: ReleasedProduct;
  readonly commit: string;
  readonly runner: ProgramRunner;
},): Promise<ProductNeeds> {
  /**
   Every manifest the released commit holds.
   */
  const manifests = await manifestsOf({
    commit,
    runner,
  },);
  /**
   What the Rust tests check can test at that commit.
   */
  const {
    testableCrates,
    textAt,
  } = await packageInputsOf({
    commit,
    runner,
    namedChecks: '',
    manifests,
  },);
  /**
   Every crate folder whose code is in the released files.
   */
  const built = coveredFoldersOf({
    subjects: product.crateRoots,
    graph: testableCrates.cargoGraph,
  },);
  /**
   The ones whose tests the Rust tests check leaves to another check, whose pass this program does not know to ask for.
   */
  const elsewhere = built.filter(function isLeftOut(folder: string,): boolean {
    return testableCrates.leftOut
      .has(folder,);
  },);
  if (elsewhere.length > 0)
    throw new SelectionError(`the ${product.title} is built from ${elsewhere.join(' ',)}, whose tests the Rust tests check leaves to another check, so its record cannot say whether they passed; product-release-proof-needs.ts has to ask that check`,);
  /**
   Every crate in the released files that the Rust tests check tests.
   */
  const crates = built
    .filter(function isTested(folder: string,): boolean {
      return testableCrates.tested
        .has(folder,);
    },)
    .toSorted(function byPath(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  if (crates.length === 0)
    throw new SelectionError(`the Rust tests check tests no crate of the ${product.title} at ${commit}, so there is nothing a release could be proven by; its crate folders are named in product-release-proof-products.data.ts`,);
  /**
   When the released commit was made.
   */
  const committed = await committedAtOf({
    runner,
    commit,
  },);
  return {
    commit,
    committedAt: committed.present ? committed.value
      .getTime() : 0,
    crates,
    checks: product.checkIds
      .map(catalogueCheck,),
    testable: testableCrates,
    graph: manifestGraphOf(manifests,),
    textAt,
  };
}

//endregion What one release needs

//region Whether a run at another commit tested the same

/**
 What of a release's suites reads differently at another commit than at the released one, as the push checks decide what
 a change needs tested again. Nothing means a pass at that commit is a pass of the released one.

 @param needs - what the release needs

 @param from - the other commit, which this repository holds

 @param runner - the program every read goes through

 @returns the crates and checks whose inputs differ, empty for none

 @example
 ```ts
 await movedSuitesOf({ needs, from: run.headSha, runner });
 ```
 */
export async function movedSuitesOf({
  needs,
  from,
  runner,
}: {
  readonly needs: ProductNeeds;
  readonly from: string;
  readonly runner: ProgramRunner;
},): Promise<readonly string[]> {
  if (from === needs.commit)
    return [];
  /**
   The paths the two commits differ in, read in either direction: a pass at a later commit and one at an earlier commit
   count alike when nothing a suite reads differs.
   */
  const changed = {
    start: from,
    paths: new Set(await changedPathsOf({
      runner,
      from,
      to: needs.commit,
    },),),
  };
  /**
   The crates the push checks would test again for that difference.
   */
  const selection = await selectTestedCrates({
    changed,
    redPackages: [],
    testable: needs.testable,
    headCommit: needs.commit,
    textAt: needs.textAt,
  },);
  /**
   The release's crates among them.
   */
  const crates = selection.all
    ? needs.crates
    : needs.crates
      .filter(function isSelected(folder: string,): boolean {
        return selection.packages
          .includes(folder,);
      },);
  /**
   The release's other checks the difference reaches.
   */
  const checks = needs.checks
    .filter(function isReached(check: PushCheck,): boolean {
      return coverageOf({
        check,
        changed,
        graph: needs.graph,
      },)
        .matched
        .length
        > 0;
    },)
    .map(function idOf(check: PushCheck,): string {
      return check.id;
    },);
  return [
    ...crates,
    ...checks,
  ];
}

//endregion Whether a run at another commit tested the same

//region What one run says

/**
 One suite a release needs passed: the Rust tests of one crate, or one check as a whole.
 */
export type Suite = {
  /**
   How a message names it: the crate folder, or the check's id.
   */
  readonly name: string;
  /**
   The check of the push checks that runs it.
   */
  readonly checkId: string;
  /**
   The crate folder, empty for a check taken as a whole.
   */
  readonly folder: string;
};

/**
 The suites one release needs passed.

 @param needs - what the release needs

 @returns the crates' tests, then the checks

 @example
 ```ts
 suitesOf(needs);
 ```
 */
export function suitesOf(needs: ProductNeeds,): readonly Suite[] {
  return [
    ...needs.crates
      .map(function ofCrate(folder: string,): Suite {
        return {
          name: folder,
          checkId: RUST_TESTS_CHECK_ID,
          folder,
        };
      },),
    ...needs.checks
      .map(function ofCheck(check: PushCheck,): Suite {
        return {
          name: check.id,
          checkId: check.id,
          folder: '',
        };
      },),
  ];
}

/**
 What one run's records say of one suite at the run's commit.

 A failure the run states counts first, whether or not the run left a complete record of the check. Otherwise a push
 run's record of the Rust tests names the red crates, and every other crate passed, at that push or an earlier one
 whose pass the push checks carried forward. A manual run carries nothing: it passed the crates its record says it looked
 at and does not name red, and says nothing of any other.

 @param suite - the suite

 @param records - the run's records, by check id

 @param failures - what the run's steps say went wrong

 @param headCommit - the run's commit

 @param manual - whether the run was started by hand or by a release

 @returns `passed`, `red`, or `unproven` when the run has no result of it

 @example
 ```ts
 saidOfSuite({ suite, records, failures, headCommit: run.headSha, manual: false });
 ```
 */
export function saidOfSuite({
  suite,
  records,
  failures,
  headCommit,
  manual,
}: {
  readonly suite: Suite;
  readonly records: ReadonlyMap<string, RecordMark>;
  readonly failures: RunFailures;
  readonly headCommit: string;
  readonly manual: boolean;
},): PushVerdict {
  /**
   What the run states failed of the suite's check.
   */
  const failed = failures.get(suite.checkId,);
  if (failed?.has(suite.folder,) === true)
    return 'red';
  /**
   What the run recorded of the suite's check.
   */
  const record = records.get(suite.checkId,);
  /**
   The crates a manual run's record says it looked at.
   */
  const looked = record?.looked ?? [];
  if (manual
    && (suite.folder !== '')
    && (!looked.includes(suite.folder,)))
    return 'unproven';
  return verdictOfCheck({
    checkId: suite.checkId,
    folder: suite.folder,
    records,
    headCommit,
  },)
    .verdict;
}

//endregion What one run says
