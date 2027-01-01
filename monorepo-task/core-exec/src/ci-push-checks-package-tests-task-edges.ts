/**
 The dependency graph of the package tests selection: the manifests' own edges plus those a package's tasks and
 `tsconfig.json` add.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import { orderedFoldersOf, } from './ci-push-checks-per-package-selection.ts';

/**
 The dependency graph with the edges the packages' own declarations add: a package that runs another package's task reads
 it, and so does one whose `tsconfig.json` names a file of it.

 @param graph - the manifests' own graph

 @param tested - the packages the check runs

 @returns the graph with both kinds of edges

 @example
 ```ts
 graphWithTaskEdges({ graph, tested });
 ```
 */
export function graphWithTaskEdges({
  graph,
  tested,
}: {
  readonly graph: DependencyGraph;
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
},): DependencyGraph {
  /**
   Each folder's declarations, the test targets' included.
   */
  const declares = new Map(graph.declares,);
  for (const target of tested.values()) {
    /**
     The packages this one reads that its manifest need not declare.
     */
    const added = [
      ...target.taskDependencyFolders,
      ...target.tsconfigFolders,
    ];
    if (added.length === 0) continue;
    declares.set(
      target.folder,
      orderedFoldersOf([
        ...(declares.get(target.folder,) ?? []),
        ...added,
      ],),
    );
  }
  return {
    folderOfName: graph.folderOfName,
    declares,
  };
}
