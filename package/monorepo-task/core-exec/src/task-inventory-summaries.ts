/**
 Builds the summarized kinds, capabilities, start counts, shared text groups and orphan list.

 @module
 */

import {
  PANTS_KINDS,
  sameTextGroupsOf,
  sameTextSignatureOf,
  type TaskTextGroup,
} from './task-inventory-kinds.ts';
import {
  KIND_DETAILS,
  type CapabilitySummary,
  type InventoryReport,
  type KindSummary,
  type SharedTextGroup,
} from './task-inventory-report.ts';
import type {
  InventoryTask,
  TaskFacts,
} from './task-inventory-types.ts';

/**
 Capabilities printed in stable order.
 */
const CAPABILITY_ORDER = [
  'network',
  'podman',
  'display',
  'gpu',
  'password',
  'person',
  'userServices',
] as const;

/**
 Examples shown for one kind or capability.
 */
const EXAMPLE_LIMIT = 2;

/**
 Smallest shared text group kept.
 */
const SHARED_GROUP_MINIMUM = 2;

/**
 Lists tasks of one Pants kind with its reason and examples.

 @param tasks - assembled inventory tasks

 @returns summaries in page order

 @example
 ```ts
 kindSummariesOf({ tasks })[0].kind;
 ```
 */
export function kindSummariesOf({ tasks, }: { readonly tasks: readonly InventoryTask[]; },): readonly KindSummary[] {
  /**
   The result value.
   */
  const result: KindSummary[] = [];
  for (const kind of PANTS_KINDS) {
    /**
     The list value.
     */
    const list: InventoryTask[] = [];
    for (const task of tasks) {
      if (task.pantsKind === kind)
        list.push(task,);
    }
    /**
     The details value.
     */
    const details = KIND_DETAILS[kind] ?? {
      title: kind,
      pantsQuestion: '',
    };
    /**
     The package list value.
     */
    const packageList = list.filter(function packageTask(task) {
      return task.packagePath !== undefined;
    },);
    /**
     The example source value.
     */
    const exampleSource = packageList.length >= EXAMPLE_LIMIT ? packageList : list;
    /**
     The examples value.
     */
    const examples: string[] = [];
    for (const task of exampleSource.slice(
      0,
      EXAMPLE_LIMIT,
    ))
      examples.push(task.name,);
    result.push({
      kind,
      title: details.title,
      pantsQuestion: details.pantsQuestion,
      count: list.length,
      examples,
    },);
  }
  return result;
}

/**
 Lists capability counts and examples; capabilities overlap.

 @param tasks - assembled inventory tasks

 @returns summaries in fixed capability order

 @example
 ```ts
 capabilitySummariesOf({ tasks }).map(function capabilityName(entry) { return entry.capability; });
 ```
 */
export function capabilitySummariesOf({
  tasks,
}: {
  readonly tasks: readonly InventoryTask[];
}): readonly CapabilitySummary[] {
  /**
   The result value.
   */
  const result: CapabilitySummary[] = [];
  for (const capability of CAPABILITY_ORDER) {
    /**
     The examples value.
     */
    const examples: string[] = [];
    /**
     The state value.
     */
    const state = { count: 0, };
    for (const task of tasks) {
      if (task.capabilities[capability]
        .length
        === 0)
        continue;
      state.count += 1;
      if (examples.length < EXAMPLE_LIMIT)
        examples.push(task.name,);
    }
    if (state.count > 0)
      result.push({
        capability,
        count: state.count,
        examples,
      },);
  }
  return result;
}

/**
 Lists start shape counts.

 @param tasks - assembled inventory tasks

 @returns start kinds ordered by count

 @example
 ```ts
 startKindsOf({ tasks });
 ```
 */
export function startKindsOf({ tasks, }: { readonly tasks: readonly InventoryTask[]; },): readonly {
  readonly kind: string;
  readonly count: number;
}[] {
  /**
   The counts value.
   */
  const counts = new Map<string, number>();
  for (const task of tasks)
    counts.set(
      task.start
        .kind,
      (counts.get(task.start
        .kind,) ?? 0) + 1,
    );
  /**
   The result value.
   */
  const result: {
    readonly kind: string;
    readonly count: number
  }[] = [];
  for (const [kind, count,] of counts)
    result.push({
      kind,
      count,
    },);
  return result.toSorted(function byCount(
    left,
    right
  ) {
    return (right.count - left.count)
      || left.kind
        .localeCompare(right.kind,);
  },);
}

/**
 Lists tasks no other task starts and no page names.

 @param tasks - assembled inventory tasks

 @returns orphan full task names

 @example
 ```ts
 orphansOf({ tasks });
 ```
 */
export function orphansOf({ tasks, }: { readonly tasks: readonly InventoryTask[]; },): readonly string[] {
  /**
   The result value.
   */
  const result: string[] = [];
  for (const task of tasks) {
    /**
     The started value.
     */
    const started = (task.waitedForBy
      .length
      > 0)
      || task.github
        .direct
      || task.github
        .reachable
      || (task.references
        .command
        .length
        > 0)
      || (task.references
        .workflow
        .length
        > 0)
      || (task.references
        .taskBody
        .length
        > 0);
    if ((!started) && (task.references
      .pages
      .length
      === 0)
      && (task.references
        .code
        .length
        === 0))
      result.push(task.name,);
  }
  return result;
}

/**
 Turns body text groups into the shared groups the report prints.

 @param facts - task facts before assembly
 
 @param groupList - body text groups

 @returns shared groups with ids, in group order

 @example
 ```ts
 sharedGroupsOf({ facts, groupList });
 ```
 */
export function sharedGroupsOf({
  facts,
  groupList,
}: {
  readonly facts: readonly TaskFacts[];
  readonly groupList: readonly TaskTextGroup[];
}): readonly SharedTextGroup[] {
  /**
   The counts value.
   */
  const counts = new Map<string, number>();
  for (const task of facts) {
    /**
     The signature value.
     */
    const signature = sameTextSignatureOf({ task, },);
    counts.set(
      signature,
      (counts.get(signature,) ?? 0) + 1,
    );
  }
  return groupList.map(function groupWithId(
    group,
    index
  ): SharedTextGroup {
    /**
     The newline value.
     */
    const newline = group.signature
      .indexOf('\n',);
    /**
     The shell value.
     */
    const shell = newline === (-1) ? group.signature : group.signature
      .slice(
      0,
      newline,
      );
    /**
     The body value.
     */
    const body = newline === (-1) ? '' : group.signature
      .slice(newline + 1,);
    return {
      id: `shared-${index + 1}`,
      shell,
      body,
      packageCount: group.packageCount,
      taskCount: counts.get(group.signature,) ?? 0,
      localNames: group.localNames,
      examples: group.examples,
    };
  },);
}

/**
 Groups package tasks by identical effective text, keeping groups of two or more packages.

 @param facts - task facts

 @returns shared groups in size order

 @example
 ```ts
 sharedTextGroupsOf({ facts });
 ```
 */
export function sharedTextGroupsOf({ facts, }: { readonly facts: readonly TaskFacts[]; },): readonly SharedTextGroup[] {
  /**
   The groups value.
   */
  const groups = sameTextGroupsOf({ tasks: facts, },)
    .filter(function manyPackages(group) {
      return group.packageCount >= SHARED_GROUP_MINIMUM;
    },);
  return sharedGroupsOf({
    facts,
    groupList: groups,
  },);
}

/**
 Builds the counts block of a report.

 @param tasks - assembled tasks
 
 @param hiddenTasks - hidden task count
 
 @param sources - parsed config files
 
 @param distinctUsageSpecs - distinct non-empty usage strings
 
 @param infoChecked - representative info reads made
 
 @param referencesFilesRead - repository files read
 
 @param referencesFilesSkipped - repository files skipped

 @returns report counts

 @example
 ```ts
 countsOf({ tasks, hiddenTasks, sources, distinctUsageSpecs, infoChecked, referencesFilesRead, referencesFilesSkipped });
 ```
 */
export function countsOf({
  tasks,
  hiddenTasks,
  sources,
  distinctUsageSpecs,
  infoChecked,
  referencesFilesRead,
  referencesFilesSkipped,
}: {
  readonly tasks: readonly InventoryTask[];
  readonly hiddenTasks: number;
  readonly sources: readonly { readonly tasks: readonly string[] }[];
  readonly distinctUsageSpecs: number;
  readonly infoChecked: number;
  readonly referencesFilesRead: number;
  readonly referencesFilesSkipped: number;
}): InventoryReport['counts'] {
  /**
   The state value.
   */
  const state = {
    rootTasks: 0,
    withTasks: 0,
    withoutTasks: 0,
  };
  for (const task of tasks) {
    if (task.packagePath === undefined)
      state.rootTasks += 1;
  }
  for (const source of sources) {
    if (source.tasks
      .length
      > 0)
      state.withTasks += 1;
    else
      state.withoutTasks += 1;
  }
  return {
    tasks: tasks.length,
    rootTasks: state.rootTasks,
    packageTasks: tasks.length - state.rootTasks,
    hiddenTasks,
    configFiles: sources.length,
    configFilesWithTasks: state.withTasks,
    configFilesWithoutTasks: state.withoutTasks,
    distinctUsageSpecs,
    infoChecked,
    referencesFilesRead,
    referencesFilesSkipped,
  };
}
