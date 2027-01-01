#!/usr/bin/env node

/**
 Moves the `rust-catalog.toml` Git entries of each followed repository to that repository's newest branch commit.

 The catalog keeps only `git` and `rev`, so Cargo and file-enforcer read it as before. This program holds the branch
 names, finds every catalog line with a followed repository's `git` value and a `rev`, asks the server once per
 repository, and writes one commit into all of those lines. Other Git entries stay untouched.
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
 Promise adapter typed through Node's own contract.
 */
const promisifyExecFile: (original: typeof execFile,) => typeof execFile.__promisify__ = promisify;
/**
 `execFile` call without a shell.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);
/**
 Longest one `git ls-remote` may run.
 */
const LS_REMOTE_TIMEOUT_MS = 60_000;
/**
 Sentinel for a server that gave no answer.
 */
const NO_ANSWER: unique symbol = Symbol('NO_ANSWER from git ls-remote',);

/**
 Commit hash or the no-answer sentinel.
 */
export type LookupResult = string | typeof NO_ANSWER;
/**
 Repository-relative path of the Rust dependency catalog.
 */
export const RUST_CATALOG_PATH = 'rust-catalog.toml';

/**
 One repository and the branch whose newest commit its catalog entries follow.
 */
export type FollowedRepository = {
  readonly git: string;
  readonly branch: string;
};

/**
 The repositories whose catalog entries the daily update moves.
 */
export const FOLLOWED_REPOSITORIES: readonly FollowedRepository[] = [
  {
    git: 'https://github.com/mozilla/uniffi-rs',
    branch: 'main',
  },
  {
    git: 'https://github.com/Aquaticat/Symphonia',
    branch: 'main',
  },
  {
    git: 'https://github.com/Aquaticat/slint',
    branch: 'music-player',
  },
];

/**
 One catalog line with a `git` and `rev`.
 */
type CatalogEntry = {
  readonly index: number;
  readonly name: string;
  readonly rev: string;
};

/**
 One `git ls-remote` request.
 */
export type LsRemoteRequest = {
  readonly git: string;
  readonly branch: string;
  readonly repository: string;
  readonly log: (message: string,) => void;
};

/**
 Options of one catalog text update.
 */
export type MoveOptions = {
  readonly text: string;
  readonly repository: string;
  readonly followed?: readonly FollowedRepository[];
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<LookupResult>;
  readonly log: (message: string,) => void;
};

/**
 Says whether a lookup returned the no-answer sentinel.

 @param value - lookup result

 @returns whether the server gave no answer
 */
function isNoAnswer(value: LookupResult,): value is typeof NO_ANSWER {
  return value === NO_ANSWER;
}

/**
 Finds catalog lines with one repository's `git` value and a `rev`.

 @param text - `rust-catalog.toml` contents

 @param git - repository URL to find

 @returns entries in source order
 */
function entriesForRepository({
  text,
  git,
}: {
  readonly text: string;
  readonly git: string;
},): CatalogEntry[] {
  /**
   Entries found in source order.
   */
  const entries: CatalogEntry[] = [];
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
    /**
     Repository URL field.
     */
    const lineGit = /\bgit\s*=\s*"(?<url>[^"]+)"/u.exec(line,)
      ?.groups
      ?.url;
    if (lineGit !== git) continue;
    /**
     Pinned commit field.
     */
    const rev = /\brev\s*=\s*"(?<commit>[0-9a-f]{40})"/u.exec(line,)
      ?.groups
      ?.commit;
    if (rev === undefined) continue;
    entries.push({
      index,
      name,
      rev,
    },);
  }
  return entries;
}

/**
 Asks a Git server for the newest commit of one branch.

 @param request - repository URL, branch, working folder and log sink for the reason of a failed ask

 @returns the commit hash, or the no-answer sentinel

 @example
 ```ts
 await newestCommitOf({ git: 'file:///repo', branch: 'main', repository: '.', log: console.log, },);
 ```
 */
export async function newestCommitOf(request: LsRemoteRequest,): Promise<LookupResult> {
  try {
    /**
     `git ls-remote` output.
     */
    const result = await execFileAsync(
      'git',
      [
        'ls-remote',
        request.git,
        `refs/heads/${request.branch}`,
      ],
      {
        cwd: request.repository,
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
    request.log(`git ls-remote ${request.git} refs/heads/${request.branch} failed: ${String(error,)}`,);
    return NO_ANSWER;
  }
}

/**
 Moves every followed repository's catalog entries to the newest commit of its branch.

 @param options - catalog text, repository folder, followed list, remote lookup and log sink

 @returns the new catalog text and whether it changed

 @example
 ```ts
 await moveBranchRevisions({ text: '', repository: '.', log: console.log, },);
 ```
 */
export async function moveBranchRevisions(options: MoveOptions,): Promise<{
  readonly text: string;
  readonly changed: boolean;
}> {
  /**
   Repositories to follow.
   */
  const followed = options.followed ?? FOLLOWED_REPOSITORIES;
  /**
   Catalog lines being edited.
   */
  const lines = options.text
    .split('\n',);
  /**
   Entries and lookup of each followed repository.
   */
  const plans = followed.map(function planFor(repository: FollowedRepository,): {
    readonly repository: FollowedRepository;
    readonly entries: readonly CatalogEntry[];
  } {
    /**
     Catalog entries naming this repository.
     */
    const entries = entriesForRepository({
      text: options.text,
      git: repository.git,
    },);
    if (entries.length === 0) {
      throw new Error(
        `${RUST_CATALOG_PATH}: no catalogue entry names followed repository ${repository.git}`,
      );
    }
    return {
      repository,
      entries,
    };
  },);
  /**
   Lookup function with the default remote caller.
   */
  const lsRemote = options.lsRemote ?? newestCommitOf;
  /**
   Newest commit for each followed repository, fetched together.
   */
  const answers = await Promise.all(plans.map(async function lookup(plan,): Promise<{
    readonly repository: FollowedRepository;
    readonly entries: readonly CatalogEntry[];
    readonly newest: LookupResult;
  }> {
    /**
     Followed repository and its entries.
     */
    const {
      repository,
      entries,
    } = plan;
    /**
     Newest commit the server named, or the no-answer sentinel.
     */
    const newest = await lsRemote({
      git: repository.git,
      branch: repository.branch,
      repository: options.repository,
      log: options.log,
    },);
    return {
      repository,
      entries,
      newest,
    };
  },),);
  /**
   Whether any catalog line changed.
   */
  const state = { changed: false, };
  for (const answer of answers) {
    /**
     Followed repository, entries and newest commit.
     */
    const {
      repository,
      entries,
      newest,
    } = answer;
    if (isNoAnswer(newest,)) {
      /**
       Names of the repository's entries.
       */
      const names = entries
        .map(function nameOf(entry,) {
          return entry.name;
        },)
        .join(', ',);
      options.log(
        `${RUST_CATALOG_PATH}: ${names}: no answer for branch ${repository.branch} of ${repository.git}; rev stays as it is`,
      );
      continue;
    }
    for (const entry of entries) {
      if (entry.rev === newest) continue;
      lines[entry.index] = (lines[entry.index] ?? '').replace(
        `rev = "${entry.rev}"`,
        `rev = "${newest}"`,
      );
      state.changed = true;
      options.log(
        `${RUST_CATALOG_PATH}: ${entry.name}: rev ${entry.rev} -> ${newest} from branch ${repository.branch} of ${repository.git}`,
      );
    }
  }
  return {
    text: lines.join('\n',),
    changed: state.changed,
  };
}

/**
 Options of one repository catalog update.
 */
export type UpdateOptions = {
  readonly repository: string;
  readonly followed?: readonly FollowedRepository[];
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<LookupResult>;
  readonly log: (message: string,) => void;
};

/**
 Updates `rust-catalog.toml` in a repository.

 @param options - repository root, followed list, remote lookup and log sink

 @returns whether the file changed

 @example
 ```ts
 await updateCatalogBranchRevisions({ repository: '.', log: console.log, },);
 ```
 */
export async function updateCatalogBranchRevisions(options: UpdateOptions,): Promise<boolean> {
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
    ...(options.followed === undefined ? {} : { followed: options.followed, }),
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
 Writes one report line to standard output.

 @param message - line without a newline
 */
function journal(message: string,): void {
  process.stdout
    .write(`${message}\n`,);
}

if ((process.argv[1] !== undefined) && (import.meta.url
  === pathToFileURL(process.argv[1],)
    .href)) {
  await updateCatalogBranchRevisions({
    repository: process.cwd(),
    log: journal,
  },);
}
