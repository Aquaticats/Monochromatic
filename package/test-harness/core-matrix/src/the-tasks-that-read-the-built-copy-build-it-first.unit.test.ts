/**
 The package's tasks that read the built copy build it before they read it, so no check answers for a copy older than the sources
 it was asked about, and the type check builds nothing: a caller that needs the build runs the combined task, which runs the build
 first.

 Every package unit test file that imports `../dist/final/node/index.mjs` is listed in `test`, which runs each of
 them against it. Nothing but a build writes that folder, so a worktree whose copy is older than its sources hands
 every one of them a
 bundle from before the change: on 2026-11-30 the type check reported
 `src/container-image-rebuild-on-changed-inputs.unit.test.ts(15,3): error TS2305: Module '"../dist/final/node/index.mjs"' has no
 exported member 'buildContainerImage'` (issue 6707). `test` already built first, which is why it passed against a copy older than the
 sources while the two lint readers answered for that copy.

 The two lint readers are also run one after the other rather than by the shared fanout template, because each of them builds first
 and two builds writing one `dist` while the other reader reads it is the same false failure in a new shape.

 This test reads each task's declaration from `mise.toml` and the root `mise.toml` templates, so a declaration that stops
 building fails here instead of surfacing as a check that answers for whatever copy a worktree happens to hold. Reading the
 files needs no mise binary on the runner, while keeping `mise.toml` as the declaration source.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 What one task declares, of the fields this test reads.

 @param depends - the tasks declared before this one

 @param extends - the root template this task inherits

 @param run - every declared step, absent when the task declares none
 */
type TaskDeclaration = {
  readonly depends?: readonly string[];
  readonly extends?: string;
  readonly run?: readonly string[];
};

/**
 What one resolved task declares, of the fields this test reads.

 @param depends - the tasks run before this one

 @param run - every word run for the task, in order, absent when it declares none
 */
type TaskAnswer = {
  readonly depends: readonly string[];
  readonly run?: readonly string[];
};

/**
 One task table of a task or template file.
 */
type TaskSection = {
  readonly name: string;
  readonly lines: readonly string[];
};

/**
 Absence of a current task table while reading a file.
 */
const NO_SECTION: unique symbol = Symbol('outside a task table');

/**
 Absence of a key in one task section.
 */
const NO_FIELD: unique symbol = Symbol('field absent from this section');

/**
 The package folder, which holds the `mise.toml` whose tasks this test reads.
 */
const PACKAGE_FOLDER = join(dirname(new URL(import.meta.url,).pathname,), '..',);

/**
 The task that runs this package's unit test files, which imports the built entry.
 */
const TEST_TASK = 'test';

/**
 The task a coordinator runs to type check and lint this package, named as this package's `mise.toml` names it.
 */
const LINT_TASK = 'lint';

/**
 The type check, which reads the declarations beside the built entry its test files import.
 */
const LINT_TYPES_TASK = 'lint:types';

/**
 The combined task a caller runs when it needs a fresh build before its type check, named by the root task template.
 */
const COMBINED_TASK = 'buildAndLint:types';

/**
 The type-aware lint, which resolves the same imports and so reads the same declarations.
 */
const LINT_OXLINT_TASK = 'lint:oxlint';

/**
 The fixer that runs the same rules as {@link LINT_OXLINT_TASK} with `--fix`, and so reads the same declarations.
 */
const FORMAT_OXLINT_TASK = 'format:oxlint';

/**
 The task that writes every built file of this package.
 */
const BUILD_TASK = 'build';

/**
 The task that writes `dist/final/node`, whose declarations and entry the readers import, and nothing else.
 */
const BUILT_NODE_TASK = 'build:js:node';

/**
 Reads the task tables of one kind from a configuration file.

 @param options - the file text and the table prefix to read

 @returns each named section with its body lines
 */
function sectionsOf({
  source,
  table,
}: {
  readonly source: string;
  readonly table: string;
},): readonly TaskSection[] {
  const sections: TaskSection[] = [];
  let current: { readonly name: string; readonly lines: string[]; } | typeof NO_SECTION = NO_SECTION;
  for (const line of source.split('\n',)) {
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      const prefix = `[${table}.`;
      if ((trimmed.startsWith(prefix,)) && (trimmed.endsWith(']',)) && (!trimmed.startsWith('[[',))) {
        const raw = trimmed.slice(prefix.length, (-1),);
        const quoted = (raw.startsWith('"',)) && (raw.endsWith('"',));
        const name = quoted ? raw.slice(1, (-1),) : raw;
        if ((name !== '') && (!name.includes('.',))) {
          current = { name, lines: [], };
          sections.push(current,);
        } else {
          current = NO_SECTION;
        }
      } else {
        current = NO_SECTION;
      }
      continue;
    }
    if (current !== NO_SECTION) current.lines.push(line,);
  }
  return sections;
}

/**
 Reads one key's value from a section body, continuing an array across lines.

 @param options - the body lines and the key to read

 @returns the value text, or nothing when the key is absent
 */
function fieldValueOf({
  lines,
  key,
}: {
  readonly lines: readonly string[];
  readonly key: string;
},): string | typeof NO_FIELD {
  for (let index = 0; index < lines.length; index += 1) {
    const trimmed = lines[index]?.trim() ?? '';
    if ((trimmed === '') || (trimmed.startsWith('#',))) continue;
    const equals = trimmed.indexOf('=',);
    if (equals === (-1)) continue;
    if (trimmed.slice(0, equals,).trim() !== key) continue;
    let value = trimmed.slice(equals + 1,).trim();
    while ((value.startsWith('[',)) && (!value.includes(']',)) && ((index + 1) < lines.length)) {
      index += 1;
      value += `\n${lines[index]?.trim() ?? ''}`;
    }
    return value;
  }
  return NO_FIELD;
}

/**
 Reads every quoted string in one field value.

 @param text - the field value text

 @returns every string in order
 */
function quotedStringsOf(text: string,): readonly string[] {
  const strings: string[] = [];
  let index = 0;
  while (index < text.length) {
    const quote = text[index];
    if ((quote !== '"') && (quote !== "'")) {
      index += 1;
      continue;
    }
    index += 1;
    let value = '';
    while ((index < text.length) && (text[index] !== quote)) {
      if ((text[index] === '\\') && ((index + 1) < text.length)) {
        value += text[index + 1] ?? '';
        index += 2;
        continue;
      }
      value += text[index] ?? '';
      index += 1;
    }
    index += 1;
    strings.push(value,);
  }
  return strings;
}

/**
 Turns one section body into the declaration fields this test reads.

 @param lines - the section body lines

 @returns the declaration
 */
function declarationOf(lines: readonly string[],): TaskDeclaration {
  const extendsValue = fieldValueOf({ lines, key: 'extends', },);
  const dependsValue = fieldValueOf({ lines, key: 'depends', },);
  const runValue = fieldValueOf({ lines, key: 'run', },);
  const extendsName = extendsValue === NO_FIELD ? undefined : quotedStringsOf(extendsValue,)[0];
  return {
    ...(extendsName === undefined ? {} : { extends: extendsName, }),
    ...(dependsValue === NO_FIELD ? {} : { depends: quotedStringsOf(dependsValue,), }),
    ...(((runValue === NO_FIELD) || runValue.startsWith('"""',) || runValue.startsWith("'''",))
      ? {}
      : { run: quotedStringsOf(runValue,), }),
  };
}

/**
 Reads the declaration of one task of this package from its `mise.toml` and the root templates.

 @param task - the task, named as this package's `mise.toml` names it

 @returns the task's dependencies and steps

 @throws Error when the package or root file lacks a named task or template
 */
async function answerAboutTask(task: string,): Promise<TaskAnswer> {
  const [packageText, rootText] = await Promise.all([
    readFile(join(PACKAGE_FOLDER, 'mise.toml',), 'utf8',),
    readFile(join(PACKAGE_FOLDER, '..', '..', '..', 'mise.toml',), 'utf8',),
  ],);
  const packageSections = sectionsOf({ source: packageText, table: 'tasks', },);
  const templateSections = sectionsOf({ source: rootText, table: 'task_templates', },);
  const section = packageSections.find((candidate,) => candidate.name === task,);
  if (section === undefined) throw new Error(`mise.toml declares no task ${task}`,);
  const own = declarationOf(section.lines,);
  const template = own.extends === undefined
    ? undefined
    : templateSections.find((candidate,) => candidate.name === own.extends,);
  if ((own.extends !== undefined) && (template === undefined))
    throw new Error(`root mise.toml declares no template ${own.extends}`,);
  const inherited = template === undefined ? {} : declarationOf(template.lines,);
  const run = own.run ?? inherited.run;
  return {
    depends: [...(inherited.depends ?? []), ...(own.depends ?? []),],
    ...(run === undefined ? {} : { run, }),
  };
}

/**
 Reads the dependencies declared for a task of this package.

 @param task - the task, named as this package's `mise.toml` names it

 @returns the tasks declared before it
 */
async function declaredDependenciesOf(task: string,): Promise<readonly string[]> {
  return (await answerAboutTask(task,)).depends;
}

/**
 Reads the words declared for a task of this package.

 @param task - the task, named as this package's `mise.toml` names it

 @returns every word run for it, in order, empty when it declares none
 */
async function wordsOfTask(task: string,): Promise<readonly string[]> {
  return (await answerAboutTask(task,)).run ?? [];
}

await describe({
  name: 'a task of this package that reads the built copy',
  children: [
    it({
      name: `${TEST_TASK} builds before it runs a test file, so no test reads a copy older than the sources`,
      fn: async () => {
        /**
         The tasks mise runs before this package's own test task.
         */
        const depends = await declaredDependenciesOf(TEST_TASK,);
        // Every package test file that imports the exports map's `dist/final/node/index.mjs` is listed in `test`, and only the `build` task writes it.
        expect(depends,).toContain(BUILD_TASK,);
      },
    },),
    it({
      name: `${LINT_TYPES_TASK} names no build, and a caller that needs one runs ${COMBINED_TASK}`,
      fn: async () => {
        /**
         The tasks mise runs before the type check.
         */
        const depends = await declaredDependenciesOf(LINT_TYPES_TASK,);
        // The owner's answer of 2026-11-29 makes a type check build nothing, so no `depends` of it may name a build.
        expect(depends,).not.toContain(BUILT_NODE_TASK,);
        /**
         The words the combined task runs, in order.
         */
        const steps = await wordsOfTask(COMBINED_TASK,);
        // The check reads the declarations beside `dist/final/node/index.mjs`, which `build:js:node` writes; a `dist` copied into a
        // fresh worktree is often older than the branch, and the check then failed on files the branch never touched (issue 6707).
        expect(steps,).toEqual([`mise run ${BUILD_TASK}`, `mise run ${LINT_TYPES_TASK}`],);
      },
    },),
    it({
      name: `${LINT_OXLINT_TASK} builds that entry before the type-aware rules read it, so a stale copy is no finding`,
      fn: async () => {
        /**
         The tasks mise runs before the type-aware lint.
         */
        const depends = await declaredDependenciesOf(LINT_OXLINT_TASK,);
        // A name an older build lacks reads as an unsafe value, and this task exits 1 on any warning.
        expect(depends,).toContain(BUILT_NODE_TASK,);
      },
    },),
    it({
      name: `${FORMAT_OXLINT_TASK} builds that entry before the fixer rewrites a file, so it fixes no stale finding`,
      fn: async () => {
        /**
         The tasks mise runs before the fixer.
         */
        const depends = await declaredDependenciesOf(FORMAT_OXLINT_TASK,);
        // The fixer runs the type-aware rules with `--fix`, so a stale copy has it rewrite test files the branch never touched.
        expect(depends,).toContain(BUILT_NODE_TASK,);
      },
    },),
    it({
      name: `${LINT_TASK} runs its two readers one after the other, so two builds never write the built copy at once`,
      fn: async () => {
        /**
         The words mise runs for the lint task, in order.
         */
        const words = await wordsOfTask(LINT_TASK,);
        // The shared fanout template starts every child at once; each of these two builds before it reads, so the fanout would have
        // two builds writing one `dist` while the other reader read it.
        expect(words,).toEqual([
          `mise run ${LINT_TYPES_TASK}`,
          `mise run ${LINT_OXLINT_TASK}`,
        ],);
      },
    },),
  ],
},);
