/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks that every guard inspection case still finds its source anchor and its named test.
// What: each case's anchor must occur as the case says, found through the same helper the inspection uses, and its
// test filter must match exactly one test defined in the crate that inspection's cargo command runs. A stale case
// passes only
// while listed in inspect-guard-cases.stale.data.ts, and a listed case that was mended must be removed from that list.
// Why: the inspections take hours and run by hand, so a stale anchor or a renamed test went unnoticed until an
// inspection failed partway; this test runs with the package's bin tests on every push and names the case.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { findGuardCaseAnchor } from './guard-case-anchor.ts';
import { staleCasesByScript } from './inspect-guard-cases.stale.data.ts';
import { cases as annotationCases } from './inspect-annotation-guards.cases.data.ts';
import { cases as findCases } from './inspect-find-guards.cases.data.ts';
import { cases as ignoredCases } from './inspect-ignored-guards.cases.data.ts';
import { cases as languageCases } from './inspect-language-guards.cases.data.ts';
import { cases as lifecycleCases } from './inspect-language-lifecycle-guards.cases.data.ts';
import { cases as navigationCases } from './inspect-language-navigation-guards.cases.data.ts';
import { cases as searchCases } from './inspect-search-guards.cases.ts';
import { cases as sidebarCases } from './inspect-sidebar-guards.cases.data.ts';
import { cases as sourceCases } from './inspect-source-guards.cases.data.ts';
import { cases as themeCases } from './inspect-theme-guards.cases.data.ts';
import { cases as watchCases } from './inspect-watch-guards.cases.data.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';

type EditLike = {
  readonly file: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
};

type CaseLike = {
  readonly name: string;
  readonly file?: string;
  readonly before?: string;
  readonly after?: string;
  readonly occurrence?: number;
  readonly test: string;
  readonly native?: boolean;
  readonly lib?: boolean;
  readonly integration?: string;
  readonly control?: boolean;
  readonly alter?: (text: string) => string;
  readonly also?: readonly EditLike[];
};

type TestTarget = {
  readonly root: string;
  readonly exact: boolean;
};

type Inspection = {
  readonly script: string;
  readonly cases: readonly CaseLike[];
  readonly target: (item: CaseLike) => TestTarget;
};

type AnchorSearchProblem = {
  readonly problem: string;
};

type TestFilterCheck = {
  readonly found: true;
} | {
  readonly found: false;
  readonly reason: string;
};

const packageFolder = resolve(import.meta.dirname, '..');

const NATIVE_ROOT = 'src/main.rs';
const LIBRARY_ROOT = 'src/lib.rs';
const LIBRARY_TEST_NAME_PREFIXES = ['logging::', 'language::'] as const;

function integrationRoot(item: CaseLike): string {
  return `tests/${item.integration ?? ''}.rs`;
}

const inspections: readonly Inspection[] = [
  {
    script: 'inspect-annotation-guards.ts',
    cases: annotationCases as unknown as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-find-guards.ts',
    cases: findCases as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.integration === undefined
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-ignored-guards.ts',
    cases: ignoredCases as unknown as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-language-guards.ts',
    cases: languageCases as readonly CaseLike[],
    target: item => item.integration === undefined
      ? { root: LIBRARY_ROOT, exact: true }
      : { root: integrationRoot(item), exact: true }
  },
  {
    script: 'inspect-language-lifecycle-guards.ts',
    cases: lifecycleCases as readonly CaseLike[],
    target: item => LIBRARY_TEST_NAME_PREFIXES.some(function starts(prefix) {
      return item.test.startsWith(prefix);
    })
      ? { root: LIBRARY_ROOT, exact: true }
      : { root: 'tests/language.rs', exact: true }
  },
  {
    script: 'inspect-language-navigation-guards.ts',
    cases: navigationCases as readonly CaseLike[],
    target: () => ({ root: NATIVE_ROOT, exact: true })
  },
  {
    script: 'inspect-search-guards.ts',
    cases: searchCases as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : ((item.integration === undefined) || (item.integration === ''))
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-sidebar-guards.ts',
    cases: sidebarCases as readonly CaseLike[],
    target: () => ({ root: NATIVE_ROOT, exact: false })
  },
  {
    script: 'inspect-source-guards.ts',
    cases: sourceCases as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-theme-guards.ts',
    cases: themeCases as readonly CaseLike[],
    target: () => ({ root: NATIVE_ROOT, exact: false })
  },
  {
    script: 'inspect-watch-guards.ts',
    cases: watchCases as unknown as readonly CaseLike[],
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  }
];

//region Finding the named tests

/** One test of the package's Rust code, and the file it stands in. */
type RustTest = {
  /** The test function's name. */
  readonly name: string;
  /** The file, from the package folder on. */
  readonly file: string;
  /** The file's text. */
  readonly text: string;
};

/** The Rust tests of each folder or file read so far. */
const testsByPlace = new Map<string, readonly RustTest[]>();

/**
 The names of the test functions in one Rust file.

 @returns each name, in the file's order

 @param text - the file's text
 */
function testNamesIn(text: string): readonly string[] {
  /** The names found. */
  const names: string[] = [];
  /** Whether a test attribute stands before the line read now. */
  const state = { afterAttribute: false };
  for (const line of text.split('\n')) {
    /** The line without its indentation. */
    const code = line.trim();
    if (code.startsWith('#[')) {
      if (code.includes('test]') || code.includes('test(')) state.afterAttribute = true;
      continue;
    }
    if ((code === '') || code.startsWith('//')) continue;
    /** Where a function's name begins in the line. */
    const nameAt = code.indexOf('fn ') + 'fn '.length;
    if (state.afterAttribute && code.includes('fn ')) names.push(code.slice(nameAt, code.indexOf('(', nameAt)));
    state.afterAttribute = false;
  }
  return names;
}

/**
 The Rust tests an inspection's cargo command can run.

 @returns every test below the crate root's folder, or of the integration test and the folder of its name

 @param root - crate root, from the package folder on
 */
function testsOf(root: string): readonly RustTest[] {
  /** The answer of an earlier case. */
  const known = testsByPlace.get(root);
  if (known !== undefined) return known;
  /** Whether the root is an integration test, which holds only its own file and folder. */
  const ofIntegration = root.startsWith('tests/');
  /** The Rust files the root can reach. */
  const files = readdirSync(resolve(packageFolder, dirname(root)), { recursive: true, encoding: 'utf8' })
    .map(entry => join(dirname(root), entry))
    .filter(entry => entry.endsWith('.rs') && ((!ofIntegration) || (entry === root) || entry.startsWith(`${root.slice(0, -'.rs'.length)}/`)));
  /** The tests in them. */
  const tests = files.flatMap(entry => {
    /** The file's text. */
    const text = readFileSync(resolve(packageFolder, entry), 'utf8');
    return testNamesIn(text).map(name => ({ name, file: entry, text }));
  });
  testsByPlace.set(root, tests);
  return tests;
}

/**
 A module's name without the ending `_tests`: this package keeps the tests of `name.rs` beside it in `name_tests.rs`, and
 calls their module `tests` in some places and `name_tests` in others.

 @returns the name without that ending

 @param module - the name
 */
function withoutTestsEnding(module: string): string {
  /** The ending. */
  const ending = '_tests';
  return module.endsWith(ending) ? module.slice(0, -ending.length) : module;
}

/**
 The modules a test's file stands for: its folders and its own name below the crate root.

 @returns each module, none for a test in the crate root itself

 @param root - crate root, from the package folder on

 @param found - the test
 */
function modulesOfFile(root: string, found: RustTest): readonly string[] {
  if (found.file === root) return [];
  /** The folder whose name every module of the crate shares: `src`, or the integration test's own. */
  const above = root.startsWith('tests/') ? root.slice(0, -'.rs'.length) : dirname(root);
  return found.file
    .slice(above.length + '/'.length, -'.rs'.length)
    .split('/')
    .map(withoutTestsEnding);
}

/**
 Whether a test's file stands where the modules of a filter say.

 A module of a filter is a folder, a file or a `mod` of the file itself. A module named `tests` says nothing, since the
 file that holds it is named after the module it tests. A test in a file whose module an exact filter leaves out has
 moved, and that filter runs nothing.

 @returns whether the filter's modules fit the file

 @param modules - the filter's parts before the test's name

 @param exact - whether the filter must name the test whole

 @param root - crate root, from the package folder on

 @param found - the test
 */
function standsInModules({
  modules,
  exact,
  root,
  found
}: {
  readonly modules: readonly string[];
  readonly exact: boolean;
  readonly root: string;
  readonly found: RustTest;
}): boolean {
  /** The modules the filter names, without the ones that say nothing. */
  const named = modules.filter(module => (module !== '') && (module !== 'tests'))
    .map(withoutTestsEnding);
  /** The modules the file stands for. */
  const places = modulesOfFile(root, found);
  return named.every(module => places.includes(module) || found.text.includes(`mod ${module} `))
    && ((!exact) || places.every(place => named.includes(place)));
}

//endregion Finding the named tests

function collectAnchorProblems(
  edit: EditLike,
  issue: string,
  reasons: string[]
): void {
  const absolute = resolve(packageFolder, edit.file);
  const searched = (function searchAnchor(): AnchorSearchProblem | { readonly problem: false } {
    let text: string;
    try {
      text = readFileSync(absolute, 'utf8');
    } catch (error) {
      return { problem: `${issue}: source file ${edit.file} is missing: ${String(error)}` };
    }
    const anchor = findGuardCaseAnchor({
      text,
      before: edit.before,
      ...(edit.occurrence === undefined ? {} : { occurrence: edit.occurrence })
    });
    if (anchor.found) return { problem: false };
    return { problem: `${issue}: source anchor is ${anchor.reason}: ${JSON.stringify(edit.before)}` };
  })();
  if (searched.problem !== false) reasons.push(searched.problem);
}

function staleReasons(item: CaseLike): string[] {
  const reasons: string[] = [];
  if (item.control !== true) {
    if ((item.alter !== undefined) && (item.file !== undefined)) {
      try {
        const text = readFileSync(resolve(packageFolder, item.file), 'utf8');
        try {
          const changed = item.alter(text);
          if (changed === text) reasons.push(`alter changes nothing in ${item.file}`);
        } catch (error) {
          reasons.push(`alter failed: ${caughtValueText(error)}`);
        }
      } catch (error) {
        reasons.push(`alter source file ${item.file} is missing: ${String(error)}`);
      }
    } else if ((item.file !== undefined) && (item.before !== undefined) && (item.after !== undefined)) {
      collectAnchorProblems(
        { file: item.file, before: item.before, after: item.after, ...(item.occurrence === undefined ? {} : { occurrence: item.occurrence }) },
        'primary anchor',
        reasons
      );
    }
    for (const [number, edit] of (item.also ?? []).entries()) {
      collectAnchorProblems(edit, `extra anchor ${number + 1}`, reasons);
    }
  }
  return reasons;
}

/**
 Checks that an inspection's test filter names exactly one test.

 @returns whether the filter names one test, or why it does not

 @param item - guard case whose test filter is checked

 @param inspection - inspection script that runs the case
 */
function testFilterCheck(item: CaseLike, inspection: Inspection): TestFilterCheck {
  const target = inspection.target(item);
  /** The filter's parts, of which the last names the test. */
  const parts = item.test.split('::');
  /** The test's name in the filter. */
  const name = parts.at(-1) ?? '';
  /** The tests the filter names. */
  const matches = testsOf(target.root).filter(found => (target.exact ? (found.name === name) : found.name.includes(name))
    && standsInModules({ modules: parts.slice(0, -1), exact: target.exact, root: target.root, found }));
  if (matches.length === 1) return { found: true };
  /** The exactness note for the root in the reason. */
  const exact = target.exact ? ' (exact)' : '';
  if (matches.length === 0) return {
    found: false,
    reason: `named test matches no test in ${target.root}${exact}: ${item.test}`
  };
  /** The matched tests named in the reason. */
  const listed = matches.map(found => `${found.file}::${found.name}`)
    .join(', ');
  return {
    found: false,
    reason: `named test matches more than one test in ${target.root}${exact}: ${item.test} (${listed})`
  };
}

/**
 Whether a guard inspection runs native window tests from the language folder, whose readers start the scripted server.

 @returns whether any native case names a test in a file below `src/native/language/`

 @param inspection - the inspection and its case list
 */
function runsLanguageWindowTests(inspection: Inspection): boolean {
  return inspection.cases.some(function namesLanguageWindowTest(item: CaseLike): boolean {
    if (inspection.target(item).root !== NATIVE_ROOT) return false;
    const name = item.test.split('::').at(-1) ?? '';
    return testsOf(NATIVE_ROOT).some(function standsInLanguageFolder(found: RustTest): boolean {
      return found.name.includes(name) && found.file.startsWith('src/native/language/');
    });
  });
}

void test('every guard inspection that runs language window tests builds the scripted server first', () => {
  const problems: string[] = [];
  for (const inspection of inspections) {
    if (!runsLanguageWindowTests(inspection)) continue;
    const text = readFileSync(resolve(packageFolder, 'bin', inspection.script), 'utf8');
    if (!text.includes('guardScriptedServerBuildCommand')) {
      problems.push(`${inspection.script}: runs language window tests but does not build ide-scripted-lsp before its cases`);
    }
  }
  assert.deepEqual(
    problems,
    [],
    `guard inspection server build check found problems:\n${problems.join('\n')}`
  );
});

void test('every guard case finds its line and its test unless it is listed stale', () => {
  const problems: string[] = [];
  const listedByScript = new Map<string, Set<string>>();
  for (const [script, names] of Object.entries(staleCasesByScript)) {
    listedByScript.set(script, new Set(names));
  }
  const inspectionByScript = new Map(inspections.map(inspection => [inspection.script, inspection]));
  for (const script of listedByScript.keys()) {
    if (!inspectionByScript.has(script)) {
      problems.push(`${script}: stale list names an inspection script that is absent`);
    }
  }
  for (const inspection of inspections) {
    const listed = listedByScript.get(inspection.script) ?? new Set<string>();
    const caseNames = new Set(inspection.cases.map(item => item.name));
    for (const name of listed) {
      if (!caseNames.has(name)) {
        problems.push(`${inspection.script}: stale list names case ${name} that the inspection does not define`);
      }
    }
    for (const item of inspection.cases) {
      const reasons = staleReasons(item);
      /** Whether the case's test filter names one test, or why it does not. */
      const filterCheck = testFilterCheck(item, inspection);
      if (!filterCheck.found) reasons.push(filterCheck.reason);
      if (reasons.length === 0) {
        if (listed.has(item.name)) {
          problems.push(`${inspection.script}: listed stale case ${item.name} is mended; remove it from inspect-guard-cases.stale.data.ts`);
        }
        continue;
      }
      if (!listed.has(item.name)) {
        problems.push(`${inspection.script}: stale case ${item.name} is not in inspect-guard-cases.stale.data.ts (${reasons.join('; ')})`);
      }
    }
  }
  assert.deepEqual(
    problems,
    [],
    `guard case check found problems:\n${problems.join('\n')}`
  );
});
/* oxlint-enable test-import/require-eventual-artifact */
