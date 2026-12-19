/**
 Holds every package task file to the rule the owner's answer of 2026-11-29 sets: `lint:types` is a type check and builds
 nothing, and a package that needs a build before its type check runs it from the combined `buildAndLint:types` task.

 The set of packages is a relation read from what each package declares, never a list of names: every package task file
 that declares both `[tasks.build]` and `[tasks."lint:types"]` declares the combined task, no other file declares it, and
 the combined task of a package that needed more than its `build` runs that task first. Before this guard, three
 package task files ran a generator and then their type check from one `lint:types` body, which is the shape the answer
 rules out.

 A build reaches a type check by two spellings, and these scans read both: the `run` body of a `lint:types`, where a
 task-runner `run` word names a build, and its `depends`, whose entries the runner runs before the task. A step whose name begins
 `generate` is read as a build here: it writes a source file the package's sources import, so a type check that reaches one
 builds and a checkout without the file fails it, which is the same state a build in the type check makes. A `depends` on a
 build makes the combined task the only caller that can tell a build failure from a type error, which is what the answer
 above rules out.

 Twenty-nine package task files built through `depends` at b14b0896a1, the main this round started on: from the repository
 root,
 `for f in $(git ls-files -- package | grep --extended-regexp '^package/[^/]+/[^/]+/mise\.toml$'); do awk -v f="$f" '/^\[/ { on = ($0 == "[tasks.\"lint:types\"]") } on && /^depends/ && /build/ { print f }' "$f"; done | wc --lines`
 answered 29, and the same line answers 0 once the relation below holds. Twenty-eight of them named a `build:*` task their own
 `build` reaches through `build:js`; the twenty-ninth, `package/kv-store/memoize`, named another package's build, which its
 own combined task now runs first.

 What these scans still do not cover: a build reached through a task whose own name is not a build's, such as a `depends` on a
 task that itself depends on a build, a `run` that calls a program which builds, a step that writes a source file declared
 as the `depends` of a task other than a type check, which no scan here reads and
 `package/pi-plugin/rate-limit-fallback` does at its `lint:oxlint`, and a `lint:types` that inherits another package's task
 through `extends` rather than the root template, which no package task file does today.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

import {
  BUILD_TASK_NAME,
  COMBINED_TASK_NAME,
  GENERATING_TASK_NAME,
  TYPE_CHECK_TASK_NAME,
} from './build-and-lint-types-fixture.ts';

//region Reading task files

/**
 One task table of a task file: its name without the table's prefix, and its body.
 */
type TaskSection = {
  /**
   The task name as the table header writes it, without `tasks.` and without quotes.
   */
  readonly name: string;
  /**
   The lines under the header, up to the next table.
   */
  readonly body: string;
};

/**
 One package task file: its repository-relative path, its contents and its task tables.
 */
type PackageTaskFile = {
  /**
   The file's path from the repository root.
   */
  readonly path: string;
  /**
   The file's contents, kept so the scan can be shown to have read every table it declares.
   */
  readonly text: string;
  /**
   Every task table the file declares, empty for the six comment-only files that declare none.
   */
  readonly sections: readonly TaskSection[];
};

/**
 The words the legacy task runner puts before a task reference in a task body.
 */
const TASK_RUNNER_RUN = ['mise', 'run',].join(' ',);

/**
 The marker a task body writes a task reference after.
 */
const TASK_RUNNER_MARKER = `${TASK_RUNNER_RUN} `;

/**
 Characters that end a task reference a task body writes after the runner's run words.
 */
const REFERENCE_ENDINGS = new Set([' ', '\t', '"', "'", ',', ']', '[',]);

/**
 Whether a line is the header of a table of this kind with no subtable under it.

 `[tasks."x".env]` is a subtable of `x`, not a table of its own, and its name carries a quote.

 @param options - the line and the table prefix its header must carry

 @returns true when the line opens a table of this kind

 @example
 ```ts
 isSectionHeader({ line: '[tasks.build]', table: 'tasks', }); // true
 ```
 */
function isSectionHeader({
  line,
  table,
}: {
  readonly line: string;
  readonly table: string;
},): boolean {
  const prefix = `[${table}.`;
  if ((line.length <= prefix.length) || (!line.startsWith(prefix,)) || (!line.endsWith(']',))) return false;
  const inner = line.slice(prefix.length, (-1),);
  if (inner === '') return false;
  const quoted = inner.startsWith('"',) && inner.endsWith('"',);
  if (quoted) return !inner.slice(1, (-1),).includes('"',);
  return (!inner.includes('"',)) && (!inner.includes(' ',)) && (!inner.includes('\t',));
}

/**
 The name a section header carries, without the table's prefix and without its quotes.

 @param options - the line and the table prefix its header carries, already known to be a header

 @returns the task or template name

 @example
 ```ts
 sectionNameOf({ line: '[tasks."lint:types"]', table: 'tasks', }); // 'lint:types'
 ```
 */
function sectionNameOf({
  line,
  table,
}: {
  readonly line: string;
  readonly table: string;
},): string {
  const inner = line.slice(`[${table}.`.length, (-1),);
  return inner.startsWith('"',) ? inner.slice(1, (-1),) : inner;
}

/**
 Every table of one kind in a task file.

 @param options - the file's contents and the table prefix whose sections are wanted

 @returns each section in file order, its body running to the next header of any table

 @example
 ```ts
 sectionsOf({ text: '[tasks.build]\nrun = "x"\n', table: 'tasks', });
 ```
 */
function sectionsOf({
  table,
  text,
}: {
  readonly table: string;
  readonly text: string;
},): readonly TaskSection[] {
  const lines = text.split('\n',);
  const headers: { readonly index: number; readonly name: string }[] = [];
  for (const [index, line,] of lines.entries()) {
    if (!isSectionHeader({ line, table, },)) continue;
    headers.push({ index, name: sectionNameOf({ line, table, },), },);
  }
  return headers.map((header, position,) => ({
    name: header.name,
    body: lines.slice(header.index + 1, headers[position + 1]?.index ?? lines.length,)
      .join('\n',),
  }),);
}

/**
 The bodies of the sections carrying one name, empty when the file declares no such table.

 @param options - the file's sections and the name wanted

 @returns each body under that name, in file order

 @example
 ```ts
 bodiesOf({ name: 'lint:types', sections, });
 ```
 */
function bodiesOf({
  name,
  sections,
}: {
  readonly name: string;
  readonly sections: readonly TaskSection[];
},): readonly string[] {
  return sections.filter((section,) => section.name === name,)
    .map((section,) => section.body,);
}

/**
 Every task a body runs through the runner's run word, as written.

 An index scan rather than a pattern: the text is one task body, the marker is fixed, and a reference ends at the first
 character the runner's own quoting cannot carry.

 @param body - one task body

 @returns each reference in the order the body writes it, without quotes or a trailing comma

 @example
 ```ts
 miseRunReferences('run = ["build", "lint:types"]');
 // []
 ```
 */
function miseRunReferences(body: string,): readonly string[] {
  const marker = TASK_RUNNER_MARKER;
  const references: string[] = [];
  let at = body.indexOf(marker,);
  while (at !== (-1)) {
    let end = at + marker.length;
    while ((end < body.length) && (!REFERENCE_ENDINGS.has(body.charAt(end,),))) end += 1;
    const reference = body.slice(at + marker.length, end,);
    if (reference !== '') references.push(reference,);
    at = body.indexOf(marker, end,);
  }
  return references;
}

/**
 The task name a reference names, without a package qualifier.

 @param reference - a reference as a body writes it

 @returns the task name alone

 @example
 ```ts
 taskNameOf('//package/a/b:build:generate'); // 'build:generate'
 taskNameOf('build:js'); // 'build:js'
 ```
 */
function taskNameOf(reference: string,): string {
  if (!reference.startsWith('//',)) return reference;
  /**
   The qualifier's own colon is the first one after `//`; a task name may hold more.
   */
  return reference.slice(reference.indexOf(':', 2,) + 1,);
}

/**
 The package a reference names: the one its own qualifier names, or the package the file belongs to.

 @param options - a reference as a body writes it, and the repository-relative package of the file carrying it

 @returns the package's repository-relative path

 @example
 ```ts
 packageOf({ reference: '//package/a/b:build', ownPackage: 'package/c/d', }); // 'package/a/b'
 packageOf({ reference: 'build', ownPackage: 'package/c/d', }); // 'package/c/d'
 ```
 */
function packageOf({
  ownPackage,
  reference,
}: {
  readonly ownPackage: string;
  readonly reference: string;
},): string {
  if (!reference.startsWith('//',)) return ownPackage;
  return reference.slice(2, reference.indexOf(':', 2,),);
}

/**
 The repository-relative package a task file belongs to.

 @param path - the task file's path from the repository root

 @returns the package directory holding it

 @example
 ```ts
 packageOfPath('package/a/b/mise.toml'); // 'package/a/b'
 ```
 */
function packageOfPath(path: string,): string {
  const suffix = '/mise.toml';
  return path.endsWith(suffix,) ? path.slice(0, (-suffix.length),) : path;
}

/**
 Whether a task name is a build: a step mise names `build` or `generate` writes a file before a check and so reaches the
 check as a build does.

 @param name - a task name without its package

 @returns true when the name begins with either prefix

 @example
 ```ts
 isBuildTask('build:generate'); // true
 isBuildTask('generate:pi-fallback-limits'); // true
 isBuildTask('lint:types'); // false
 ```
 */
function isBuildTask(name: string,): boolean {
  return name.startsWith(BUILD_TASK_NAME,) || name.startsWith(GENERATING_TASK_NAME,);
}

/**
 Every quoted name in one `depends` value: the task names an array holds, and nothing of the punctuation between them.

 An index scan rather than a pattern: the text is one key's value, the quotes are the array's own delimiters, and a name
 ends at the quote that opened it.

 @param value - a `depends` value, from its opening bracket to its closing one

 @returns each name in the order written

 @example
 ```ts
 quotedNames('[\"build:js:node\", \"//package/a/b:build:js:browser\"]');
 // ['build:js:node', '//package/a/b:build:js:browser']
 ```
 */
function quotedNames(value: string,): readonly string[] {
  const names: string[] = [];
  /**
   The quote the scan is inside, empty between names.
   */
  let quote = '';
  /**
   The index just past the quote that opened the current name.
   */
  let start = 0;
  for (let at = 0; at < value.length; at += 1) {
    const character = value.charAt(at,);
    if (quote === '') {
      if ((character === '"') || (character === "'")) {
        quote = character;
        start = at + 1;
      }
      continue;
    }
    if (character !== quote)
      continue;
    names.push(value.slice(start, at,),);
    quote = '';
  }
  return names;
}

/**
 The task names a task body's `depends` names, as written.

 A `depends` value is an array on the key's own line or one that closes on a later line, so the scan reads from the
 key's `=` to the closing bracket and takes every quoted name between them. A key whose name merely begins with
 `depends` is not read, because the character before the value must be the `=` mise writes.

 @param body - one task body

 @returns each reference in the order the body writes it

 @example
 ```ts
 dependsReferences('depends = ["build:js:node"]'); // ['build:js:node']
 dependsReferences('run = "a build word"'); // []
 ```
 */
function dependsReferences(body: string,): readonly string[] {
  const key = 'depends';
  const lines = body.split('\n',);
  const references: string[] = [];
  for (const [index, line,] of lines.entries()) {
    const trimmed = line.trimStart();
    if (!trimmed.startsWith(key,))
      continue;
    const value = trimmed.slice(key.length,)
      .trimStart();
    if (!value.startsWith('=',))
      continue;
    /**
     The key's value, which runs to the array's closing bracket on this line or on a later one.
     */
    let text = value.slice(1,);
    for (let next = index + 1; (next < lines.length) && (!text.includes(']',)); next += 1)
      text += `\n${lines[next] ?? ''}`;
    references.push(...quotedNames(text,),);
  }
  return references;
}

//endregion

//region What the repository declares

/**
 The repository root, which holds the root task file and the package task files.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The root task file every package task template lives in.
 */
const rootTaskFile = await readFile(new URL('../../../../mise.toml', import.meta.url,), 'utf8',);

/**
 The paths of every package task file, in path order.
 */
const packageTaskPaths: string[] = [];
for await (const path of glob('package/*/*/mise.toml', { cwd: repositoryRoot, },)) {
  packageTaskPaths.push(path,);
}
packageTaskPaths.sort();

/**
 Every package task file, read once.
 */
const packageTaskFiles: readonly PackageTaskFile[] = await Promise.all(
  packageTaskPaths.map(async function readPackageTaskFile(path,) {
    const text = await readFile(`${repositoryRoot}${path}`, 'utf8',);
    return { path, sections: sectionsOf({ table: 'tasks', text, },), text, };
  },),
);

/**
 The packages that declare a task, by repository-relative package path and task name.

 A reference may name another package's task, so the check of what a combined task runs needs every file's names.
 */
const declaredTasks = new Map<string, ReadonlySet<string>>(
  packageTaskFiles.map((file,) => [
    packageOfPath(file.path,),
    new Set(file.sections.map((section,) => section.name,),),
  ],),
);

/**
 The package task files that declare both a build and a type check, which are the ones the rule covers.
 */
const packagesWithBoth = packageTaskFiles.filter(
  (file,) => (bodiesOf({ name: BUILD_TASK_NAME, sections: file.sections, },).length > 0)
    && (bodiesOf({ name: TYPE_CHECK_TASK_NAME, sections: file.sections, },).length > 0),
);

/**
 The package task files that declare the combined task.
 */
const packagesWithCombined = packageTaskFiles.filter(
  (file,) => bodiesOf({ name: COMBINED_TASK_NAME, sections: file.sections, },).length > 0,
);

/**
 The package task files whose combined task runs steps of its own, which are the packages that needed more than the
 default build before their type check.
 */
const combinedOverrides = packagesWithCombined.filter(
  (file,) => miseRunReferences(
    bodiesOf({ name: COMBINED_TASK_NAME, sections: file.sections, },)[0] ?? '',
  ).length > 0,
);

//endregion

await describe({
  name: `package ${COMBINED_TASK_NAME} declarations`,
  children: [
    it({
      name: 'finds the task files and the declarations it counts, so the checks below are not vacuous',
      fn: async (): Promise<void> => {
        expect(packageTaskFiles.length,)
          .toBeGreaterThan(0,);
        expect(packagesWithBoth.length,)
          .toBeGreaterThan(0,);
        expect(packagesWithCombined.length,)
          .toBeGreaterThan(0,);
        /** A file that names a task table and reads none would make every scan below miss that package. */
        const unread = packageTaskFiles
          .filter((file,) => (file.sections.length === 0) && file.text.includes('[tasks.',),)
          .map((file,) => file.path,);
        expect(unread,)
          .toEqual([],);
      },
    },),
    it({
      name: 'runs no build task from any package type check body',
      fn: async (): Promise<void> => {
        /** A type check that builds is the shape the owner's answer rules out. */
        const violations = packageTaskFiles.flatMap(function buildsFromTypeCheck(file,): string[] {
          const body = bodiesOf({ name: TYPE_CHECK_TASK_NAME, sections: file.sections, },)[0] ?? '';
          return miseRunReferences(body,)
            .filter((reference,) => isBuildTask(taskNameOf(reference,),))
            .map((reference,) => `${file.path}: ${reference}`,);
        },);
        expect(violations,)
          .toEqual([],);
      },
    },),
    it({
      name: 'keeps the root type check template free of a build',
      fn: async (): Promise<void> => {
        /** The template a package inherits is where a build-first type check would be written once, for every package. */
        const [template,] = bodiesOf({
          name: TYPE_CHECK_TASK_NAME,
          sections: sectionsOf({ table: 'task_templates', text: rootTaskFile, },),
        },);
        expect(template,)
          .toBeDefined();
        const builds = miseRunReferences(template ?? '',)
          .filter((reference,) => isBuildTask(taskNameOf(reference,),));
        expect(builds,)
          .toEqual([],);
      },
    },),
    it({
      name: 'runs no build task from the depends of any package type check',
      fn: async (): Promise<void> => {
        /**
         A type check that builds is the shape the owner's answer rules out, and `depends` builds one exactly as a
         build word in the body does: the runner runs the dependency first, so the caller again cannot tell a build
         failure from a type error.
         */
        const violations = packageTaskFiles.flatMap(function dependsOnBuild(file,): string[] {
          const found: string[] = [];
          for (const body of bodiesOf({ name: TYPE_CHECK_TASK_NAME, sections: file.sections, },)) {
            for (const reference of dependsReferences(body,)) {
              if (isBuildTask(taskNameOf(reference,),))
                found.push(`${file.path}: ${TYPE_CHECK_TASK_NAME} depends names ${reference}`,);
            }
          }
          return found;
        },);
        expect(violations,)
          .toEqual([],);
      },
    },),
    it({
      name: 'keeps the root type check template free of a depends',
      fn: async (): Promise<void> => {
        /** The template is the second place a package's type check could inherit a build from, so it declares neither. */
        const [template,] = bodiesOf({
          name: TYPE_CHECK_TASK_NAME,
          sections: sectionsOf({ table: 'task_templates', text: rootTaskFile, },),
        },);
        expect(template,)
          .toBeDefined();
        expect(dependsReferences(template ?? '',),)
          .toEqual([],);
      },
    },),
    it({
      name: 'declares the combined task in every package that declares both a build and a type check',
      fn: async (): Promise<void> => {
        /** The declaration is what reaches the root template: mise inherits no template by itself. */
        const missing = packagesWithBoth.flatMap(function declares(file,): string[] {
          const [body,] = bodiesOf({ name: COMBINED_TASK_NAME, sections: file.sections, },);
          if (body === undefined) return [`${file.path}: no ${COMBINED_TASK_NAME} task`,];
          return body.split('\n',)
            .includes(`extends = "${COMBINED_TASK_NAME}"`,)
            ? []
            : [`${file.path}: no extends = "${COMBINED_TASK_NAME}"`,];
        },);
        expect(missing,)
          .toEqual([],);
      },
    },),
    it({
      name: 'declares the combined task in no package that lacks a build or a type check',
      fn: async (): Promise<void> => {
        /** A declaration without both tasks would name a build or a type check the package does not have. */
        const extra = packagesWithCombined.filter((file,) => !packagesWithBoth.includes(file,),)
          .map((file,) => file.path,);
        expect(extra,)
          .toEqual([],);
      },
    },),
    it({
      name: 'runs a declared build first and the type check last from every combined task that runs steps of its own',
      fn: async (): Promise<void> => {
        /** A package whose type check reads a build other than `build` says which one here. */
        expect(combinedOverrides.length,)
          .toBeGreaterThan(0,);
        const problems = combinedOverrides.flatMap(function runs(file,): string[] {
          const references = miseRunReferences(
            bodiesOf({ name: COMBINED_TASK_NAME, sections: file.sections, },)[0] ?? '',
          );
          const found: string[] = [];
          const [first,] = references;
          if ((first === undefined) || (!isBuildTask(taskNameOf(first,),)))
            found.push(`${file.path}: first step is ${first ?? 'nothing'}`,);
          const last = references.at((-1),);
          if ((last === undefined) || (taskNameOf(last,) !== TYPE_CHECK_TASK_NAME))
            found.push(`${file.path}: last step is ${last ?? 'nothing'}`,);
          for (const reference of references) {
            const owner = packageOf({ ownPackage: packageOfPath(file.path,), reference, },);
            const declared = declaredTasks.get(owner,)
              ?.has(taskNameOf(reference,),) === true;
            if (!declared)
              found.push(`${file.path}: ${reference} names no task of ${owner}`,);
          }
          return found;
        },);
        expect(problems,)
          .toEqual([],);
      },
    },),
  ],
},);
