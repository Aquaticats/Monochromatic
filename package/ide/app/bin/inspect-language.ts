#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Real-server checks of the headless Language module: all five feature paths, an external reload,
// and the stale-reply case, against disposable TypeScript and Rust projects on the host.
// Servers run with the production launch policy, confined by bubblewrap, so the project trees
// are compared before and after: only the file the plan itself rewrites may change.
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
import { createHash } from 'node:crypto';
import {
  cp,
  lstat,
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
import { isProcessNumberName } from './process-number-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;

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
 The private agent scratch root, not /tmp: the sandbox replaces /tmp, so a project there is refused.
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
 Language servers report resolved paths, so the fixture root is resolved up front.
 */
const base = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-language-inspect-'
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
console.log(`LANGUAGE_INSPECT_ARTIFACT=${  base}`);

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
 Character offset (Unicode scalar values, as the application counts) of `needle` plus `within` characters.
 
 @returns The offsetOf result.
 */
function offsetOf({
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
  return [...text.slice(
    0,
    index
  )].length + within;
}

/**
 TypeScript project. An accented letter and an astral character precede the call on its line,
 so UTF-8, UTF-16, and character columns all differ.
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
      name: 'inspect-ts',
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
      include: ['src'],
    },
    null,
    2
  )  }\n`
}));
(await write({
  root: ts,
  relative: 'src/greet.ts',
  text: [
    '/** Build a greeting for one name. */',
    'export function greet(name: string): string {',
    '  return `hello ${name}`;',
    '}',
    ''
  ].join('\n')
}));
/**
 The ts main value.
 */
const tsMain = [
  'import { greet } from "./greet";',
  '',
  'const label = "héllo 😀"; const message = greet("wörld");',
  'const count: number = "not a number";',
  'const biggest = Math.max(1, 2);',
  'console.log(label, message, count, biggest);',
  '',
].join('\n');
(await write({
  root: ts,
  relative: 'src/main.ts',
  text: tsMain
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

/**
 Dependency-free Rust project of the same shape: a cross-file definition, a type error, a standard-library type.
 */
const rust = join(
  base,
  'rust-project'
);
(await write({
  root: rust,
  relative: 'Cargo.toml',
  text: [
    '[package]',
    'name = "inspect-rust"',
    'version = "0.1.0"',
    'edition = "2024"',
    '',
    '[workspace]',
    ''
  ].join('\n')
}));
// A committed lockfile, as real projects have: confined, cargo cannot write one into the read-only project,
// and without it rust-analyzer skips `cargo check`, so no rustc diagnostics would arrive.
(await write({
  root: rust,
  relative: 'Cargo.lock',
  text: [
    '# This file is automatically @generated by Cargo.',
    '# It is not intended for manual editing.',
    'version = 4',
    '',
    '[[package]]',
    'name = "inspect-rust"',
    'version = "0.1.0"',
    ''
  ].join('\n')
}));
(await write({
  root: rust,
  relative: 'src/shape.rs',
  text: [
    '/// Multiply width by height.',
    'pub fn area(width: u32, height: u32) -> u32 {',
    '    width * height',
    '}',
    ''
  ].join('\n')
}));
/**
 The rust main value.
 */
const rustMain = [
  'mod shape;',
  '',
  'use shape::area;',
  '',
  'fn main() {',
  '    let label = "héllo 😀"; let total = area(2, 3);',
  '    let wrong: u32 = "not a number";',
  '    let name = String::new();',
  '    println!("{label} {total} {wrong} {name}");',
  '}',
  '',
].join('\n');
(await write({
  root: rust,
  relative: 'src/main.rs',
  text: rustMain
}));

/**
 One plan per language. `fixed` removes the type error and shifts every later position by one line.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  readonly file?: string;
  [field: string]: unknown;
};
/**
 The LanguagePlan type.
 */
type LanguagePlan = {
  readonly project: string;
  readonly steps: readonly PlanStep[];
};
/**
 The plan function.

 @returns The plan result.
 */
function plan({
  project,
  file,
  text,
  call,
  external,
  wrong,
  right,
  warm,
  settle
}: {
  readonly project: string;
  readonly file: string;
  readonly text: string;
  readonly call: string;
  readonly external: string;
  readonly wrong: string;
  readonly right: string;
  readonly warm: number;
  readonly settle: number;
}): LanguagePlan {
  /**
   The fixed value.
   */
  const fixed = `// reloaded\n${  text.replace(
    wrong,
    right
  )}`;
  /**
   The broken value.
   */
  const broken = `// reloaded twice\n${  text}`;
  return {
    project,
    steps: [
      {
        label: 'open',
        do: 'open',
        file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: warm
      },
      {
        label: 'hover',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'definition',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'references',
        do: 'request',
        kind: 'references',
        at: offsetOf({
          text,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'external',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text,
          needle: external,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'blank',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text,
          needle: '\n\n',
          within: 1
        }),
        until: 'empty',
        seconds: warm
      },
      {
        label: 'hints',
        do: 'hints',
        first: 0,
        visible: 40,
        minimum: 1,
        seconds: warm
      },
      {
        label: 'diagnostics',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: warm
      },
      {
        label: 'reload',
        do: 'reload',
        text: fixed
      },
      {
        label: 'hover-reloaded',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'definition-reloaded',
        do: 'request',
        kind: 'definition',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        until: 'locations',
        seconds: warm
      },
      {
        label: 'hints-reloaded',
        do: 'hints',
        first: 0,
        visible: 40,
        minimum: 1,
        seconds: warm
      },
      // An empty set is published at the reload itself, so the fix is judged only after the servers had time to answer.
      {
        label: 'settle',
        do: 'sleep',
        milliseconds: settle
      },
      {
        label: 'diagnostics-fixed',
        do: 'diagnostics',
        minimum: 0,
        maximum: 0,
        seconds: 1
      },
      {
        label: 'stale',
        do: 'stale',
        at: offsetOf({
          text: fixed,
          needle: call,
          within: 1
        }),
        text: broken,
        settle: 4_000
      },
      {
        label: 'hover-restored',
        do: 'request',
        kind: 'hover',
        at: offsetOf({
          text: broken,
          needle: call,
          within: 1
        }),
        until: 'hover',
        seconds: warm
      },
      {
        label: 'diagnostics-restored',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: warm
      },
      {
        label: 'close',
        do: 'close'
      },
    ],
  };
}
/**
 The LanguageCase type.
 */
type LanguageCase = {
  readonly name: string;
  readonly plan: LanguagePlan;
  readonly definition: string;
  readonly external: string;
  readonly externalOutside: boolean;
  readonly hover: string;
  readonly diagnostic: string;
  readonly compilerSource?: string;
};
/**
 The cases value.
 */
const cases: LanguageCase[] = [
  {
    name: 'typescript',
    plan: plan({
      project: ts,
      file: 'src/main.ts',
      text: tsMain,
      call: 'greet("wörld")',
      external: 'max(1, 2)',
      wrong: '"not a number"',
      right: '7',
      warm: 60,
      settle: 5_000
    }),
    definition: 'src/greet.ts',
    external: 'lib.es5.d.ts',
    externalOutside: false,
    hover: 'greet',
    diagnostic: '2322',
  },
  {
    name: 'rust',
    plan: plan({
      project: rust,
      file: 'src/main.rs',
      text: rustMain,
      call: 'area(2, 3)',
      external: 'String::new',
      wrong: '"not a number"',
      right: '7',
      warm: 120,
      settle: 15_000
    }),
    definition: 'src/shape.rs',
    external: 'string.rs',
    externalOutside: true,
    hover: 'area',
    diagnostic: 'E0308',
    compilerSource: 'rustc',
  },
];

/**
 Processes whose working directory is inside the fixture, read from /proc.
 
 @returns The leftovers result.
 */
async function leftovers() {
  return (await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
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
        return cwd.startsWith(base) ? [`${pid  } ${  cwd  } ${  (await readFile(
        join(
          '/proc',
          pid,
          'comm'
        ),
        'utf8'
      )).trim()}`] : [];
      } catch (error) { return []; }
    });
}

/**
 The version function.

 @returns The version result.
 */
async function version({
  command,
  args
}: {
  readonly command: string;
  readonly args: readonly string[]
}): Promise<string> { return ((await spawnProcess(
  command,
  args,
  { encoding: 'utf8' }
))
  .stdout
  ?? '').trim(); }
/**
 The summary value.
 */
const summary: {
  readonly base: string;
  readonly versions: Record<string, string>;
  readonly cases: unknown[]
} = {
  base,
  versions: {
    rustAnalyzer: (await version({
      command: 'rust-analyzer',
      args: ['--version']
    })),
    node: (await version({
      command: 'node',
      args: ['--version']
    })),
    typescript: JSON.parse((await readFile(
      join(
        ts,
        'node_modules',
        'typescript',
        'package.json'
      ),
      'utf8'
    )))
      .version,
  },
  cases: [],
};
/**
 The application's private state, which holds each server's cargo and cache redirects, goes below the fixture.
 No cargo redirect is set here: the launch policy sets them inside the sandbox.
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
 */
async function snapshot(root: string): Promise<Record<string, SnapshotEntry>> {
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
type LanguageTarget = {
  readonly path?: string;
  readonly outsideProject?: boolean;
  readonly range?: unknown;
  readonly sameDocument?: boolean
};
/**
 The LanguageReply type.
 */
type LanguageReply = { outcome: {
  readonly targets?: readonly LanguageTarget[];
  readonly text?: string
} };
/**
 The DiagnosticItem type.
 */
type DiagnosticItem = {
  readonly source?: string;
  readonly code?: unknown
};
/**
 The StepResult type.
 */
type StepResult = {
  readonly ready?: boolean;
  readonly matched?: boolean;
  readonly enough?: boolean;
  readonly within?: boolean;
  readonly delivered?: boolean
};
/**
 The LanguageEvent type.
 */
type LanguageEvent = {
  readonly step?: unknown;
  readonly result?: StepResult;
  readonly reply?: LanguageReply;
  readonly hints?: {
    readonly items: readonly unknown[];
    readonly revision: number
  };
  readonly diagnostics?: { items?:readonly DiagnosticItem[] };
  readonly done?: unknown;
  readonly fence?: unknown;
};
/**
 The failed value.
 */
let failed = false;
for (const item of cases) {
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
      item.plan,
      null,
      2
    )
  ));
/**
   node_modules is a read-only copy for the TypeScript server; its tree is compared too.
   */
  const before = await snapshot(item.plan
    .project);
  /**
   The run value.
   */
  const run = (await spawnProcess(
    binary,
    [planPath],
    {
      encoding: 'utf8',
      env,
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  /**
   The after value.
   */
  const after = await snapshot(item.plan
    .project);
  /**
   The tree value.
   */
  const tree = {
    added: Object.keys(after)
      .filter(function filterKey(key) { return !(key in before); }),
    removed: Object.keys(before)
      .filter(function filterKey(key) { return !(key in after); }),
    changed: Object.keys(after)
      .filter(function filterKey(key) { return (key in before) && (JSON.stringify(before[key]) !== JSON.stringify(after[key])); }),
  };
  (await writeFile(
    join(
      results,
      `${item.name  }.events.jsonl`
    ),
    run.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.stderr.txt`
    ),
    run.stderr ?? ''
  ));
  if (run.error) throw run.error;
  /**
   The events value.
   */
  const events = (run.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LanguageEvent { return JSON.parse(line); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The indexOf function.
  
   @param label - The label argument.
  
   @returns The indexOf result.
   */
  function indexOf(label: string): number {
    return item.plan
      .steps
      .findIndex(function findIndexStep(step) { return step.label === label; });
  }
  /**
   The result function.
  
   @param label - The label argument.
  
   @returns The result result.
   */
  function result(label: string): StepResult {
    return steps[indexOf(label)]
      ?.result
      ?? {};
  }
/**
   Position in the event stream of a step record, or -1 when the plan has no such step or the run recorded none.
 
@param event - The event argument.
 
 @returns The positionOf result.
 */
  function positionOf(event: LanguageEvent | undefined): number {
    return event === undefined ? -1 : events.indexOf(event); 
  }
  /**
   The repliesOf function.
  
   @param label - The label argument.
  
   @returns The repliesOf result.
   */
  function repliesOf(label: string): LanguageReply[] {
/**
     Replies recorded between the previous step record and this one belong to this step.
     */
    const index = indexOf(label);
    /**
     The end value.
     */
    const end = positionOf(steps[index]);
    /**
     The start value.
     */
    const start = index === 0 ? 0 : positionOf(steps[index - 1]);
    return events.slice(
      start,
      end
    )
      .flatMap(function flatMapEvent(event) { return (event.reply ? [event.reply] : []); });
  }
  /**
   The lastOf function.
  
   @returns The lastOf result.
   */
  function lastOf<Key extends 'hints' | 'diagnostics'>({
    label,
    key
  }: {
    readonly label: string;
    readonly key: Key
  }): LanguageEvent[Key] | undefined {
    /**
     The end value.
     */
    const end = positionOf(steps[indexOf(label)]);
    return events.slice(
      0,
      end
    )
      .filter(function filterEvent(event) { return event[key]; })
      .at(-1)?.[key];
  }
  /**
   The targets function.
  
   @param label - The label argument.
  
   @returns The targets result.
   */
  function targets(label: string): LanguageTarget[] {
    return repliesOf(label)
      .flatMap(function flatMapReply(reply) { return reply.outcome
        .targets
        ?? []; });
  }
  /**
   The hoverText function.
  
   @param label - The label argument.
  
   @returns The hoverText result.
   */
  function hoverText(label: string): string {
    return repliesOf(label)
      .map(function mapReply(reply) { return reply.outcome
        .text
        ?? ''; })
      .join('\n');
  }
  /**
   The checks value.
   */
  const checks: [
    string,
    boolean
  ][] = [
    [
      'process exited cleanly',
      run.status === 0
    ],
    [
      'every step was recorded',
      steps.length
        === item.plan
          .steps
          .length
    ],
    [
      'a server became ready',
      result('ready')
        .ready
        === true
    ],
    [
      'hover names the called function',
      (result('hover')
        .matched
        === true)
        && hoverText('hover')
          .includes(item.hover)
    ],
    [
      'definition opens the other project file',
      targets('definition')
        .some(function someTarget(target) { return target.path
          ?.endsWith(item.definition)
          && (target.outsideProject === false)
          && Array.isArray(target.range); })
    ],
    [
      'references include both files',
      targets('references')
        .some(function someTarget(target) { return target.sameDocument; })
        && targets('references')
          .some(function someTarget(target) { return target.path
            ?.endsWith(item.definition); })
    ],
    [
      `dependency definition is ${  item.externalOutside ? 'flagged outside project' : 'inside the project'}`,
      targets('external')
        .some(function someTarget(target) { return target.path
          ?.endsWith(item.external)
          && (target.outsideProject === item.externalOutside); })
    ],
    [
      'hover on a blank line is an empty result',
      result('blank')
        .matched
        === true
    ],
    [
      'inlay hints arrived',
      (result('hints')
        .enough
        === true) && ((lastOf({
          label: 'hints',
          key: 'hints'
        })
          ?.items
          .length
          ?? 0) > 0)
    ],
    [
      'diagnostics name the type error',
      (result('diagnostics')
        .within
        === true)
        && JSON.stringify(lastOf({
          label: 'diagnostics',
          key: 'diagnostics'
        }))
          .includes(item.diagnostic)
    ],
    [
      'hover after the reload names the same function',
      (result('hover-reloaded')
        .matched
        === true)
        && hoverText('hover-reloaded')
          .includes(item.hover)
    ],
    [
      'definition after the reload still resolves',
      targets('definition-reloaded')
        .some(function someTarget(target) { return target.path
          ?.endsWith(item.definition); })
    ],
    [
      'inlay hints after the reload describe the new revision',
      (result('hints-reloaded')
        .enough
        === true) && (lastOf({
          label: 'hints-reloaded',
          key: 'hints'
        })
          ?.revision
          === 1)
    ],
    [
      'diagnostics stay empty after the fix',
      result('diagnostics-fixed')
        .within
        === true
    ],
    [
      'the overtaken reply was not delivered',
      result('stale')
        .delivered
        === false
    ],
    [
      'hover works after the stale case',
      (result('hover-restored')
        .matched
        === true)
        && hoverText('hover-restored')
          .includes(item.hover)
    ],
    [
      'diagnostics return with the restored error',
      (result('diagnostics-restored')
        .within
        === true)
        && JSON.stringify(lastOf({
          label: 'diagnostics-restored',
          key: 'diagnostics'
        }))
          .includes(item.diagnostic)
    ],
  ];
  /**
   The left value.
   */
  const left = (await leftovers());
  // The plan's reload steps rewrite the displayed file from the application side; nothing else may change.
  checks.push(
    [
      'no process is left in the fixture',
      left.length === 0
    ],
    [
      'the servers added and removed nothing in the project',
      (tree.added
        .length
        === 0) && (tree.removed
          .length
          === 0)
    ],
    [
      'only the reloaded file changed',
      tree.changed
        .every(function everyPath(path) { return path
          === item.plan
            .steps[0]
            ?.file; })
    ]
  );
/**
   Diagnostic items published with the compiler as their source (Rust: `cargo check` through rust-analyzer).
   Each record is a full snapshot, so the largest one counts, not the sum over records.
   */
  const compilerItems = events.flatMap(function flatMapEvent(event) {
    return (event.diagnostics ? [event.diagnostics] : []); 
  })
    .map(function mapDiagnostics(diagnostics) {
      return (diagnostics.items ?? []).filter(function filterDiagnostic(diagnostic) {
        return diagnostic.source === item.compilerSource; 
      }); 
    })
    .reduce<DiagnosticItem[]>(
    function largestCallback(
      largest,
      found
    ) { return (found.length > largest.length ? found : largest); },
    []
    );
  if (item.compilerSource) checks.push([
    `compiler diagnostics arrived from ${  item.compilerSource}`,
    compilerItems.length > 0
  ]);
  /**
   The record value.
   */
  const record = {
    compilerDiagnosticItems: compilerItems.length,
    compilerCodes: [...new Set(compilerItems.map(function mapDiagnostic(diagnostic) { return diagnostic.code; }))],
    name: item.name,
    exit: run.status,
    tree,
    staleCase: result('stale'),
    fence: events.find(function findEvent(event) { return event.done; })
      ?.fence,
    leftovers: left,
    projectEntries: (await readdir(item.plan
      .project))
      .toSorted(),
    checks: checks.map(function mapName([name, passed]) { return ({
      name,
      passed
    }); }),
  };
  summary.cases
    .push(record);
  for (const [name, passed] of checks) {
    if (!passed) failed = true;
    console.log(`${(passed ? 'PASS ' : 'FAIL ') + item.name
       }: ${
       name}`);
  }
}
/**
 The results path value.
 */
const resultsPath = join(
  results,
  'results.json'
);
(await writeFile(
  resultsPath,
  JSON.stringify(
    summary,
    null,
    2
  )
));
if (failed) throw new Error(`Language inspection FAILED: ${  resultsPath}`);
console.log(`Language inspection passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
