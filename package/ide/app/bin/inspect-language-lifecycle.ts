#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Lifecycle check of the headless Language module against real servers on disposable projects:
// open, one request, close, and the worker's shutdown, with every record the application logged
// captured. helix-lsp forwards each line a server writes to standard error into that log, so the
// capture holds the servers' standard error too. The log goes through the application's pipeline,
// which re-labels helix-lsp's records for healthy servers (src/logging/relabel.rs); every helix-lsp
// record is made visible here, so the re-labelled ones are checked for, not only their absence at ERROR.
// Part 1 (quiet shutdown): no ERROR-level record, no shutdown error text at WARN or ERROR or outside a
// record, helix-lsp's healthy-server records kept whole below WARN, no process left.
// Part 2 (abrupt end): SIGKILL of the application process leaves no server and no sandbox process.
// Servers run with the production launch policy, confined by bubblewrap.
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import { spawn } from 'node:child_process';
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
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
import { pathExists } from './async-file-system.ts';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { typescriptInStore } from './typescript-in-store.ts';
import {
  isBareShutdownError,
  isMootErrorAnswer,
  isServerStandardErrorEnd,
  isServerStandardErrorLine,
  levelOf,
  withoutColourSequences
} from './language-log-records.ts';
import { isProcessNumberName } from './process-number-name.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_19 value used by this script.
 */
const VALUE_19 = 19;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;
/**
 The VALUE_30 value used by this script.
 */
const VALUE_30 = 30;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_2_000 value used by this script.
 */
const VALUE_2_000 = 2_000;
/**
 The VALUE_5 value used by this script.
 */
const VALUE_5 = 5;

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
 The private agent scratch root, on the same file system as real projects.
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
    'ide-language-lifecycle-'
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
console.log(`LANGUAGE_LIFECYCLE_ARTIFACT=${  base}`);

/**
 region fixtures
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
 The ts value.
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
      name: 'lifecycle-ts',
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
  'const message = greet("world");',
  'console.log(message);',
  ''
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
 The rust value.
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
    'name = "lifecycle-rust"',
    'version = "0.1.0"',
    'edition = "2024"',
    '',
    '[workspace]',
    ''
  ].join('\n')
}));
// A committed lockfile, as real projects have: confined, cargo cannot write one into the read-only project.
(await write({
  root: rust,
  relative: 'Cargo.lock',
  text: [
    '# This file is automatically @generated by Cargo.',
    '# It is not intended for manual editing.',
    'version = 4',
    '',
    '[[package]]',
    'name = "lifecycle-rust"',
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
  'fn main() {',
  '    let total = shape::area(2, 3);',
  '    println!("{total}");',
  '}',
  ''
].join('\n');
(await write({
  root: rust,
  relative: 'src/main.rs',
  text: rustMain
}));
// endregion

/**
 region observation helpers
 Every process, as { pid, parent, start, name }. The start time tells a reused process number from the original.
 */
type ProcessInfo = {
  readonly pid: number;
  readonly parent: number;
  readonly start: string | undefined;
  readonly name: string
};
/**
 The processes function.

 @returns The processes result.
 */
async function processes(): Promise< ProcessInfo[] > {
  /**
   The entries value.
   */
  const entries = await Promise.all((await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .map(async function mapPid(pid) {
      try {
      /**
       The stat value.
       */
        const stat = (await readFile(
          join(
            '/proc',
            pid,
            'stat'
          ),
          'utf8'
        ));
    // The command name is in parentheses and may contain spaces; fields follow the last `)`.
      /**
       The fields value.
       */
        const fields = stat.slice(stat.lastIndexOf(')') + 2)
          .split(' ');
        return [{
          pid: Number(pid),
          parent: Number(fields[1]),
          start: fields[VALUE_19],
          name: stat.slice(
            stat.indexOf('(') + 1,
            stat.lastIndexOf(')')
          )
        }];
      } catch (error) { return []; }
    }));
  return entries.flat();
}
/**
 Every descendant of `root`, found before the application process is ended.
 
@param root - The root argument.
 
 @returns The descendants result.
 */
async function descendants(root: number | undefined): Promise<ProcessInfo[]> {
  /**
   The all value.
   */
  const all = (await processes());
  /**
   The found value.
   */
  const found: ProcessInfo[] = [];
  /**
   The frontier value.
   */
  let frontier: (number | undefined)[] = [root];
  while (frontier.length > 0) {
    /**
     The next value.
     */
    const next: ProcessInfo[] = [];
    for (const item of all) {
      if (frontier.includes(item.parent)) next.push(item);
    }
    found.push(...next);
    /**
     The frontier of the next round.
     */
    const nextFrontier: (number | undefined)[] = [];
    for (const item of next) nextFrontier.push(item.pid);
    frontier = nextFrontier;
  }
  return found;
}
/**
 Which of the recorded processes still exist (same process number and same start time).
 
@param recorded - The recorded argument.
 
 @returns The surviving result.
 */
async function surviving(recorded: ProcessInfo[]): Promise<ProcessInfo[]> {
  /**
   The now value.
   */
  const now = (await processes());
  return recorded.filter(function filterItem(item) {
    return now.some(function someCurrent(current) {
      return (current.pid === item.pid) && (current.start === item.start); 
    }); 
  });
}
/**
 Processes carrying the session marker in their environment, or working inside the fixture.
 
@param marker - The marker argument.
 
 @returns The marked result.
 */
async function marked(marker: string): Promise< string[] > {
  /**
   The entries value.
   */
  const entries = await Promise.all((await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .map(async function mapPid(pid) {
    /**
     The found value.
     */
      let found = false;
      try {
        found = (await readFile(
          join(
            '/proc',
            pid,
            'environ'
          ),
          'latin1'
        )).includes(`IDE_LANGUAGE_SESSION=${  marker}`);
      } catch (error) { /* another user's process, or it ended */ }
      try {
        found ||= (await readlink(join(
          '/proc',
          pid,
          'cwd'
        ))).startsWith(base);
      } catch (error) { /* as above */ }
      try {
        return found ? [`${pid  } ${  (await readFile(
      join(
        '/proc',
        pid,
        'comm'
      ),
      'utf8'
    )).trim()}`] : [];
      } catch (error) { return []; }
    }));
  return entries.flat();
}
/**
 One record of the application log per line; ANSI color sequences removed.
 
@param text - The text argument.
 
 @returns The logRecords result.
 */
function logRecords(text: string): string[] {
  return withoutColourSequences(text)
    .split('\n')
    .filter(Boolean);
}
/**
 A phrase a process prints when it reports its own shutdown as a failure is a bare shutdown error when it reaches
 the log at WARN or ERROR, or outside any record; below WARN it is labelled for what it is.
 */
const bareLevels = new Set<string | undefined>([
  'WARN',
  'ERROR',
  undefined
]);
/**
 The three helix-lsp record shapes for a healthy server, worded as helix-lsp words them.
 */
const helixShapes: [
  string,
  (line: string) => boolean
][] = [
  [
    'server standard error line',
    isServerStandardErrorLine
  ],
  [
    'end of server standard error',
    isServerStandardErrorEnd
  ],
  [
    'moot error answer',
    isMootErrorAnswer
  ],
];
/**
 The tomlTable function.

 @param variables - The variables argument.

 @returns The tomlTable result.
 */
function tomlTable(variables: Record<string, string>): string {
  return `{ ${
   Object.entries(variables)
     .map(function mapName([name, value]) { return `${name  } = ${  JSON.stringify(value)}`; })
     .join(', ')
   } }`;
}
// endregion

/**
 The application's private state, which holds each server's cargo and cache redirects, goes below the fixture.
 RUST_LOG adds every helix-lsp record, protocol messages included, to the worker's debug records.
 */
const environment: NodeJS.ProcessEnv = {
  ...process.env,
  XDG_CACHE_HOME: join(
    base,
    'app-cache'
  ),
  RUST_LOG: 'ide_app=debug,helix_lsp=debug'
};
delete environment.CARGO_TARGET_DIR;
delete environment.CARGO_BUILD_BUILD_DIR;
/**
 The LifecycleCase type.
 */
type LifecycleCase = {
  readonly name: string;
  readonly server: string;
  readonly project: string;
  readonly file: string;
  readonly at: number;
  readonly warm: number;
  readonly hover: string;
  readonly definition: (marker: string) => string;
};
/**
 The cases value.
 */
const cases: LifecycleCase[] = [
  {
    name: 'typescript',
    server: 'typescript-native',
    project: ts,
    file: 'src/main.ts',
    at: offsetOf({
      text: tsMain,
      needle: 'greet("world")',
      within: 1
    }),
    warm: 60,
    hover: 'greet',
    definition: function definitionMarker(marker: string) { return `[language-server.typescript-native]\ncommand = "node_modules/typescript/bin/tsc"\nenvironment = ${  tomlTable({ IDE_LANGUAGE_SESSION: marker })
       }\n`; }
  },
  {
    name: 'rust',
    server: 'rust-analyzer',
    project: rust,
    file: 'src/main.rs',
    at: offsetOf({
      text: rustMain,
      needle: 'area(2, 3)',
      within: 1
    }),
    warm: 120,
    hover: 'area',
    definition: function definitionMarker(marker: string) { return `[language-server.rust-analyzer]\nenvironment = ${  tomlTable({ IDE_LANGUAGE_SESSION: marker })
       }\n`; }
  },
];
/**
 The summary value.
 */
const summary: {
  readonly base: string;
  readonly cases: unknown[]
} = {
  base,
  cases: []
};
/**
 The failed value.
 */
let failed = false;
/**
 The record function.
 */
async function record({
  name,
  checks,
  extra = {}
}: {
  readonly name: string;
  readonly checks: [
    string,
    boolean
  ][];
  readonly extra?: Record<string, unknown>
}): Promise< void > {
  summary.cases
    .push({
      name,
      checks: checks.map(function mapCheck([check, passed]) { return ({
        check,
        passed
      }); }),
      ...extra
    });
  for (const [check, passed] of checks) {
    if (!passed) failed = true;
    console.log(`${(passed ? 'PASS ' : 'FAIL ') + name
       }: ${
       check}`);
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
}

/**
 region part 1: open, one request, close, and the worker's own shutdown.
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
type LifecycleEvent = {
  readonly step?: unknown;
  readonly result?: { matched?: boolean };
  readonly reply?: { outcome: { text?: string } };
};
for (const item of cases) {
  /**
   The marker value.
   */
  const marker = `quiet-${  item.name
     }-${
     process.pid}`;
  /**
   The plan value.
   */
  const plan = {
    project: item.project,
    extra_languages: item.definition(marker),
    steps: [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: item.warm
      },
      {
        label: 'hover',
        do: 'request',
        kind: 'hover',
        at: item.at,
        until: 'hover',
        seconds: item.warm
      },
      {
        label: 'close',
        do: 'close'
      },
    ]
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.quiet.plan.json`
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
  const run = (await spawnProcess(
    binary,
    [planPath],
    {
      encoding: 'utf8',
      env: environment,
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.quiet.events.jsonl`
    ),
    run.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.quiet.log.txt`
    ),
    run.stderr ?? ''
  ));
  if (run.error) throw run.error;
  /**
   The events value.
   */
  const events = (run.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LifecycleEvent { return JSON.parse(line); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The hover text value.
   */
  const hoverText = events.flatMap(function flatMapEvent(event) {
    return (event.reply ? [event.reply
      .outcome
      .text
      ?? ''] : []);
  })
    .join('\n');
  /**
   The lines value.
   */
  const lines = logRecords(run.stderr ?? '');
  /**
   The errors value.
   */
  const errors = lines.filter(function filterLine(line) {
    return levelOf(line) === 'ERROR'; 
  });
  /**
   The bare value.
   */
  const bare = lines.filter(function filterLine(line) {
    return isBareShutdownError(line) && bareLevels.has(levelOf(line)); 
  });
/**
   Each re-labelled record with its level; one at WARN or ERROR fails, as any ERROR record does.
   */
  const relabelled = lines.flatMap(function flatMapLine(line) {
    return helixShapes.filter(function filterValue([, matches]) {
      return matches(line); 
    })
      .map(function mapShape([shape]) { return ({
        shape,
        level: levelOf(line),
        line
      }); });
  });
  /**
   The loud value.
   */
  const loud = relabelled.filter(function filterEntry(entry) {
    return !([
      'INFO',
      'DEBUG'
    ] as (string | undefined)[]).includes(entry.level);
  });
  /**
   The shapes value.
   */
  const shapes = Object.fromEntries(helixShapes.map(function mapShape([shape]) {
    return [
      shape,
      relabelled.filter(function filterEntry(entry) { return entry.shape === shape; })
        .map(function mapEntry(entry) { return entry.level; })
    ];
  }));
  /**
   The state value.
   */
  const state = join(
    base,
    'app-cache',
    'monochromatic-ide',
    'language'
  );
  /**
   The confined value.
   */
  const confined = (await pathExists(state))
    && (await readdir(
      state,
      {
        recursive: true,
        encoding: 'utf8'
      }
    ))
      .some(function somePath(path) { return path.endsWith(item.server); });
  /**
   The left value.
   */
  const left = (await marked(marker));
  (await record({
    name: `${item.name  } quiet shutdown`,
    checks: [
      [
        'the application process exited with status 0',
        run.status === 0
      ],
      [
        'every step was recorded',
        steps.length
          === plan.steps
            .length
      ],
      [
        'hover names the called function',
        (steps[2]
          ?.result
          ?.matched
          === true) && hoverText.includes(item.hover)
      ],
      [
        'the server ran with private sandbox state',
        confined
      ],
      [
        `the log has no ERROR-level record (${  errors.length
           } found)`,
        errors.length === 0
      ],
      [
        `the log has no bare shutdown error (${  bare.length
           } found)`,
        bare.length === 0
      ],
      [
        `helix-lsp's healthy-server records are in the log below WARN (${  relabelled.length
           } found, ${
           loud.length
           } at WARN or above)`,
        (relabelled.length > 0) && (loud.length === 0)
      ],
      [
        'no server or sandbox process is left',
        left.length === 0
      ],
    ],
    extra: {
      errors,
      bare,
      warnings: lines.filter(function filterLine(line) { return levelOf(line) === 'WARN'; }),
      left,
      records: lines.length,
      shapes,
      relabelled: relabelled.map(function mapEntry(entry) { return entry.line
        .slice(
        0,
        VALUE_300
        ); })
    }
  }));
  for (const line of new Set([
    ...errors,
    ...bare,
    ...loud.map(function mapEntry(entry) { return entry.line; })
  ])) console.log(`     ${  line.slice(
    0,
    VALUE_300
  )}`);
  console.log(`     helix-lsp healthy-server records by shape, with their levels: ${  JSON.stringify(shapes)}`);
}
// endregion

// region part 2: SIGKILL of the application process while a server is ready and has answered.
for (const item of cases) {
  /**
   The marker value.
   */
  const marker = `killed-${  item.name
     }-${
     process.pid}`;
  /**
   The plan value.
   */
  const plan = {
    project: item.project,
    extra_languages: item.definition(marker),
    steps: [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: item.warm
      },
      {
        label: 'hover',
        do: 'request',
        kind: 'hover',
        at: item.at,
        until: 'hover',
        seconds: item.warm
      },
    // The application process is ended from outside during this step.
      {
        label: 'idle',
        do: 'sleep',
        milliseconds: 600_000
      },
    ]
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.killed.plan.json`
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
   The child value.
   */
  const child = spawn(
    binary,
    [planPath],
    {
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The output value.
   */
  let output = '';
  /**
   The log value.
   */
  let log = '';
  child.stdout
    .on(
    'data',
    function chunkCallback(chunk) { output += chunk; }
    );
  child.stderr
    .on(
    'data',
    function chunkCallback(chunk) { log += chunk; }
    );
  /**
   The ended value.
   */
  const ended = new Promise<{
    readonly code: number | null;
    readonly signal: NodeJS.Signals | null
  }>(function doneCallback(_resolve) { child.on(
    'exit',
    function codeCallback(
      code,
      signal
    ) {  _resolve({
      code,
      signal
    }); }
  ); });
  /**
   The answered function.
  
   @returns The answered result.
   */
  function answered() {
    return output.split('\n')
      .filter(Boolean)
      .some(function someLine(line) {
        try {
        /**
         The parsed event record of this line.
         */
          const event = JSON.parse(line);
          return (event.step === 2) && (event.result
            .matched
            === true);
        }
        catch (error) {
          return false;
        }
      });
  }
  /**
   The deadline value.
   */
  const deadline = Date.now() + (((item.warm * 2)
    + VALUE_30)
    * MILLISECONDS_PER_SECOND);
  while ((!answered()) && (child.exitCode === null)
    && (Date.now() < deadline)) await wait(100);
  /**
   The hover answered value.
   */
  const hoverAnswered = answered();
  // Let background work that follows the first answer (cargo check, project loading) get under way.
  await wait(VALUE_2_000);
  /**
   The before value.
   */
  const before = (await descendants(child.pid));
  /**
   The marked before value.
   */
  const markedBefore = (await marked(marker));
  child.kill('SIGKILL');
  /**
   The outcome value.
   */
  const outcome = await ended;
  /**
   The ticks value.
   */
  const ticks: {
    readonly second: number;
    readonly descendants: readonly string[];
    readonly marked: readonly string[]
  }[] = [];
  /**
   The started value.
   */
  const started = Date.now();
  for (const second of [
    0,
    1,
    VALUE_5,
    10
  ]) {
    await wait(Math.max(
      0,
      (second * MILLISECONDS_PER_SECOND)
        - (Date.now() - started)
    ));
    ticks.push({
      second,
      descendants: (await surviving(before))
        .map(function mapEntry(entry) { return `${entry.pid  } ${  entry.name}`; }),
      marked: (await marked(marker))
    });
  }
  (await writeFile(
    join(
      results,
      `${item.name  }.killed.events.jsonl`
    ),
    output
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.killed.log.txt`
    ),
    log
  ));
  /**
   The last value.
   */
  const last = ticks.at(-1);
  if (last === undefined) throw new Error('No tick was recorded after the application was ended');
  /**
   The first empty value.
   */
  const firstEmpty = ticks.find(function findTick(tick) {
    return (tick.descendants
      .length
      === 0) && (tick.marked
        .length
        === 0);
  })
    ?.second;
  (await record({
    name: `${item.name  } SIGKILL of the application`,
    checks: [
      [
        'the server answered a hover before the application was ended',
        hoverAnswered
      ],
      [
        'the application was ended by SIGKILL',
        outcome.signal === 'SIGKILL'
      ],
      [
        'a bubblewrap process and a server process were running',
        before.some(function someEntry(entry) { return entry.name === 'bwrap'; }) && (before.length >= 2)
          && (markedBefore.length > 0)
      ],
      [
        'no descendant of the application is left after 10 s',
        last.descendants
          .length
          === 0
      ],
      [
        'no process with the session marker or inside the fixture is left after 10 s',
        last.marked
          .length
          === 0
      ],
    ],
    extra: {
      before: before.map(function mapEntry(entry) { return `${entry.pid  } ${
       entry.name
       } parent ${
       entry.parent}`; }),
      markedBefore,
      ticks,
      firstEmptySecond: firstEmpty
    }
  }));
  console.log(`     processes before: ${
     before.map(function mapEntry(entry) { return entry.name; })
       .join(', ')
     }; first empty tick: ${
     firstEmpty ?? 'none'
     } s`);
}
// endregion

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
if (failed) throw new Error(`Language lifecycle FAILED: ${  resultsPath}`);
console.log(`Language lifecycle passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
