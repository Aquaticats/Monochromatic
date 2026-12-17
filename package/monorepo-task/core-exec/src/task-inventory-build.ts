/**
 Builds the complete task inventory report from mise, the config files, references and the wait graph.

 @module
 */

import { realpath, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import { compareDeclarations, } from './task-inventory-compare.ts';
import { factsOfTask, } from './task-inventory-facts.ts';
import { githubReach, } from './task-inventory-github.ts';
import { resolveGraphEdges, } from './task-inventory-graph.ts';
import {
  pantsKindOf,
  sameTextGroupsOf,
  sameTextSignatureOf,
} from './task-inventory-kinds.ts';
import { readMiseTasks, } from './task-inventory-mise.ts';
import {
  scanReferences,
  summaryOfReferences,
} from './task-inventory-references.ts';
import type {
  GraphEdges,
  GraphTask,
  InventoryTask,
  TaskFacts,
} from './task-inventory-types.ts';
import type {
  ReferenceScan,
  TaskReferences,
} from './task-inventory-references-types.ts';
import type {
  InventoryReport,
  SharedTextGroup,
} from './task-inventory-report.ts';
import {
  capabilitySummariesOf,
  countsOf,
  kindSummariesOf,
  orphansOf,
  sharedGroupsOf,
  startKindsOf,
} from './task-inventory-summaries.ts';
import { readTaskSources, } from './task-inventory-toml.ts';

/**
 Empty edges for a task the graph did not list.
 */
const NO_EDGES: GraphEdges = {
  declaredWaitsFor: [],
  bodyWaitsFor: [],
  fanoutTargets: [],
  waitsFor: [],
  waitedForBy: [],
  unresolvedReferences: [],
};

/**
 Empty references for a task no file named.
 */
const NO_REFERENCES: TaskReferences = {
  workflow: [],
  command: [],
  code: [],
  taskBody: [],
  pages: [],
};

/**
 Root task name start offset after `//:`.
 */
const ROOT_NAME_START = 3;

/**
 Smallest shared text group kept by the report.
 */
const SHARED_GROUP_MINIMUM = 2;

/**
 Task separator search start after the package prefix.
 */
const SEPARATOR_SEARCH_START = 2;

/**
 Reads everything and assembles one inventory report.

 @param root - repository root
 
 @param withInfo - whether representative `mise tasks info` reads run

 @returns complete inventory report

 @example
 ```ts
 await buildInventory({ root: '/repo', withInfo: true });
 ```
 */
export async function buildInventory({
  root: wantedRoot,
  withInfo,
}: {
  readonly root: string;
  readonly withInfo: boolean;
}): Promise<InventoryReport> {
  /**
   The root value.
   */
  const root = await realpath(resolve(wantedRoot,),);
  /**
   The sources value.
   */
  const sources = await readTaskSources({ root, },);
  /**
   The mise value.
   */
  const mise = await readMiseTasks({
    root,
    withInfo,
  },);
  /**
   The anonymous value.
   */
  const {hidden} = mise;
  /**
   The comparison value.
   */
  const comparison = compareDeclarations({
    sources,
    tasks: hidden,
    root,
  },);
  /**
   The root vars value.
   */
  const rootVars = comparison.sourceByPath
    .get('mise.toml',)
    ?.vars
    ?? {};
  /**
   The facts value.
   */
  const facts: TaskFacts[] = [];
  for (const task of hidden) {
    facts.push(factsOfTask({
      task,
      root,
      rootVars,
      sourceByPath: comparison.sourceByPath,
      usageSpecs: mise.usageSpecs,
    },),);
  }
  /**
   The names value.
   */
  const names = new Set(hidden.map(function nameOf(task) {
    return task.name;
  },),);
  /**
   The graph tasks value.
   */
  const graphTasks: GraphTask[] = facts.map(function graphTaskOf(task) {
    return {
      name: task.name,
      localName: task.localName,
      ...(task.packagePath === undefined ? {} : { packagePath: task.packagePath, }),
      depends: task.depends,
      dependsPost: task.dependsPost,
      waitFor: task.waitFor,
      env: task.env,
      references: task.start
        .references,
      start: task.start,
    };
  },);
  /**
   The edges value.
   */
  const edges = resolveGraphEdges({
    tasks: graphTasks,
    names,
  },);
  /**
   The root by name value.
   */
  const rootByName = new Map<string, string>();
  /**
   The aliases value.
   */
  const aliases = new Map<string, string>();
  /**
   The local names value.
   */
  const localNames = new Map<string, string[]>();
  /**
   The local doc names value.
   */
  const localDocNames = new Map<string, string[]>();
  for (const task of hidden) {
    if (task.name
      .startsWith('//:',))
      rootByName.set(
        task.name
          .slice(ROOT_NAME_START,),
        task.name,
      );
    for (const alias of task.aliases)
      aliases.set(
        alias,
        task.name,
      );
    /**
     The separator value.
     */
    const separator = task.name
      .indexOf(
      ':',
      SEPARATOR_SEARCH_START,
      );
    /**
     The local name value.
     */
    const localName = task.name
      .startsWith('//:',) ? task.name
        .slice(ROOT_NAME_START,) : task.name
          .slice(separator + 1,);
    /**
     The all value.
     */
    const all = localNames.get(localName,) ?? [];
    all.push(task.name,);
    localNames.set(
      localName,
      all,
    );
    if (localName.includes(':',) || localName.includes('-',)) {
      /**
       The list value.
       */
      const list = localDocNames.get(localName,) ?? [];
      list.push(task.name,);
      localDocNames.set(
        localName,
        list,
      );
    }
  }
  /**
   The scan value.
   */
  const scan: ReferenceScan = await scanReferences({
    root,
    names,
    rootByName,
    aliases,
    localNames,
    localDocNames,
  },);
  /**
   The reference by task value.
   */
  const referenceByTask = new Map<string, TaskReferences>();
  for (const fact of facts) {
    referenceByTask.set(
      fact.name,
      summaryOfReferences({
        references: scan.references,
        name: fact.name,
      },),
    );
  }
  /**
   The waits value.
   */
  const waits = new Map<string, readonly string[]>();
  for (const [name, taskEdges,] of edges)
    waits.set(
      name,
      taskEdges.waitsFor,
    );
  /**
   The github value.
   */
  const github = githubReach({
    references: referenceByTask,
    waits,
  },);
  /**
   The groups value.
   */
  const groups = sameTextGroupsOf({ tasks: facts, },)
    .filter(function manyPackages(group) {
      return group.packageCount >= SHARED_GROUP_MINIMUM;
    },);
  /**
   The shared text groups value.
   */
  const sharedTextGroups: readonly SharedTextGroup[] = sharedGroupsOf({
    facts,
    groupList: groups,
  },);
  /**
   The group id by signature value.
   */
  const groupIdBySignature = new Map<string, string>();
  for (const [index, group,] of groups.entries())
    groupIdBySignature.set(
      group.signature,
      `shared-${index + 1}`,
    );
  /**
   The inventory tasks value.
   */
  const inventoryTasks: (InventoryTask & { readonly sharedTextGroup?: string })[] = facts.map(function assemble(task) {
    /**
     The task edges value.
     */
    const taskEdges = edges.get(task.name,) ?? NO_EDGES;
    /**
     The references value.
     */
    const references = referenceByTask.get(task.name,) ?? NO_REFERENCES;
    /**
     The signature value.
     */
    const signature = sameTextSignatureOf({ task, },);
    /**
     The group id value.
     */
    const groupId = groupIdBySignature.get(signature,);
    return {
      ...task,
      ...taskEdges,
      references,
      github: {
        direct: github.direct
          .has(task.name,),
        reachable: github.reachable
          .has(task.name,),
      },
      pantsKind: pantsKindOf({
        task,
        edges: taskEdges,
        root,
      },),
      ...(groupId === undefined ? {} : { sharedTextGroup: groupId, }),
    };
  },)
    .toSorted(function byName(
      left,
      right
    ) { return left.name
      .localeCompare(right.name,); },);
  /**
   The kinds value.
   */
  const kinds = kindSummariesOf({ tasks: inventoryTasks, },);
  /**
   The capabilities value.
   */
  const capabilities = capabilitySummariesOf({ tasks: inventoryTasks, },);
  /**
   The start kinds value.
   */
  const startKinds = startKindsOf({ tasks: inventoryTasks, },);
  /**
   The orphans value.
   */
  const orphans = orphansOf({ tasks: inventoryTasks, },);
  /**
   The distinct usage value.
   */
  const distinctUsage = new Set(hidden.filter(function usesUsage(task) {
    return task.usage !== '';
  },)
    .map(function usageOf(task) { return task.usage; },),).size;
  /**
   The hidden count value.
   */
  const hiddenCount = hidden.filter(function hiddenTask(task) {
    return task.hide;
  },)
    .length;
  /**
   The counts value.
   */
  const counts = countsOf({
    tasks: inventoryTasks,
    hiddenTasks: hiddenCount,
    sources,
    distinctUsageSpecs: distinctUsage,
    infoChecked: mise.infoChecked
      .length,
    referencesFilesRead: scan.filesRead,
    referencesFilesSkipped: scan.filesSkipped,
  },);
  return {
    schemaVersion: 1,
    commands: {
      listing: 'mise tasks ls --all --hidden --json',
      info: 'mise tasks info --json <one representative task per distinct usage string>',
      run: 'node package/monorepo-task/core-exec/src/task-inventory.ts --root . --format json',
    },
    counts,
    mismatches: comparison.mismatches,
    info: {
      checked: mise.infoChecked,
      ...(mise.infoError === undefined ? {} : { error: mise.infoError, }),
    },
    capabilities,
    startKinds,
    kinds,
    sharedTextGroups,
    orphans,
    tasks: inventoryTasks,
  };
}
