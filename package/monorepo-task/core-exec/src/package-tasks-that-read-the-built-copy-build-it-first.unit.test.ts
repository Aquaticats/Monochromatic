/**
 Holds every guarded package task that reads its own built copy to a task that builds it first.

 A task reads a package's built copy when it runs a file whose import graph reaches the package's `dist/` or `bundle/`
 output, when its own body names such a file, or when it is a type check or linter for a package whose TypeScript files
 import that output. Every active package task file under `package/` is read directly, and the root task templates are
 read for the declarations an `extends` inherits, so no `mise` binary is needed to ask about the task graph.

 The guarded packages are the 23 packages that carried a per-package copy of this guard, which this test replaced on
 2026-12-17. Building first in every other package waits for the task-tool move: the owner's answer of 2026-11-10 is
 "Hold until Pants (Recommended)" (`doc/handover/questions-for-the-owner.md`, "Build guard on unit tests that read
 built output (issue 1658)"), so the test counts the other packages' reading tasks without failing on them.

 The type check is the one task that builds nothing, by the owner's answer of 2026-11-29: a caller that needs the fresh
 build runs the package's `buildAndLint:types` task, which runs a build first. A package with no build task, or with no
 file and no task that reads its own build output, is left out for a reason read from its own files.

 Four controls keep the scan honest: it must find the model reader package, it must leave the source-reading package
 alone, every package it leaves out must carry a reason read from its files, and every package named in the guard list
 must still be an active package.

 @module
 */

import {
  existsSync,
  statSync,
} from 'node:fs';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Names, paths and types

/**
 The words the legacy task runner puts before a task reference in a task body.
 */
const TASK_RUNNER_RUN = ['mise', 'run',].join(' ',);

/**
 The marker a task body writes a task reference after.
 */
const TASK_RUNNER_MARKER = `${TASK_RUNNER_RUN} `;

/**
 Absolute path of the worktree root, because a package test runs with its package folder as the working directory.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Glob naming every active package task file under `package/`.
 */
const PACKAGE_TASK_FILE_GLOB = 'package/*/*/mise.toml';

/**
 Suffix that turns a package task file path into its package folder.
 */
const TASK_FILE_SUFFIX = '/mise.toml';

/**
 Glob naming every source file whose imports and path strings are scanned.
 */
const SOURCE_FILE_GLOB = '**/*.{ts,tsx,mts,cts,js,mjs,cjs}';

/**
 Folders the source scan never descends into.
 */
const SOURCE_SKIP_FOLDERS = [
  '**/node_modules/**',
  '**/dist/**',
  '**/bundle/**',
  '**/target/**',
  '**/.git/**',
] as const;

/**
 Suffixes of files that carry JavaScript or TypeScript source.
 */
const SOURCE_FILE_SUFFIXES = ['.ts', '.tsx', '.mts', '.cts', '.js', '.mjs', '.cjs',] as const;

/**
 File name suffixes the source scan treats as a file path.
 */
const PATH_FILE_SUFFIXES = ['.ts', '.tsx', '.mts', '.cts', '.js', '.mjs', '.cjs',] as const;

/**
 Built output folders every package may use.
 */
const ARTIFACT_FOLDERS = ['dist', 'bundle',] as const;

/**
 Global selector that runs a package's unit test files.
 */
const UNIT_TEST_GLOB = '**/*.unit.test.ts';

/**
 Suffix of a unit test file name.
 */
const UNIT_TEST_SUFFIX = '.unit.test.ts';

/**
 Type check task name.
 */
const TYPE_CHECK_TASK = 'lint:types';

/**
 Combined build-then-type-check task name.
 */
const COMBINED_TYPE_CHECK_TASK = 'buildAndLint:types';

/**
 Type-aware lint task name.
 */
const LINT_OXLINT_TASK = 'lint:oxlint';

/**
 Type-aware fixer task name.
 */
const FORMAT_OXLINT_TASK = 'format:oxlint';

/**
 Aggregate lint task name.
 */
const LINT_TASK = 'lint';

/**
 Task-name segment that marks a build task.
 */
const BUILD_SEGMENT = 'build';

/**
 Root `mise.toml` file, holding the templates package task files extend.
 */
const ROOT_TASK_FILE = join(REPOSITORY_ROOT, 'mise.toml',);

/**
 Model reader package the scan must find.
 */
const MODEL_READER_PACKAGE = 'package/config/pnpr';

/**
 Package that builds font binaries while its tests read the source it ships; the scan must leave it out.
 */
const SOURCE_READING_PACKAGE = 'package/typeface/aquaticat';

/**
 Package whose test task the scan must find.
 */
const RENAMED_TEST_TASK_PACKAGE = 'package/test-harness/core-matrix';

/**
 Packages whose per-package copy of this guard this test replaced, and which therefore stay checked.

 Building first in every other package waits for the task-tool move: the owner's answer of 2026-11-10 is
 "Hold until Pants (Recommended)" (`doc/handover/questions-for-the-owner.md`, "Build guard on unit tests that read
 built output (issue 1658)").
 */
const GUARDED_PACKAGES = [
  'package/agent-harness-shared/model-selection',
  'package/backup-path/cli',
  'package/config/lfs-r2-worker',
  'package/config/pnpr',
  'package/css/cli',
  'package/electron-infra/core',
  'package/git-executable/core',
  'package/kv-store/core',
  'package/llm/image-diff',
  'package/mcp/mvm',
  'package/mcp/stdio',
  'package/mutation-test/cli',
  'package/mvm/cli',
  'package/or-throw/core',
  'package/oxlint-plugin/shared',
  'package/oxlint-plugin/test-support',
  'package/pi-shared/model-review',
  'package/pi-shared/subagent-driver',
  'package/repository-move/cli',
  'package/terminal-exec/cli',
  'package/test-harness/core-matrix',
  'package/upstream-fork/conf',
  'package/vmsync/cli',
] as const;

/**
 Sentinel returned when a line opens no task table.
 */
const NO_TASK_HEADER: unique symbol = Symbol('Missing task table header on this line');

/**
 Sentinel returned when a package declares no such task.
 */
const NO_TASK: unique symbol = Symbol('Missing package task declaration');

/**
 Sentinel returned when no local module stands at a path.
 */
const NO_LOCAL_MODULE: unique symbol = Symbol('Missing local module at this path');

/**
 Sentinel for the absence of a current task table while parsing.
 */
const NO_SECTION: unique symbol = Symbol('Missing current task table while parsing');

/**
 Sentinel for the absence of an open triple-quoted string while parsing.
 */
const NO_TRIPLE: unique symbol = Symbol('Missing open triple-quoted string while parsing');

/**
 Sentinel for a quoted string that names no artifact path.
 */
const NO_QUOTED_TARGET: unique symbol = Symbol('Missing artifact path in quoted string');

/**
 One task or template table header.
 */
type TaskHeader = {
  readonly kind: 'tasks' | 'task_templates';
  readonly name: string;
};

/**
 One task table being collected while reading a file.
 */
type TaskSectionBuilder = TaskHeader & {
  readonly body: string[];
};

/**
 One parsed task declaration as its task file writes it.
 */
type ParsedTask = {
  readonly name: string;
  extends?: string;
  readonly depends: string[];
  run?: {
    readonly commands: readonly string[];
    readonly script: boolean;
  };
  readonly ownRunText: string;
};

/**
 What parsing one task file returns: its own tasks and its templates.
 */
type ParsedFile = {
  readonly tasks: readonly ParsedTask[];
  readonly templates: readonly ParsedTask[];
};

/**
 One task after its `extends` template is merged.
 */
type ResolvedTask = {
  readonly name: string;
  readonly depends: readonly string[];
  readonly commands: readonly string[];
  readonly script: boolean;
  readonly runText: string;
  readonly fanout: boolean;
};

/**
 One file's direct and inherited links to the package's built output.
 */
type FileFacts = {
  readonly importedFamilies: Set<string>;
  readonly touchedFamilies: Set<string>;
  readonly localImports: Set<string>;
};

/**
 One package's task map, manifest facts and scanned files.
 */
type PackageFacts = {
  readonly path: string;
  readonly tasks: ReadonlyMap<string, ParsedTask>;
  readonly manifestName: string;
  readonly manifestExports: unknown;
  readonly manifestMain: string;
  readonly artifactDirectories: readonly string[];
  readonly files: ReadonlyMap<string, FileFacts>;
  readonly importedFamilies: ReadonlySet<string>;
  readonly touchedFamilies: ReadonlySet<string>;
};

/**
 What one task reads, its artifact families and the reasons a failure line names.
 */
type TaskReads = {
  readonly reads: boolean;
  readonly families: ReadonlySet<string>;
  readonly reasons: readonly string[];
};

/**
 One rule failure: the package, its task and what to write.
 */
type Offender = {
  readonly packagePath: string;
  readonly taskName: string;
  readonly line: string;
};

/**
 A package the scan leaves out and the reason its own files give.
 */
type SkippedPackage = {
  readonly packagePath: string;
  readonly reason: string;
};

//endregion

//region Reading task files and templates

/**
 Whether a character can continue a source identifier.

 @param character - one character of source

 @returns true for a letter, digit, underscore or dollar

 @example
 ```ts
 isIdentifierPart('a'); // true
 ```
 */
function isIdentifierPart(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 Whether a character is whitespace the tokenizer steps over.

 @param character - one character of source

 @returns true for a space, tab, carriage return or newline

 @example
 ```ts
 isWhitespace('\n'); // true
 ```
 */
function isWhitespace(character: string,): boolean {
  return (character === ' ') || (character === '\t') || (character === '\n') || (character === '\r');
}

/**
 Decodes the escape forms a TOML basic string can carry.

 @param text - raw quoted string body

 @returns decoded string body

 @example
 ```ts
 decodeBasicString('a\\nb'); // 'a\nb'
 ```
 */
function decodeBasicString(text: string,): string {
  let out = '';
  let index = 0;
  while (index < text.length) {
    const character = text[index] ?? '';
    if (character !== '\\') {
      out += character;
      index += 1;
      continue;
    }
    const escape = text[index + 1] ?? '';
    if (escape === 'n') out += '\n';
    else if (escape === 't') out += '\t';
    else if (escape === 'r') out += '\r';
    else if (escape === '"') out += '"';
    else if (escape === '\\') out += '\\';
    else if (escape === 'u') {
      const code = Number.parseInt(text.slice(index + 2, index + 6,), 16,);
      out += String.fromCodePoint(Number.isNaN(code,) ? 0 : code,);
      index += 4;
    }
    else out += escape;
    index += 2;
  }
  return out;
}

/**
 Reads every quoted string in a text, including array names and inline task-list entries.

 @param text - text holding quoted values

 @returns every string value in order

 @example
 ```ts
 quotedStringsOf('["build", "test:unit"]'); // ['build', 'test:unit']
 ```
 */
function quotedStringsOf(text: string,): readonly string[] {
  const values: string[] = [];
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
      if ((quote === '"') && (text[index] === '\\') && ((index + 1) < text.length)) {
        value += (text[index] ?? '') + (text[index + 1] ?? '');
        index += 2;
        continue;
      }
      value += text[index] ?? '';
      index += 1;
    }
    index += 1;
    values.push(quote === '"' ? decodeBasicString(value,) : value,);
  }
  return values;
}

/**
 Removes a TOML comment outside quoted strings.

 @param line - one task file line

 @returns the line before its comment

 @example
 ```ts
 withoutComment('run = "x" # comment'); // 'run = "x" '
 ```
 */
function withoutComment(line: string,): string {
  const state = { quote: '', };
  for (let index = 0; index < line.length; index += 1) {
    const character = line[index] ?? '';
    if (state.quote !== '') {
      if ((state.quote === '"') && (character === '\\')) {
        index += 1;
        continue;
      }
      if (character === state.quote) state.quote = '';
      continue;
    }
    if ((character === '"') || (character === "'")) state.quote = character;
    else if (character === '#') return line.slice(0, index,);
  }
  return line;
}

/**
 Whether an array value has closed at its top level.

 @param text - text from an opening bracket onward

 @returns true when the closing bracket sits outside strings

 @example
 ```ts
 arrayHasClosed('["build"]'); // true
 ```
 */
function arrayHasClosed(text: string,): boolean {
  const state = { depth: 0, quote: '', };
  for (let index = 0; index < text.length; index += 1) {
    const character = text[index] ?? '';
    if (state.quote !== '') {
      if ((state.quote === '"') && (character === '\\')) {
        index += 1;
        continue;
      }
      if (character === state.quote) state.quote = '';
      continue;
    }
    if ((character === '"') || (character === "'")) {
      state.quote = character;
      continue;
    }
    if ((character === '[') || (character === '{')) state.depth += 1;
    else if ((character === ']') || (character === '}')) {
      state.depth -= 1;
      if (state.depth === 0) return true;
    }
  }
  return false;
}

/**
 Parses one `run` value that is not a triple-quoted block.

 @param value - raw value after the equals sign

 @returns its command strings and whether it is a script

 @example
 ```ts
 parseRunValue('["build"]'); // { commands: ['build'], script: false }
 ```
 */
function parseRunValue(value: string,): { readonly commands: readonly string[]; readonly script: boolean } {
  const trimmed = value.trim();
  if (trimmed.startsWith('[',)) {
    const commands: string[] = [];
    let depth = 0;
    let quote = '';
    let start = 1;
    const entries: string[] = [];
    for (let index = 1; index < trimmed.length; index += 1) {
      const character = trimmed[index] ?? '';
      if (quote !== '') {
        if ((quote === '"') && (character === '\\')) {
          index += 1;
          continue;
        }
        if (character === quote) quote = '';
        continue;
      }
      if ((character === '"') || (character === "'")) {
        quote = character;
        continue;
      }
      if ((character === '{') || (character === '[')) depth += 1;
      else if ((character === '}') || (character === ']')) {
        if ((character === ']') && (depth === 0)) {
          entries.push(trimmed.slice(start, index,),);
          break;
        }
        depth -= 1;
      }
      else if ((character === ',') && (depth === 0)) {
        entries.push(trimmed.slice(start, index,),);
        start = index + 1;
      }
    }
    for (const entry of entries) {
      const trimmedEntry = entry.trim();
      if (trimmedEntry === '') continue;
      if (trimmedEntry.startsWith('{',)) {
        for (const name of quotedStringsOf(trimmedEntry,)) commands.push(`${TASK_RUNNER_RUN} ${name}`,);
      }
      else commands.push(...quotedStringsOf(trimmedEntry,),);
    }
    return { commands, script: commands.some((command,) => command.includes('\n',)), };
  }
  if (trimmed.startsWith('"',) || trimmed.startsWith("'",)) {
    const quote = trimmed.charAt(0,);
    let raw = '';
    for (let index = 1; index < trimmed.length; index += 1) {
      const character = trimmed[index] ?? '';
      if ((character === '\\') && (quote === '"') && ((index + 1) < trimmed.length)) {
        raw += character + (trimmed[index + 1] ?? '');
        index += 1;
        continue;
      }
      if (character === quote) break;
      raw += character;
    }
    const text = quote === '"' ? decodeBasicString(raw,) : raw;
    return { commands: [text,], script: text.includes('\n',), };
  }
  return { commands: [trimmed,], script: true, };
}

/**
 Parses one task table body into the declaration fields this test reads.

 @param name - task or template name from its table header

 @param bodyLines - lines from after the header to the next table

 @returns the parsed task declaration

 @example
 ```ts
 parseTask('test:unit', ['extends = "test:unit"', 'depends = ["build"]']);
 ```
 */
function parseTask(name: string, bodyLines: readonly string[],): ParsedTask {
  const task: {
    name: string;
    extends?: string;
    readonly depends: string[];
    run?: { readonly commands: readonly string[]; readonly script: boolean };
    ownRunText: string;
  } = { name, depends: [], ownRunText: '', };
  let index = 0;
  while (index < bodyLines.length) {
    const line = bodyLines[index] ?? '';
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('#',)) {
      index += 1;
      continue;
    }
    const equals = trimmed.indexOf('=',);
    if (equals === (-1)) {
      index += 1;
      continue;
    }
    const key = trimmed.slice(0, equals,).trim();
    if ((key !== 'extends') && (key !== 'depends') && (key !== 'run')) {
      index += 1;
      continue;
    }
    let value = trimmed.slice(equals + 1,).trim();
    let scriptBlock = false;
    if (value.startsWith('"""',) || value.startsWith("'''",)) {
      const delimiter = value.slice(0, 3,);
      const rest = value.slice(3,);
      let text = '';
      if (rest.includes(delimiter,)) {
        text = rest.slice(0, rest.indexOf(delimiter,),);
      }
      else {
        const parts = [rest,];
        index += 1;
        while (index < bodyLines.length) {
          const next = bodyLines[index] ?? '';
          const close = next.lastIndexOf(delimiter,);
          if ((close !== (-1)) && (next.slice(close + delimiter.length,).trim() === '')) {
            const before = next.slice(0, close,);
            if (before !== '') parts.push(before,);
            break;
          }
          parts.push(next,);
          index += 1;
        }
        text = parts.join('\n',);
      }
      value = delimiter === '"""' ? decodeBasicString(text,) : text;
      scriptBlock = true;
    }
    else if (value.startsWith('[',) && (!arrayHasClosed(value,))) {
      const parts = [withoutComment(value,),];
      index += 1;
      while (index < bodyLines.length) {
        const cleaned = withoutComment(bodyLines[index] ?? '',);
        parts.push(cleaned,);
        if (arrayHasClosed(parts.join('\n',),)) break;
        index += 1;
      }
      value = parts.join('\n',);
    }
    else value = withoutComment(value,);
    if (key === 'extends') {
      const [extendsName,] = quotedStringsOf(value,);
      if (extendsName !== undefined) task.extends = extendsName;
    }
    else if (key === 'depends') task.depends.push(...quotedStringsOf(value,),);
    else {
      const run = scriptBlock
        ? { commands: [value,], script: true, }
        : parseRunValue(value,);
      task.run = run;
      task.ownRunText = run.commands.join('\n',);
    }
    index += 1;
  }
  return task;
}

/**
 The task or template table a section header opens, ignoring nested subtables.

 @param line - one trimmed section header line

 @returns its kind and name, or nothing when the header is not a task table

 @example
 ```ts
 taskHeaderOf('[tasks."lint:types"]'); // { kind: 'tasks', name: 'lint:types' }
 ```
 */
function taskHeaderOf(line: string,): TaskHeader | typeof NO_TASK_HEADER {
  for (const kind of ['tasks', 'task_templates',] as const) {
    const prefix = `[${kind}.`;
    if ((!line.startsWith(prefix,)) || (!line.endsWith(']',))) continue;
    let inner = line.slice(prefix.length, (-1),).trim();
    if (((inner.startsWith('"',)) && (inner.endsWith('"',)))
      || ((inner.startsWith("'",)) && (inner.endsWith("'",)))) {
      inner = inner.slice(1, (-1),);
    }
    if ((inner === '') || inner.includes('.',) || inner.includes('"',)) return NO_TASK_HEADER;
    return { kind, name: inner, };
  }
  return NO_TASK_HEADER;
}

/**
 Parses one task file into its task tables and template tables.

 @param text - contents of one `mise.toml`

 @returns the parsed tasks and templates in file order

 @example
 ```ts
 parseTaskFile('[tasks.build]\nextends = "build"\n');
 ```
 */
function parseTaskFile(text: string,): ParsedFile {
  const tasks: ParsedTask[] = [];
  const templates: ParsedTask[] = [];
  const state: {
    current: TaskSectionBuilder | typeof NO_SECTION;
    triple: string | typeof NO_TRIPLE;
  } = { current: NO_SECTION, triple: NO_TRIPLE, };
  const flush = () => {
    if (state.current === NO_SECTION) return;
    const task = parseTask(state.current.name, state.current.body,);
    if (state.current.kind === 'tasks') tasks.push(task,);
    else templates.push(task,);
    state.current = NO_SECTION;
  };
  for (const line of text.split('\n',)) {
    if (state.triple !== NO_TRIPLE) {
      if (state.current !== NO_SECTION) state.current.body.push(line,);
      if (line.trimEnd() === state.triple) state.triple = NO_TRIPLE;
      continue;
    }
    const trimmed = line.trim();
    if ((trimmed.startsWith('[')) && (trimmed.endsWith(']',)) && (!trimmed.startsWith('[[',))) {
      flush();
      const header = taskHeaderOf(trimmed,);
      if (header !== NO_TASK_HEADER) state.current = { ...header, body: [], };
      continue;
    }
    if (state.current !== NO_SECTION) {
      state.current.body.push(line,);
      const equals = line.indexOf('=',);
      if (equals !== (-1)) {
        const value = line.slice(equals + 1,).trim();
        for (const delimiter of ['"""', "'''",] as const) {
          if (value.startsWith(delimiter,) && (!value.slice(3,).includes(delimiter,))) {
            state.triple = delimiter;
          }
        }
      }
    }
    else {
      for (const delimiter of ['"""', "'''",] as const) {
        const equals = line.indexOf('=',);
        if ((equals !== (-1)) && line.slice(equals + 1,).trim().startsWith(delimiter,)) {
          const rest = line.slice(equals + 1,).trim().slice(3,);
          if (!rest.includes(delimiter,)) state.triple = delimiter;
        }
      }
    }
  }
  flush();
  return { tasks, templates, };
}

//endregion

//region Resolving tasks and references

/**
 Resolves one package task with its root template's declarations merged.

 @param packageFacts - package holding the task

 @param taskName - task name as its package declares it

 @param templates - root templates by name

 @returns the merged task, or {@link NO_TASK} when the package declares it not

 @example
 ```ts
 resolveTask(packageFacts, 'test:unit', templates);
 ```
 */
function resolveTask(
  packageFacts: PackageFacts,
  taskName: string,
  templates: ReadonlyMap<string, ParsedTask>,
): ResolvedTask | typeof NO_TASK {
  const own = packageFacts.tasks.get(taskName,);
  if (own === undefined) return NO_TASK;
  const template = own.extends === undefined ? undefined : templates.get(own.extends,);
  const depends = [...(template?.depends ?? []), ...own.depends,];
  const run = own.run ?? template?.run;
  const ownText = own.ownRunText;
  const templateText = own.run === undefined ? (template?.ownRunText ?? '') : '';
  const runText = `${ownText}\n${templateText}`;
  return {
    name: own.name,
    depends,
    commands: run?.commands ?? [],
    script: run?.script ?? false,
    runText,
    fanout: runText.includes('{{vars.fanout}}',),
  };
}

/**
 Every task reference a task body writes after the runner's run word.

 @param text - one task body or command

 @returns the referenced task names in order

 @example
 ```ts
 taskReferencesIn('build && test:unit');
 ```
 */
function taskReferencesIn(text: string,): readonly string[] {
  const references: string[] = [];
  for (const marker of [TASK_RUNNER_MARKER,] as const) {
    let at = text.indexOf(marker,);
    while (at !== (-1)) {
      let end = at + marker.length;
      while (end < text.length) {
        const character = text.charAt(end,);
        if ((isWhitespace(character,)) || (character === '"') || (character === "'") || (character === '`')
          || (character === '\\') || (character === '}') || (character === ']') || (character === ')')) break;
        end += 1;
      }
      let reference = text.slice(at + marker.length, end,);
      if (reference.endsWith(',',)) reference = reference.slice(0, (-1),);
      if ((reference !== '') && (!reference.startsWith('-',))) references.push(reference,);
      at = text.indexOf(marker, end,);
    }
  }
  return references;
}

/**
 Splits a task reference into its package qualifier and task name.

 @param reference - task name or `//package/a/b:name` reference

 @returns package path when the reference carries one, and its task name

 @example
 ```ts
 referenceParts('//package/a/b:build:js'); // { packagePath: 'package/a/b', taskName: 'build:js' }
 ```
 */
function referenceParts(reference: string,): { readonly packagePath?: string; readonly taskName: string } {
  if (reference.startsWith('//',)) {
    const colon = reference.indexOf(':', 2,);
    if (colon !== (-1)) return { packagePath: reference.slice(2, colon,), taskName: reference.slice(colon + 1,), };
  }
  return { taskName: reference, };
}

/**
 Whether a task name is a build task.

 @param taskName - task name without a package qualifier

 @returns true when a colon-separated segment is `build`

 @example
 ```ts
 isBuildTaskName('build:js:node'); // true
 ```
 */
function isBuildTaskName(taskName: string,): boolean {
  return taskName.split(':',).includes(BUILD_SEGMENT,);
}

/**
 Direct child task names a fanout task would start.

 @param packageFacts - package holding the tasks

 @param parentName - fanout task name

 @returns sorted direct child task names

 @example
 ```ts
 directChildrenOf(packageFacts, 'lint'); // ['lint:oxlint', 'lint:types']
 ```
 */
function directChildrenOf(packageFacts: PackageFacts, parentName: string,): readonly string[] {
  const prefix = `${parentName}:`;
  return [...packageFacts.tasks.keys(),]
    .filter((name,) => name.startsWith(prefix,) && (name.slice(prefix.length,).split(':',).length === 1))
    .toSorted();
}

//endregion

//region Reading source files and artifact paths

/**
 Whether a path sits at or below a folder.

 @param path - path to test

 @param folder - folder that holds it

 @returns true when path equals folder or starts with it

 @example
 ```ts
 isUnder('a/b/c', 'a/b'); // true
 ```
 */
function isUnder(path: string, folder: string,): boolean {
  return (path === folder) || path.startsWith(`${folder}/`,);
}

/**
 Resolves a relative specifier against the file that writes it.

 @param file - repository-relative file path

 @param specifier - relative import specifier

 @returns repository-relative path the specifier names

 @example
 ```ts
 resolveRelativePath('package/a/b/src/x.ts', '../dist/y.mjs');
 ```
 */
function resolveRelativePath(file: string, specifier: string,): string {
  const segments = file.split('/',).slice(0, (-1),);
  for (const part of specifier.split('/',)) {
    if ((part === '') || (part === '.')) continue;
    if (part === '..') segments.pop();
    else segments.push(part,);
  }
  return segments.join('/',);
}

/**
 Whether a path is inside one package's built output.

 @param packagePath - package folder

 @param target - repository-relative path

 @param artifactDirectories - manifest shipping directories

 @returns true when target lies under the package's `dist/`, `bundle/` or a shipping directory

 @example
 ```ts
 isArtifactPath('package/a/b', 'package/a/b/dist/final/node/x.mjs', []);
 ```
 */
function isArtifactPath(
  packagePath: string,
  target: string,
  artifactDirectories: readonly string[],
): boolean {
  for (const folder of ARTIFACT_FOLDERS) {
    if ((target === `${packagePath}/${folder}`) || target.startsWith(`${packagePath}/${folder}/`,)) return true;
  }
  if (!target.startsWith(`${packagePath}/`,)) return false;
  const rest = target.slice(packagePath.length + 1,);
  return artifactDirectories.some((directory,) => isUnder(rest, directory,),);
}

/**
 The artifact family a built path belongs to, which decides the build task that writes it.

 @param packagePath - package folder

 @param target - repository-relative built path

 @returns family name such as `node`, `browser`, `client` or `other`

 @example
 ```ts
 artifactFamilyOf('package/a/b', 'package/a/b/dist/final/node/x.mjs'); // 'node'
 ```
 */
function artifactFamilyOf(packagePath: string, target: string,): string {
  const rest = target.slice(packagePath.length + 1,);
  if (rest.startsWith('dist/final/node/',)) return 'node';
  if (rest.startsWith('dist/final/neutral/',) || rest.startsWith('dist/final/browser/',)) return 'browser';
  if (rest.startsWith('dist/final/client/',) || rest.startsWith('dist/client/',)) return 'client';
  return 'other';
}

/**
 Whether a manifest target names source rather than built output.

 @param target - string target from `exports`, `main`, `module` or `bin`

 @returns true when target lies under `src/` or ends in a source suffix outside build folders

 @example
 ```ts
 isSourceTarget('./src/index.ts'); // true
 ```
 */
function isSourceTarget(target: string,): boolean {
  if (target === '') return true;
  const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
  if (cleaned.startsWith('src/',)) return true;
  for (const folder of ARTIFACT_FOLDERS) {
    if ((cleaned === folder) || cleaned.startsWith(`${folder}/`,)) return false;
  }
  return SOURCE_FILE_SUFFIXES.some((suffix,) => cleaned.endsWith(suffix,),);
}

/**
 Every string leaf an export-map value can resolve to.

 @param value - one export-map value

 @returns string targets in condition order

 @example
 ```ts
 exportLeafTargets({ default: './dist/index.mjs' }); // ['./dist/index.mjs']
 ```
 */
function exportLeafTargets(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) return value.flatMap(function targetsOf(entry,) {
    return exportLeafTargets(entry,);
  },);
  if ((value !== null) && ((typeof value) === 'object')) {
    return Object.values(value,).flatMap(function targetsOf(entry,) {
      return exportLeafTargets(entry,);
    },);
  }
  return [];
}

/**
 Manifest targets for one export subpath, including wildcard export keys.

 @param exportsField - manifest `exports` value

 @param subpath - export key such as `.` or `./worker`

 @returns every string target that subpath can resolve to

 @example
 ```ts
 exportTargetsFor('./dist/index.mjs', '.'); // ['./dist/index.mjs']
 ```
 */
function exportTargetsFor(exportsField: unknown, subpath: string,): readonly string[] {
  if ((exportsField === null) || (exportsField === undefined)) return [];
  if ((typeof exportsField) === 'string') return subpath === '.' ? [exportsField,] : [];
  if (Array.isArray(exportsField,)) {
    return subpath === '.' ? exportLeafTargets(exportsField,) : [];
  }
  if ((typeof exportsField) !== 'object') return [];
  const record = exportsField as Record<string, unknown>;
  const keys = Object.keys(record,);
  if (keys.every((key,) => !key.startsWith('.',))) {
    return subpath === '.' ? exportLeafTargets(record,) : [];
  }
  for (const [key, target,] of Object.entries(record,)) {
    if (key === subpath) return exportLeafTargets(target,);
  }
  for (const [key, target,] of Object.entries(record,)) {
    const star = key.indexOf('*',);
    if (star === (-1)) continue;
    const prefix = key.slice(0, star,);
    const suffix = key.slice(star + 1,);
    if ((!subpath.startsWith(prefix,)) || (!subpath.endsWith(suffix,))) continue;
    const captured = subpath.slice(prefix.length, subpath.length - suffix.length,);
    return exportLeafTargets(target,)
      .map((leaf,) => leaf.replace('*', captured,),)
      .filter((leaf,) => leaf !== '');
  }
  return [];
}

/**
 Shipping folders a package manifest names under build output.

 @param manifest - parsed `package.json`

 @returns package-relative folders that hold build products

 @example
 ```ts
 shippingDirectoriesOf({ exports: { '.': './dist/final/node/index.mjs' } });
 ```
 */
function shippingDirectoriesOf(manifest: Record<string, unknown>,): readonly string[] {
  const directories = new Set<string>();
  const targets: string[] = [];
  for (const value of [manifest.main, manifest.module, manifest.bin,]) {
    targets.push(...exportLeafTargets(value,),);
  }
  targets.push(...exportLeafTargets(manifest.exports,),);
  for (const target of targets) {
    const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
    if (!ARTIFACT_FOLDERS.some((folder,) => (cleaned === folder) || cleaned.startsWith(`${folder}/`,),)) continue;
    const slash = cleaned.lastIndexOf('/',);
    if (slash > 0) directories.add(cleaned.slice(0, slash,),);
  }
  return [...directories,];
}

/**
 A file the package has when a relative module specifier resolves to it.

 @param repositoryRelativePath - path derived from the specifier

 @returns repository-relative file path, or null when no file stands there

 @example
 ```ts
 localModuleOf('package/a/b/src/helper');
 ```
 */
function localModuleOf(repositoryRelativePath: string,): string | typeof NO_LOCAL_MODULE {
  const candidates = [
    repositoryRelativePath,
    `${repositoryRelativePath}.ts`,
    `${repositoryRelativePath}.mjs`,
    `${repositoryRelativePath}.js`,
    `${repositoryRelativePath}/index.ts`,
    `${repositoryRelativePath}/index.mjs`,
  ];
  for (const candidate of candidates) {
    const absolute = join(REPOSITORY_ROOT, candidate,);
    if (existsSync(absolute,) && statSync(absolute,).isFile()) return candidate;
  }
  return NO_LOCAL_MODULE;
}

/**
 Whether a string names a path to a file, ending in a suffix after its last slash.

 @param value - one string literal from source

 @returns true when the last path segment carries a dot-based suffix

 @example
 ```ts
 namesBuiltFilePath('../dist/final/node/index.mjs'); // true
 ```
 */
function namesBuiltFilePath(value: string,): boolean {
  const withoutQuery = value.split('?',)[0]?.split('#',)[0] ?? '';
  const lastSlash = withoutQuery.lastIndexOf('/',);
  const lastDot = withoutQuery.lastIndexOf('.',);
  return (lastDot > lastSlash) && (lastDot < (withoutQuery.length - 1));
}

/**
 The built files one string literal names, relative to its package.

 @param options - package, file and string to resolve

 @returns artifact paths and families the string names

 @example
 ```ts
 quotedArtifactPaths({ packagePath: 'package/a/b', file: 'package/a/b/src/x.ts', value: '../dist/x.mjs', artifactDirectories: [] });
 ```
 */
function quotedArtifactPaths(
  options: {
    readonly packagePath: string;
    readonly file: string;
    readonly value: string;
    readonly artifactDirectories: readonly string[];
  },
): readonly { readonly path: string; readonly family: string }[] {
  if (!namesBuiltFilePath(options.value,)) return [];
  const cleaned = options.value.split('?',)[0]?.split('#',)[0] ?? '';
  const target = ((cleaned.startsWith('./',)) || (cleaned.startsWith('../',)))
    ? resolveRelativePath(options.file, cleaned,)
    : cleaned.startsWith(`${options.packagePath}/`,)
      ? cleaned
      : ((cleaned.startsWith('dist/',)) || (cleaned.startsWith('bundle/',)))
        ? `${options.packagePath}/${cleaned}`
        : NO_QUOTED_TARGET;
  if ((target === NO_QUOTED_TARGET) || (!isArtifactPath(options.packagePath, target, options.artifactDirectories,))) return [];
  return [{ path: target, family: artifactFamilyOf(options.packagePath, target,), },];
}

/**
 A file's import specifiers and every string literal, read without a regex.

 @param text - contents of one source file

 @returns unique module specifiers and string values

 @example
 ```ts
 tokenizeSource("import { a } from '../dist/index.mjs'");
 ```
 */
function tokenizeSource(text: string,): { readonly specifiers: readonly string[]; readonly strings: readonly string[] } {
  const specifiers = new Set<string>();
  const strings = new Set<string>();
  const state = { index: 0, lastKeyword: '', afterDot: false, };
  while (state.index < text.length) {
    const character = text[state.index] ?? '';
    if (isWhitespace(character,)) {
      state.index += 1;
      continue;
    }
    if ((character === '/') && (text[state.index + 1] === '/')) {
      while ((state.index < text.length) && (text[state.index] !== '\n')) state.index += 1;
      continue;
    }
    if ((character === '/') && (text[state.index + 1] === '*')) {
      const close = text.indexOf('*/', state.index + 2,);
      state.index = close === (-1) ? text.length : close + 2;
      continue;
    }
    if ((character === '"') || (character === "'")) {
      const quote = character;
      state.index += 1;
      let value = '';
      while ((state.index < text.length) && (text[state.index] !== quote)) {
        if ((text[state.index] === '\\') && ((state.index + 1) < text.length)) {
          value += text[state.index + 1] ?? '';
          state.index += 2;
          continue;
        }
        if (text[state.index] === '\n') break;
        value += text[state.index] ?? '';
        state.index += 1;
      }
      state.index += 1;
      strings.add(value,);
      if ((state.lastKeyword !== '') && (!state.afterDot)) specifiers.add(value,);
      state.lastKeyword = '';
      state.afterDot = false;
      continue;
    }
    if (character === '`') {
      state.index += 1;
      let value = '';
      let interpolates = false;
      while ((state.index < text.length) && (text[state.index] !== '`')) {
        if ((text[state.index] === '\\') && ((state.index + 1) < text.length)) {
          value += text[state.index + 1] ?? '';
          state.index += 2;
          continue;
        }
        if ((text[state.index] === '$') && (text[state.index + 1] === '{')) {
          interpolates = true;
          state.index += 2;
          continue;
        }
        value += text[state.index] ?? '';
        state.index += 1;
      }
      state.index += 1;
      strings.add(value,);
      if ((state.lastKeyword !== '') && (!state.afterDot) && (!interpolates)) specifiers.add(value,);
      state.lastKeyword = '';
      state.afterDot = false;
      continue;
    }
    if (isIdentifierPart(character,)) {
      let word = '';
      while ((state.index < text.length) && isIdentifierPart(text[state.index] ?? '',)) {
        word += text[state.index] ?? '';
        state.index += 1;
      }
      state.lastKeyword = ((!state.afterDot) && ((word === 'import') || (word === 'from') || (word === 'require'))) ? word : '';
      state.afterDot = false;
      continue;
    }
    if (character === '.') {
      state.afterDot = true;
      state.lastKeyword = '';
      state.index += 1;
      continue;
    }
    if (character === '(') {
      state.index += 1;
      state.afterDot = false;
      continue;
    }
    state.lastKeyword = '';
    state.afterDot = false;
    state.index += 1;
  }
  return { specifiers: [...specifiers,], strings: [...strings,], };
}

/**
 Whether a string is a path character the file token scanner accepts.

 @param character - one character of task body text

 @returns true for a letter, digit or path punctuation

 @example
 ```ts
 isPathCharacter('/'); // true
 ```
 */
function isPathCharacter(character: string,): boolean {
  return isIdentifierPart(character,)
    || (character === '/')
    || (character === '.')
    || (character === '-')
    || (character === '@');
}

/**
 File paths and unit-test glob a task body names.

 @param packagePath - package folder the task belongs to

 @param text - task body or command

 @returns existing package files named and whether it discovers unit tests

 @example
 ```ts
 filePathsInText('package/a/b', 'node src/x.unit.test.ts');
 ```
 */
function filePathsInText(
  packagePath: string,
  text: string,
): { readonly files: readonly string[]; readonly runsUnitTests: boolean } {
  const files = new Set<string>();
  const state = { index: 0, };
  while (state.index < text.length) {
    if (!isPathCharacter(text[state.index] ?? '',)) {
      state.index += 1;
      continue;
    }
    let end = state.index;
    while ((end < text.length) && isPathCharacter(text[end] ?? '',)) end += 1;
    const token = text.slice(state.index, end,);
    if (PATH_FILE_SUFFIXES.some((suffix,) => token.endsWith(suffix,),)) {
      const cleaned = token.startsWith('/',) ? token.slice(1,) : token;
      const stripped = cleaned.startsWith('./',) ? cleaned.slice(2,) : cleaned;
      for (const candidate of [stripped, `${packagePath}/${stripped}`,]) {
        const absolute = join(REPOSITORY_ROOT, candidate,);
        if (candidate.startsWith(`${packagePath}/`,) && existsSync(absolute,) && statSync(absolute,).isFile()) {
          files.add(candidate,);
          break;
        }
      }
    }
    state.index = end;
  }
  return {
    files: [...files,],
    runsUnitTests: text.includes(UNIT_TEST_GLOB,),
  };
}

/**
 Built file paths a task body names, such as a spawned launcher or a checked bundle.

 @param packagePath - package folder the task belongs to

 @param text - task body or command

 @returns repository-relative built paths inside the package

 @example
 ```ts
 builtPathsInText('package/a/b', "readFile('dist/final/node/index.mjs')");
 ```
 */
function builtPathsInText(packagePath: string, text: string,): readonly string[] {
  const paths = new Set<string>();
  const state = { search: 0, };
  while (state.search < text.length) {
    const distAt = text.indexOf('dist/', state.search,);
    const bundleAt = text.indexOf('bundle/', state.search,);
    const starts = [distAt, bundleAt,].filter((value,) => value !== (-1));
    if (starts.length === 0) break;
    const found = Math.min(...starts,);
    let left = found;
    while ((left > 0) && isPathCharacter(text[left - 1] ?? '',)) left -= 1;
    let right = found;
    while ((right < text.length) && isPathCharacter(text[right] ?? '',)) right += 1;
    const token = text.slice(left, right,);
    const cleaned = token.startsWith('./',) ? token.slice(2,) : token;
    const lastSlash = cleaned.lastIndexOf('/',);
    const lastSegment = cleaned.slice(lastSlash + 1,);
    const lastDot = lastSegment.lastIndexOf('.',);
    const builtCodeFile = PATH_FILE_SUFFIXES.some((suffix,) => lastSegment.endsWith(suffix,),);
    const extensionlessExecutable = (lastDot === (-1)) && ((text[left - 1] === '.') || (text[left] === '.'));
    const ownPath = cleaned.startsWith('dist/',) || cleaned.startsWith('bundle/',)
      || cleaned.startsWith(`${packagePath}/`);
    const candidate = cleaned.startsWith('dist/',) || cleaned.startsWith('bundle/',)
      ? `${packagePath}/${cleaned}`
      : cleaned;
    if (ownPath && (builtCodeFile || extensionlessExecutable)
      && isArtifactPath(packagePath, candidate, [],)) {
      paths.add(candidate,);
    }
    state.search = right > found ? right : found + 1;
  }
  return [...paths,];
}

/**
 Scans one package's files for links to its own built output.

 @param packageFacts - package facts being built

 @param manifest - parsed package manifest

 @returns the package facts with scanned files and transitive families

 @example
 ```ts
 await scanPackageFiles(packageFacts, manifest);
 ```
 */
async function scanPackageFiles(
  packageFacts: PackageFacts,
  manifest: Record<string, unknown>,
): Promise<PackageFacts> {
  const files = new Map<string, FileFacts>();
  const relativeFiles = await Array.fromAsync(glob(SOURCE_FILE_GLOB, {
    cwd: join(REPOSITORY_ROOT, packageFacts.path,),
    exclude: [...SOURCE_SKIP_FOLDERS,],
  },),);
  await Promise.all(relativeFiles.map(async function readAndScan(relativeFile,) {
    const file = `${packageFacts.path}/${relativeFile}`;
    const text = await readFile(join(REPOSITORY_ROOT, file,), 'utf8',);
    const importedFamilies = new Set<string>();
    const touchedFamilies = new Set<string>();
    const localImports = new Set<string>();
    const tokenized = tokenizeSource(text,);
    for (const specifier of tokenized.specifiers) {
      if (specifier.startsWith('./',) || specifier.startsWith('../',)) {
        const resolved = resolveRelativePath(file, specifier,);
        if (isArtifactPath(packageFacts.path, resolved, packageFacts.artifactDirectories,)) {
          importedFamilies.add(artifactFamilyOf(packageFacts.path, resolved,),);
          touchedFamilies.add(artifactFamilyOf(packageFacts.path, resolved,),);
        }
        else {
          const local = localModuleOf(resolved,);
          if ((local !== NO_LOCAL_MODULE) && local.startsWith(`${packageFacts.path}/`,)) localImports.add(local,);
        }
        continue;
      }
      if ((packageFacts.manifestName !== '')
        && ((specifier === packageFacts.manifestName) || specifier.startsWith(`${packageFacts.manifestName}/`,))) {
        const subpath = specifier === packageFacts.manifestName
          ? '.'
          : `.${specifier.slice(packageFacts.manifestName.length,)}`;
        const isSourceSubpath = (subpath === './ts') || subpath.startsWith('./ts/',);
        const targets = isSourceSubpath
          ? [`./src/${specifier.slice(packageFacts.manifestName.length + 4,) || 'index'}`,]
          : exportTargetsFor(manifest.exports, subpath,);
        const fallback = (subpath === '.') && ((typeof manifest.main) === 'string') ? [manifest.main,] : [];
        const resolvedTargets = targets.length > 0 ? targets : fallback;
        for (const target of resolvedTargets) {
          if (!isSourceTarget(target,)) {
            const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
            const artifactPath = `${packageFacts.path}/${cleaned}`;
            importedFamilies.add(artifactFamilyOf(packageFacts.path, artifactPath,),);
            touchedFamilies.add(artifactFamilyOf(packageFacts.path, artifactPath,),);
          }
          else if (target !== '') {
            const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
            const local = localModuleOf(`${packageFacts.path}/${cleaned}`,);
            if ((local !== NO_LOCAL_MODULE) && local.startsWith(`${packageFacts.path}/`,)) localImports.add(local,);
          }
        }
      }
    }
    for (const value of tokenized.strings) {
      for (const found of quotedArtifactPaths({
        packagePath: packageFacts.path,
        file,
        value,
        artifactDirectories: packageFacts.artifactDirectories,
      },)) {
        touchedFamilies.add(found.family,);
      }
    }
    files.set(file, { importedFamilies, touchedFamilies, localImports, },);
  },),);
  const reverseImports = new Map<string, string[]>();
  const reverseTouches = new Map<string, string[]>();
  for (const [file, facts,] of files) {
    for (const local of facts.localImports) {
      if (!files.has(local,)) continue;
      const importers = reverseImports.get(local,) ?? [];
      importers.push(file,);
      reverseImports.set(local, importers,);
      const touchers = reverseTouches.get(local,) ?? [];
      touchers.push(file,);
      reverseTouches.set(local, touchers,);
    }
  }
  const propagate = (
    field: 'importedFamilies' | 'touchedFamilies',
    reverse: ReadonlyMap<string, readonly string[]>,
  ) => {
    const queue: string[] = [];
    for (const [file, facts,] of files) {
      if (facts[field].size > 0) queue.push(file,);
    }
    while (queue.length > 0) {
      const current = queue.pop();
      if (current === undefined) break;
      const currentFacts = files.get(current,);
      if (currentFacts === undefined) continue;
      for (const importer of reverse.get(current,) ?? []) {
        const importerFacts = files.get(importer,);
        if (importerFacts === undefined) continue;
        let changed = false;
        for (const family of currentFacts[field]) {
          if (!importerFacts[field].has(family,)) {
            importerFacts[field].add(family,);
            changed = true;
          }
        }
        if (changed) queue.push(importer,);
      }
    }
  };
  propagate('importedFamilies', reverseImports,);
  propagate('touchedFamilies', reverseTouches,);
  const importedFamilies = new Set<string>();
  const touchedFamilies = new Set<string>();
  for (const facts of files.values()) {
    for (const family of facts.importedFamilies) importedFamilies.add(family,);
    for (const family of facts.touchedFamilies) touchedFamilies.add(family,);
  }
  return { ...packageFacts, files, importedFamilies, touchedFamilies, };
}

//endregion

//region Deciding which tasks read built output and build it first

/**
 Whether a task name declares a build that writes an artifact family.

 @param taskName - build task name without package qualifier

 @param family - artifact family such as `node`, `browser`, `client` or `other`

 @returns true when that task writes the family

 @example
 ```ts
 buildTaskCovers('build:js:node', 'node'); // true
 ```
 */
function buildTaskCovers(taskName: string, family: string,): boolean {
  if (taskName === 'build') return true;
  if (taskName === 'build:js') return (family === 'node') || (family === 'browser') || (family === 'client');
  if (family === 'node') return taskName === 'build:js:node';
  if (family === 'browser') return taskName === 'build:js:browser';
  if (family === 'client') return taskName === 'build:js:client';
  return false;
}

/**
 Every artifact family a list of dependencies builds.

 @param packageFacts - package whose tasks the dependencies name

 @param depends - dependency task names

 @returns artifact families the dependencies cover

 @example
 ```ts
 coveredFamilies(packageFacts, ['build']);
 ```
 */
function coveredFamilies(packageFacts: PackageFacts, depends: readonly string[],): ReadonlySet<string> {
  const families = new Set<string>();
  for (const dependency of depends) {
    const parts = referenceParts(dependency,);
    if ((parts.packagePath !== undefined) && (parts.packagePath !== packageFacts.path)) continue;
    if (!packageFacts.tasks.has(parts.taskName,)) continue;
    for (const family of ['node', 'browser', 'client', 'other',]) {
      if (buildTaskCovers(parts.taskName, family,)) families.add(family,);
    }
  }
  return families;
}

/**
 Whether a covered family set contains every required family.

 @param covered - families a task's build steps cover

 @param required - families the task reads

 @returns true when every required family is covered

 @example
 ```ts
 coversEvery(coveredFamilies(packageFacts, ['build']), new Set(['node']));
 ```
 */
function coversEvery(covered: ReadonlySet<string>, required: ReadonlySet<string>,): boolean {
  for (const family of required) {
    if (!covered.has(family,)) return false;
  }
  return true;
}

/**
 Every reason and artifact family one task reads.

 @param packageFacts - package holding the task

 @param taskName - task to inspect

 @param templates - root templates by name

 @param stack - task names already being inspected, to stop a cycle

 @returns whether it reads built output, its families and the reasons

 @example
 ```ts
 taskReads(packageFacts, 'test:unit', templates);
 ```
 */
function taskReads(
  packageFacts: PackageFacts,
  taskName: string,
  templates: ReadonlyMap<string, ParsedTask>,
  stack: readonly string[] = [],
): TaskReads {
  if (stack.includes(taskName,) || isBuildTaskName(taskName,)) {
    return { reads: false, families: new Set(), reasons: [], };
  }
  const task = resolveTask(packageFacts, taskName, templates,);
  if (task === NO_TASK) return { reads: false, families: new Set(), reasons: [], };
  const families = new Set<string>();
  const reasons: string[] = [];
  const paths = filePathsInText(packageFacts.path, task.runText,);
  if (paths.runsUnitTests) {
    const readers = [...packageFacts.files.entries(),]
      .filter(([file, facts,]) => file.endsWith(UNIT_TEST_SUFFIX,) && (facts.touchedFamilies.size > 0));
    if (readers.length > 0) {
      reasons.push(`runs unit test files that read built output (${String(readers.length,)} files)`,);
      for (const [, facts,] of readers) {
        for (const family of facts.touchedFamilies) families.add(family,);
      }
    }
  }
  for (const file of paths.files) {
    const facts = packageFacts.files.get(file,);
    if ((facts === undefined) || (facts.touchedFamilies.size === 0)) continue;
    reasons.push(`runs ${file}, which reads built output`,);
    for (const family of facts.touchedFamilies) families.add(family,);
  }
  for (const builtPath of builtPathsInText(packageFacts.path, task.runText,)) {
    reasons.push(`names built path ${builtPath}`,);
    families.add(artifactFamilyOf(packageFacts.path, builtPath,),);
  }
  for (const reference of taskReferencesIn(task.runText,)) {
    const parts = referenceParts(reference,);
    if ((parts.packagePath !== undefined) && (parts.packagePath !== packageFacts.path)) continue;
    if ((parts.taskName === TYPE_CHECK_TASK)
      || (parts.taskName === LINT_OXLINT_TASK)
      || (parts.taskName === FORMAT_OXLINT_TASK)) {
      if (packageFacts.importedFamilies.size > 0) {
        reasons.push(`runs ${parts.taskName}, which reads built declarations`,);
        for (const family of packageFacts.importedFamilies) families.add(family,);
      }
      continue;
    }
    const child = taskReads(packageFacts, parts.taskName, templates, [...stack, taskName,],);
    if (!child.reads) continue;
    reasons.push(`runs ${parts.taskName}, which reads built output`,);
    for (const family of child.families) families.add(family,);
  }
  if (task.fanout) {
    for (const childName of directChildrenOf(packageFacts, taskName,)) {
      if (isBuildTaskName(childName,)) continue;
      const child = taskReads(packageFacts, childName, templates, [...stack, taskName,],);
      if (!child.reads) continue;
      reasons.push(`fanout child ${childName} reads built output`,);
      for (const family of child.families) families.add(family,);
    }
  }
  return {
    reads: reasons.length > 0,
    families,
    reasons: [...new Set(reasons,),],
  };
}

/**
 Whether a run's build commands cover every required family before its first reader command.

 @param packageFacts - package holding the task

 @param task - resolved task whose run is checked

 @param required - artifact families the task reads

 @param templates - root templates by name

 @returns true when every required family is built before the task reads

 @example
 ```ts
 runBuildsBeforeReads(packageFacts, task, new Set(['node']), templates);
 ```
 */
function runBuildsBeforeReads(
  packageFacts: PackageFacts,
  task: ResolvedTask,
  required: ReadonlySet<string>,
  templates: ReadonlyMap<string, ParsedTask>,
): boolean {
  if (task.commands.length === 0) return false;
  if ((task.commands.length === 1) && task.script) {
    const text = task.commands[0] ?? '';
    const buildMarkers = [`${TASK_RUNNER_RUN} build`, "['run', 'build']", '["run", "build"]', "'run', 'build'", '"run", "build"',];
    const buildPositions = buildMarkers
      .map((marker,) => text.indexOf(marker,))
      .filter((at,) => at !== (-1));
    if (buildPositions.length === 0) return false;
    const earliestBuild = Math.min(...buildPositions,);
    const builtPaths = builtPathsInText(packageFacts.path, text,);
    if (builtPaths.length > 0) {
      const firstAt = text.indexOf(builtPaths[0] ?? '',);
      if ((firstAt !== (-1)) && (firstAt < earliestBuild)) return false;
    }
    return coversEvery(coveredFamilies(packageFacts, ['build',],), required,);
  }
  const builtFamilies = new Set<string>();
  for (const command of task.commands) {
    const references = taskReferencesIn(command,);
    const commandBuilds: string[] = [];
    for (const reference of references) {
      const parts = referenceParts(reference,);
      if ((parts.packagePath !== undefined) && (parts.packagePath !== packageFacts.path)) continue;
      if (isBuildTaskName(parts.taskName,) && packageFacts.tasks.has(parts.taskName,)) {
        commandBuilds.push(parts.taskName,);
      }
    }
    if (commandBuilds.length > 0) {
      for (const buildName of commandBuilds) {
        for (const family of ['node', 'browser', 'client', 'other',]) {
          if (buildTaskCovers(buildName, family,)) builtFamilies.add(family,);
        }
      }
      continue;
    }
    const readFamilies = new Set<string>();
    for (const reference of references) {
      const parts = referenceParts(reference,);
      if ((parts.packagePath !== undefined) && (parts.packagePath !== packageFacts.path)) continue;
      if ((parts.taskName === TYPE_CHECK_TASK)
        || (parts.taskName === LINT_OXLINT_TASK)
        || (parts.taskName === FORMAT_OXLINT_TASK)) {
        if (packageFacts.importedFamilies.size > 0) {
          for (const family of packageFacts.importedFamilies) readFamilies.add(family,);
        }
        continue;
      }
      const child = taskReads(packageFacts, parts.taskName, templates, [task.name,],);
      for (const family of child.families) readFamilies.add(family,);
    }
    const fileScan = filePathsInText(packageFacts.path, command,);
    if (fileScan.runsUnitTests) {
      for (const [file, facts,] of packageFacts.files) {
        if (file.endsWith(UNIT_TEST_SUFFIX,)) {
          for (const family of facts.touchedFamilies) readFamilies.add(family,);
        }
      }
    }
    for (const file of fileScan.files) {
      for (const family of packageFacts.files.get(file,)?.touchedFamilies ?? []) readFamilies.add(family,);
    }
    for (const builtPath of builtPathsInText(packageFacts.path, command,)) {
      readFamilies.add(artifactFamilyOf(packageFacts.path, builtPath,),);
    }
    if ((readFamilies.size > 0) && (!coversEvery(builtFamilies, readFamilies,))) return false;
  }
  return coversEvery(builtFamilies, required,);
}

/**
 Whether a task builds every family it reads, through its dependencies or its run.

 @param packageFacts - package holding the task

 @param task - resolved task under check

 @param required - artifact families the task reads

 @param templates - root templates by name

 @returns true when the task builds first

 @example
 ```ts
 taskBuildsFirst(packageFacts, task, new Set(['node']), templates);
 ```
 */
function taskBuildsFirst(
  packageFacts: PackageFacts,
  task: ResolvedTask,
  required: ReadonlySet<string>,
  templates: ReadonlyMap<string, ParsedTask>,
): boolean {
  if (coversEvery(coveredFamilies(packageFacts, task.depends,), required,)) return true;
  return runBuildsBeforeReads(packageFacts, task, required, templates,);
}

/**
 The build task a failure line tells the author to add for a family set.

 @param packageFacts - package holding the task

 @param families - artifact families the task reads

 @returns a build task name the package declares

 @example
 ```ts
 suggestedBuildTask(packageFacts, new Set(['node'])); // 'build:js:node'
 ```
 */
function suggestedBuildTask(packageFacts: PackageFacts, families: ReadonlySet<string>,): string {
  const direct: string[] = [];
  for (const family of families) {
    if ((family === 'node') && packageFacts.tasks.has('build:js:node',)) direct.push('build:js:node',);
    else if ((family === 'browser') && packageFacts.tasks.has('build:js:browser',)) direct.push('build:js:browser',);
    else if ((family === 'client') && packageFacts.tasks.has('build:js:client',)) direct.push('build:js:client',);
    else return 'build';
  }
  const unique = [...new Set(direct,),];
  if ((unique.length === 1) && coversEvery(coveredFamilies(packageFacts, unique,), families,)) {
    return unique[0] ?? 'build';
  }
  return 'build';
}

/**
 Whether a script text carries a build invocation.

 @param text - task body or script

 @returns true when the text runs a build task

 @example
 ```ts
 scriptHasBuild("execFileSync('mise', ['run', 'build'])");
 ```
 */
function scriptHasBuild(text: string,): boolean {
  if (taskReferencesIn(text,).some((reference,) => isBuildTaskName(referenceParts(reference,).taskName,),)) return true;
  for (const marker of ["'run', 'build'", '"run", "build"', "'run','build'", '"run","build"', "['run', 'build']", '["run", "build"]',]) {
    if (text.includes(marker,)) return true;
  }
  return false;
}

//endregion

//region The repository scan and the one check

/**
 Whether a build task exists in a package's task map.

 @param packageFacts - package to inspect

 @returns true when it declares a `build` or `build:*` task

 @example
 ```ts
 declaresBuildTask(packageFacts); // true
 ```
 */
function declaresBuildTask(packageFacts: PackageFacts,): boolean {
  return [...packageFacts.tasks.keys(),].some((name,) => isBuildTaskName(name,),);
}

/**
 Reads one package manifest, or an empty object when the package has none.

 @param manifestPath - absolute path of the manifest

 @returns the parsed manifest fields

 @example
 ```ts
 await manifestAt(join(REPOSITORY_ROOT, 'package/a/b/package.json'));
 ```
 */
async function manifestAt(manifestPath: string,): Promise<Record<string, unknown>> {
  if (!existsSync(manifestPath,)) return {};
  const loaded: unknown = JSON.parse(await readFile(manifestPath, 'utf8',),);
  if ((typeof loaded) !== 'object') return {};
  if (loaded === null) return {};
  if (Array.isArray(loaded,)) return {};
  return loaded as Record<string, unknown>;
}

/**
 Reads every package task file and root template, then scans each package's files.

 @returns every active package's facts, sorted by path

 @example
 ```ts
 const packages = await scanPackages();
 ```
 */
async function scanPackages(): Promise<readonly PackageFacts[]> {
  const globbed = await Array.fromAsync(glob(PACKAGE_TASK_FILE_GLOB, { cwd: REPOSITORY_ROOT, },),);
  const packagePaths = globbed.map((file,) => file.slice(0, (-TASK_FILE_SUFFIX.length),),).toSorted();
  return Promise.all(packagePaths.map(async function scanOne(packagePath,) {
    const taskText = await readFile(join(REPOSITORY_ROOT, packagePath, 'mise.toml',), 'utf8',);
    const parsed = parseTaskFile(taskText,);
    const tasks = new Map(parsed.tasks.map((task,) => [task.name, task,],),);
    const manifestPath = join(REPOSITORY_ROOT, packagePath, 'package.json',);
    const manifest = await manifestAt(manifestPath,);
    const base: PackageFacts = {
      path: packagePath,
      tasks,
      manifestName: (typeof manifest.name) === 'string' ? manifest.name : '',
      manifestExports: manifest.exports,
      manifestMain: (typeof manifest.main) === 'string' ? manifest.main : '',
      artifactDirectories: shippingDirectoriesOf(manifest,),
      files: new Map(),
      importedFamilies: new Set(),
      touchedFamilies: new Set(),
    };
    return scanPackageFiles(base, manifest,);
  },),);
}

/**
 Builds the failure line naming the package, its task and what to write.

 @param packagePath - offending package folder

 @param taskName - offending task name

 @param reason - why the task reads built output

 @param write - what the author should write

 @returns one plain failure line

 @example
 ```ts
 offenderLine('package/a/b', 'test:unit', 'runs its unit tests', 'depends = ["build"]');
 ```
 */
function offenderLine(packagePath: string, taskName: string, reason: string, write: string,): string {
  return `${packagePath}: task ${taskName} reads built output (${reason}) and does not build it first; write ${write}`;
}

/**
 Whether a lint task runs its two readers one after the other after any leading build step.

 @param lintTask - resolved lint task

 @returns true when its commands are sequential and in the expected order

 @example
 ```ts
 lintRunsSequentially(lintTask);
 ```
 */
function lintRunsSequentially(lintTask: ResolvedTask,): boolean {
  const { commands, fanout, } = lintTask;
  if (fanout) return false;
  const firstReader = commands.findIndex((command,) => {
    const references = taskReferencesIn(command,);
    return !references.some((reference,) => isBuildTaskName(referenceParts(reference,).taskName,),);
  },);
  const offset = firstReader === (-1) ? commands.length : firstReader;
  return ((offset + 2) === commands.length)
    && (commands[offset] === `${TASK_RUNNER_RUN} lint:types`)
    && (commands[offset + 1] === `${TASK_RUNNER_RUN} lint:oxlint`);
}

const rootText = await readFile(ROOT_TASK_FILE, 'utf8',);
const templates = new Map<string, ParsedTask>();
for (const task of parseTaskFile(rootText,).templates) templates.set(task.name, task,);
const packages = await scanPackages();
const guardedPackageSet = new Set<string>(GUARDED_PACKAGES,);
const packagePathSet = new Set(packages.map((entry,) => entry.path,),);
const missingGuardedPackages = GUARDED_PACKAGES.filter((path,) => !packagePathSet.has(path,),);
const offenders: Offender[] = [];
const skipped: SkippedPackage[] = [];
const readerPackagePaths = new Set<string>();

for (const packageFacts of packages) {
  if (!declaresBuildTask(packageFacts,)) {
    skipped.push({ packagePath: packageFacts.path, reason: 'declares no build task in its mise.toml', },);
    continue;
  }
  const status = {
    reads: (packageFacts.importedFamilies.size > 0) || (packageFacts.touchedFamilies.size > 0),
  };
  if (status.reads) readerPackagePaths.add(packageFacts.path,);

  if ((packageFacts.importedFamilies.size > 0) && packageFacts.tasks.has(TYPE_CHECK_TASK,)) {
    const typeCheck = resolveTask(packageFacts, TYPE_CHECK_TASK, templates,);
    if (typeCheck !== NO_TASK) {
      const hasBuildDepends = typeCheck.depends.some((dependency,) => {
        const parts = referenceParts(dependency,);
        return ((parts.packagePath === undefined) || (parts.packagePath === packageFacts.path))
          && isBuildTaskName(parts.taskName,);
      },);
      if (hasBuildDepends || scriptHasBuild(typeCheck.runText,)) {
        offenders.push({
          packagePath: packageFacts.path,
          taskName: TYPE_CHECK_TASK,
          line: offenderLine(packageFacts.path, TYPE_CHECK_TASK, 'type check', 'no build on it, and buildAndLint:types as the caller that needs a fresh build',),
        },);
      }
      const combinedName = COMBINED_TYPE_CHECK_TASK;
      const combined = resolveTask(packageFacts, combinedName, templates,);
      if (combined === NO_TASK) {
        offenders.push({
          packagePath: packageFacts.path,
          taskName: combinedName,
          line: offenderLine(packageFacts.path, combinedName, 'missing combined reader', `run = ["${TASK_RUNNER_RUN} build", "${TASK_RUNNER_RUN} lint:types"]`,),
        },);
      }
      else {
        let builtBefore = combined.depends.some((dependency,) => {
          const parts = referenceParts(dependency,);
          return ((parts.packagePath === undefined) || (parts.packagePath === packageFacts.path))
            && isBuildTaskName(parts.taskName,);
        },);
        let sawTypeCheck = false;
        let badOrder = false;
        for (const command of combined.commands) {
          const references = taskReferencesIn(command,);
          if (references.some((reference,) => isBuildTaskName(referenceParts(reference,).taskName,),)) {
            builtBefore = true;
            continue;
          }
          if (references.some((reference,) => referenceParts(reference,).taskName === TYPE_CHECK_TASK,)) {
            sawTypeCheck = true;
            if (!builtBefore) badOrder = true;
          }
        }
        if (badOrder || (!builtBefore) || ((combined.commands.length > 0) && (!sawTypeCheck))) {
          offenders.push({
            packagePath: packageFacts.path,
            taskName: combinedName,
            line: offenderLine(packageFacts.path, combinedName, 'type check reads built declarations', `run = ["${TASK_RUNNER_RUN} build", "${TASK_RUNNER_RUN} lint:types"]`,),
          },);
        }
      }
    }
  }

  if (packageFacts.importedFamilies.size > 0) {
    for (const lintTaskName of [LINT_OXLINT_TASK, FORMAT_OXLINT_TASK,] as const) {
      const task = resolveTask(packageFacts, lintTaskName, templates,);
      if (task === NO_TASK) continue;
      if (taskBuildsFirst(packageFacts, task, packageFacts.importedFamilies, templates,)) continue;
      const suggestion = suggestedBuildTask(packageFacts, packageFacts.importedFamilies,);
      offenders.push({
        packagePath: packageFacts.path,
        taskName: lintTaskName,
        line: offenderLine(packageFacts.path, lintTaskName, 'resolves its imports', `depends = ["${suggestion}"]`,),
      },);
    }
    const lintTask = resolveTask(packageFacts, LINT_TASK, templates,);
    if ((lintTask !== NO_TASK) && (!lintRunsSequentially(lintTask,))) {
      offenders.push({
        packagePath: packageFacts.path,
        taskName: LINT_TASK,
        line: offenderLine(packageFacts.path, LINT_TASK, 'its two readers run concurrently or out of order', `run = ["${TASK_RUNNER_RUN} lint:types", "${TASK_RUNNER_RUN} lint:oxlint"]`,),
      },);
    }
  }

  for (const taskName of packageFacts.tasks.keys()) {
    if ((taskName === TYPE_CHECK_TASK) || (taskName === LINT_OXLINT_TASK) || (taskName === FORMAT_OXLINT_TASK)
      || (taskName === LINT_TASK) || (taskName === COMBINED_TYPE_CHECK_TASK) || isBuildTaskName(taskName,)) continue;
    const reads = taskReads(packageFacts, taskName, templates,);
    if (!reads.reads) continue;
    status.reads = true;
    readerPackagePaths.add(packageFacts.path,);
    const task = resolveTask(packageFacts, taskName, templates,);
    if (task === NO_TASK) continue;
    if (taskBuildsFirst(packageFacts, task, reads.families, templates,)) continue;
    const suggestion = suggestedBuildTask(packageFacts, reads.families,);
    offenders.push({
      packagePath: packageFacts.path,
      taskName,
      line: offenderLine(packageFacts.path, taskName, reads.reasons[0] ?? 'reads built output', `depends = ["${suggestion}"]`,),
    },);
  }

  if (!status.reads) {
    skipped.push({ packagePath: packageFacts.path, reason: 'no source file or task reads its own built output', },);
  }
}

const guardedOffenders = offenders.filter((offender,) => guardedPackageSet.has(offender.packagePath,),);
const otherOffenderCount = offenders.length - guardedOffenders.length;
const offenderLines = guardedOffenders.map((offender,) => offender.line,);
const sourceReadingReason = skipped.find((entry,) => entry.packagePath === SOURCE_READING_PACKAGE,);
const hasBuildWithoutReader = skipped.filter((entry,) => entry.reason.startsWith('no source file',),).length;

await describe({
  name: 'package tasks that read the built copy',
  children: [
    it({
      name: 'finds the task files and the model reader packages, so the scan is not vacuous',
      fn: async () => {
        expect(packages.length,).toBeGreaterThan(0,);
        expect(readerPackagePaths.has(MODEL_READER_PACKAGE,),).toBe(true,);
        expect(readerPackagePaths.has(RENAMED_TEST_TASK_PACKAGE,),).toBe(true,);
        expect(hasBuildWithoutReader,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'names only packages that still exist in the guard list, so a removed package cannot leave the check',
      fn: async () => {
        expect(GUARDED_PACKAGES.length,).toBeGreaterThan(0,);
        expect(missingGuardedPackages,).toEqual([],);
      },
    },),
    it({
      name: `leaves ${SOURCE_READING_PACKAGE} out for the reason its own files give`,
      fn: async () => {
        expect(sourceReadingReason,).toBeDefined();
        expect(sourceReadingReason?.reason,).toBe('no source file or task reads its own built output',);
      },
    },),
    it({
      name: 'gives every skipped package a reason read from its files, never a name in this test',
      fn: async () => {
        expect(skipped.length,).toBeGreaterThan(0,);
        expect(skipped.every((entry,) => entry.reason !== '',),).toBe(true,);
      },
    },),
    it({
      name: 'reports how many tasks outside the guard list read built files without building first, under the owner hold',
      fn: async () => {
        console.log(
          `${String(otherOffenderCount,)} task entries outside the 23 guarded packages read built files without building first; building first in every package holds until Pants ("Hold until Pants (Recommended)", doc/handover/questions-for-the-owner.md, 2026-11-10).`,
        );
      },
    },),
    it({
      name: 'every guarded task that reads built output builds it first, and names the package, task and what to write when it does not',
      fn: async () => {
        if (offenderLines.length > 0) throw new Error(offenderLines.join('\n',),);
        expect(offenderLines,).toEqual([],);
      },
    },),
  ],
},);

//endregion
