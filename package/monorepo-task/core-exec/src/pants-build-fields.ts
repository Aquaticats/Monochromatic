/**
 Target naming and simple task fields for the Pants BUILD-file generator.

 @module
 */

import { posix, } from 'node:path';

import {
  expandVariables,
  isTomlTable,
} from './pants-build-template.ts';
import {
  DEFAULT_TASK_TIMEOUT_SECONDS,
  type TomlTable,
} from './pants-build-types.ts';

//region Names and simple fields

/**
 Convert a mise task name to its Pants target name.

 @param name - mise task name

 @returns name with every colon changed to a dot

 @example
 ```ts
 pantsTargetName('build:js:node'); // 'build.js.node'
 ```
 */
export function pantsTargetName(name: string,): string {
  return name.split(':',)
    .join('.',);
}

/**
 Direct child task names of a fanout task.

 @param name - fanout task name

 @param names - every sibling task name

 @returns child names exactly one colon deeper, in input order

 @example
 ```ts
 directChildrenOf({ name: 'build', names: ['build', 'build:js', 'build:js:node'] }); // ['build:js']
 ```
 */
export function directChildrenOf({
  name,
  names,
}: {
  readonly name: string;
  readonly names: readonly string[];
},): readonly string[] {
  /**
   The prefix every child name starts with.
   */
  const prefix = `${name}:`;
  /**
   How many colon-separated segments the parent name has.
   */
  const parentSegments = name.split(':',)
    .length;
  /**
   Child names gathered in input order.
   */
  const children: string[] = [];
  for (const candidate of names) {
    if (!candidate.startsWith(prefix,)) {
      continue;
    }
    if (candidate.split(':',)
      .length
      === (parentSegments + 1)) {
      children.push(candidate,);
    }
  }
  return children;
}

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Seconds in one hour.
 */
const SECONDS_PER_HOUR = 3_600;

/**
 Whether every character of a text is a decimal digit.

 @param text - text to inspect

 @returns true for a non-empty run of digits

 @example
 ```ts
 allDigits('45'); // true
 ```
 */
function allDigits(text: string,): boolean {
  if (text === '') {
    return false;
  }
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Read and validate one task timeout.

 @param value - task `timeout` value

 @returns timeout seconds or the reason the value cannot be used

 @example
 ```ts
 timeoutSecondsOf({ value: undefined }); // { seconds: 900 }
 ```
 */
function timeoutSecondsOf({ value, }: { readonly value: unknown; },): {
  readonly seconds?: number;
  readonly error?: string;
} {
  if ((value === undefined) || (value === null)) {
    return { seconds: DEFAULT_TASK_TIMEOUT_SECONDS, };
  }
  if ((typeof value) === 'number') {
    if (Number.isInteger(value,) && (value > 0)) {
      return { seconds: value, };
    }
    return { error: `timeout ${String(value,)} is not a positive whole number of seconds`, };
  }
  if ((typeof value) !== 'string') {
    return { error: 'timeout is not a number or duration string', };
  }
  /**
   The timeout text with outer whitespace removed.
   */
  const trimmed = value.trim();
  if (trimmed === '') {
    return { error: 'timeout is empty', };
  }
  /**
   The last character, which may be a duration unit.
   */
  const suffix = trimmed.at(-1);
  /**
   Seconds in the named unit, absent when the suffix is not a unit.
   */
  const multiplier = suffix === 's' ? 1 : suffix === 'm' ? SECONDS_PER_MINUTE : suffix === 'h' ? SECONDS_PER_HOUR : undefined;
  /**
   The numeric part of the duration.
   */
  const digits = multiplier === undefined ? trimmed : trimmed.slice(
    0,
    -1,
  );
  if (!allDigits(digits,)) {
    return { error: `timeout "${value}" is not a duration in seconds, minutes or hours`, };
  }
  /**
   The duration converted to whole seconds.
   */
  const seconds = Number(digits,) * (multiplier ?? 1);
  if ((!Number.isInteger(seconds,)) || (seconds <= 0)) {
    return { error: `timeout "${value}" is not a positive whole duration`, };
  }
  return { seconds, };
}

/**
 Resolve one task `dir` field into the Pants target workdir.

 @param text - expanded directory text

 @param packagePath - package path relative to the repository

 @param repoRelative - whether the text is relative to the repository root

 @returns workdir or the reason it cannot be expressed

 @example
 ```ts
 workdirOf({ text: '.', packagePath: 'package/a/b', repoRelative: false }); // { workdir: '.' }
 ```
 */
function workdirOf({
  text,
  packagePath,
  repoRelative,
}: {
  readonly text: unknown;
  readonly packagePath: string;
  readonly repoRelative: boolean;
},): {
  readonly workdir?: string;
  readonly error?: string;
} {
  if ((text === undefined) || (text === null)) {
    return { workdir: '.', };
  }
  if ((typeof text) !== 'string') {
    return { error: 'dir is not a string', };
  }
  if (text === '') {
    return { workdir: '.', };
  }
  /**
   The directory text with outer whitespace removed.
   */
  const trimmed = text.trim();
  if (trimmed.includes('{{',)) {
    return { error: `dir "${text}" has a template placeholder the generator cannot resolve`, };
  }
  if (trimmed.startsWith('/',)) {
    return { error: `dir "${text}" is an absolute path`, };
  }
  if (repoRelative) {
    /**
     The directory path relative to the repository root.
     */
    const normalized = posix.normalize(trimmed,);
    /**
     The directory relative to the package folder.
     */
    const relativePath = posix.relative(
      packagePath,
      normalized,
    );
    if (relativePath === '') {
      return { workdir: '.', };
    }
    /**
     How many package folders separate the workdir from the repository root.
     */
    const packageDepth = packagePath.split('/')
      .filter(function hasText(segment,) {
        return segment !== '';
      },)
      .length;
    /**
     How many parent steps the relative path climbs.
     */
    const ups = relativePath.split('/')
      .filter(function isUp(segment,) {
        return segment === '..';
      },)
      .length;
    if (ups > packageDepth) {
      return { error: `dir "${text}" leaves the repository`, };
    }
    return { workdir: relativePath, };
  }
  if (trimmed === '.') {
    return { workdir: '.', };
  }
  if (trimmed.split('/',)
    .includes('..',)) {
    return { error: `dir "${text}" leaves the package folder`, };
  }
  return { workdir: posix.normalize(trimmed,), };
}

/**
 Resolve a task `env` table into Pants `extra_env_vars` entries.

 @param value - env value

 @param rootVars - root variables

 @param packageVars - package variables

 @returns entries or the reason the table cannot be expressed

 @example
 ```ts
 envEntriesOf({ value: { A: '1' }, rootVars: {}, packageVars: {} }); // { entries: ['A=1'] }
 ```
 */
function envEntriesOf({
  value,
  rootVars,
  packageVars,
}: {
  readonly value: unknown;
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
},): {
  readonly entries?: readonly string[];
  readonly error?: string
} {
  if ((value === undefined) || (value === null)) {
    return { entries: [], };
  }
  if (!isTomlTable(value,)) {
    return { error: 'env is not a table', };
  }
  /**
   The `KEY=value` entries in table order.
   */
  const entries: string[] = [];
  for (const [key, raw,] of Object.entries(value,)) {
    if ((typeof raw) !== 'string') {
      return { error: `env ${key} is not a string`, };
    }
    /**
     The expanded value.
     */
    const expanded = expandVariables({
      text: raw,
      rootVars,
      packageVars,
    },);
    if (!expanded.ok) {
      return { error: `env ${key}: ${expanded.reason}`, };
    }
    if (expanded.text
      .includes('{{',)) {
      return { error: `env ${key} has an unresolved template placeholder`, };
    }
    if (key.includes('=',) || (key.trim() === '')
      || (key !== key.trim())) {
      return { error: `env key "${key}" is not a plain variable name`, };
    }
    entries.push(`${key}=${expanded.text}`,);
  }
  return { entries, };
}

//endregion Names and simple fields

//region Task field resolution

/**
 Resolve the timeout, workdir, environment and hidden fields of one task.

 @param merged - task table after `extends` resolution

 @param packagePath - package path relative to the repository

 @param rootVars - root variables

 @param packageVars - package variables

 @returns resolved fields or the reason one cannot be expressed

 @example
 ```ts
 const fields = taskFieldsOf({ merged, packagePath, rootVars, packageVars });
 ```
 */
export function taskFieldsOf({
  merged,
  packagePath,
  rootVars,
  packageVars,
}: {
  readonly merged: TomlTable;
  readonly packagePath: string;
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
},): {
  readonly timeout?: number;
  readonly workdir?: string;
  readonly extraEnvVars?: readonly string[];
  readonly hidden?: boolean;
  readonly error?: string;
} {
  /**
   The validated timeout.
   */
  const timeout = timeoutSecondsOf({ value: merged.timeout, },);
  if ((timeout.seconds === undefined) || (timeout.error !== undefined)) {
    return { error: timeout.error ?? 'timeout could not be read', };
  }
  /**
   The expanded `dir` text, when the task declares one.
   */
  const dirExpansion = (typeof merged.dir) === 'string'
    ? expandVariables({
      text: merged.dir,
      rootVars,
      packageVars,
    },)
    : undefined;
  if ((dirExpansion !== undefined) && (!dirExpansion.ok)) {
    return { error: `dir: ${dirExpansion.reason}`, };
  }
  /**
   The directory text after replacing mise's config-root token.
   */
  const dirPath = dirExpansion === undefined
    ? undefined
    : dirExpansion.text
      .replaceAll(
      '{{config_root}}',
      packagePath,
      );
  /**
   Whether the directory names mise's config root.
   */
  const repoRelative = ((typeof merged.dir) === 'string')
    && merged.dir
      .includes('{{config_root}}',);
  if ((merged.dir !== undefined) && (merged.dir !== null)
    && ((typeof merged.dir) !== 'string')) {
    return { error: 'dir is not a string', };
  }
  /**
   The validated workdir.
   */
  const workdir = workdirOf({
    text: dirPath,
    packagePath,
    repoRelative,
  },);
  if ((workdir.workdir === undefined) || (workdir.error !== undefined)) {
    return { error: workdir.error ?? 'dir could not be read', };
  }
  /**
   The validated environment table.
   */
  const envEntries = envEntriesOf({
    value: merged.env,
    rootVars,
    packageVars,
  },);
  if ((envEntries.entries === undefined) || (envEntries.error !== undefined)) {
    return { error: envEntries.error ?? 'env could not be read', };
  }
  return {
    timeout: timeout.seconds,
    workdir: workdir.workdir,
    extraEnvVars: envEntries.entries,
    hidden: merged.hide === true,
  };
}

/**
 Read the root and package variables of one generation.

 @param rootConfig - decoded root configuration

 @param packageConfig - decoded package configuration

 @returns root variables, package variables and templates

 @example
 ```ts
 variablesOf({ rootConfig: { vars: { a: 'x' } }, packageConfig: { vars: { b: 'y' } } });
 ```
 */
export function variablesOf({
  rootConfig,
  packageConfig,
}: {
  readonly rootConfig: TomlTable;
  readonly packageConfig: TomlTable;
},): {
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
  readonly templates: TomlTable
} {
  /**
   The root `[vars]` table.
   */
  const rootVars = isTomlTable(rootConfig.vars,) ? rootConfig.vars : {};
  /**
   The package `[vars]` table.
   */
  const packageVars = isTomlTable(packageConfig.vars,) ? packageConfig.vars : {};
  /**
   The root `[task_templates]` table.
   */
  const templates = isTomlTable(rootConfig.task_templates,) ? rootConfig.task_templates : {};
  return {
    rootVars,
    packageVars,
    templates,
  };
}

//endregion Task field resolution
