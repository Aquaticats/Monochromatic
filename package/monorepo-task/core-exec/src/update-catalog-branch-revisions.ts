#!/usr/bin/env node

/**
 Moves every `rust-catalog.toml` Git entry that names a `branch` to that branch's newest commit.

 The entry's `rev` stays the commit that Cargo manifests and lock files build. `branch` only tells this daily-update
 step where to take the next `rev` from. Entries sharing one repository and branch get one and the same commit.
 When the server gives no answer the entry stays as it was, one line says so, and the update goes on.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- why regex: catalog entry lines are one-line TOML inline tables and Cargo Git commits are fixed 40-hex strings; input-bound: one catalog line; backtracking-safety: each pattern is anchored or a fixed character class with no nested repetition. */

import { execFile, } from 'node:child_process';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { promisify, } from 'node:util';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, because the generic `promisify(execFile)`
 form trips `strict-void-return` (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;

/**
 The `execFile` call without a shell.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Longest one `git ls-remote` may run before the entry counts as having no answer.
 */
const LS_REMOTE_TIMEOUT_MS = 60_000;

/**
 The sentinel a lookup returns when the server gave no answer.
 */
const NO_ANSWER: unique symbol = Symbol('NO_ANSWER from git ls-remote',);

/**
 What a branch lookup returns: a commit hash or the no-answer sentinel.
 */
export type LookupResult = string | typeof NO_ANSWER;

/**
 Repository-relative path of the Rust dependency catalog this step edits.
 */
export const RUST_CATALOG_PATH = 'rust-catalog.toml';

/**
 A group of catalog entries for one repository and branch.
 */
type BranchGroup = readonly BranchEntry[];

/**
 One catalog line that holds a Git entry with `git`, `rev` and `branch`.
 */
type BranchEntry = {
  /**
   Zero-based line index.
   */
  readonly index: number;
  /**
   Dependency name in the catalog.
   */
  readonly name: string;
  /**
   Repository URL.
   */
  readonly git: string;
  /**
   Commit currently pinned.
   */
  readonly rev: string;
  /**
   Branch whose newest commit replaces the revision.
   */
  readonly branch: string;
};

/**
 What one `git ls-remote` call asks for.
 */
export type LsRemoteRequest = {
  /**
   Repository URL.
   */
  readonly git: string;
  /**
   Branch name without `refs/heads/`.
   */
  readonly branch: string;
  /**
   Directory the command runs in.
   */
  readonly repository: string;
};

/**
 The options of one catalog update.
 */
export type UpdateOptions = {
  /**
   Catalog text to move.
   */
  readonly text: string;
  /**
   Folder `git ls-remote` runs in.
   */
  readonly repository: string;
  /**
   Function returning the newest commit of a branch.
   */
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<LookupResult>;
  /**
   Sink for one line per moved or unanswered entry.
   */
  readonly log: (message: string,) => void;
};

/**
 Turns a failed lookup into the no-answer sentinel.

 @param failure - caught error value

 @returns the no-answer sentinel
 */
function noAnswerFrom(failure: unknown,): typeof NO_ANSWER {
  if (Error.isError(failure,)) return NO_ANSWER;
  return NO_ANSWER;
}

/**
 Says whether a lookup returned the no-answer sentinel.

 @param value - lookup result

 @returns whether the server gave no answer
 */
function isNoAnswer(value: LookupResult,): value is typeof NO_ANSWER {
  return value === NO_ANSWER;
}

/**
 Finds the branch-carrying entries of a catalog text.

 @param text - `rust-catalog.toml` contents

 @returns entries in source order

 @example
 ```ts
 branchEntriesOf('[catalog]\nuniffi = { git = "https://x", rev = "a", branch = "main" }\n',);
 ```
 */
export function branchEntriesOf(text: string,): BranchEntry[] {
  /**
   Entries found in source order.
   */
  const entries: BranchEntry[] = [];
  /**
   Catalog lines.
   */
  const lines = text.split('\n',);
  for (let index = 0; index < lines.length; index += 1) {
    /**
     Current catalog line.
     */
    const line = lines[index] ?? '';
    /**
     Dependency name at the start of an inline table entry.
     */
    const name = /^\s*(?<name>[A-Za-z0-9_-]+)\s*=\s*\{/u.exec(line,)
      ?.groups
      ?.name;
    if (name === undefined) continue;
    if (!/\bbranch\s*=\s*"/u.test(line,)) continue;
    /**
     Repository URL field.
     */
    const git = /\bgit\s*=\s*"(?<url>[^"]+)"/u.exec(line,)
      ?.groups
      ?.url;
    /**
     Pinned commit field.
     */
    const rev = /\brev\s*=\s*"(?<commit>[0-9a-f]{40})"/u.exec(line,)
      ?.groups
      ?.commit;
    /**
     Branch field.
     */
    const branch = /\bbranch\s*=\s*"(?<branch>[^"]+)"/u.exec(line,)
      ?.groups
      ?.branch;
    if ((git === undefined) || (rev === undefined)
      || (branch === undefined)) continue;
    entries.push({
      index,
      name,
      git,
      rev,
      branch,
    },);
  }
  return entries;
}

/**
 Asks a Git server for the newest commit of one branch.

 @param request - repository URL, branch and working folder

 @returns the commit hash, or the no-answer sentinel

 @example
 ```ts
 await newestCommitOf({ git: 'file:///repo', branch: 'main', repository: '.', },);
 ```
 */
export async function newestCommitOf(request: LsRemoteRequest,): Promise<LookupResult> {
  /**
   Repository URL.
   */
  const {
    git,
    branch,
    repository
  } = request;
  try {
    /**
     `git ls-remote` output.
     */
    const result = await execFileAsync(
      'git',
      [
        'ls-remote',
        git,
        `refs/heads/${branch}`,
      ],
      {
        cwd: repository,
        timeout: LS_REMOTE_TIMEOUT_MS,
      },
    );
    /**
     First output line.
     */
    const line = `${result.stdout}\n`.split('\n',)[0] ?? '';
    /**
     Commit hash before the tab.
     */
    const commit = line.split('\t',)[0] ?? '';
    if (!/^[0-9a-f]{40}$/u.test(commit,)) return NO_ANSWER;
    return commit;
  } catch (error) {
    return noAnswerFrom(error,);
  }
}

/**
 Updates a catalog text's branch entries from their Git branches.

 @param options - catalog text, repository folder, remote lookup and log sink

 @returns the new catalog text and whether it changed

 @example
 ```ts
 await moveBranchRevisions({ text: '', repository: '.', log: console.log, },);
 ```
 */
export async function moveBranchRevisions(options: UpdateOptions,): Promise<{
  readonly text: string;
  readonly changed: boolean;
}> {
  /**
   Catalog entries that carry a branch.
   */
  const entries = branchEntriesOf(options.text,);
  if (entries.length === 0) return {
    text: options.text,
    changed: false,
  };
  /**
   Entries grouped by repository and branch.
   */
  const groups = new Map<string, BranchGroup>();
  for (const entry of entries) {
    /**
     Group key.
     */
    const key = `${entry.git}\u0000${entry.branch}`;
    /**
     Existing entries of the group.
     */
    const group = groups.get(key,);
    if (group === undefined) groups.set(
      key,
      [entry,],
    );
    else {
      /**
       Copy of the group with the new entry.
       */
      const nextGroup: BranchEntry[] = [
        ...group,
        entry,
      ];
      groups.set(
        key,
        nextGroup,
      );
    }
  }
  /**
   Catalog lines being edited.
   */
  const lines = options.text
    .split('\n',);
  /**
   Lookup function with the default remote caller.
   */
  const lsRemote = options.lsRemote ?? newestCommitOf;
  /**
   Mutation state shared with the group loop.
   */
  const state = { changed: false, };
  /**
   Repository and branch groups in map order.
   */
  const groupList = Array.from(groups.values(),);
  /**
   Newest commit for each group, fetched together.
   */
  const answers = await Promise.all(groupList.map(
    async function lookup(group: BranchGroup,): Promise<{
      readonly group: BranchGroup;
      readonly newest: LookupResult;
    }> {
      /**
       First entry of this repository and branch group.
       */
      const [first,] = group;
      if (first === undefined) return {
        group,
        newest: NO_ANSWER,
      };
      /**
       Newest commit the server named, or the no-answer sentinel.
       */
      const newest = await lsRemote(
        {
          git: first.git,
          branch: first.branch,
          repository: options.repository,
        },
      );
      return {
        group,
        newest,
      };
    },),);
  for (const answer of answers) {
    /**
     Entries of this repository and branch group.
     */
    const {
      group,
      newest
    } = answer;
    /**
     First entry of this repository and branch group.
     */
    const [first,] = group;
    if (first === undefined) continue;
    if (isNoAnswer(newest,)) {
      options.log(
        `${RUST_CATALOG_PATH}: ${group.map(function nameOf(entry,) {
          return entry.name;
        },)
          .join(', ',)}: no answer for branch ${first.branch} of ${first.git}; rev stays as it is`,
      );
      continue;
    }
    for (const entry of group) {
      if (entry.rev === newest) continue;
      /**
       Catalog line before the revision replacement.
       */
      const oldLine = lines[entry.index] ?? '';
      lines[entry.index] = oldLine.replace(
        `rev = "${entry.rev}"`,
        `rev = "${newest}"`,
      );
      state.changed = true;
      options.log(
        `${RUST_CATALOG_PATH}: ${entry.name}: rev ${entry.rev} -> ${newest} from branch ${entry.branch} of ${entry.git}`,
      );
    }
  }
  return {
    text: lines.join('\n',),
    changed: state.changed,
  };
}

/**
 Updates `rust-catalog.toml` in a repository.

 @param options - repository root, remote lookup and log sink

 @returns whether the file changed

 @example
 ```ts
 await updateCatalogBranchRevisions({ repository: '.', log: console.log, },);
 ```
 */
export async function updateCatalogBranchRevisions(options: {
  readonly repository: string;
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<LookupResult>;
  readonly log: (message: string,) => void;
},): Promise<boolean> {
  /**
   Catalog path in the repository.
   */
  const path = join(
    options.repository,
    RUST_CATALOG_PATH,
  );
  /**
   Catalog text before the update.
   */
  const before = await readFile(
    path,
    'utf8',
  );
  /**
   Update result.
   */
  const result = await moveBranchRevisions({
    text: before,
    repository: options.repository,
    ...(options.lsRemote === undefined ? {} : { lsRemote: options.lsRemote, }),
    log: options.log,
  },);
  if (!result.changed) return false;
  await writeFile(
    path,
    result.text,
    'utf8',
  );
  return true;
}

/**
 Writes one line of the step's report to standard output.

 @param message - line without a newline
 */
function journal(message: string,): void {
  process.stdout
    .write(`${message}\n`,);
}

/**
 Runs the step when invoked as a program, from the repository root.
 */
if ((process.argv[1] !== undefined) && (import.meta.url
  === pathToFileURL(process.argv[1],)
    .href)) {
  await updateCatalogBranchRevisions({
    repository: process.cwd(),
    log: journal,
  },);
}
