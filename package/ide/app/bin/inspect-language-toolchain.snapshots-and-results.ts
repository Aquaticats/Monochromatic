/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// snapshots and results for inspect-language-toolchain.
import {
  lstat,
  readFile,
  readdir,
  readlink
} from 'node:fs/promises';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import {
  base,
  outside,
  wanted
} from './inspect-language-toolchain.fixtures-and-toolchains.ts';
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
 The TreeDifference type.
 */
type TreeDifference = {
  readonly added: readonly string[];
  readonly removed: readonly string[];
  readonly changed: readonly string[]
};
/**
 The difference function.

 @returns The difference result.

 @internal
 */
export function difference({
  before,
  after
}: {
  readonly before: Record<string, SnapshotEntry>;
  readonly after: Record<string, SnapshotEntry>
}): TreeDifference { return {
  added: Object.keys(after)
    .filter(function filterKey(key) { return !(key in before); }),
  removed: Object.keys(before)
    .filter(function filterKey(key) { return !(key in after); }),
  changed: Object.keys(after)
    .filter(function filterKey(key) { return (key in before) && (JSON.stringify(before[key]) !== JSON.stringify(after[key])); }),
}; }
/**
 The unchanged function.

 @param tree - The tree argument.

 @returns The unchanged result.

 @internal
 */
export function unchanged(tree: TreeDifference): boolean {
  return (tree.added
    .length
    === 0) && (tree.removed
      .length
      === 0)
    && (tree.changed
      .length
      === 0);
}

/**
 Processes of the fixtures: a working directory inside a fixture.
 
 @returns The leftovers result.

 @internal
 */
export async function leftovers(): Promise<Promise<string[]>[]> {
  return (await readdir('/proc'))
    .filter(function filterName(name) { return /^\d+$/u.test(name); })
    .flatMap(async function flatMapPid(pid) {
      try {
      /**
       The cwd value.
       */
        const cwd = (await readlink(join(
          '/proc',
          pid,
          'cwd'
        )));
      /**
       The command value.
       */
        const command = (await readFile(
          join(
            '/proc',
            pid,
            'cmdline'
          ),
          'utf8'
        )).split('\0')
          .join(' ')
          .trim();
      /**
       The inside value.
       */
        const inside = cwd.startsWith(base) || cwd.startsWith(outside);
        return inside ? [`${pid  } ${  cwd  } ${  command}`] : [];
      } catch (error) { return []; }
    });
}

/**
 The summary value.
 */
export const summary: {
  readonly base: string;
  readonly outside: string;
  readonly tools: readonly string[];
  readonly cases: unknown[]
} = {
  base,
  outside,
  tools: wanted,
  cases: []
};
/**
 The failed value.
 */
export const failed = { happened: false };
/**
 The report function.

 @internal
 */
export function report({
  name,
  passed
}: {
  readonly name: string;
  readonly passed: boolean
}): void {
  if (!passed) failed.happened = true;
  console.log((passed ? 'PASS ' : 'FAIL ') + name);
}
/**
 The application's private state goes below the fixture. The launcher-like PATH replaces the shell's.
 
@param path - The path argument.
 
 @returns The environment result.

 @internal
 */
export function environment(path: string): NodeJS.ProcessEnv {
  return {
    ...process.env,
    PATH: path,
    XDG_CACHE_HOME: join(
      base,
      'app-cache'
    )
  };
}
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
export type LookupEvent = {
  readonly step?: unknown;
  readonly result?: {
    readonly ready?: boolean;
    readonly matched?: boolean
  };
  readonly reply?: { readonly outcome: { readonly text?: string } };
  readonly diagnostics?: { readonly items?: readonly {
    readonly source?: string;
    readonly message?: string
  }[] };
};
/**
 The noticeText function.

 @param events - The events argument.

 @returns The noticeText result.

 @internal
 */
export function noticeText(events: readonly LookupEvent[]): string {
  return events.flatMap(function flatMapEvent(event) {
    return (event.diagnostics ? [event.diagnostics] : []); 
  })
    .flatMap(function flatMapDiagnostics(diagnostics) { return diagnostics.items ?? []; })
    .filter(function filterItem(item) { return item.source === 'language support'; })
    .map(function mapItem(item) { return item.message; })
    .join('\n');
}
