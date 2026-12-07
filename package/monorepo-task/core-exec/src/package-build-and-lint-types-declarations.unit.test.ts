/**
 Holds every package task file to the rule the owner's answer of 2026-11-29 sets: `lint:types` is a type check and builds
 nothing, and a package that needs a build before its type check runs it from the combined `buildAndLint:types` task.

 The set of packages is a relation read from what each package declares, never a list of names: every package task file
 that declares both `[tasks.build]` and `[tasks."lint:types"]` declares the combined task, no other file declares it, and
 the combined task of a package that needed more than its `build` runs that task first. Before this guard, three
 package task files ran a generator and then their type check from one `lint:types` body, which is the shape the answer
 rules out.

 What these scans do not cover: a `lint:types` that builds through `depends` rather than through its own `run`. Twenty-nine
 package task files did at 9860f33dd5, the base this guard was written on: from the repository root,
 `for f in $(git ls-files -- package | grep --extended-regexp '^package/[^/]+/[^/]+/mise\.toml$'); do awk -v f="$f" '/^\[/ { on = ($0 == "[tasks.\"lint:types\"]") } on && /^depends/ && /build/ { print f }' "$f"; done | wc --lines`
 answers 29. Those declarations are another round's subject: this task removes no build from a `depends`, so a scan that
 included them would fail with no remedy this task may write.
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
import { fileURLToPath, } from 'node:url';

import {
  BUILD_TASK_NAME,
  COMBINED_TASK_NAME,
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
 One package task file: its repository-relative path and its contents.
 */
type PackageTaskFile = {
  /**
   The file's path from the repository root.
   */
  readonly path: string;
  /**
   The file's contents.
   */
  readonly text: string;
  /**
   Every task table the file declares.
   */
  readonly sections: readonly TaskSection[];
};

/**
 Every table of one kind in a task file.

 @param options - the file's contents and the table prefix whose sections are wanted

 @returns each section in file order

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
  /**
   A table header of this kind, in either the quoted or the bare form mise accepts.
   */
  const header = new RegExp(`^\\[${table}\\.(?:"([^"]+)"|([A-Za-z0-9_-]+))\\]$`, 'u',);
  const sections: TaskSection[] = [];
  let name: string | undefined;
  let body: string[] = [];
  /**
   Any other table ends the body being read, which also ends the `[tasks."x".env]` subtables mise allows.
   */
  const close = (): void => {
    if (name === undefined) return;
    sections.push({ body: body.join('\n',), name, },);
    name = undefined;
    body = [];
  };
  for (const line of text.split('\n',)) {
    const match = header.exec(line,);
    if (match !== null) {
      close();
      name = match[1] ?? match[2] ?? '';
      continue;
    }
    if (line.startsWith('[',)) {
      close();
      continue;
    }
    if (name !== undefined) body.push(line,);
  }
  close();
  return sections;
}

/**
 The body of one task table, or nothing when the file declares no such task.

 @param options - the file's sections and the task name wanted

 @returns the body's text, or an empty text when the task is absent

 @example
 ```ts
 bodyOf({ sections, name: 'lint:types', });
 ```
 */
function bodyOf({
  name,
  sections,
}: {
  readonly name: string;
  readonly sections: readonly TaskSection[];
},): string | undefined {
  return sections.find((section,) => section.name === name,)
    ?.body;
}

/**
 Every task a body runs through `mise run`, as written.

 @param body - one task body

 @returns each reference in the order the body writes it, without quotes or a trailing comma

 @example
 ```ts
 miseRunReferences('run = ["mise run build", "mise run lint:types"]');
 // ['build', 'lint:types']
 ```
 */
function miseRunReferences(body: string,): readonly string[] {
  return [...body.matchAll(/mise run ([^\s"',\]]+)/gu),].flatMap(function capture(match,): string[] {
    const reference = match[1];
    return reference === undefined ? [] : [reference,];
  },);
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
 The package a reference names, or nothing when it names a task of the file's own package.

 @param reference - a reference as a body writes it

 @returns the package's repository-relative path

 @example
 ```ts
 packageOf('//package/a/b:build'); // 'package/a/b'
 ```
 */
function packageOf(reference: string,): string | undefined {
  if (!reference.startsWith('//',)) return undefined;
  return reference.slice(2, reference.indexOf(':', 2,),);
}

/**
 Whether a task name is a build task, by the prefix mise task names here give builds.

 @param name - a task name without its package

 @returns true when the name begins with the build prefix

 @example
 ```ts
 isBuildTask('build:generate'); // true
 isBuildTask('lint:types'); // false
 ```
 */
function isBuildTask(name: string,): boolean {
  return name.startsWith(BUILD_TASK_NAME,);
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
 Every package task file, in path order, so each is read once.
 */
const packageTaskFiles: PackageTaskFile[] = [];
for await (const path of glob('package/*/*/mise.toml', { cwd: repositoryRoot, },)) {
  const text = await readFile(`${repositoryRoot}${path}`, 'utf8',);
  packageTaskFiles.push({ path, sections: sectionsOf({ table: 'tasks', text, },), text, },);
}
packageTaskFiles.sort((left, right,) => (left.path < right.path ? (-1) : 1));

/**
 The package task files that declare both a build and a type check, which are the ones the rule covers.
 */
const packagesWithBoth = packageTaskFiles.filter((file,) => (bodyOf({ name: BUILD_TASK_NAME, sections: file.sections, },) !== undefined)
  && (bodyOf({ name: TYPE_CHECK_TASK_NAME, sections: file.sections, },) !== undefined),);

/**
 The package task files that declare the combined task.
 */
const packagesWithCombined = packageTaskFiles.filter((file,) => bodyOf({ name: COMBINED_TASK_NAME, sections: file.sections, },) !== undefined,);

/**
 The package task files whose combined task runs anything of its own, which are the packages that needed more than the
 default build.
 */
const combinedOverrides = packagesWithCombined.filter((file,) => miseRunReferences(
  bodyOf({ name: COMBINED_TASK_NAME, sections: file.sections, },) ?? '',
).length > 0,);

//endregion

await describe({
  name: `package ${COMBINED_TASK_NAME} declarations`,
  children: [
    it({
      name: 'finds the task files and the declarations it counts, so the checks below are not vacuous',
      fn: async (): Promise<void> => {
        expect(packageTaskFiles.length,).toBeGreaterThan(0,);
        expect(packagesWithBoth.length,).toBeGreaterThan(0,);
        expect(packagesWithCombined.length,).toBeGreaterThan(0,);
        expect(packageTaskFiles.filter((file,) => (file.sections.length > 0) && (file.text !== ''),).length,)
          .toBe(packageTaskFiles.length,);
      },
    },),
    it({
      name: 'runs no build task from any package type check body',
      fn: async (): Promise<void> => {
        /** A type check that builds is the shape the owner's answer rules out. */
        const violations = packageTaskFiles.flatMap(function buildsFromTypeCheck(file,): string[] {
          const body = bodyOf({ name: TYPE_CHECK_TASK_NAME, sections: file.sections, },) ?? '';
          return miseRunReferences(body,)
            .filter((reference,) => isBuildTask(taskNameOf(reference,),))
            .map((reference,) => `${file.path}: ${reference}`,);
        },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'keeps the root type check template free of a build',
      fn: async (): Promise<void> => {
        /** The template a package inherits is where a build-first type check would be written once, for every package. */
        const template = bodyOf({
          name: TYPE_CHECK_TASK_NAME,
          sections: sectionsOf({ table: 'task_templates', text: rootTaskFile, },),
        },);
        expect(template,).toBeDefined();
        const builds = miseRunReferences(template ?? '',)
          .filter((reference,) => isBuildTask(taskNameOf(reference,),));
        expect(builds,).toEqual([],);
      },
    },),
    it({
      name: 'declares the combined task in every package that declares both a build and a type check',
      fn: async (): Promise<void> => {
        /** The declaration is what reaches the root template: mise inherits no template by itself. */
        const missing = packagesWithBoth.flatMap(function declares(file,): string[] {
          const body = bodyOf({ name: COMBINED_TASK_NAME, sections: file.sections, },);
          if (body === undefined) return [`${file.path}: no ${COMBINED_TASK_NAME} task`,];
          const extendsLine = body.split('\n',)
            .find((line,) => line.startsWith('extends = ',),);
          return extendsLine === `extends = "${COMBINED_TASK_NAME}"` ? [] : [`${file.path}: ${extendsLine ?? 'no extends'}`,];
        },);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'declares the combined task in no package that lacks a build or a type check',
      fn: async (): Promise<void> => {
        /** A declaration without both tasks would name a build or a type check the package does not have. */
        const extra = packagesWithCombined.filter((file,) => !packagesWithBoth.includes(file),)
          .map((file,) => file.path,);
        expect(extra,).toEqual([],);
      },
    },),
    it({
      name: 'runs a declared build first and the type check last from every combined task that runs its own steps',
      fn: async (): Promise<void> => {
        /** A package whose type check reads a build other than `build` says which one here. */
        expect(combinedOverrides.length,).toBeGreaterThan(0,);
        const problems = combinedOverrides.flatMap(function runs(file,): string[] {
          const references = miseRunReferences(
            bodyOf({ name: COMBINED_TASK_NAME, sections: file.sections, },) ?? '',
          );
          const found: string[] = [];
          const [first,] = references;
          if ((first === undefined) || !isBuildTask(taskNameOf(first,),))
            found.push(`${file.path}: first step is ${first ?? 'nothing'}`,);
          if (taskNameOf(references.at((-1),) ?? '',) !== TYPE_CHECK_TASK_NAME)
            found.push(`${file.path}: last step is ${references.at((-1),) ?? 'nothing'}`,);
          for (const reference of references) {
            const owner = packageOf(reference,);
            const declared = owner === undefined
              ? bodyOf({ name: taskNameOf(reference,), sections: file.sections, },) !== undefined
              : packageTaskFiles.find((candidate,) => candidate.path === `${owner}/mise.toml`,)
                ?.sections.some((section,) => section.name === taskNameOf(reference,),) === true;
            if (!declared) found.push(`${file.path}: ${reference} names no declared task`,);
          }
          return found;
        },);
        expect(problems,).toEqual([],);
      },
    },),
  ],
},);
