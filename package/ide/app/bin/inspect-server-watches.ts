#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Count the inotify watches the language servers take, confined as in production, on large disposable
// projects: a dependency-free Rust workspace of many crates with a filled `target` and `.git`, whose first
// crate also holds a `node_modules` as a package with both manifests does, and a TypeScript 7 project with a
// large `node_modules` and `.git`. Watched directories are classified by inode into source, target,
// `.git`, `node_modules`, and outside the project. Every process the headless Language module
// starts is sampled from /proc (inotify descriptors and their `wd:` lines) while the servers load.
// The IDE watches the project's source folders for the servers and forwards changes; each production case
// also changes a file the displayed file imports, outside the IDE, and waits for the displayed file's
// diagnostics to follow. The cases without forwarding are the positive control: the same change must leave
// the diagnostics stale. SERVER_WATCH_BEFORE_BINARY names an older ide-language-inspect build to measure as
// "before" (cases rust-before and typescript-before, which only open, wait SERVER_WATCH_BEFORE_SECONDS, and
// close, since older builds know fewer steps).
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import { spawn } from 'node:child_process';
import { execFileProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  readyFromEvents,
  stepEvent,
  stepOutcome,
  type PlanStep,
  type ServerEvent
} from './server-watch-steps.ts';
import {
  inotifyWatchCount,
  inotifyWatchInodes
} from './inotify-fdinfo.ts';
import { isProcessNumberName } from './process-number-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_3_000 value used by this script.
 */
const VALUE_3_000 = 3_000;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The VALUE_256 value used by this script.
 */
const VALUE_256 = 256;
/**
 The VALUE_40 value used by this script.
 */
const VALUE_40 = 40;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
/**
 The VALUE_25 value used by this script.
 */
const VALUE_25 = 25;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_500 value used by this script.
 */
const VALUE_500 = 500;

/**
 The binary value.
 */
const binary = resolve('target/debug/ide-language-inspect');
/**
 The store value.
 */
const store = join(
  (await execFileProcess(
    'pnpm',
    [
      'store',
      'path'
    ],
    { encoding: 'utf8' }
  ))
    .trim(),
  'links'
);
/**
 The typescript value.
 */
const typescript = await typescriptInStore({ store });
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The base value.
 */
const base = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-server-watches-'
  ))),
));
/**
 The results value.
 */
const results = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`SERVER_WATCHES_ARTIFACT=${  base}`);
/**
 Production cases wait for the servers to register watchers and for the baseline diagnostics before this
 pause, so it only has to cover the scan and the watches; an older build's rust-analyzer adds its own
 watches only after loading and building compile-time dependencies, which took up to 60 s on a loaded host.
 */
const sampleSeconds = Number(process.env
  .SERVER_WATCH_SECONDS
  ?? '20');
/**
 An older build's cases only open, wait, and close; its rust-analyzer needs the long wait to add its watches.
 */
const beforeSeconds = Number(process.env
  .SERVER_WATCH_BEFORE_SECONDS
  ?? '150');

/**
 The write function.
 */
async function write({
  root,
  relative,
  text
}: {
  readonly root: string;
  readonly relative: string;
  readonly text: string
}): Promise< void > {
  /**
   The target value.
   */
  const target = join(
    root,
    relative
  );
  (await mkdir(
    join(
      target,
      '..'
    ),
    { recursive: true }
  ));
  (await writeFile(
    target,
    text
  ));
}
/**
 The directories value.
 */
let directories = 0;
/**
 The folder function.
 */
async function folder({
  root,
  relative
}: {
  readonly root: string;
  readonly relative: string
}): Promise< void > {
  (await mkdir(
    join(
      root,
      relative
    ),
    { recursive: true }
  ));
  directories++;
}
/**
 Directories that should not affect results: a build tree and a git directory of realistic shape.
 
@param root - The root argument.
 */
async function filler(root: string): Promise<void> {
  for (let index = 0; index < VALUE_3_000; index++) (await folder({
    root,
    relative: `target/debug/build/dep-${
       String(index)
         .padStart(
        VALUE_4,
        '0'
        )
       }/out`
  }));
  for (let index = 0; index < VALUE_256; index++) (await folder({
    root,
    relative: `.git/objects/${
       index.toString(16)
         .padStart(
        2,
        '0'
        )}`
  }));
  (await folder({
    root,
    relative: '.git/refs/heads'
  }));
}

/**
 Rust: forty member crates of twenty-five module directories each, no dependencies, with a lockfile.
 */
const rust = join(
  base,
  'rust-workspace'
);
/**
 The crates value.
 */
const crates: string[] = [];
for (let crate = 0; crate < VALUE_40; crate++) {
  /**
   The name value.
   */
  const name = `c${
     String(crate)
       .padStart(
      VALUE_3,
      '0'
      )}`;
  crates.push(name);
  (await write({
    root: rust,
    relative: `crates/${  name
       }/Cargo.toml`,
    text: [
      '[package]',
      `name = "${  name
         }"`,
      'version = "0.1.0"',
      'edition = "2024"',
      ''
    ].join('\n')
  }));
  /**
   The modules value.
   */
  const modules: string[] = [];
  for (let module = 0; module < VALUE_25; module++) {
    /**
     The module name value.
     */
    const moduleName = `m${
       String(module)
         .padStart(
        2,
        '0'
        )}`;
    modules.push(`pub mod ${  moduleName
       };`);
    (await write({
      root: rust,
      relative: `crates/${  name
         }/src/${
         moduleName
         }/mod.rs`,
      text: `pub fn value() -> u32 { ${  module
         } }\n`
    }));
    directories++;
  }
  // The displayed file imports from another file; renaming the import there makes an unresolved import here.
  modules.push(
    'use crate::m00::value as first;',
    'pub fn uses() -> u32 { first() }'
  );
  (await write({
    root: rust,
    relative: `crates/${  name
       }/src/lib.rs`,
    text: `${modules.join('\n')  }\n`
  }));
}
// A package with both Cargo.toml and package.json keeps its JavaScript dependencies beside its sources.
for (let pkg = 0; pkg < MILLISECONDS_PER_SECOND; pkg++) (await folder({
  root: rust,
  relative: `crates/c000/node_modules/pkg-${
     String(pkg)
       .padStart(
      VALUE_4,
      '0'
      )
     }/lib`
}));
(await write({
  root: rust,
  relative: 'Cargo.toml',
  text: [
    '[workspace]',
    'resolver = "3"',
    `members = [${
       crates.map(function mapName(name) { return `"crates/${  name  }"`; })
         .join(', ')
       }]`,
    ''
  ].join('\n')
}));
// Confined, cargo cannot write a lockfile into the read-only project, so one is committed as real projects have.
(await write({
  root: rust,
  relative: 'Cargo.lock',
  text: [
    '# This file is automatically @generated by Cargo.',
    '# It is not intended for manual editing.',
    'version = 4',
    '',
    ...crates.flatMap(function flatMapName(name) { return [
      '[[package]]',
      `name = "${  name
       }"`,
      'version = "0.1.0"',
      ''
    ]; })
  ].join('\n')
}));
(await filler(rust));

/**
 TypeScript: forty source directories of twenty-five files that import from generated packages.
 */
const ts = join(
  base,
  'ts-project'
);
(await write({
  root: ts,
  relative: 'package.json',
  text: `${JSON.stringify(
    {
      name: 'watch-ts',
      private: true,
      type: 'module'
    },
    null,
    2
  )  }\n`
}));
(await write({
  root: ts,
  relative: 'tsconfig.json',
  text: `${JSON.stringify(
    {
      compilerOptions: {
        target: 'es2022',
        module: 'esnext',
        moduleResolution: 'bundler',
        strict: true,
        noEmit: true
      },
      include: ['src']
    },
    null,
    2
  )  }\n`
}));
for (let pkg = 0; pkg < VALUE_3_000; pkg++) {
  /**
   The name value.
   */
  const name = `pkg-${
     String(pkg)
       .padStart(
      VALUE_4,
      '0'
      )}`;
  (await write({
    root: ts,
    relative: `node_modules/${  name
       }/package.json`,
    text: `${JSON.stringify({
      name,
      version: '1.0.0',
      types: 'index.d.ts'
    })  }\n`
  }));
  (await write({
    root: ts,
    relative: `node_modules/${  name
       }/index.d.ts`,
    text: 'export declare const value: number;\n'
  }));
  (await folder({
    root: ts,
    relative: `node_modules/${  name
       }/lib`
  }));
}
for (let group = 0; group < VALUE_40; group++) {
  for (let file = 0; file < VALUE_25; file++) {
    /**
     The pkg value.
     */
    const pkg = `pkg-${
       String((group * VALUE_25) + file)
         .padStart(
        VALUE_4,
        '0'
        )}`;
    (await write({
      root: ts,
      relative: `src/g${
         String(group)
           .padStart(
          2,
          '0'
          )
         }/f${
         String(file)
           .padStart(
          2,
          '0'
          )
         }.ts`,
      text: `import { value } from "${  pkg
         }";\nexport const doubled: number = value * 2;\n`
    }));
  }
  directories++;
}
// The displayed file imports from another file; removing the export there makes an error here.
(await write({
  root: ts,
  relative: 'src/g00/dep.ts',
  text: 'export const local: number = 1;\n'
}));
(await write({
  root: ts,
  relative: 'src/g00/f00.ts',
  text: 'import { value } from "pkg-0000";\nimport { local } from "./dep";\nexport const doubled: number = value * 2 + local;\n'
}));
(await cp(
  typescript.compiler,
  join(
    ts,
    'node_modules',
    'typescript'
  ),
  { recursive: true }
));
(await cp(
  typescript.platformBinary,
  join(
    ts,
    'node_modules',
    '@typescript',
    'typescript-linux-x64'
  ),
  { recursive: true }
));
(await filler(ts));
/**
 The countDirectories function.

 @param root - The root argument.

 @returns The countDirectories result.
 */
async function countDirectories(root: string): Promise<number> {
  /**
   The count value.
   */
  let count = 0;
  /**
   The walk value.
   */
  const walk = async function directoryCallback(directory: string): Promise< void > {
    for (const entry of (await readdir(
      directory,
      { withFileTypes: true }
    ))) {
      if (entry.isDirectory() && (!entry.isSymbolicLink())) {
        count++;
        await walk(join(
          directory,
          entry.name
        ));
      }
    }
  };
  await walk(root);
  return count;
}

/**
 Every process below `root` (by parent links in /proc/<pid>/stat), with its inotify watch count.
 */
type WatchRow = {
  readonly pid: number;
  readonly comm: string;
  readonly instances: number;
  readonly watches: number
};
/**
 The descendants function.

 @param root - The root argument.

 @returns The descendants result.
 */
async function descendants(root: number | undefined): Promise< WatchRow[] > {
  // A process that did not start has no descendants.
  if (root === undefined) return [];
  /**
   The parents value.
   */
  const parents = new Map<number, number>();
  for (const pid of (await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })) {
    try {
      /**
       The stat value.
       */
      const stat = (await readFile(
        `/proc/${  pid
           }/stat`,
        'utf8'
      ));
      parents.set(
        Number(pid),
        Number(stat.slice(stat.lastIndexOf(')') + 2)
          .split(' ')[1])
      );
    } catch (error) { /* exited */ }
  }
  /**
   The found value.
   */
  const found = new Set<number>([root]);
  /**
   The grew value.
   */
  let grew = true;
  while (grew) {
    grew = false;
    for (const [pid, parent] of parents) {
      if (found.has(parent) && (!found.has(pid))) {
        found.add(pid);
        grew = true;
      }
    }
  }
  /**
   The rows value.
   */
  const rows: WatchRow[] = [];
  for (const pid of found) {
    /**
     The comm value.
     */
    let comm: string;
    /**
     The fds value.
     */
    let fds: string[];
    try {
      comm = (await readFile(
        `/proc/${  pid  }/comm`,
        'utf8'
      ))
        .trim();
      fds = (await readdir(`/proc/${  pid
         }/fd`));
    } catch (error) { continue; }
    /**
     The instances value.
     */
    let instances = 0;
    /**
     The watches value.
     */
    let watches = 0;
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
      instances++;
      try {
        watches += inotifyWatchCount({ fdinfo: (await readFile(
          `/proc/${  pid
           }/fdinfo/${
           fd}`,
          'utf8'
        )) });
      } catch (error) { /* closed */ }
    }
    rows.push({
      pid,
      comm,
      instances,
      watches
    });
  }
  return rows;
}

/**
 The env value.
 */
const env: NodeJS.ProcessEnv = {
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
const selected = process.env
  .SERVER_WATCH_CASES ? new Set(process.env
    .SERVER_WATCH_CASES
    .split(',')) : undefined;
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
  ...(process.env
    .SERVER_WATCH_BEFORE_BINARY ? [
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
const cases = Array.from(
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
  const walk = async function directoryCallback({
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
  };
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
const inodes = new Map<string, Map<number, string>>([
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
 */
async function watchedInodes(pid: number): Promise< number[] > {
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
const summary: {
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
type PlanStepWithAction = {
  readonly do: string;
  [field: string]: unknown
} & PlanStep;
for (const item of cases) {
  // The changed file starts each case with its original content, outside any watch the case can see.
  if (item.change) (await writeFile(
    join(
      item.project,
      item.change
        .file
    ),
    item.change
      .original
  ));
  /**
   The steps value.
   */
  const steps: PlanStepWithAction[] = item.change
    ? [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: 120
      },
      // A server registers its watchers once it has loaded the project; the IDE then scans and watches.
      ...(item.forward ? [{
        label: 'folders',
        do: 'folders',
        minimum: 1,
        seconds: 150
      }] : []),
      {
        label: 'baseline',
        do: 'diagnostics',
        minimum: 0,
        maximum: 0,
        seconds: 120
      },
      {
        label: 'load',
        do: 'sleep',
        milliseconds: sampleSeconds * MILLISECONDS_PER_SECOND
      },
      {
        label: 'change',
        do: 'write',
        file: item.change
          .file,
        text: item.change
          .changed
      },
      {
        label: 'updated',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: 60
      },
      {
        label: 'close',
        do: 'close'
      },
    ]
    : [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: 120
      },
      {
        label: 'load',
        do: 'sleep',
        milliseconds: beforeSeconds * MILLISECONDS_PER_SECOND
      },
      {
        label: 'close',
        do: 'close'
      },
    ];
  /**
   The plan value.
   */
  const plan = {
    project: item.project,
    ...(item.extra_languages ? { extra_languages: item.extra_languages } : {}),
    ...(item.change ? { forward_file_changes: item.forward } : {}),
    steps
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      plan,
      null,
      2
    )
  ));
  /**
   The run value.
   */
  const run = spawn(
    item.binary ?? binary,
    [planPath],
    {
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The stdout value.
   */
  let stdout = '';
  /**
   The stderr value.
   */
  let stderr = '';
  run.stdout
    .on(
    'data',
    function chunkCallback(chunk) { stdout += chunk; }
    );
  run.stderr
    .on(
    'data',
    function chunkCallback(chunk) { stderr += chunk; }
    );
  /**
   The done value.
   */
  const done = once(
    run,
    'exit'
  );
  /**
   The peaks value.
   */
  const peaks = new Map<string, {
    readonly comm: string;
    readonly instances: number;
    readonly watches: number
  }>();
  /**
   The sample start value.
   */
  const sampleStart = performance.now();
  /**
   The first watch seconds value.
   */
  let firstWatchSeconds: number | null = null;
  /**
   The kinds value.
   */
  const kinds: Record<string, Record<string, number>> = {};
  // The session's own process is the loop condition: its exit is what ends the sampling.
  while ((run.exitCode === null) && (run.signalCode === null)) {
    for (const row of (await descendants(run.pid))) {
      /**
       The key value.
       */
      const key = row.comm;
      /**
       The previous value.
       */
      const previous = peaks.get(key) ?? {
        comm: row.comm,
        instances: 0,
        watches: 0
      };
      peaks.set(
        key,
        {
          comm: row.comm,
          instances: Math.max(
            previous.instances,
            row.instances
          ),
          watches: Math.max(
            previous.watches,
            row.watches
          )
        }
      );
      if ((row.watches > 0) && (firstWatchSeconds === null)) firstWatchSeconds = Math.round((performance.now() - sampleStart) / MILLISECONDS_PER_SECOND);
      if ((row.watches > 0) && (row.watches >= previous.watches)) {
        /**
         The counted value.
         */
        const counted: Record<string, number> = {};
        for (const inode of (await watchedInodes(row.pid))) {
          /**
           The kind value.
           */
          const kind = inodes.get(item.project)
            ?.get(inode)
            ?? 'outside the project';
          counted[kind] = (counted[kind] ?? 0) + 1;
        }
        kinds[row.comm] = counted;
      }
    }
    await wait(VALUE_500);
  }
  /**
   The anonymous value.
   */
  const [status] = await done;
  (await writeFile(
    join(
      results,
      `${item.name  }.events.jsonl`
    ),
    stdout
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.stderr.txt`
    ),
    stderr
  ));
  /**
   The events value.
   */
  const events = stdout.split('\n')
    .filter(Boolean)
    .map(function mapLine(line): ServerEvent { return JSON.parse(line); });
  /**
   The ready value.
   */
  const ready = readyFromEvents({
    events,
    steps
  });
/**
   What each labelled step returned: `within` for waits, `folders` for the folder count.
 
@param label - The label argument.
 
 @returns The outcome result.
 */
  function outcome(label: string): ServerEvent['result'] {
    return stepOutcome({
      events,
      steps,
      label
    });
  }
/**
   The change step records when the file was written; the updated step records when the wait ended.
   */
  const updated = stepEvent({
    events,
    steps,
    label: 'updated'
  });
  /**
   The changed value.
   */
  const changed = stepEvent({
    events,
    steps,
    label: 'change'
  });
  /**
   The updated after value.
   */
  const updatedAfter = updated?.result
    ?.within
    && changed ? updated.ms - changed.ms : null;
  /**
   The processes value.
   */
  const processes = [...peaks.values()].toSorted(function sortLeft(
    left,
    right
  ) { return right.watches - left.watches; });
  /**
   The total watches value.
   */
  const totalWatches = processes.reduce(
    function reduceSum(
      sum,
      row
    ) { return sum + row.watches; },
    0
  );
  /**
   The record value.
   */
  const record = {
    name: item.name,
    exit: status,
    ready,
    total_watches: totalWatches,
    processes,
    watched_kinds: kinds,
    first_watch_seconds: firstWatchSeconds,
    folders: outcome('folders'),
    baseline: outcome('baseline'),
    updated: outcome('updated'),
    updated_after_ms: updatedAfter
  };
  summary.cases
    .push(record);
  console.log(JSON.stringify({
    name: record.name,
    exit: status,
    ready,
    total_watches: totalWatches,
    processes: processes.filter(function filterRow(row) { return row.instances > 0; })
      .map(function mapRow(row) { return `${row.comm  }=${  row.watches  } watches/${  row.instances  } instances`; })
      .join(', '),
    watched_kinds: kinds,
    folders: record.folders,
    baseline_within: record.baseline
      ?.within
      ?? null,
    updated_within: record.updated
      ?.within
      ?? null,
    updated_after_ms: updatedAfter
  }));
}
(await writeFile(
  join(
    results,
    'results.json'
  ),
  JSON.stringify(
    summary,
    null,
    2
  )
));
console.log(`directories: ${  JSON.stringify(summary.directories)}`);
console.log(`Server watch results: ${  join(
  results,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
