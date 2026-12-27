/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// Checks that every guard inspection case still finds its source anchor and its named test.
// What: each case's anchor must occur as the case says, found through the same helper the inspection uses, and its
// test filter must match a test defined in the crate that inspection's cargo command runs. A stale case passes only
// while listed in inspect-guard-cases.stale.data.ts, and a listed case that was mended must be removed from that list.
// Why: the inspections take hours and run by hand, so a stale anchor or a renamed test went unnoticed until an
// inspection failed partway; this test runs with the package's bin tests on every push and names the case.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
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
    cases: annotationCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-find-guards.ts',
    cases: findCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.integration === undefined
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-ignored-guards.ts',
    cases: ignoredCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-language-guards.ts',
    cases: languageCases,
    target: item => item.integration === undefined
      ? { root: LIBRARY_ROOT, exact: true }
      : { root: integrationRoot(item), exact: true }
  },
  {
    script: 'inspect-language-lifecycle-guards.ts',
    cases: lifecycleCases,
    target: item => LIBRARY_TEST_NAME_PREFIXES.some(prefix => item.test.startsWith(prefix))
      ? { root: LIBRARY_ROOT, exact: true }
      : { root: 'tests/language.rs', exact: true }
  },
  {
    script: 'inspect-language-navigation-guards.ts',
    cases: navigationCases,
    target: () => ({ root: NATIVE_ROOT, exact: true })
  },
  {
    script: 'inspect-search-guards.ts',
    cases: searchCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.integration === undefined || item.integration === ''
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-sidebar-guards.ts',
    cases: sidebarCases,
    target: () => ({ root: NATIVE_ROOT, exact: false })
  },
  {
    script: 'inspect-source-guards.ts',
    cases: sourceCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  },
  {
    script: 'inspect-theme-guards.ts',
    cases: themeCases,
    target: () => ({ root: NATIVE_ROOT, exact: false })
  },
  {
    script: 'inspect-watch-guards.ts',
    cases: watchCases,
    target: item => item.native === true
      ? { root: NATIVE_ROOT, exact: false }
      : item.lib === true
        ? { root: LIBRARY_ROOT, exact: false }
        : { root: integrationRoot(item), exact: false }
  }
];

//region Rust test-name discovery

type Token = {
  readonly type: 'ident' | 'string' | 'punct' | 'other';
  readonly value: string;
};

function lexRust(text: string): Token[] {
  const tokens: Token[] = [];
  let index = 0;
  while (index < text.length) {
    const character = text[index]!;
    if (/\s/.test(character)) {
      index++;
      continue;
    }
    if (character === '/' && text[index + 1] === '/') {
      index += 2;
      while (index < text.length && text[index] !== '\n') index++;
      continue;
    }
    if (character === '/' && text[index + 1] === '*') {
      index += 2;
      let depth = 1;
      while (index < text.length && depth > 0) {
        if (text[index] === '/' && text[index + 1] === '*') {
          depth++;
          index += 2;
        } else if (text[index] === '*' && text[index + 1] === '/') {
          depth--;
          index += 2;
        } else {
          index++;
        }
      }
      continue;
    }
    if (
      (character === 'r' && (text[index + 1] === '"' || text[index + 1] === '#'))
      || (character === 'b' && text[index + 1] === 'r'
        && (text[index + 2] === '"' || text[index + 2] === '#'))
    ) {
      let cursor = index;
      if (text[cursor] === 'b') cursor++;
      cursor++;
      let hashes = 0;
      while (text[cursor] === '#') {
        hashes++;
        cursor++;
      }
      if (text[cursor] === '"') {
        cursor++;
        const endMarker = '"' + '#'.repeat(hashes);
        const end = text.indexOf(endMarker, cursor);
        if (end < 0) {
          index = text.length;
          continue;
        }
        tokens.push({ type: 'string', value: text.slice(cursor, end) });
        index = end + endMarker.length;
        continue;
      }
    }
    if (character === '"') {
      index++;
      let value = '';
      while (index < text.length && text[index] !== '"') {
        if (text[index] === '\\') {
          const escape = text[index + 1];
          if (escape === 'n') value += '\n';
          else if (escape === 't') value += '\t';
          else if (escape === 'r') value += '\r';
          else if (escape === '\\') value += '\\';
          else if (escape === '"') value += '"';
          else value += escape ?? '';
          index += 2;
        } else {
          value += text[index];
          index++;
        }
      }
      index++;
      tokens.push({ type: 'string', value });
      continue;
    }
    if (character === '\'') {
      if (text[index + 1] === '\\') {
        let cursor = index + 2;
        while (cursor < text.length && text[cursor] !== '\'') cursor++;
        if (cursor < text.length) {
          index = cursor + 1;
          tokens.push({ type: 'other', value: 'char' });
          continue;
        }
      } else if (/[A-Za-z_]/.test(text[index + 1] ?? '') && text[index + 2] !== '\'') {
        index++;
        while (index < text.length && /[A-Za-z0-9_]/.test(text[index]!)) index++;
        tokens.push({ type: 'other', value: 'lifetime' });
        continue;
      } else {
        let cursor = index + 1;
        while (cursor < text.length && text[cursor] !== '\'') {
          if (text[cursor] === '\\') cursor++;
          cursor++;
        }
        index = Math.min(cursor + 1, text.length);
        tokens.push({ type: 'other', value: 'char' });
        continue;
      }
    }
    if (/[A-Za-z_]/.test(character)) {
      let cursor = index + 1;
      while (cursor < text.length && /[A-Za-z0-9_]/.test(text[cursor]!)) cursor++;
      tokens.push({ type: 'ident', value: text.slice(index, cursor) });
      index = cursor;
      continue;
    }
    if (/[0-9]/.test(character)) {
      let cursor = index + 1;
      while (cursor < text.length && /[A-Za-z0-9_.]/.test(text[cursor]!)) cursor++;
      tokens.push({ type: 'other', value: text.slice(index, cursor) });
      index = cursor;
      continue;
    }
    tokens.push({ type: 'punct', value: character });
    index++;
  }
  return tokens;
}

function attributePath(attribute: readonly Token[]): string[] {
  const parts: string[] = [];
  for (const token of attribute) {
    if (token.value === '(' || token.value === '=') break;
    if (token.type === 'ident') parts.push(token.value);
    else if (token.value === ':') continue;
    else break;
  }
  return parts;
}

function pathAttribute(attributes: readonly (readonly Token[])[]): string | undefined {
  for (const attribute of attributes) {
    const path = attributePath(attribute);
    if (path.length === 1 && path[0] === 'path') {
      const value = attribute.find(token => token.type === 'string');
      if (value !== undefined) return value.value;
    }
  }
  return undefined;
}

function isTestAttribute(attributes: readonly (readonly Token[])[]): boolean {
  return attributes.some(attribute => {
    const path = attributePath(attribute);
    return path.length > 0 && path.at(-1) === 'test';
  });
}

function matchingIndex(
  tokens: readonly Token[],
  openIndex: number,
  limit: number,
  open: string,
  close: string
): number {
  let depth = 0;
  for (let index = openIndex; index < limit; index++) {
    if (tokens[index]!.value === open) depth++;
    else if (tokens[index]!.value === close) {
      depth--;
      if (depth === 0) return index;
    }
  }
  return limit - 1;
}

const testCache = new Map<string, Set<string>>();

function definedTestsIn(rootFile: string): Set<string> {
  const cached = testCache.get(rootFile);
  if (cached !== undefined) return cached;
  const tests = new Set<string>();
  const visited = new Set<string>();
  const visitFile = (file: string, modulePath: readonly string[]): void => {
    if (!existsSync(file)) return;
    const key = file + '\0' + modulePath.join('::');
    if (visited.has(key)) return;
    visited.add(key);
    const tokens = lexRust(readFileSync(file, 'utf8'));
    parseScope(tokens, 0, tokens.length, modulePath, file);
  };
  const resolveChild = (
    file: string,
    name: string,
    path: string | undefined
  ): string | undefined => {
    if (path !== undefined) {
      const candidate = resolve(dirname(file), path);
      return existsSync(candidate) ? candidate : undefined;
    }
    const base = basename(file);
    const isCrateRoot = file === resolve(packageFolder, NATIVE_ROOT)
      || file === resolve(packageFolder, LIBRARY_ROOT)
      || /\/tests\/[^/]+\.rs$/.test(file);
    const moduleDirectory = isCrateRoot
      ? dirname(file)
      : base === 'mod.rs'
        ? dirname(file)
        : join(dirname(file), base.slice(0, -3));
    const beside = join(moduleDirectory, name + '.rs');
    if (existsSync(beside)) return beside;
    const nested = join(moduleDirectory, name, 'mod.rs');
    if (existsSync(nested)) return nested;
    return undefined;
  };
  const parseScope = (
    tokens: readonly Token[],
    start: number,
    end: number,
    modulePath: readonly string[],
    file: string
  ): void => {
    let index = start;
    let attributes: Token[][] = [];
    while (index < end) {
      const token = tokens[index]!;
      if (token.type === 'punct' && token.value === '#') {
        if (tokens[index + 1]?.value === '!') {
          if (tokens[index + 2]?.value === '[') {
            let depth = 0;
            let cursor = index + 2;
            for (; cursor < end; cursor++) {
              if (tokens[cursor]!.value === '[') depth++;
              else if (tokens[cursor]!.value === ']') {
                depth--;
                if (depth === 0) {
                  cursor++;
                  break;
                }
              }
            }
            index = cursor;
            continue;
          }
          index += 2;
          continue;
        }
        if (tokens[index + 1]?.value === '[') {
          let depth = 0;
          let cursor = index + 1;
          const inner: Token[] = [];
          for (; cursor < end; cursor++) {
            const current = tokens[cursor]!;
            if (current.value === '[') {
              depth++;
              if (depth === 1) continue;
            } else if (current.value === ']') {
              depth--;
              if (depth === 0) {
                cursor++;
                break;
              }
            }
            inner.push(current);
          }
          attributes.push(inner);
          index = cursor;
          continue;
        }
        index++;
        continue;
      }
      if (token.type === 'ident' && token.value === 'pub') {
        index++;
        if (tokens[index]?.value === '(') {
          index = matchingIndex(tokens, index, end, '(', ')') + 1;
        }
        continue;
      }
      if (
        token.type === 'ident'
        && ['async', 'unsafe', 'const', 'default', 'extern'].includes(token.value)
      ) {
        index++;
        if (token.value === 'extern' && tokens[index]?.type === 'string') index++;
        continue;
      }
      if (token.type === 'ident' && token.value === 'mod') {
        const nameToken = tokens[index + 1];
        if (nameToken?.type !== 'ident') {
          index++;
          attributes = [];
          continue;
        }
        const next = tokens[index + 2];
        const path = pathAttribute(attributes);
        attributes = [];
        if (next?.value === ';') {
          const child = resolveChild(file, nameToken.value, path);
          if (child !== undefined) visitFile(child, [...modulePath, nameToken.value]);
          index += 3;
          continue;
        }
        if (next?.value === '{') {
          const close = matchingIndex(tokens, index + 2, end, '{', '}');
          parseScope(tokens, index + 3, close, [...modulePath, nameToken.value], file);
          index = close + 1;
          continue;
        }
        index += 2;
        continue;
      }
      if (token.type === 'ident' && token.value === 'fn') {
        const nameToken = tokens[index + 1];
        if (nameToken?.type === 'ident' && isTestAttribute(attributes)) {
          tests.add([...modulePath, nameToken.value].join('::'));
        }
        attributes = [];
        let cursor = index + 2;
        while (cursor < end) {
          const current = tokens[cursor]!;
          if (current.value === ';') {
            cursor++;
            break;
          }
          if (current.value === '{') {
            cursor = matchingIndex(tokens, cursor, end, '{', '}') + 1;
            break;
          }
          if (current.value === '(') {
            cursor = matchingIndex(tokens, cursor, end, '(', ')') + 1;
            continue;
          }
          if (current.value === '[') {
            cursor = matchingIndex(tokens, cursor, end, '[', ']') + 1;
            continue;
          }
          cursor++;
        }
        index = cursor;
        continue;
      }
      if (token.type === 'punct' && token.value === '{') {
        index = matchingIndex(tokens, index, end, '{', '}') + 1;
        attributes = [];
        continue;
      }
      if (token.type === 'punct' && token.value === ';') {
        index++;
        attributes = [];
        continue;
      }
      let cursor = index;
      let skipped = false;
      while (cursor < end) {
        const current = tokens[cursor]!;
        if (current.value === ';') {
          cursor++;
          skipped = true;
          break;
        }
        if (current.value === '{') {
          cursor = matchingIndex(tokens, cursor, end, '{', '}') + 1;
          skipped = true;
          break;
        }
        if (current.value === '(') {
          cursor = matchingIndex(tokens, cursor, end, '(', ')') + 1;
          continue;
        }
        if (current.value === '[') {
          cursor = matchingIndex(tokens, cursor, end, '[', ']') + 1;
          continue;
        }
        cursor++;
      }
      index = skipped ? cursor : index + 1;
      attributes = [];
    }
  };
  visitFile(resolve(packageFolder, rootFile), []);
  testCache.set(rootFile, tests);
  return tests;
}

//endregion Rust test-name discovery

function anchorProblem(edit: EditLike, issue: string): string | undefined {
  const absolute = resolve(packageFolder, edit.file);
  let text: string;
  try {
    text = readFileSync(absolute, 'utf8');
  } catch {
    return `${issue}: source file ${edit.file} is missing`;
  }
  const anchor = findGuardCaseAnchor({
    text,
    before: edit.before,
    ...(edit.occurrence === undefined ? {} : { occurrence: edit.occurrence })
  });
  if (anchor.found) return undefined;
  return `${issue}: source anchor is ${anchor.reason}: ${JSON.stringify(edit.before)}`;
}

function staleReasons(item: CaseLike): string[] {
  const reasons: string[] = [];
  if (item.control !== true) {
    if (item.alter !== undefined && item.file !== undefined) {
      let text: string | undefined;
      try {
        text = readFileSync(resolve(packageFolder, item.file), 'utf8');
      } catch {
        reasons.push(`alter source file ${item.file} is missing`);
      }
      if (text !== undefined) {
        try {
          const changed = item.alter(text);
          if (changed === text) reasons.push(`alter changes nothing in ${item.file}`);
        } catch (error) {
          reasons.push(`alter failed: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
    } else if (item.file !== undefined && item.before !== undefined && item.after !== undefined) {
      const problem = anchorProblem(
        { file: item.file, before: item.before, after: item.after, ...(item.occurrence === undefined ? {} : { occurrence: item.occurrence }) },
        'primary anchor'
      );
      if (problem !== undefined) reasons.push(problem);
    }
    for (const [number, edit] of (item.also ?? []).entries()) {
      const problem = anchorProblem(edit, `extra anchor ${number + 1}`);
      if (problem !== undefined) reasons.push(problem);
    }
  }
  return reasons;
}

function testFilterFindsTest(item: CaseLike, inspection: Inspection): boolean {
  const target = inspection.target(item);
  const defined = definedTestsIn(target.root);
  for (const name of defined) {
    if (target.exact ? name === item.test : name.includes(item.test)) return true;
  }
  return false;
}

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
      if (!testFilterFindsTest(item, inspection)) {
        const target = inspection.target(item);
        reasons.push(`named test is absent from ${target.root}${target.exact ? ' (exact)' : ''}: ${item.test}`);
      }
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
