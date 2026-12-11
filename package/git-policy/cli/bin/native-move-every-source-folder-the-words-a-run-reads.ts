/**
 The words one run of the every-folder command reads, each with the value its own default gives it.

 A fixture names the two roots a run reads its data and its source tree from, so they are handed in rather than read
 here: this module parses whatever the process was given, and its caller says which tree that is.

 The reading stands in a function and not at a module's top, because a unit test imports this module for the type of
 its answer: a reading at the top would parse the arguments of the test runner as the command's own.
 */
import { join, } from 'node:path';
import {
  parseArgs,
} from 'node:util';

/**
 The words one run of this command reads.
 */
export type TheWordsThisCommandReads = {
  /**
   The crate's root, which this command's `bin/` sits in.
   */
  readonly 'crate-root': string;
  /**
   The repository's root, three folders above the crate's own.
   */
  readonly 'repository-root': string;
  /**
   The planning data's file.
   */
  readonly 'data': string;
  /**
   The folder the rows under `layout-placement/decided/` stand in.
   */
  readonly 'decided': string;
  /**
   The page the plan's target tree is read from.
   */
  readonly 'target-tree-files': string;
  /**
   The list of libraries the split lifts, when a run names one.
   */
  readonly 'lifts'?: string;
  /**
   The group file, when a run names one.
   */
  readonly 'group'?: string;
  /**
   The folders beside the crate whose TypeScript and `mise.toml` name source paths.
   */
  readonly 'beside-the-crate': readonly string[];
  /**
   Whether the run writes nothing.
   */
  readonly 'dry-run': boolean;
  /**
   The check each folder's move runs, when a run names one.
   */
  readonly 'check-command'?: string;
  /**
   The words each folder's commit message begins with.
   */
  readonly 'message-prefix': string;
};

/**
 Reads the words this run was given, each one either read or absent.

 @param crateRoot - the crate's root, which the words a run leaves out name

 @param repositoryRoot - the repository's root, which the data and the plan's page are read from when a run names none

 @returns the words a run is given, each one either read or absent

 @example
 ```ts
 const options = optionsOf({ crateRoot, repositoryRoot });
 ```
 */
export function optionsOf({
  crateRoot,
  repositoryRoot,
}: {
  readonly crateRoot: string;
  readonly repositoryRoot: string;
},): { readonly values: TheWordsThisCommandReads; } {
  /**
   Every word this command reads, each with the type `parseArgs` gives it.
   */
  const parsed = parseArgs({
    options: {
      'crate-root': {
        type: 'string',
        default: crateRoot,
      },
      'repository-root': {
        type: 'string',
        default: repositoryRoot,
      },
      'data': {
        type: 'string',
        default: join(
          repositoryRoot,
          'doc',
          'planning',
          'cli-git-source-layout-groups.json',
        ),
      },
      'decided': {
        type: 'string',
        default: join(
          crateRoot,
          'layout-placement',
          'decided',
        ),
      },
      'target-tree-files': {
        type: 'string',
        default: join(
          repositoryRoot,
          'doc',
          'planning',
          'cli-git-source-layout-target-tree-files.md',
        ),
      },
      'lifts': { type: 'string', },
      'group': { type: 'string', },
      'beside-the-crate': {
        type: 'string',
        multiple: true,
        default: [],
      },
      'dry-run': {
        type: 'boolean',
        default: false,
      },
      'check-command': { type: 'string', },
      'message-prefix': {
        type: 'string',
        default: 'refactor',
      },
    },
    allowPositionals: false,
  },);
  /**
   The words a run is given, each one either read or absent: a word no run writes stays out of the answer, so no field
   carries a type that says both.
   */
  return {
    values: {
      'crate-root': parsed.values['crate-root'],
      'repository-root': parsed.values['repository-root'],
      data: parsed.values
        .data,
      decided: parsed.values
        .decided,
      'target-tree-files': parsed.values['target-tree-files'],
      'beside-the-crate': parsed.values['beside-the-crate'],
      'dry-run': parsed.values['dry-run'],
      'message-prefix': parsed.values['message-prefix'],
      ...(parsed.values
        .lifts
        === undefined ? {} : { lifts: parsed.values
          .lifts, }),
      ...(parsed.values
        .group
        === undefined ? {} : { group: parsed.values
          .group, }),
      ...(parsed.values['check-command'] === undefined
        ? {}
        : { 'check-command': parsed.values['check-command'], }),
    },
  };
}
