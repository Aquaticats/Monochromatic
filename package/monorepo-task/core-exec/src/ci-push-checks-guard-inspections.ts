/**
 The nightly guard inspections check: which cases one night runs, the plan's decision for them, and the legs they run in.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type { CommitTextReader, CommitTextsReader, } from './ci-push-checks-package-tests-check.ts';
import {
  isAmongSharedPaths,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';
import {
  changedCaseTokensOfList,
  functionNamesIn,
  GUARD_INSPECTION_SHARED_RUNNER,
  GUARD_INSPECTIONS,
  GUARD_INSPECTIONS_CHECK_ID,
  GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS,
  type GuardInspection,
  type GuardInspectionCase,
  isGuardInspectionCaseToken,
  loadGuardInspectionCases,
  testFunctionNameOf,
} from './ci-push-checks-guard-inspections-cases.ts';

export {
  GUARD_INSPECTION_SHARED_RUNNER,
  GUARD_INSPECTION_TASK_ADDRESSES,
  GUARD_INSPECTIONS,
  GUARD_INSPECTIONS_CASES_PER_LEG,
  GUARD_INSPECTIONS_CHECK_ID,
  guardInspectionCaseToken,
  isGuardInspectionCaseToken,
  loadGuardInspectionCases,
  parseGuardInspectionCaseToken,
  type GuardInspection,
  type GuardInspectionCase,
} from './ci-push-checks-guard-inspections-cases.ts';

//region Selecting the cases of one night

/**
 The cases one range selects: the red ones, the ones whose source file, test function or entry changed, the ones a
 changed script or the shared runner reaches (one case of every script), and every case for a change of a shared input.

 @param changed - the range since the last green night, or `start: whole-tree` for every case

 @param redCases - the cases the last record said were red

 @param cases - every current guard case

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every case, or the selected cases' tokens in script and case order

 @example
 ```ts
 await selectGuardInspectionCases({ changed, redCases: [], cases, headCommit, textAt });
 ```
 */
export async function selectGuardInspectionCases({
  changed,
  redCases,
  cases,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly redCases: readonly string[];
  readonly cases: readonly GuardInspectionCase[];
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<PackageSelection> {
  if (changed.start === WHOLE_TREE_START) return {
    all: true,
    packages: [],
  };
  /**
   The changed paths, in the range's order.
   */
  const paths = [...changed.paths,];
  /**
   The first changed path that is a shared input.
   */
  const shared = paths.find(function isShared(path: string,): boolean {
    return isAmongSharedPaths({
      path,
      patterns: GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS,
    },);
  },);
  if (shared !== undefined) return {
    all: true,
    packages: [],
    reason: `${shared} changed, so it runs every guard case`,
  };
  /**
   The current cases by token.
   */
  const known = new Set(cases.map(function tokenOf(item: GuardInspectionCase,): string {
    return item.token;
  },),);
  /**
   The selected tokens.
   */
  const selected = new Set(redCases.filter(function isKnown(token: string,): boolean {
    return known.has(token,);
  },),);
  /**
   The case list files among the changed paths.
   */
  const changedLists = new Set(paths.filter(function isCasesFile(path: string,): boolean {
    return GUARD_INSPECTIONS.some(function hasCasesFile(inspection: GuardInspection,): boolean {
      return inspection.casesFile === path;
    },);
  },),);
  for (const casesFile of changedLists) {
    /**
     The inspection whose case list changed.
     */
    const inspection = GUARD_INSPECTIONS.find(function isCasesFile(candidate: GuardInspection,): boolean {
      return candidate.casesFile === casesFile;
    },);
    if (inspection === undefined) continue;
    /**
     The list at both ends of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: changed.start,
        path: casesFile,
      },),
      textAt({
        commit: headCommit,
        path: casesFile,
      },),
    ],);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one list's two versions are read together before the next, keeping its result with its script. */
    for (const token of await changedCaseTokensOfList({
      inspection,
      cases,
      before,
      after,
    },)) selected.add(token,);
  }
  /**
   Whether a script or the shared runner changed, which runs one case of every script.
   */
  const scriptChanged = paths.some(function isScriptOrRunner(path: string,): boolean {
    return (path === GUARD_INSPECTION_SHARED_RUNNER)
      || GUARD_INSPECTIONS.some(function isScript(inspection: GuardInspection,): boolean {
        return inspection.scriptFile === path;
      },);
  },);
  if (scriptChanged) {
    for (const inspection of GUARD_INSPECTIONS) {
      /**
       The first case of this script.
       */
      const first = cases.find(function isFirst(item: GuardInspectionCase,): boolean {
        return item.task === inspection.task;
      },);
      if (first !== undefined) selected.add(first.token,);
    }
  }
  /**
   The test function names of every case, by name, for changed Rust files.
   */
  const tokensByFunction = new Map<string, string[]>();
  for (const item of cases) {
    /**
     The function name its test names.
     */
    const functionName = testFunctionNameOf(item.test,);
    /**
     The tokens already filed under it.
     */
    const list = tokensByFunction.get(functionName,);
    if (list === undefined) tokensByFunction.set(
      functionName,
      [item.token,],
    );
    else list.push(item.token,);
  }
  for (const path of paths) {
    if (!path.startsWith('package/ide/app/',)) continue;
    /**
     The path relative to the package folder.
     */
    const relative = path.slice('package/ide/app/'.length,);
    for (const item of cases) {
      if (item.file === relative) selected.add(item.token,);
    }
    if (!path.endsWith('.rs',)) continue;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- a changed Rust file is read once, then the names it declares select their cases. */
    const text = await textAt({
      commit: headCommit,
      path,
    },);
    for (const name of functionNamesIn(text,)) {
      for (const token of tokensByFunction.get(name,) ?? []) selected.add(token,);
    }
  }
  return {
    all: false,
    packages: cases.filter(function isSelected(item: GuardInspectionCase,): boolean {
      return selected.has(item.token,);
    },)
      .map(function tokenOf(item: GuardInspectionCase,): string {
        return item.token;
      },),
  };
}

//endregion Selecting the cases of one night

//region The plan's decision

/**
 The decision of a run that does not start this check.

 @param reason - why it does not start

 @returns the decision

 @example
 ```ts
 notStartedDecisionOf('it runs at night');
 ```
 */
function notStartedDecisionOf(reason: string,): PackageDecision {
  return {
    id: GUARD_INSPECTIONS_CHECK_ID,
    run: false,
    start: WHOLE_TREE_START,
    reason,
    record: 'never',
    packages: '',
    fail: false,
  };
}

/**
 The cases a manual run's `cases` input names: full tokens, `script#case`, or a case name unique across scripts.

 @param names - the words of the input

 @param cases - every current guard case

 @returns each named case token, in script and case order

 @throws {@link SelectionError} when a word names no case, or a case name shared by two scripts

 @example
 ```ts
 resolveGuardInspectionCases({ names: ['theme-repaint'], cases });
 ```
 */
export function resolveGuardInspectionCases({
  names,
  cases,
}: {
  readonly names: readonly string[];
  readonly cases: readonly GuardInspectionCase[];
},): readonly string[] {
  /**
   The selected tokens.
   */
  const selected = new Set<string>();
  for (const word of names) {
    /**
     The cases this word names.
     */
    let matches: readonly GuardInspectionCase[];
    if (word.includes('#',)) {
      /**
       Where the case name begins.
       */
      const hashAt = word.lastIndexOf('#',);
      /**
       The script part before the hash.
       */
      const script = word.slice(0, hashAt,);
      /**
       The case name after the hash.
       */
      const name = word.slice(hashAt + 1,);
      /**
       The inspection the script part names.
       */
      const inspection = GUARD_INSPECTIONS.find(function isNamed(candidate: GuardInspection,): boolean {
        return (candidate.task === script)
          || candidate.task.endsWith(`:${script}`,)
          || (candidate.scriptFile === script)
          || candidate.scriptFile.endsWith(`/${script}`,);
      },);
      if (inspection === undefined) throw new SelectionError(`the manual run names no guard inspection script: ${word}`,);
      matches = cases.filter(function isNamed(item: GuardInspectionCase,): boolean {
        return (item.task === inspection.task) && (item.name === name);
      },);
    }
    else {
      matches = cases.filter(function isNamed(item: GuardInspectionCase,): boolean {
        return item.name === word;
      },);
      if (matches.length > 1) throw new SelectionError(`the manual run names the guard case ${word} more than one script holds; name it as script#case`,);
    }
    if (matches.length === 0) throw new SelectionError(`the manual run names no guard inspection case: ${word}`,);
    for (const item of matches) selected.add(item.token,);
  }
  return cases.filter(function isSelected(item: GuardInspectionCase,): boolean {
    return selected.has(item.token,);
  },)
    .map(function tokenOf(item: GuardInspectionCase,): string {
      return item.token;
    },);
}

/**
 The plan's decision for the guard inspections check.

 The daily run decides by the record its last green night wrote. A manual run that names it runs the cases in the
 `cases` input, or every case when that input is empty. No other run starts it.

 @param record - what the record store answered for this check

 @param kind - the kind of run

 @param isNamed - whether a manual run names this check

 @param namedCases - the case words a manual run gave, or none

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit in one answer, when the plan supplies one

 @returns the check's decision, with its case tokens

 @example
 ```ts
 await decideGuardInspectionsCheck({ record, kind: 'schedule', isNamed: false, requestChanged, changedPathsFrom, headCommit, textAt });
 ```
 */
export async function decideGuardInspectionsCheck({
  record,
  kind,
  isNamed,
  namedCases = [],
  requestChanged,
  changedPathsFrom,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly record: RecordState;
  readonly kind: RunKind;
  readonly isNamed: boolean;
  readonly namedCases?: readonly string[];
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<PackageDecision> {
  if ((kind === 'push-main') || (kind === 'push-other') || (kind === 'request')) {
    return notStartedDecisionOf('it runs at night, and in a manual run that names it',);
  }
  if ((kind === 'dispatch') && (!isNamed)) {
    return notStartedDecisionOf('a manual run starts it only when it names it',);
  }
  /**
   The current guard cases of the commit under test.
   */
  const cases = await loadGuardInspectionCases({
    headCommit,
    textAt,
    ...(textsAt === undefined ? {} : { textsAt, }),
  },);
  /**
   Every case token, in script and case order.
   */
  const allTokens = cases.map(function tokenOf(item: GuardInspectionCase,): string {
    return item.token;
  },);
  if (kind === 'dispatch') {
    /**
     The named tokens, or every token when the input named none.
     */
    const tokens = namedCases.length === 0
      ? allTokens
      : resolveGuardInspectionCases({
        names: namedCases,
        cases,
      },);
    return {
      id: GUARD_INSPECTIONS_CHECK_ID,
      run: true,
      start: WHOLE_TREE_START,
      reason: namedCases.length === 0
        ? 'a manual dispatch runs every guard case'
        : `the manual run names ${String(tokens.length,)} guard case(s)`,
      record: 'never',
      packages: tokens.join(' ',),
      fail: false,
    };
  }
  return await decidePackageCheck({
    check: {
      id: GUARD_INSPECTIONS_CHECK_ID,
      words: {
        does: 'runs',
        reads: 'inputs',
        subjects: 'guard inspection cases',
        counted: 'guard case',
      },
      everyPackage: function everyCase(): string {
        return allTokens.join(' ',);
      },
      unreadableStore: 'fails',
      isRecordedFolder: isGuardInspectionCaseToken,
      select: async function selectForNight({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        return await selectGuardInspectionCases({
          changed,
          redCases: redPackages,
          cases,
          headCommit,
          textAt,
        },);
      },
    },
    record,
    // The daily run decides by its own record, the way a push to main decides the other per-package checks.
    kind: kind === 'schedule' ? 'push-main' : kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion The plan's decision
