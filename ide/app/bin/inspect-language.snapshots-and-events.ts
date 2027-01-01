/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// snapshots and events for inspect-language.
import { join } from 'node:path';
import {
  lstat,
  readFile,
  readdir,
  readlink
} from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { base } from './inspect-language.disposable-fixtures.ts';
/**
 The application's private state, which holds each server's cargo and cache redirects, goes below the fixture.
 No cargo redirect is set here: the launch policy sets them inside the sandbox.
 */
export const env: NodeJS.ProcessEnv = {
  ...process.env,
  XDG_CACHE_HOME: join(
    base,
    'app-cache'
  )
};
delete env.CARGO_TARGET_DIR;
delete env.CARGO_BUILD_BUILD_DIR;
/**
 Every path with type, size, mode, times, link count, inode, content hash, and link target.
 */
type SnapshotEntry = {
  readonly mode: number;
  readonly size: number;
  readonly mtime: string;
  readonly ctime: string;
  readonly nlink: number;
  readonly ino: string;
  target?: string;
  sha256?: string;
};
/**
 The snapshot function.

 @param root - The root argument.

 @returns The snapshot result.

 @internal
 */
export async function snapshot(root: string): Promise<Record<string, SnapshotEntry>> {
  /**
   The entries value.
   */
  const entries: Record<string, SnapshotEntry> = {};
  /**
   The walk value.
   
   @param directory - The directory argument.
   */
  async function walk(directory: string): Promise< void > {
    for (const name of (await readdir(directory))
      .toSorted()) {
      /**
       The path value.
       */
      const path = join(
        directory,
        name
      );
      /**
       The stat value.
       */
      const stat = (await lstat(
        path,
        { bigint: true }
      ));
      /**
       The entry value.
       */
      const entry: SnapshotEntry = {
        mode: Number(stat.mode),
        size: Number(stat.size),
        mtime: String(stat.mtimeNs),
        ctime: String(stat.ctimeNs),
        nlink: Number(stat.nlink),
        ino: String(stat.ino)
      };
      if (stat.isSymbolicLink()) entry.target = (await readlink(path));
      else if (stat.isFile()) entry.sha256 = createHash('sha256')
        .update((await readFile(path)))
        .digest('hex');
      entries[path.slice(root.length + 1)] = entry;
      if (stat.isDirectory()) await walk(path);
    }
  }
  await walk(root);
  return entries;
}
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
export type LanguageTarget = {
  readonly path?: string;
  readonly outsideProject?: boolean;
  readonly range?: unknown;
  readonly sameDocument?: boolean
};
/**
 The LanguageReply type.
 */
export type LanguageReply = { readonly outcome: {
  readonly targets?: readonly LanguageTarget[];
  readonly text?: string
} };
/**
 The DiagnosticItem type.
 */
export type DiagnosticItem = {
  readonly source?: string;
  readonly code?: unknown
};
/**
 The StepResult type.
 */
export type StepResult = {
  readonly ready?: boolean;
  readonly matched?: boolean;
  readonly enough?: boolean;
  readonly within?: boolean;
  readonly delivered?: boolean
};
/**
 The LanguageEvent type.
 */
export type LanguageEvent = {
  readonly step?: unknown;
  readonly result?: StepResult;
  readonly reply?: LanguageReply;
  readonly hints?: {
    readonly items: readonly unknown[];
    readonly revision: number
  };
  readonly diagnostics?: { readonly items?: readonly DiagnosticItem[] };
  readonly done?: unknown;
  readonly fence?: unknown;
};
