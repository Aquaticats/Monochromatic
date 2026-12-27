/**
 The guard inspection cases of one commit, their tokens, their source anchors and the result lines their scripts print.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { stripTypeScriptTypes, } from 'node:module';

import { SelectionError, } from './ci-push-checks-error.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import {
  GUARD_INSPECTIONS,
  type GuardInspection,
  type GuardInspectionCase,
} from './ci-push-checks-guard-inspections-cases.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading the cases

/**
 Whether a value is a record as literal data writes one.

 @param value - the value

 @returns whether it is a plain object

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 The full token of one guard case.

 @param task - its Pants task address

 @param name - its case name

 @returns `task#name`

 @example
 ```ts
 guardInspectionCaseToken({ task: '//package/ide/app:inspect.theme-guards', name: 'theme-repaint' });
 ```
 */
export function guardInspectionCaseToken({
  task,
  name,
}: {
  readonly task: string;
  readonly name: string;
},): string {
  return `${task}#${name}`;
}

/**
 Whether text is a token of one guard inspection case.

 @param text - the token

 @returns whether it names a known script and a case name without a comma or space

 @example
 ```ts
 isGuardInspectionCaseToken('//package/ide/app:inspect.theme-guards#theme-repaint'); // true
 ```
 */
export function isGuardInspectionCaseToken(text: string,): boolean {
  /**
   Where the case name begins.
   */
  const hashAt = text.lastIndexOf('#',);
  if (hashAt <= 0) return false;
  /**
   The task part before the hash.
   */
  const task = text.slice(
    0,
    hashAt,
  );
  /**
   The case name after the hash.
   */
  const name = text.slice(hashAt + 1,);
  return (name !== '') && (!name.includes(',',))
    && (!name.includes(' ',))
    && GUARD_INSPECTIONS.some(function isTask(inspection: GuardInspection,): boolean {
      return inspection.task === task;
    },);
}

/**
 The parts of one token: its task and its case name.

 @param token - the token

 @returns the task and case name

 @throws {@link SelectionError} when the token names no known script or no case

 @example
 ```ts
 parseGuardInspectionCaseToken('//package/ide/app:inspect.theme-guards#theme-repaint');
 ```
 */
export function parseGuardInspectionCaseToken(token: string,): {
  readonly task: string;
  readonly name: string;
} {
  if (!isGuardInspectionCaseToken(token,)) throw new SelectionError(`not a guard inspection case: ${token}`,);
  /**
   Where the case name begins.
   */
  const hashAt = token.lastIndexOf('#',);
  return {
    task: token.slice(
      0,
      hashAt,
    ),
    name: token.slice(hashAt + 1,),
  };
}

/**
 One entry as canonical text: functions compare by their source, so a changed `alter` selects its case too.

 @param entry - the case entry

 @returns its canonical text

 @example
 ```ts
 canonicalCaseOf({ name: 'a', test: 'b' });
 ```
 */
function canonicalCaseOf(entry: Readonly<Record<string, unknown>>,): string {
  return JSON.stringify(
    entry,
    function leaveFunctionSource(
      _key: string,
      value: unknown,
    ): unknown {
      return (typeof value) === 'function' ? `function:${String(value,)}` : value;
    },
  );
}

/**
 The cases one case-list module text holds.

 @param inspection - the script the list belongs to

 @param text - the module text

 @returns each case, by its name

 @throws {@link SelectionError} when the text does not load or holds no case list

 @example
 ```ts
 await casesOfListText({ inspection, text });
 ```
 */
/**
 The module a case list's text loads as, with its types stripped.

 @param inspection - the script the list belongs to

 @param text - the module text

 @returns the loaded module

 @throws {@link SelectionError} when the text does not load

 @example
 ```ts
 await loadedCasesModuleOf({ inspection, text });
 ```
 */
async function loadedCasesModuleOf({
  inspection,
  text,
}: {
  readonly inspection: GuardInspection;
  readonly text: string;
},): Promise<unknown> {
  try {
    return await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(text,),)}`,);
  }
  catch (error) {
    throw new SelectionError(`cannot read ${inspection.casesFile}: ${String(error,)}`,);
  }
}

/**
 The cases one case-list module text holds.

 @param inspection - the script the list belongs to

 @param text - the module text

 @returns each case, by its name

 @throws {@link SelectionError} when the text does not load or holds no case list

 @example
 ```ts
 await casesOfListText({ inspection, text });
 ```
 */
async function casesOfListText({
  inspection,
  text,
}: {
  readonly inspection: GuardInspection;
  readonly text: string;
},): Promise<ReadonlyMap<string, GuardInspectionCase>> {
  /**
   The loaded module.
   */
  const loaded = await loadedCasesModuleOf({
    inspection,
    text,
  },);
  if (!isRecord(loaded,)) throw new SelectionError(`${inspection.casesFile} holds no exported cases list`,);
  /**
   The exported cases value.
   */
  const casesValue = loaded.cases;
  if (!Array.isArray(casesValue,)) throw new SelectionError(`${inspection.casesFile} holds no exported cases list`,);
  /**
   Each case, by its name.
   */
  const cases = new Map<string, GuardInspectionCase>();
  for (const item of casesValue) {
    if (!isRecord(item,)) throw new SelectionError(`${inspection.casesFile} holds a case without a name, test or source file`,);
    /**
     The case's name, test filter and optional source file.
     */
    const {
      name,
      test,
      file,
    } = item;
    if (((typeof name) !== 'string') || ((typeof test) !== 'string')
      || ((file !== undefined) && ((typeof file) !== 'string'))) {
      throw new SelectionError(`${inspection.casesFile} holds a case without a name, test or source file`,);
    }
    cases.set(
      name,
      {
        task: inspection.task,
        scriptFile: inspection.scriptFile,
        casesFile: inspection.casesFile,
        name,
        ...((typeof file) === 'string' ? { file, } : {}),
        test,
        token: guardInspectionCaseToken({
          task: inspection.task,
          name,
        },),
        canonical: canonicalCaseOf(item,),
      },
    );
  }
  return cases;
}

/**
 Every guard case of one commit, read from the commit's own case lists.

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit in one answer, when the plan supplies one

 @returns every case, in script and case order

 @throws {@link SelectionError} when a case list does not load

 @example
 ```ts
 await loadGuardInspectionCases({ headCommit, textAt });
 ```
 */
export async function loadGuardInspectionCases({
  headCommit,
  textAt,
  textsAt,
}: {
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<readonly GuardInspectionCase[]> {
  /**
   Every case list's path.
   */
  const paths = GUARD_INSPECTIONS.map(function casesFileOf(inspection: GuardInspection,): string {
    return inspection.casesFile;
  },);
  /**
   Each case list's text at this commit.
   */
  const texts = textsAt === undefined
    ? new Map(
      await Promise.all(paths.map(async function read(path: string,): Promise<readonly [
        string,
        string
      ]> {
        return [
          path,
          await textAt({
            commit: headCommit,
            path,
          },),
        ];
      },),),
    )
    : await textsAt({
      commit: headCommit,
      paths,
    },);
  /**
   Every case of every script.
   */
  const cases: GuardInspectionCase[] = [];
  for (const inspection of GUARD_INSPECTIONS) {
    /**
     The case list's text.
     */
    const text = texts.get(inspection.casesFile,) ?? '';
    if (text === '') continue;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each list is read in script order, so the result stays in script order. */
    cases.push(...(await casesOfListText({
      inspection,
      text,
    },)).values(),);
  }
  return cases;
}

/**
 The last part of a test filter, which names its Rust function.

 @param test - the filter, as `module::tests::name`

 @returns the function name

 @example
 ```ts
 testFunctionNameOf('language::fence::tests::result_for_an_old_file_generation_is_dropped');
 ```
 */
export function testFunctionNameOf(test: string,): string {
  return test.split('::',)
    .at(-1,)
    ?? test;
}

/**
 Every function name a Rust source text declares.

 @param text - the source text

 @returns each name after `fn`

 @example
 ```ts
 functionNamesIn('fn a() {}'); // a set holding 'a'
 ```
 */
export function functionNamesIn(text: string,): ReadonlySet<string> {
  /**
   The names found.
   */
  const names = new Set<string>();
  /**
   Where the next search starts.
   */
  let from = text.indexOf('fn ',);
  while (from !== (-1)) {
    /**
     Where the name starts after `fn`.
     */
    let start = from + 'fn '.length;
    while ((start < text.length) && (((text[start] ?? '') === ' ') || ((text[start] ?? '') === '\t'))) start += 1;
    /**
     Where the name ends.
     */
    let end = start;
    while (end < text.length) {
      /**
       The character at this position.
       */
      const character = text.charAt(end,);
      if (!(((character >= 'a') && (character <= 'z')) || ((character >= 'A') && (character <= 'Z'))
        || ((character >= '0') && (character <= '9'))
        || (character === '_'))) break;
      end += 1;
    }
    if (end > start) names.add(text.slice(
      start,
      end,
    ),);
    from = text.indexOf(
      'fn ',
      from + 'fn '.length,
    );
  }
  return names;
}

/**
 The cases whose entries a changed case list selected.

 @param inspection - the script whose list changed

 @param cases - every current case

 @param before - the list at the range's start

 @param after - the list at the commit under test

 @returns the changed cases' tokens

 @example
 ```ts
 await changedCaseTokensOfList({ inspection, cases, before, after });
 ```
 */
/**
 The cases an earlier list text holds, or nothing when it cannot be read.

 @param inspection - the script the list belongs to

 @param text - the earlier list text

 @returns the earlier cases, or nothing when the text cannot be read

 @example
 ```ts
 await earlierCasesOfListText({ inspection, text });
 ```
 */
async function earlierCasesOfListText({
  inspection,
  text,
}: {
  readonly inspection: GuardInspection;
  readonly text: string;
},): Promise<Absence<ReadonlyMap<string, GuardInspectionCase>>> {
  try {
    return present(await casesOfListText({
      inspection,
      text,
    },),);
  }
  catch (error) {
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 The cases whose entries a changed case list selected.

 @param inspection - the script whose list changed

 @param cases - every current case

 @param before - the list at the range's start

 @param after - the list at the commit under test

 @returns the changed cases' tokens

 @example
 ```ts
 await changedCaseTokensOfList({ inspection, cases, before, after });
 ```
 */
export async function changedCaseTokensOfList({
  inspection,
  cases,
  before,
  after,
}: {
  readonly inspection: GuardInspection;
  readonly cases: readonly GuardInspectionCase[];
  readonly before: string;
  readonly after: string;
},): Promise<readonly string[]> {
  /**
   The script's current cases.
   */
  const own = cases.filter(function isOfScript(item: GuardInspectionCase,): boolean {
    return item.task === inspection.task;
  },);
  if ((before === '') || (after === '')) {
    return own.map(function tokenOf(item: GuardInspectionCase,): string {
      return item.token;
    },);
  }
  /**
   The earlier entries, or none when the earlier list cannot be read.
   */
  const earlier = await earlierCasesOfListText({
    inspection,
    text: before,
  },);
  if (!earlier.present) {
    return own.map(function tokenOf(item: GuardInspectionCase,): string {
      return item.token;
    },);
  }
  return own.filter(function changed(item: GuardInspectionCase,): boolean {
    /**
     The earlier case list's entries by case name.
     */
    const earlierMap = earlier.value;
    /**
     The earlier list's entry for this case, or nothing when it was not listed before.
     */
    const earlierCase = earlierMap.get(item.name,);
    return (earlierCase === undefined) || (earlierCase.canonical !== item.canonical);
  },)
    .map(function tokenOf(item: GuardInspectionCase,): string {
      return item.token;
    },);
}

//endregion Reading the cases

/**
 One JSON result line of a guard script, or nothing when the line is no result object.

 @param text - the line without indentation

 @returns the result record, or nothing

 @example
 ```ts
 guardResultOf('{"name":"a","accepted":true}');
 ```
 */
export function guardResultOf(text: string,): Absence<Readonly<Record<string, unknown>>> {
  try {
    /**
     The parsed JSON value.
     */
    const parsed: unknown = JSON.parse(text,);
    return isRecord(parsed,) ? present(parsed,) : NOTHING_FOUND;
  }
  catch (error) {
    void String(error,);
    return NOTHING_FOUND;
  }
}
