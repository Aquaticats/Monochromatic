/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// cases and watched inodes for inspect-server-watches.
import { join } from 'node:path';
import {
  readFile,
  readdir,
  readlink,
  stat
} from 'node:fs/promises';
import { inotifyWatchInodes } from './inotify-fdinfo.ts';
import type { PlanStep } from './server-watch-steps.ts';
import {
  base,
  sampleSeconds
} from './inspect-server-watches.disposable-projects.ts';
import {
  rust,
  ts
} from './inspect-server-watches.project-trees.ts';
import { countDirectories } from './inspect-server-watches.process-watch-rows.ts';
/**
 The env value.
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
 The selected value.
 */
const selected = ((process.env
  .SERVER_WATCH_CASES
  === undefined) || (process.env
    .SERVER_WATCH_CASES
    === '')) ? undefined : new Set((process.env
      .SERVER_WATCH_CASES
      ?? '')
      .split(','));
/**
 Each change replaces the imported file's content; the next case writes the original back first.
 rust-analyzer's own analysis reports a call with the wrong number of arguments (mismatched-arg-count);
 `cargo check` runs only on save, so it is turned off here and cannot report the change by coincidence.
 */
const rustChange = {
  file: 'crates/c000/src/m00/mod.rs',
  original: 'pub fn value() -> u32 { 0 }\n',
  changed: 'pub fn value(extra: u32) -> u32 { extra }\n'
};
/**
 The rust native only value.
 */
const rustNativeOnly = '[language-server.rust-analyzer.config]\ncheckOnSave = false\n';
/**
 The ts change value.
 */
const tsChange = {
  file: 'src/g00/dep.ts',
  original: 'export const local: number = 1;\n',
  changed: 'export const other: number = 1;\n'
};
/**
 The WatchCase type.
 */
type WatchCase = {
  readonly name: string;
  readonly project: string;
  readonly file: string;
  readonly change?: {
    readonly file: string;
    readonly original: string;
    readonly changed: string
  };
  readonly forward?: boolean;
  readonly extra_languages?: string;
  readonly binary?: string;
};
/**
 The all cases value.
 */
const allCases: WatchCase[] = [
  {
    name: 'rust-production',
    project: rust,
    file: 'crates/c000/src/lib.rs',
    change: rustChange,
    forward: true,
    extra_languages: rustNativeOnly
  },
  {
    name: 'rust-no-forwarding',
    project: rust,
    file: 'crates/c000/src/lib.rs',
    change: rustChange,
    forward: false,
    extra_languages: rustNativeOnly
  },
  {
    name: 'typescript-production',
    project: ts,
    file: 'src/g00/f00.ts',
    change: tsChange,
    forward: true
  },
  {
    name: 'typescript-no-forwarding',
    project: ts,
    file: 'src/g00/f00.ts',
    change: tsChange,
    forward: false
  },
  ...(((process.env
    .SERVER_WATCH_BEFORE_BINARY
    !== undefined) && (process.env
      .SERVER_WATCH_BEFORE_BINARY
      !== '')) ? [
        {
          name: 'rust-before',
          project: rust,
          file: 'crates/c000/src/lib.rs',
          binary: process.env
            .SERVER_WATCH_BEFORE_BINARY
        },
        {
          name: 'typescript-before',
          project: ts,
          file: 'src/g00/f00.ts',
          binary: process.env
            .SERVER_WATCH_BEFORE_BINARY
        },
      ] : []),
];
/**
 SERVER_WATCH_ROUNDS repeats the selected cases in order, so two cases alternate and runs of one case can be compared.
 */
const rounds = Number(process.env
  .SERVER_WATCH_ROUNDS
  ?? '1');
/**
 The chosen value.
 */
const chosen = allCases.filter(function filterItem(item) {
  return (!selected) || selected.has(item.name); 
});
/**
 The cases value.
 */
export const cases: {
  project: string;
  file: string;
  change?: {
    readonly file: string;
    readonly original: string;
    readonly changed: string
  };
  forward?: boolean;
  extra_languages?: string;
  binary?: string;
  name: string
}[] = Array.from(
  { length: rounds },
  function _Callback(
    _,
    round
  ) {
    return chosen.map(function mapItem(item) {
      return ({
        ...item,
        name: rounds > 1 ? `${item.name  }-${  round + 1}` : item.name
      });
    });
  }
)
  .flat();
/**
 Directory inodes of each project, classified, so watched inodes can be named.
 
@param root - The root argument.
 
 @returns The classify result.
 */
async function classify(root: string): Promise< Map<number, string> > {
  /**
   The kinds value.
   */
  const kinds = new Map<number, string>();
  /**
   The walk value.
   */
  async function walk({
    directory,
    kind
  }: {
    readonly directory: string;
    readonly kind: string
  }): Promise< void > {
    for (const entry of (await readdir(
      directory,
      { withFileTypes: true }
    ))) {
      if ((!entry.isDirectory()) || entry.isSymbolicLink()) continue;
      /**
       The child value.
       */
      const child = join(
        directory,
        entry.name
      );
      /**
       The child kind value.
       */
      const childKind = kind !== 'source' ? kind : entry.name === 'target' ? 'target' : entry.name === '.git' ? 'git' : entry.name === 'node_modules' ? 'node_modules' : 'source';
      kinds.set(
        (await stat(child))
          .ino,
        childKind
      );
      await walk({
        directory: child,
        kind: childKind
      });
    }
  }
  kinds.set(
    (await stat(root))
      .ino,
    'source'
  );
  await walk({
    directory: root,
    kind: 'source'
  });
  return kinds;
}
/**
 The inodes value.
 */
export const inodes: Map<string, Map<number, string>> = new Map<string, Map<number, string>>([
  [
    rust,
    await classify(rust)
  ],
  [
    ts,
    await classify(ts)
  ]
]);
/**
 Watched inodes of one process, read from its inotify descriptors.
 
@param pid - The pid argument.
 
 @returns The watchedInodes result.

 @internal
 */
export async function watchedInodes(pid: number): Promise< number[] > {
  /**
   The found value.
   */
  const found: number[] = [];
  /**
   The fds value.
   */
  let fds: string[] = [];
  try {
    fds = (await readdir(`/proc/${  pid
     }/fd`));
  } catch (error) { return found; }
  for (const fd of fds) {
    /**
     The target value.
     */
    let target: string;
    try {
      target = (await readlink(`/proc/${  pid
       }/fd/${
       fd}`));
    } catch (error) { continue; }
    if (target !== 'anon_inode:inotify') continue;
    /**
     The info value.
     */
    let info = '';
    try {
      info = (await readFile(
        `/proc/${  pid
         }/fdinfo/${
         fd}`,
        'utf8'
      ));
    } catch (error) { continue; }
    found.push(...inotifyWatchInodes({ fdinfo: info }));
  }
  return found;
}
/**
 The summary value.
 */
export const summary: {
  readonly base: string;
  readonly directories: Record<string, number>;
  readonly sample_seconds: number;
  readonly cases: unknown[]
} = {
  base,
  directories: {
    rust: await countDirectories(rust),
    typescript: await countDirectories(ts)
  },
  sample_seconds: sampleSeconds,
  cases: [],
};
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
export type PlanStepWithAction = {
  readonly do: string;
  [field: string]: unknown
} & PlanStep;
