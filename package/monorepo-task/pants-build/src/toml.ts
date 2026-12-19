/**
 Reading the mise task files and resolving `extends`, `{{vars.*}}` and
 `{{config_root}}` the way the tasks see them.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-named-capture-group -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/catch-binding -- scoped suppression justified in README.md */
/* oxlint-disable unicorn/no-array-sort -- scoped suppression justified in README.md */


import {
  readFileSync,
  readdirSync,
  statSync,
} from 'node:fs';

import {
  getStaticTOMLValue,
  parseTOML,
} from '@monochromatic-dev/toml-edit-core/ts';

import {
  NOT_A_GIT_CHECKOUT,
  type TrackedPaths,
} from './tracked-files.ts';
import type {
  TaskDefinition,
  TomlTable,
} from './types.ts';

//region TOML and templates

/**
 Parse one TOML file with the repository's TOML parser wrapper.

 @param path - file to read

 @returns decoded top-level table

 @example
 ```ts
 const root = readToml('mise.toml');
 ```
 */
export function readToml(path: string): TomlTable {
  /**
   Ast value computed for this task.
   */
  const ast = parseTOML(readFileSync(
    path,
    'utf8'
  ),);
  return getStaticTOMLValue(ast,) as TomlTable;
}

/**
 Expand `{{config_root}}` and `{{vars.*}}` placeholders recursively.

 Unknown placeholders stay in the result so the planner can name them in a
 refusal instead of dropping text silently.

 @param text - source text to expand

 @param vars - root and package-local variables

 @param configRoot - value of `{{config_root}}`

 @param seen - recursion guard for cyclic variables

 @returns expanded text, or null on a variable cycle

 @example
 ```ts
 expandTemplate({ text: '{{vars.tool}} run', vars: { tool: 'node' }, configRoot: '.', },);
 ```
 */
export function expandTemplate({
  text,
  vars,
  configRoot,
  seen = new Set(),
}: {
  readonly text: string;
  readonly vars: TomlTable;
  readonly configRoot: string;
  readonly seen?: ReadonlySet<string>;
},): string | null {
  /**
   Result value computed for this task.
   */
  let result = text.replaceAll(
    '{{config_root}}',
    configRoot,
  );
  for (let round = 0; round < 64; round += 1) {
    /**
     Cycle value computed for this task.
     */
    let cycle = false;
    /**
     Next value computed for this task.
     */
    const next = result.replaceAll(
      /\{\{\s*vars\.([A-Za-z0-9_-]+)\s*\}\}/gu,
      function replaceVar(
        _match: string,
        key: string,
      ): string {
        if (seen.has(key,)) {
          cycle = true;
          return _match;
        }
        /**
         Value value computed for this task.
         */
        const value = vars[key];
        if ((typeof value) !== 'string') {
          return _match;
        }
        /**
         Expanded value computed for this task.
         */
        const expanded = expandTemplate({
          text: value,
          vars,
          configRoot,
          seen: new Set([
            ...seen,
            key,
          ]),
        },);
        if (expanded === null) {
          cycle = true;
          return _match;
        }
        return expanded;
      },
    );
    if (cycle) {
      return null;
    }
    if (next === result) {
      return result;
    }
    result = next;
  }
  return null;
}

/**
 Merge one task entry over its `extends` template chain.

 @param name - task name in the package config

 @param raw - package task table

 @param templates - root `[task_templates]` table

 @param localTasks - package `[tasks]` table for local extends

 @returns merged task table

 @example
 ```ts
 resolveTask({ name: 'build', raw: { extends: 'build' }, templates: templates, localTasks: localTasks, },);
 ```
 */
export function resolveTask({
  name,
  raw,
  templates,
  localTasks,
}: {
  readonly name: string;
  readonly raw: TomlTable;
  readonly templates: TomlTable;
  readonly localTasks: TomlTable;
},): TomlTable {
  /**
   Chain value computed for this task.
   */
  const chain: TomlTable[] = [];
  /**
   Walk an extends chain before merging its entries.
   */
  function visit(
    {
      entry,
      seen,
    }: {
      readonly entry: TomlTable;
      readonly seen: Set<string>;
    },
  ): void {
    /**
     ParentName value computed for this task.
     */
    const parentName = entry.extends;
    if ((typeof parentName) === 'string') {
      /**
       Template value computed for this task, preferred as mise resolves an
       `extends` name against `[task_templates]` before a sibling task.
       */
      const template = templates[parentName];
      if (((typeof template) === 'object') && (template !== null)
        && (!seen.has(`template:${parentName}`,))) {
        seen.add(`template:${parentName}`,);
        visit({
          entry: template as TomlTable,
          seen,
        },);
      }
      else {
        /**
         LocalParent value computed for this task.
         */
        const localParent = parentName === name ? undefined : localTasks[parentName];
        if (((typeof localParent) === 'object') && (localParent !== null)
          && (!seen.has(`local:${parentName}`,))) {
          seen.add(`local:${parentName}`,);
          visit({
            entry: localParent as TomlTable,
            seen,
          },);
        }
      }
    }
    chain.push(entry,);
  }
  visit({
    entry: raw,
    seen: new Set(),
  },);
  /**
   Entries value computed for this task.
   */
  const entries: [
    string,
    unknown
  ][] = [];
  for (const entry of chain) {
    for (const [key, value] of Object.entries(entry,)) {
      if (key !== 'extends') {
        entries.push([
          key,
          value,
        ],);
      }
    }
  }
  return Object.fromEntries(entries,);
}

/**
 Build the resolved task list for one config, inheriting root templates and variables.

 @param config - decoded package or root config

 @param templates - root task templates

 @param rootVars - root variables

 @param packagePath - repository-relative package directory, empty for root

 @returns resolved tasks in declaration order

 @example
 ```ts
 tasksOf({ config: config, templates: templates, rootVars: rootVars, packagePath: 'package/logger/core', },);
 ```
 */
export function tasksOf({
  config,
  templates,
  rootVars,
  packagePath,
}: {
  readonly config: TomlTable;
  readonly templates: TomlTable;
  readonly rootVars: TomlTable;
  readonly packagePath: string;
},): TaskDefinition[] {
  /**
   RawTasks value computed for this task.
   */
  const rawTasks = (config.tasks ?? {}) as TomlTable;
  /**
   LocalVars value computed for this task.
   */
  const localVars = (config.vars ?? {}) as TomlTable;
  /**
   Vars value computed for this task.
   */
  const vars: TomlTable = {
    ...rootVars,
    ...localVars,
  };
  /**
   Definitions value computed for this task.
   */
  const definitions: TaskDefinition[] = [];
  for (const [name, raw] of Object.entries(rawTasks,)) {
    if (name.startsWith('_',) || ((typeof raw) !== 'object')
      || (raw === null)) {
      continue;
    }
    definitions.push({
      name,
      raw: raw as TomlTable,
      merged: resolveTask({
        name,
        raw: raw as TomlTable,
        templates,
        localTasks: rawTasks,
      },),
      vars,
      packagePath,
    },);
  }
  return definitions;
}

/**
 List active package directories whose `mise.toml` Git tracks.

 @param input - repository root, or repository root and tracked paths from Git

 @returns sorted repository-relative package paths

 @example
 ```ts
 activePackages('/repo').includes('package/logger/core');
 ```
 */
export function activePackages(
  input: string | {
    readonly repoRoot: string;
    readonly trackedPaths: TrackedPaths;
  },
): string[] {
  /**
   Absolute repository root.
   */
  const repoRoot = (typeof input) === 'string' ? input : input.repoRoot;
  /**
   Tracked paths from Git, or the sentinel outside a Git checkout.
   */
  const trackedPaths = (typeof input) === 'string' ? NOT_A_GIT_CHECKOUT : input.trackedPaths;
  /**
   Out value computed for this task.
   */
  const out: string[] = [];
  if (trackedPaths !== NOT_A_GIT_CHECKOUT) {
    /**
     Package paths with a tracked mise task file.
     */
    const packages = new Set<string>();
    for (const path of trackedPaths) {
      /**
       Path segments of the tracked file.
       */
      const segments = path.split('/',);
      /**
       Path segments as named components.
       */
      const [root, category, name, taskFile,] = segments;
      if (segments.length !== 4) {
        continue;
      }
      if (root !== 'package') {
        continue;
      }
      if (taskFile !== 'mise.toml') {
        continue;
      }
      if ((category === undefined) || (name === undefined)) {
        continue;
      }
      packages.add(`package/${category}/${name}`,);
    }
    return [...packages].sort();
  }
  /**
   PackageRoot value computed for this task.
   */
  const packageRoot = `${repoRoot}/package`;
  for (const category of readdirSync(packageRoot,)) {
    /**
     CategoryPath value computed for this task.
     */
    const categoryPath = `${packageRoot}/${category}`;
    if (!statSync(categoryPath,)
      .isDirectory()) {
      continue;
    }
    for (const name of readdirSync(categoryPath,)) {
      /**
       PackagePath value computed for this task.
       */
      const packagePath = `${categoryPath}/${name}`;
      if (!statSync(packagePath,)
        .isDirectory()) {
        continue;
      }
      try {
        statSync(`${packagePath}/mise.toml`,);
      }
      catch {
        continue;
      }
      out.push(`package/${category}/${name}`,);
    }
  }
  return out.sort();
}

//endregion TOML and templates
