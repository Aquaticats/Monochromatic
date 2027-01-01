/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// observation helpers for inspect-language-confinement.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import {
  lstat,
  readFile,
  readdir,
  readlink,
  stat
} from 'node:fs/promises';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { isProcessNumberName } from './process-number-name.ts';
import { projectStateDirectoryName } from './project-state-directory-name.ts';
import { pathExists } from './async-file-system.ts';
import { isCredentialEnvironmentName } from './credential-environment-name.ts';
import {
  VALUE_4,
  base,
  HEX_CB_F2_9C_E4_84_22_23_25N,
  BIGINT_DEFAULT_MASK,
  BIGINT_ALL_BITS
} from './inspect-language-confinement.fixtures.ts';

/**
 Assert a parsed probe document.

 @param value - The parsed probe JSON.

 @returns Whether the value matches the shape.

 @internal
 */
function assertProbeDocument(value: unknown): value is ProbeDocument {
  return isJsonObject(value) && Array.isArray(value.results);
}
/**
 region observation helpers
 Every path with type, size, mode, times, link count, inode, content hash, and link target.
 */
export type SnapshotEntry = {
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
      const metadata = (await lstat(
        path,
        { bigint: true }
      ));
      /**
       The entry value.
       */
      const entry: SnapshotEntry = {
        mode: Number(metadata.mode),
        size: Number(metadata.size),
        mtime: String(metadata.mtimeNs),
        ctime: String(metadata.ctimeNs),
        nlink: Number(metadata.nlink),
        ino: String(metadata.ino)
      };
      if (metadata.isSymbolicLink()) entry.target = (await readlink(path));
      else if (metadata.isFile()) entry.sha256 = createHash('sha256')
        .update((await readFile(path)))
        .digest('hex');
      entries[path.slice(root.length)] = entry;
      if (metadata.isDirectory()) await walk(path);
    }
  }
  await walk(root);
  return entries;
}
/**
 The TreeDiff type.
 */
type TreeDiff = {
  readonly added: readonly string[];
  readonly removed: readonly string[];
  readonly changed: readonly string[]
};
/**
 The treeDiff function.

 @returns The treeDiff result.

 @internal
 */
export function treeDiff({
  before,
  after
}: {
  readonly before: Record<string, SnapshotEntry>;
  readonly after: Record<string, SnapshotEntry>
}): TreeDiff { return {
  added: Object.keys(after)
    .filter(function filterKey(key) { return !(key in before); }),
  removed: Object.keys(before)
    .filter(function filterKey(key) { return !(key in after); }),
  changed: Object.keys(after)
    .filter(function filterKey(key) { return (key in before) && (JSON.stringify(before[key]) !== JSON.stringify(after[key])); }),
}; }
/**
 Processes carrying the session marker in their environment.
 
@param marker - The marker argument.
 
 @returns The marked result.

 @internal
 */
export async function marked(marker: string): Promise< string[] > {
  /**
   The candidates value.
   */
  const candidates = (await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); });
  /**
   The flags value.
   */
  const flags = await Promise.all(candidates.map(async function hasMarker(pid) {
    try {
      return (await readFile(
        join(
          '/proc',
          pid,
          'environ'
        ),
        'latin1'
      )).includes(`IDE_LANGUAGE_SESSION=${  marker}`);
    } catch (error) { return false; }
  }));
  return candidates.filter(function keepMarked(
    _pid,
    index
  ) { return flags[index] === true; });
}
/**
 The sleep function.

 @param milliseconds - The milliseconds argument.

 @returns The sleep result.

 @internal
 */
export function sleep(milliseconds: number): 'ok' | 'not-equal' | 'timed-out' {
  return Atomics.wait(
    new Int32Array(new SharedArrayBuffer(VALUE_4)),
    0,
    0,
    milliseconds
  );
}
/**
 The state root value.
 */
export const stateRoot: string = join(
  base,
  'app-cache',
  'monochromatic-ide',
  'language'
);
/**
 The private state directory the application derives for one server and project:
 `<state root>/<project name>-<FNV-1a 64 of the project path>/<server>`, computed independently here.
 
 @returns The stateOf result.

 @internal
 */
export function stateOf({
  project,
  server,
  root = stateRoot
}: {
  readonly project: string;
  readonly server: string;
  readonly root?: string
}): string {
  /**
   The hash value.
   */
  const hash = Buffer.from(project)
    .reduce(
    function foldHash(
      current,
      byte
    ) {
      return ((current ^ BigInt(byte)) * BIGINT_DEFAULT_MASK) & BIGINT_ALL_BITS;
    },
    HEX_CB_F2_9C_E4_84_22_23_25N
    );
  /**
   The name value.
   */
  const name = projectStateDirectoryName(project);
  return join(
    root,
    `${name
       }-${
       hash.toString(16)
         .padStart(
          16,
          '0'
        )}`,
    server
  );
}
/**
 The host path of the private /tmp of the most recent run for one server's state directory. Each process binds its own
 `tmp-<process id>-<nonce>` directory as /tmp; a process that ended leaves it until a later launch removes it, and a
 run of this script ends before the next starts, so the newest one is the run just made.
 
@param state - The state argument.
 
 @returns The scratchOf result.

 @internal
 */
export async function scratchOf(state: string): Promise< string > {
  /**
   The names value.
   */
  const names = ((await pathExists(state)) ? (await readdir(state)) : []).filter(function filterName(name) {
    return /^tmp-\d+-[0-9a-f]+$/u.test(name); 
  });
  /**
   The newest value.
   */
  const entries = await Promise.all(names.map(async function mapName(name): Promise<{
    readonly name: string;
    readonly at: number
  }> {
    return ({
      name,
      at: (await stat(join(
        state,
        name
      ))).mtimeMs
    });
  }));
  /**
   The newest value.
   */
  const [newest] = entries.toSorted(function sortLeft(
    left,
    right
  ) { return right.at - left.at; });
  return join(
    state,
    newest?.name ?? 'tmp'
  );
}
/**
 One probe report written by the escape probe script, and the attempts it records.
 */
type ProbeResult = {
  readonly label: string;
  readonly ok?: boolean;
  readonly code?: string;
  readonly stderr?: string
};
/**
 The ProbeDocument type.
 */
export type ProbeDocument = {
  readonly who: string;
  readonly results: readonly ProbeResult[];
  readonly writableMounts?: readonly string[];
  readonly environment: readonly string[]
};
/**
 The probeDocuments function.

 @param directory - The directory argument.

 @returns The probeDocuments result.

 @internal
 */
export async function probeDocuments(directory: string): Promise< ProbeDocument[] > {
  return await Promise.all(((await pathExists(directory)) ? (await readdir(directory)) : [])
    .filter(function filterName(name) { return name.startsWith('probe-') && name.endsWith('.json'); })
    .map(async function mapName(name): Promise<ProbeDocument> {
      /**
       The probe document text.
       */
      const text = (await readFile(
        join(
          directory,
          name
        ),
        'utf8'
      ));
      return parseJsonAs({
        text,
        guard: assertProbeDocument
      });
    }));
}
/**
 The tomlTable function.

 @param variables - The variables argument.

 @returns The tomlTable result.

 @internal
 */
export function tomlTable(variables: Readonly<Record<string, string>>): string {
  return `{ ${
   Object.entries(variables)
     .map(function mapName([name, value]: readonly [
       string,
       string
     ]) { return `${name  } = ${  JSON.stringify(value)}`; })
     .join(', ')
   } }`;
}
/**
 The credential names value.
 */
export const credentialNames: string[] = Object.keys(process.env)
  .filter(function filterName(name) { return isCredentialEnvironmentName(name); });
/**
 The host namespaces value.
 */
export const hostNamespaces: Record<string, string> = Object.fromEntries(
  await Promise.all([
    'user',
    'pid',
    'net',
    'mnt'
  ].map(async function mapKind(kind: string): Promise<[
    string,
    string
  ]> { return [
    kind,
    (await readlink(`/proc/self/ns/${  kind}`))
  ]; })),
);
// endregion
/**
 The offsetOf function.

 @returns The offsetOf result.

 @internal
 */
export function offsetOf({
  text,
  needle,
  within = 0
}: {
  readonly text: string;
  readonly needle: string;
  readonly within?: number
}): number {
  /**
   The index value.
   */
  const index = text.indexOf(needle);
  if (index === (-1)) throw new Error(`fixture text lacks ${  needle}`);
  return Array.from(text.slice(
    0,
    index
  ))
    .length
    + within;
}
