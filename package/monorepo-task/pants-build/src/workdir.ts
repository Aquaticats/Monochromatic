/**
 Working directory, timeout and environment resolution for Pants targets.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-named-capture-group -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable eslint/init-declarations -- scoped suppression justified in README.md */
/* oxlint-disable unicorn/no-useless-fallback-in-spread -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  expandTemplate,
} from './toml.ts';
import type {
  TaskDefinition,
  TomlTable,
} from './types.ts';

//region Workdir, timeout, environment

/**
 Normalize a POSIX path, returning null when it climbs above the repository root.

 @param path - path to normalize

 @returns normalized relative path, or null outside the repository
 */
function normalizeRepoPath(path: string): string | null {
  /**
   Parts value computed for this task.
   */
  const parts: string[] = [];
  for (const part of path.split('/',)) {
    if ((part === '') || (part === '.')) {
      continue;
    }
    if (part === '..') {
      if (parts.length === 0) {
        return null;
      }
      parts.pop();
      continue;
    }
    parts.push(part,);
  }
  return parts.join('/',);
}

/**
 Compute a relative POSIX path from one repository directory to another.

 @param from - source directory

 @param to - destination directory

 @returns relative path, `.` when equal
 */
export function relativeDir({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): string {
  /**
   FromParts value computed for this task.
   */
  const fromParts = from === '' ? [] : from.split('/',);
  /**
   ToParts value computed for this task.
   */
  const toParts = to === '' ? [] : to.split('/',);
  /**
   Common value computed for this task.
   */
  let common = 0;
  while ((common < fromParts.length) && (common < toParts.length)
    && (fromParts[common] === toParts[common])) {
    common += 1;
  }
  /**
   Up value computed for this task.
   */
  const up = Array.from(
    { length: fromParts.length - common, },
    function parentStep() {
      return '..';
    },
  );
  /**
   Down value computed for this task.
   */
  const down = toParts.slice(common,);
  /**
   Parts value computed for this task.
   */
  const parts = [
    ...up,
    ...down
  ];
  return parts.length === 0 ? '.' : parts.join('/',);
}

/**
 Parse a positive timeout value in seconds or a duration string.

 @param value - raw timeout field

 @returns seconds, or null when invalid
 */
function parseTimeout(value: unknown): number | null {
  if (((typeof value) === 'number') && Number.isFinite(value,)
    && (value > 0)) {
    return Math.floor(value,);
  }
  if ((typeof value) !== 'string') {
    return null;
  }
  /**
   Match value computed for this task.
   */
  const match = /^\s*(\d+(?:\.\d+)?)\s*(s|m|h)?\s*$/u.exec(value,);
  if (match === null) {
    return null;
  }
  /**
   Amount value computed for this task.
   */
  const amount = Number(match[1],);
  /**
   Factor value computed for this task.
   */
  const factor = match[2] === 'm' ? 60 : match[2] === 'h' ? 3_600 : 1;
  return Math.floor(amount * factor,);
}

/**
 Expand an environment table through the task variables.

 @param table - raw environment table

 @param vars - visible variables

 @param configRoot - value of `{{config_root}}`

 @returns expanded entries
 */
export function expandEnv({
  table,
  vars,
  configRoot,
}: {
  readonly table: TomlTable;
  readonly vars: TomlTable;
  readonly configRoot: string;
},): Record<string, string> {
  /**
   Out value computed for this task.
   */
  const out: Record<string, string> = {};
  for (const [key, value] of Object.entries(table,)) {
    if ((typeof value) === 'string') {
      out[key] = expandTemplate({
        text: value,
        vars,
        configRoot,
      },) ?? value;
    }
    else if (((typeof value) === 'number') || ((typeof value) === 'boolean')) {
      out[key] = String(value,);
    }
  }
  return out;
}

/**
 Read usage spec defaults as the mise `usage_<name>` variables a task reads them from.

 @param usage - task usage spec, when it has one

 @returns environment entries for every argument or flag carrying a default
 */
function usageDefaultEnvOf(usage: unknown,): Record<string, string> {
  /**
   Environment entries read from defaults.
   */
  const env: Record<string, string> = {};
  if ((typeof usage) !== 'string') {
    return env;
  }
  for (const line of usage.split(/\r?\n/u,)) {
    /**
     Declaration keyword and its argument or flag spelling.
     */
    const declaration = /^\s*(?:arg|flag)\s+["']([^"']+)["']/u.exec(line,);
    /**
     Default value written beside the declaration.
     */
    const defaultMatch = /\bdefault=(?:"([^"]*)"|'([^']*)')/u.exec(line,);
    if ((declaration === null) || (defaultMatch === null)) {
      continue;
    }
    /**
     Spelling between the quotes, long flag name or argument orientation.
     */
    const rawName = declaration[1] ?? '';
    /**
     Long flag spelling when present.
     */
    const longFlag = /--([A-Za-z0-9-]+)/u.exec(rawName,);
    /**
     Short flag spelling when present.
     */
    const shortFlag = /^-([A-Za-z0-9])/u.exec(rawName,);
    /**
     Variable suffix mise derives from the argument or flag name.
     */
    const nameSource = longFlag?.[1] ?? shortFlag?.[1]
      ?? rawName.replaceAll(
        /[[\]<>]/gu,
        '',
      );
    /**
     Environment variable name mise sets for this argument or flag.
     */
    const name = nameSource.replaceAll(
      '-',
      '_',
    );
    if (name === '') {
      continue;
    }
    env[`usage_${name}`] = defaultMatch[1]
      ?? defaultMatch[2]
      ?? '';
  }
  return env;
}

/**
 Resolve a task's working directory, environment and timeout.

 @param task - resolved task

 @returns fields for the target, or an unsupported reason
 */
export function settingsOf(task: TaskDefinition,): {
  readonly workdir: string;
  readonly timeout: number;
  readonly extraEnv: Record<string, string>;
} | { readonly error: string } {
  /**
   ConfigRoot value computed for this task.
   */
  const configRoot = task.packagePath === '' ? '.' : task.packagePath;
  /**
   DirText value computed for this task.
   */
  const dirText = (typeof task.merged
    .dir) === 'string'
    ? expandTemplate({
      text: task.merged
        .dir,
      vars: task.vars,
      configRoot,
    },)
    : '';
  if ((dirText === null) || dirText.includes('{{',)) {
    return { error: `dir uses an unresolved template placeholder (${String(task.merged
      .dir)})`, };
  }
  if (dirText.startsWith('/',)) {
    return { error: 'dir outside the repository cannot be expressed as a Pants workdir', };
  }
  /**
   Joined value computed for this task.
   */
  let joined: string;
  if (task.packagePath === '') {
    joined = dirText;
  }
  else if ((dirText === '') || (dirText === '.')) {
    joined = task.packagePath;
  }
  else if ((dirText === task.packagePath) || dirText.startsWith(`${task.packagePath}/`,)) {
    joined = dirText;
  }
  else {
    joined = `${task.packagePath}/${dirText}`;
  }
  /**
   Normalized value computed for this task.
   */
  const normalized = normalizeRepoPath(joined,);
  if (normalized === null) {
    return { error: 'dir outside the repository cannot be expressed as a Pants workdir', };
  }
  /**
   Workdir value computed for this task.
   */
  let workdir: string;
  if (task.packagePath === '') {
    workdir = normalized === '' ? '.' : `/${normalized}`;
  }
  else if (normalized === task.packagePath) {
    workdir = '.';
  }
  else if (normalized === '') {
    workdir = '/';
  }
  else {
    workdir = `/${normalized}`;
  }
  /**
   Timeout value computed for this task.
   */
  const timeout = task.merged
    .timeout
    === undefined
    ? 900
    : parseTimeout(task.merged
      .timeout,);
  if ((timeout === null) || (timeout <= 0)) {
    return { error: `timeout ${String(task.merged
      .timeout)} is not a positive number of seconds`, };
  }
  /**
   ExtraEnv value computed for this task.
   */
  const extraEnv: Record<string, string> = {
    MISE_MONOREPO_ROOT: relativeDir({
      from: normalized,
      to: '',
    },),
    MISE_CONFIG_ROOT: relativeDir({
      from: normalized,
      to: task.packagePath,
    },),
    MISE_TASK_NAME: task.packagePath === '' ? `//:${task.name}` : `//${task.packagePath}:${task.name}`,
    ...(task.merged
      .__configEnv as Record<string, string> | undefined
      ?? {}),
  };
  /**
   TaskEnv value computed for this task.
   */
  const taskEnv = ((typeof task.merged
    .env) === 'object') && (task.merged
      .env
      !== null)
    ? expandEnv({
      table: task.merged
        .env as TomlTable,
      vars: task.vars,
      configRoot,
    },)
    : {};
  return {
    workdir,
    timeout,
    extraEnv: {
      ...extraEnv,
      ...usageDefaultEnvOf(task.merged
        .usage,),
      ...taskEnv,
    },
  };
}

//endregion Workdir, timeout, environment
