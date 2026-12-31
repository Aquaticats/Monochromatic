/**
 One reader of the package tests check's file import graph, cached per commit, for the plan's package inputs.

 Imports only sibling files that import only `node:` modules, because the check chooser runs with the runner's own Node.

 @module
 */

import { treePathsOf, } from './ci-push-checks-git.ts';
import {
  importGraphOfCommit,
  type ImportGraph,
} from './ci-push-checks-package-tests-import-graph.ts';
import { sourceTextsOfCommit, } from './ci-push-checks-source-text-of-a-commit.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 A cached reader of one commit's file import graph.

 @param runner - runs Git on the commit

 @param manifests - the commit's manifest files

 @returns a function that reads the graph of one commit once

 @example
 ```ts
 const importGraphAt = importGraphReaderOf({ runner, manifests });
 ```
 */
export function importGraphReaderOf({
  runner,
  manifests,
}: {
  readonly runner: ProgramRunner;
  readonly manifests: readonly ManifestFile[];
},): (commit: string,) => Promise<ImportGraph> {
  /**
   The file import graph of one commit, read once per commit.
   */
  const importGraphs = new Map<string, Promise<ImportGraph>>();
  return function importGraphAt(at: string,): Promise<ImportGraph> {
    /**
     The graph an earlier call read for this commit.
     */
    const held = importGraphs.get(at,);
    if (held !== undefined) return held;
    /**
     The graph this call reads.
     */
    const read = (async function readImportGraph(): Promise<ImportGraph> {
      /**
       Every path the commit's tree holds.
       */
      const paths = await treePathsOf({
        runner,
        commit: at,
      },);
      return await importGraphOfCommit({
        paths,
        manifests,
        textsOf: async function textsOfCommit(sourcePaths: readonly string[],) {
          return await sourceTextsOfCommit({
            runner,
            commit: at,
            paths: sourcePaths,
          },);
        },
      },);
    })();
    importGraphs.set(
      at,
      read,
    );
    return read;
  };
}
