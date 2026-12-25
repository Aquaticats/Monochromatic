/**
 The lists of crates GitHub needs as literal text in two workflows: the choices a person dispatches from and the manifests
 whose change starts a publish. Both are written from the registry, so adding a crate stays one entry of data.

 A trigger block cannot read a file, which is why the lists are written rather than computed by a job. The files are read
 and written by indentation, as the tests that check them do, because this package has no YAML parser and the files are
 written in one regular style.

 @module
 */

import {
  manifestFileName,
  publishWorkflowPath,
  releaseWorkflowPath,
} from './constants.ts';
import type { CrateRegistry, } from './crate-registry.ts';
import { CrateReleaseError, } from './error.ts';
import {
  blockBelow,
  indentOf,
} from './workflow-text.ts';

/**
 Where one list of a workflow sits, as the keys that lead to it, and the items the registry gives it.
 */
type WorkflowList = {
  readonly keys: readonly string[];
  readonly items: readonly string[];
};

/**
 Where a key sits below another: the first line of the block that holds exactly that key at the block's own indentation.

 @param lines - all lines of the file

 @param from - index of the parent key's line, or `-1` for the top of the file

 @param key - key without its colon

 @returns the line index

 @throws CrateReleaseError when the parent block holds no such key

 @example
 ```ts
 keyBelow({ lines: ['on:', '  push:'], from: 0, key: 'push' });
 ```
 */
function keyBelow({
  lines,
  from,
  key,
}: {
  readonly lines: readonly string[];
  readonly from: number;
  readonly key: string;
}): number {
  /**
   Lines of the parent's block.
   */
  const block = from === (-1) ? lines : blockBelow({
    lines,
    at: from,
    stopsAt: indentOf(lines[from] ?? '') + 1,
  });
  /**
   Indentation of the block's own keys, taken from its first line that is neither blank nor a comment.
   */
  const indentation = indentOf(block.find(function isCode(entry) {
    return (entry.trim() !== '') && (!entry.trim()
      .startsWith('#'));
  }) ?? '');
  /**
   Position of the key inside the block.
   */
  const at = block.findIndex(function isKey(entry) {
    return (indentOf(entry) === indentation) && (entry.trim() === `${key}:`);
  });
  if (at === (-1))
    throw new CrateReleaseError(`The workflow holds no "${key}:" where the list of crates belongs.`);
  return from
    + 1
    + at;
}

/**
 Replace the items of one list, which are the lines right below its key that start with a dash at the key's own
 indentation.

 @param lines - all lines of the file

 @param list - where the list sits and what it holds

 @returns the lines with the list replaced

 @throws CrateReleaseError when a key on the way is absent

 @example
 ```ts
 withList({ lines: ['on:', '  push:', '    paths:', "    - 'a'"], list: { keys: ['on', 'push', 'paths'], items: ["'b'"] } });
 ```
 */
function withList({
  lines,
  list,
}: {
  readonly lines: readonly string[];
  readonly list: WorkflowList;
}): readonly string[] {
  /**
   Line of the list's own key.
   */
  const at = list.keys
    .reduce(
    function descend(
      from,
      key,
    ) {
      return keyBelow({
        lines,
        from,
        key,
      });
    },
    -1,
    );
  /**
   The indentation the items share with their key.
   */
  const margin = ' '.repeat(indentOf(lines[at] ?? ''));
  /**
   How many lines after the key are items of the list.
   */
  const count = lines.slice(at + 1)
    .findIndex(function isPastList(entry) {
      return !entry.startsWith(`${margin}- `);
    });
  return [
    ...lines.slice(
      0,
      at + 1,
    ),
    ...list.items
      .map(function item(value) {
        return `${margin}- ${value}`;
      }),
    ...lines.slice(at
      + 1
      + (count === (-1) ? lines.length : count)),
  ];
}

/**
 The text of a workflow with its crate lists written from the registry.

 @param path - repository-relative path of one of the two workflows

 @param text - its present text

 @param registry - validated registry

 @returns the text the file should hold, the present one when nothing differs

 @throws CrateReleaseError when the path is neither workflow or a list's key is absent

 @example
 ```ts
 workflowWithCrateLists({ path: publishWorkflowPath, text, registry });
 ```
 */
export function workflowWithCrateLists({
  path,
  text,
  registry,
}: {
  readonly path: string;
  readonly text: string;
  readonly registry: CrateRegistry;
}): string {
  /**
   The crates a person can pick, in the registry's order.
   */
  const choices: WorkflowList = {
    keys: [
      'on',
      'workflow_dispatch',
      'inputs',
      'crate',
      'options',
    ],
    items: [...registry.keys()],
  };
  /**
   The manifests whose change on `main` starts a publish.
   */
  const paths: WorkflowList = {
    keys: [
      'on',
      'push',
      'paths',
    ],
    items: [...registry.values()].map(function manifestPath(entry) {
      return `'${entry.crateDirectory}/${manifestFileName}'`;
    }),
  };
  /**
   The lists each workflow holds.
   */
  const lists = new Map([
    [
      publishWorkflowPath,
      [
        choices,
        paths,
      ],
    ],
    [
      releaseWorkflowPath,
      [choices],
    ],
  ]).get(path);
  if (lists === undefined)
    throw new CrateReleaseError(`${path} is not a workflow that lists crates.`);
  return lists.reduce<readonly string[]>(
    function write(
      lines,
      list,
    ) {
      return withList({
        lines,
        list,
      });
    },
    text.split('\n'),
  )
    .join('\n');
}
