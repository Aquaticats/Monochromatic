#!/usr/bin/env node

/**
 Moves every `rust-catalog.toml` Git entry that names a `branch` to that branch's newest commit.

 The entry's `rev` stays the commit that Cargo manifests and lock files build. `branch` only tells this daily-update
 step where to take the next `rev` from. Entries sharing one repository and branch get one and the same commit.
 When the server gives no answer the entry stays as it was, one line says so, and the update goes on.

 @module
 */

import { execFile, } from 'node:child_process';
import { readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { promisify, } from 'node:util';

/**
 The `execFile` call without a shell.
 */
const execFileAsync = promisify(execFile,);

/**
 Longest one `git ls-remote` may run before the entry counts as having no answer.
 */
const LS_REMOTE_TIMEOUT_MS = 60_000;

/**
 Repository-relative path of the Rust dependency catalog this step edits.
 */
export const RUST_CATALOG_PATH = 'rust-catalog.toml';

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
 Finds the branch-carrying entries of a catalog text.

 @param text - `rust-catalog.toml` contents

 @returns entries in source order
 */
export function branchEntriesOf(text: string,): BranchEntry[] {
  const entries: BranchEntry[] = [];
  const lines = text.split('\n',);
  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index] ?? '';
    const name = /^\s*([A-Za-z0-9_-]+)\s*=\s*\{/u.exec(line,)?.[1];
    if (name === undefined) continue;
    if (!/\bbranch\s*=\s*"/u.test(line,)) continue;
    const git = /\bgit\s*=\s*"([^"]+)"/u.exec(line,)?.[1];
    const rev = /\brev\s*=\s*"([0-9a-f]{40})"/u.exec(line,)?.[1];
    const branch = /\bbranch\s*=\s*"([^"]+)"/u.exec(line,)?.[1];
    if (git === undefined || rev === undefined || branch === undefined) continue;
    entries.push({ index, name, git, rev, branch, },);
  }
  return entries;
}

/**
 Asks a Git server for the newest commit of one branch.

 @param request - repository URL, branch and working folder

 @returns the commit hash, or `undefined` when the server gave no answer

 @throws Never; failures become `undefined`
 */
export async function newestCommitOf({
  git,
  branch,
  repository,
}: LsRemoteRequest,): Promise<string | undefined> {
  try {
    const result = await execFileAsync(
      'git',
      ['ls-remote', git, `refs/heads/${branch}`,],
      { cwd: repository, timeout: LS_REMOTE_TIMEOUT_MS, },
    );
    const line = `${result.stdout}\n`.split('\n',)[0] ?? '';
    const commit = line.split('\t',)[0] ?? '';
    if (!/^[0-9a-f]{40}$/u.test(commit,)) return undefined;
    return commit;
  } catch {
    return undefined;
  }
}

/**
 Updates a catalog text's branch entries from their Git branches.

 @param options - catalog text, repository folder, remote lookup and log sink

 @returns the new catalog text and whether it changed
 */
export async function moveBranchRevisions({
  text,
  repository,
  lsRemote = newestCommitOf,
  log,
}: {
  readonly text: string;
  readonly repository: string;
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<string | undefined>;
  readonly log: (message: string,) => void;
},): Promise<{ readonly text: string; readonly changed: boolean; }> {
  const entries = branchEntriesOf(text,);
  if (entries.length === 0) return { text, changed: false, };
  const groups = new Map<string, BranchEntry[]>();
  for (const entry of entries) {
    const key = `${entry.git}\u0000${entry.branch}`;
    const group = groups.get(key,);
    if (group === undefined) groups.set(key, [entry,],);
    else group.push(entry,);
  }
  const lines = text.split('\n',);
  let changed = false;
  for (const group of groups.values()) {
    const first = group[0];
    if (first === undefined) continue;
    const newest = await lsRemote({ git: first.git, branch: first.branch, repository, },);
    if (newest === undefined) {
      log(
        `${RUST_CATALOG_PATH}: ${group.map(entry => entry.name,).join(', ')}: no answer for branch ${first.branch} of ${first.git}; rev stays as it is`,
      );
      continue;
    }
    for (const entry of group) {
      if (entry.rev === newest) continue;
      const oldLine = lines[entry.index] ?? '';
      lines[entry.index] = oldLine.replace(
        new RegExp(`\\brev\\s*=\\s*"${entry.rev}"`, 'u',),
        `rev = "${newest}"`,
      );
      changed = true;
      log(
        `${RUST_CATALOG_PATH}: ${entry.name}: rev ${entry.rev} -> ${newest} from branch ${entry.branch} of ${entry.git}`,
      );
    }
  }
  return { text: lines.join('\n',), changed, };
}

/**
 Updates `rust-catalog.toml` in a repository.

 @param options - repository root, remote lookup and log sink

 @returns whether the file changed
 */
export async function updateCatalogBranchRevisions({
  repository,
  lsRemote = newestCommitOf,
  log,
}: {
  readonly repository: string;
  readonly lsRemote?: (request: LsRemoteRequest,) => Promise<string | undefined>;
  readonly log: (message: string,) => void;
},): Promise<boolean> {
  const path = join(repository, RUST_CATALOG_PATH,);
  const before = await readFile(path, 'utf8',);
  const result = await moveBranchRevisions({
    text: before,
    repository,
    lsRemote,
    log,
  },);
  if (!result.changed) return false;
  await writeFile(path, result.text, 'utf8',);
  return true;
}

/**
 Runs the step when invoked as a program, from the repository root.
 */
if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1],).href) {
  await updateCatalogBranchRevisions({
    repository: process.cwd(),
    log: message => process.stdout.write(`${message}\n`,),
  },);
}
