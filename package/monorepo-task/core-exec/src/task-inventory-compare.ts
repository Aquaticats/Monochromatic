/**
 Compares task declarations in root and package `mise.toml` files with mise's own listing.

 @module
 */

import { relative, } from 'node:path';

import { splitTaskName, } from './task-inventory-names.ts';
import type { InventoryMismatch, } from './task-inventory-report.ts';
import type { TomlSourceInventory, } from './task-inventory-toml.ts';

/**
 One mise task's name and source file.
 */
export type ListedTaskSource = {
  readonly name: string;
  readonly source: string;
};

/**
 What the comparison found and the lookups it built.
 */
export type DeclarationComparison = {
  readonly mismatches: InventoryMismatch;
  readonly listedByPath: ReadonlyMap<string, ReadonlySet<string>>;
  readonly sourceByPath: ReadonlyMap<string, TomlSourceInventory>;
};

/**
 Turns one full task name into the local name inside its file.

 @param name - full task name

 @returns local task name

 @example
 ```ts
 localNameOf({ name: '//package/demo/app:build' }); // 'build'
 ```
 */
function localNameOf({ name, }: { readonly name: string; },): string {
  return splitTaskName({ name, },)
    .localName;
}

/**
 Compares task declarations in files with mise's listing.

 @param sources - parsed config files
 
 @param tasks - hidden mise listing
 
 @param root - repository root

 @returns mismatches and lookup sets

 @example
 ```ts
 compareDeclarations({ sources, tasks, root }).mismatches.declaredNotListed;
 ```
 */
export function compareDeclarations({
  sources,
  tasks,
  root,
}: {
  readonly sources: readonly TomlSourceInventory[];
  readonly tasks: readonly ListedTaskSource[];
  readonly root: string;
}): DeclarationComparison {
  /**
   The source by path value.
   */
  const sourceByPath = new Map(sources.map(function sourceMap(source) {
    return [
      source.path,
      source,
    ] as const;
  },),);
  /**
   The listed by path value.
   */
  const listedByPath = new Map<string, Set<string>>();
  /**
   The name counts value.
   */
  const nameCounts = new Map<string, number>();
  /**
   The listed not declared value.
   */
  const listedNotDeclared: {
    readonly name: string;
    readonly source: string
  }[] = [];
  for (const task of tasks) {
    nameCounts.set(
      task.name,
      (nameCounts.get(task.name,) ?? 0) + 1,
    );
    /**
     The source path value.
     */
    const sourcePath = relative(
      root,
      task.source,
    )
      .replaceAll(
      '\\',
      '/',
      );
    /**
     The local name value.
     */
    const localName = localNameOf({ name: task.name, },);
    /**
     The listed value.
     */
    const listed = listedByPath.get(sourcePath,) ?? new Set<string>();
    listed.add(localName,);
    listedByPath.set(
      sourcePath,
      listed,
    );
    /**
     The source value.
     */
    const source = sourceByPath.get(sourcePath,);
    if ((source === undefined) || (!source.tasks
      .includes(localName,)))
      listedNotDeclared.push({
        name: task.name,
        source: sourcePath,
      },);
  }
  /**
   The duplicate names value.
   */
  const duplicateNames: string[] = [];
  for (const [name, count,] of nameCounts) {
    if (count > 1)
      duplicateNames.push(name,);
  }
  duplicateNames.sort();
  /**
   The declared not listed value.
   */
  const declaredNotListed: {
    readonly source: string;
    readonly task: string
  }[] = [];
  /**
   The duplicate declarations value.
   */
  const duplicateDeclarations: {
    readonly source: string;
    readonly task: string
  }[] = [];
  for (const source of sources) {
    /**
     The counts value.
     */
    const counts = new Map<string, number>();
    for (const task of source.tasks)
      counts.set(
        task,
        (counts.get(task,) ?? 0) + 1,
      );
    for (const [task, count,] of counts) {
      if (count > 1)
        duplicateDeclarations.push({
          source: source.path,
          task,
        },);
      /**
       The listed value.
       */
      const listed = listedByPath.get(source.path,);
      if ((listed === undefined) || (!listed.has(task,)))
        declaredNotListed.push({
          source: source.path,
          task,
        },);
    }
  }
  declaredNotListed.sort(function bySource(
    left,
    right
  ) {
    return left.source
      .localeCompare(right.source,)
      || left.task
        .localeCompare(right.task,);
  },);
  listedNotDeclared.sort(function byName(
    left,
    right
  ) { return left.name
    .localeCompare(right.name,); },);
  duplicateDeclarations.sort(function bySource(
    left,
    right
  ) {
    return left.source
      .localeCompare(right.source,)
      || left.task
        .localeCompare(right.task,);
  },);
  return {
    mismatches: {
      declaredNotListed,
      listedNotDeclared,
      duplicateNames,
      duplicateDeclarations,
    },
    listedByPath,
    sourceByPath,
  };
}
