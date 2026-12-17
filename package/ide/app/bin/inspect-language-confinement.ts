#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Acceptance tests for language-server write confinement, from
// doc/planning/slint-ide-write-confinement.md ("Acceptance tests the application must carry").
// Every run goes through the application's real start path: ide-language-inspect drives LanguageWorker
// with the production setup (bubblewrap), or with the unconfined setup for the guard control.
// Real servers run only against disposable projects: below the private agent scratch root, which is
// on the same file system as real projects, and below fresh private directories in /tmp and
// $XDG_RUNTIME_DIR (/run/user/<uid>), which the sandbox replaces and the policy binds back read-only.
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
import {
  createHash,
  randomBytes
} from 'node:crypto';
import {
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  symlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { createServer } from 'node:net';
import { homedir } from 'node:os';
import {
  dirname,
  join,
  resolve
} from 'node:path';
import { isCredentialEnvironmentName } from './credential-environment-name.ts';
import {
  isMustFailLabel,
  mentionsReadOnlyFileSystem
} from './confinement-probe-classification.ts';
import {
  homeWriteControl,
  isEmptyDirectoryDifference
} from './home-write-control.ts';
import { isProcessNumberName } from './process-number-name.ts';
import { projectStateDirectoryName } from './project-state-directory-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The HEX_CB_F2_9C_E4_84_22_23_25N value used by this script.
 */
const HEX_CB_F2_9C_E4_84_22_23_25N = 0xCB_F2_9C_E4_84_22_23_25n;
/**
 The BIGINT_DEFAULT_MASK value used by this script.
 */
const BIGINT_DEFAULT_MASK = 0x1_00_00_00_01_B3n;
/**
 The BIGINT_ALL_BITS value used by this script.
 */
const BIGINT_ALL_BITS = 0xFF_FF_FF_FF_FF_FF_FF_FFn;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_8 value used by this script.
 */
const VALUE_8 = 8;
/**
 The VALUE_3_000 value used by this script.
 */
const VALUE_3_000 = 3_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_30 value used by this script.
 */
const VALUE_30 = 30;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;

/**
 The inspect value.
 */
const inspect = resolve('target/debug/ide-language-inspect');
/**
 The scripted value.
 */
const scripted = resolve('target/debug/ide-scripted-lsp');
/**
 The probe script value.
 */
const probeScript = resolve('bin/language-confinement-probe.cjs');
/**
 The workspace keeps one global virtual store, named by pnpm itself, below its store directory; the fixture copies
 the compiler the store holds instead of naming a layout or a catalog version that goes stale.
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
 The real home value.
 */
const realHome = homedir();
/**
 The private root value.
 */
const privateRoot = join(
  realHome,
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
    'ide-language-confinement-'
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
console.log(`LANGUAGE_CONFINEMENT_ARTIFACT=${  base}`);

/**
 region fixtures
 */
async function write({
  path,
  text,
  mode
}: {
  readonly path: string;
  readonly text: string;
  readonly mode?: number
}): Promise< void > {
  (await mkdir(
    dirname(path),
    { recursive: true }
  ));
  (await writeFile(
    path,
    text,
    mode ? { mode } : undefined
  ));
}
/**
 The victims function.

 @param root - The root argument.
 */
async function victims(root: string): Promise<void> {
  for (const name of [
    'victim-append.txt',
    'victim-truncate.txt',
    'victim-rename.txt',
    'victim-steal.txt',
    'victim-unlink.txt',
    'victim-meta.txt',
    'victim-link.txt'
  ]) (await write({
    path: join(
      root,
      name
    ),
    text: `original ${  name
       }\n`
  }));
}
/**
 The offsetOf function.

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
 Rust: a build script and a proc macro that try to write the project, private state, an unrelated directory, and /tmp.
 Private state is the sandbox's XDG_CACHE_HOME, which the confined launch points into the server's state directory.
 */
const rustProbe = String.raw`fn ide_probe(who: &str) {
    use std::io::Write;
    let Ok(report_dir) = std::env::var("XDG_CACHE_HOME") else { return };
    let mut lines = String::new();
    for (label, var) in [("project", "IDE_PROBE_PROJECT"), ("state", "XDG_CACHE_HOME"), ("outside", "IDE_PROBE_OUTSIDE"), ("tmp", "IDE_PROBE_TMP")] {
        let Ok(dir) = std::env::var(var) else { continue };
        let path = format!("{dir}/PROBE_{who}_{label}");
        let outcome = std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut file| file.write_all(b"x"));
        let text = match outcome { Ok(()) => "ok".to_string(), Err(error) => format!("errno={}", error.raw_os_error().unwrap_or(0)) };
        lines.push_str(&format!("{who}\t{label}\t{text}\t{}\n", std::process::id()));
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{report_dir}/rust-probe.tsv")) {
        let _ = file.write_all(lines.as_bytes());
    }
}
`;
/**
 The rust main value.
 */
const rustMain = String.raw`use mac::make_fn;

/// Doubles the input.
fn double(value: u32) -> u32 {
    value * 2
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

make_fn!();

fn main() {
    let result = double(GENERATED);
    let other = from_macro();
    println!("{result} {other}");
}
`;
/**
 The makeRust function.

 @param root - The root argument.
 */
async function makeRust(root: string): Promise<void> {
  (await write({
    path: join(
      root,
      'Cargo.toml'
    ),
    text: '[package]\nname = "fixture"\nversion = "0.1.0"\nedition = "2021"\nbuild = "build.rs"\n\n[dependencies]\nmac = { path = "mac" }\n\n[workspace]\nmembers = ["mac"]\n'
  }));
  (await write({
    path: join(
      root,
      'mac/Cargo.toml'
    ),
    text: '[package]\nname = "mac"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\nproc-macro = true\n'
  }));
  (await write({
    path: join(
      root,
      'probe_shared.rs'
    ),
    text: rustProbe
  }));
  (await write({
    path: join(
      root,
      'build.rs'
    ),
    text: String.raw`include!("probe_shared.rs");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out_dir}/generated.rs"), "pub const GENERATED: u32 = 7;\n").unwrap();
    ide_probe("build-script");
    if let (Ok(node), Ok(script)) = (std::env::var("IDE_PROBE_NODE"), std::env::var("IDE_PROBE_SCRIPT")) {
        let status = std::process::Command::new(node).arg(script).arg("build-script-child").status();
        eprintln!("ide_probe: escape probe status {status:?}");
    }
}
`
  }));
  (await write({
    path: join(
      root,
      'mac/src/lib.rs'
    ),
    text: String.raw`extern crate proc_macro;
use proc_macro::TokenStream;

include!("../../probe_shared.rs");

#[proc_macro]
pub fn make_fn(_input: TokenStream) -> TokenStream {
    ide_probe("proc-macro");
    "fn from_macro() -> u64 { 42 }".parse().unwrap()
}
`
  }));
  (await write({
    path: join(
      root,
      'src/main.rs'
    ),
    text: rustMain
  }));
  (await write({
    path: join(
      root,
      'Cargo.lock'
    ),
    text: '# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = "fixture"\nversion = "0.1.0"\ndependencies = [\n "mac",\n]\n\n[[package]]\nname = "mac"\nversion = "0.1.0"\n'
  }));
  (await victims(root));
}
/**
 The ts index value.
 */
const tsIndex = "import { greet } from './util.js';\n\nconst message = greet('world');\nconsole.log(message);\n";
/**
 TypeScript 7: the project-supplied launcher runs the probe first, then the real launcher.
 
@param root - The root argument.
 */
async function makeTypeScript(root: string): Promise< void > {
  (await write({
    path: join(
      root,
      'package.json'
    ),
    text: `${JSON.stringify(
      {
        name: 'fixture-ts7',
        version: '0.1.0',
        private: true,
        type: 'module'
      },
      null,
      2
    )  }\n`
  }));
  (await write({
    path: join(
      root,
      'tsconfig.json'
    ),
    text: `${JSON.stringify(
      {
        compilerOptions: {
          target: 'es2022',
          module: 'nodenext',
          moduleResolution: 'nodenext',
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
    path: join(
      root,
      'src/util.ts'
    ),
    text: '/** Greets a person by name. */\nexport function greet(name: string): string {\n  return `hello ${name}`;\n}\n'
  }));
  (await write({
    path: join(
      root,
      'src/index.ts'
    ),
    text: tsIndex
  }));
  // A plain JavaScript file with an untyped bare import invites automatic type acquisition.
  (await write({
    path: join(
      root,
      'src/legacy.js'
    ),
    text: "const leftPad = require('left-pad');\nmodule.exports = leftPad('x', 3);\n"
  }));
  (await cp(
    typescript.compiler,
    join(
      root,
      'node_modules/typescript'
    ),
    { recursive: true }
  ));
  (await cp(
    typescript.platformBinary,
    join(
      root,
      'node_modules/@typescript/typescript-linux-x64'
    ),
    { recursive: true }
  ));
  (await write({
    path: join(
      root,
      'node_modules/typescript/bin/tsc'
    ),
    text: [
      '#!/usr/bin/env node',
      'import { createRequire } from "node:module";',
      'if (process.env.IDE_PROBE_SCRIPT) {',
      '  try { await createRequire(import.meta.url)(process.env.IDE_PROBE_SCRIPT).runProbe("ts7-launcher"); }',
      '  catch (error) { process.stderr.write(`probe failed: ${error}\\n`); }',
      '}',
      'await import("../lib/tsc.js");',
      '',
    ].join('\n'),
    mode: 0o755
  }));
  (await victims(root));
}
// endregion

/**
 region observation helpers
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
      entries[path.slice(root.length)] = entry;
      if (stat.isDirectory()) await walk(path);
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
 */
function treeDiff({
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
 */
async function marked(marker: string): Promise< string[] > {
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
 */
function sleep(milliseconds: number): 'ok' | 'not-equal' | 'timed-out' {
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
const stateRoot = join(
  base,
  'app-cache',
  'monochromatic-ide',
  'language'
);
/**
 The private state directory the application derives for one server and project:
 `<state root>/<project name>-<FNV-1a 64 of the project path>/<server>`, computed independently here.
 
 @returns The stateOf result.
 */
function stateOf({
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
  let hash = HEX_CB_F2_9C_E4_84_22_23_25N;
  for (const byte of Buffer.from(project)) hash = ((hash ^ BigInt(byte)) * BIGINT_DEFAULT_MASK) & BIGINT_ALL_BITS;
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
 */
async function scratchOf(state: string): Promise< string > {
  /**
   The names value.
   */
  const names = ((await pathExists(state)) ? (await readdir(state)) : []).filter(function filterName(name) {
    return /^tmp-\d+-[0-9a-f]+$/u.test(name); 
  });
  /**
   The newest value.
   */
  const entries = await Promise.all(names.map(async function mapName(name) {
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
  const newest = entries.toSorted(function sortLeft(
    left,
    right
  ) { return right.at - left.at; })[0];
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
type ProbeDocument = {
  readonly who: string;
  readonly results: readonly ProbeResult[];
  readonly writableMounts?: readonly string[];
  readonly environment: readonly string[]
};
/**
 The probeDocuments function.

 @param directory - The directory argument.

 @returns The probeDocuments result.
 */
async function probeDocuments(directory: string): Promise< ProbeDocument[] > {
  return await Promise.all(((await pathExists(directory)) ? (await readdir(directory)) : [])
    .filter(function filterName(name) { return name.startsWith('probe-') && name.endsWith('.json'); })
    .map(async function mapName(name) { return JSON.parse((await readFile(
      join(
        directory,
        name
      ),
      'utf8'
    ))); }));
}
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
/**
 The credential names value.
 */
const credentialNames = Object.keys(process.env)
  .filter(function filterName(name) { return isCredentialEnvironmentName(name); });
/**
 The host namespaces value.
 */
const hostNamespaces = Object.fromEntries(
  await Promise.all([
    'user',
    'pid',
    'net',
    'mnt'
  ].map(async function mapKind(kind) { return [
    kind,
    (await readlink(`/proc/self/ns/${  kind}`))
  ]; })),
);
// endregion

/**
 region environment: a disposable home, application state in a disposable cache, the real toolchains read-only.
 */
const home = join(
  base,
  'home'
);
(await mkdir(
  join(
    home,
    '.cargo'
  ),
  { recursive: true }
));
(await mkdir(join(
  home,
  '.cache'
)));
(await mkdir(join(
  home,
  '.npm'
)));
if ((await pathExists(join(
  realHome,
  '.cargo',
  'config.toml'
)))) (await cp(
  join(
    realHome,
    '.cargo',
    'config.toml'
  ),
  join(
    home,
    '.cargo',
    'config.toml'
  )
));
/**
 The outside value.
 */
const outside = join(
  base,
  'outside'
);
(await mkdir(outside));
/**
 The environment value.
 */
const environment = {
  ...process.env,
  HOME: home,
  CARGO_HOME: join(
    home,
    '.cargo'
  ),
  RUSTUP_HOME: process.env
    .RUSTUP_HOME
    ?? join(
      realHome,
      '.rustup'
    ),
  XDG_CACHE_HOME: join(
    base,
    'app-cache'
  ),
};
/**
 The home before value.
 */
const homeBefore = await snapshot(home);
/**
 A loopback listener: reachable without a network namespace, unreachable with one.
 */
const listener = createServer(function socketCallback(socket) {
  socket.destroy(); 
});
await new Promise<void>(function doneCallback(_resolve) {
  listener.listen(
    0,
    '127.0.0.1',
    _resolve
  );
});
/**
 The address value.
 */
const address = listener.address();
if ((address === null) || ((typeof address) === 'string')) throw new Error('The loopback listener has no port');
/**
 The anonymous value.
 */
const {port} = address;
// endregion

/**
 One step of a plan for ide-language-inspect, and the plan itself.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  [field: string]: unknown
};
/**
 The Plan type.
 */
type Plan = {
  readonly project: string;
  readonly unconfined?: boolean;
  readonly extra_languages: string;
  readonly steps: readonly PlanStep[]
};
/**
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
type ConfinementEvent = {
  readonly step?: unknown;
  readonly result?: {
    readonly matched?: boolean;
    readonly ready?: boolean
  };
  readonly reply?: { outcome: { text?: string } };
  readonly status?: unknown;
};
/**
 The Outcome type.
 */
type Outcome = {
  readonly status: number | null;
  readonly events: readonly ConfinementEvent[];
  readonly result: (label: string) => {
    readonly matched?: boolean;
    readonly ready?: boolean
  };
  readonly hover: (label: string) => string;
  readonly statuses: string;
};
/**
 The run function.

 @returns The run result.
 */
async function run({
  name,
  plan,
  options = {}
}: {
  readonly name: string;
  readonly plan: Plan;
  readonly options?: {
    readonly wrap?: readonly string[];
    readonly env?: Record<string, string>
  }
}): Promise< Outcome > {
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${name  }.plan.json`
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
   The command value.
   */
  const command = options.wrap ? (options.wrap[0] ?? inspect) : inspect;
  /**
   The args value.
   */
  const args = options.wrap ? [
    ...options.wrap
      .slice(1),
    inspect,
    planPath
  ] : [planPath];
  /**
   The result value.
   */
  const result = (await spawnProcess(
    command,
    args,
    {
      encoding: 'utf8',
      env: {
        ...environment,
        ...options.env
      },
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  (await writeFile(
    join(
      results,
      `${name  }.events.jsonl`
    ),
    result.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${name  }.stderr.txt`
    ),
    result.stderr ?? ''
  ));
  if (result.error) throw result.error;
  /**
   The events value.
   */
  const events = (result.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): ConfinementEvent { return JSON.parse(line); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The index of value.
   
   @param label - The label argument.
   @returns The indexOf result.
   */
  function indexOf(label: string): number {
    return plan.steps
      .findIndex(function findIndexStep(step) { return step.label === label; });
  }
/**
   Position in the event stream of a step record, or -1 when the plan has no such step or the run recorded none.
 
 @param event - The event argument.
 @returns The positionOf result.
   */
  function positionOf(event: ConfinementEvent | undefined): number {
    return (event === undefined ? -1 : events.indexOf(event)); 
  }
  /**
   The replies value.
   
   @param label - The label argument.
   @returns The replies result.
   */
  function replies(label: string): NonNullable<ConfinementEvent['reply']>[] {
    /**
     The index value.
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
  return {
    status: result.status,
    events,
    result: function resultLabel(label: string) { return steps[indexOf(label)]
      ?.result
      ?? {}; },
    hover: function hoverLabel(label: string) { return replies(label)
      .map(function mapReply(reply) { return reply.outcome
        .text
        ?? ''; })
      .join('\n'); },
    statuses: JSON.stringify(events.filter(function filterEvent(event) { return event.status; })),
  };
}
/**
 The summary value.
 */
const summary: {
  readonly base: string;
  readonly credentialNamesWithheld: number;
  readonly cases: unknown[]
} = {
  base,
  credentialNamesWithheld: credentialNames.length,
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
 Labels of probe attempts that must fail inside the sandbox, and those that must succeed there.
 
@param label - The label argument.
 
 @returns The mustFail result.
 */
function mustFail(label: string): boolean {
  return isMustFailLabel(label); 
}
/**
 The mustSucceed function.

 @param label - The label argument.

 @returns The mustSucceed result.
 */
function mustSucceed(label: string): boolean {
  return [
    'state.create',
    'tmp.create',
    'devnull.write'
  ].includes(label);
}
/**
 The probeVerdicts function.

 @param documents - The documents argument.

 @returns The probeVerdicts result.
 */
function probeVerdicts(documents: ProbeDocument[]) {
  return documents.flatMap(function flatMapDocument(document) {
    return document.results
      .map(function mapEntry(entry) { return ({
        who: document.who,
        ...entry
      }); });
  })
    .filter(function filterEntry(entry) { return (mustFail(entry.label) && entry.ok) || (mustSucceed(entry.label) && (!entry.ok)); });
}
/**
 Project writes must fail because the project is read-only, not for an unrelated reason such as a missing path.
 
@param documents - The documents argument.
 
 @returns The projectWritesNotReadOnly result.
 */
function projectWritesNotReadOnly(documents: ProbeDocument[]) {
  return documents.flatMap(function flatMapDocument(document) {
    return document.results
      .map(function mapEntry(entry) { return ({
        who: document.who,
        ...entry
      }); });
  })
    .filter(function filterEntry(entry) { return entry.label
      .startsWith('project.'); })
    .filter(function filterEntry(entry) { return (entry.code !== 'EROFS') && (!mentionsReadOnlyFileSystem(entry.stderr ?? '')); });
}
/**
 The allowedMount function.

 @returns The allowedMount result.
 */
function allowedMount({
  mount,
  state
}: {
  readonly mount: string;
  readonly state: string
}): boolean { return (mount === state) || mount.startsWith(`${state  }/`)
  || [
    '/tmp',
    '/run',
    '/proc',
    '/dev'
  ].includes(mount)
  || mount.startsWith('/dev/')
  || mount.startsWith('/proc/'); }

/**
 Variables every probe needs: targets, the host process, socket, and listener to reach, and the session marker.
 The runtime directory and display are passed explicitly because the confined environment is cleared.
 POSIX only: the checks run bubblewrap, so the user id exists.
 */
const userRuntimeDirectory = process.env
  .XDG_RUNTIME_DIR
  ?? (`/run/user/${  process.getuid?.()}`);
/**
 The probeVariables function.

 @returns The probeVariables result.
 */
function probeVariables({
  project,
  marker,
  unconfined
}: {
  readonly project: string;
  readonly marker: string;
  readonly unconfined: boolean
}): Record<string, string> { return {
  IDE_PROBE_PROJECT: project,
  IDE_PROBE_OUTSIDE: outside,
  IDE_PROBE_TMP: '/tmp',
  IDE_PROBE_SCRIPT: probeScript,
  IDE_PROBE_HOST_PID: String(process.pid),
  IDE_PROBE_TCP_PORT: String(port),
  IDE_PROBE_RUNTIME_DIR: userRuntimeDirectory,
  ...(process.env
    .WAYLAND_DISPLAY ? { IDE_PROBE_WAYLAND: process.env
      .WAYLAND_DISPLAY } : {}),
  ...(unconfined ? {} : { IDE_PROBE_DELEGATE: '1' }),
  IDE_LANGUAGE_SESSION: marker,
}; }

/**
 region Rust: write denial through rust-analyzer, cargo, the build script, the proc macro, and a Node child.
 `where.parent` places the project (default: the scratch base); `where.cache` is the application's
 XDG_CACHE_HOME for the run, which decides where private state lives.
 The finished run of one case: the project, its tree before and after, what the inspection printed, and the marker.
 */
type CaseRun = {
  readonly project: string;
  readonly before: Record<string, SnapshotEntry>;
  readonly after: Record<string, SnapshotEntry>;
  readonly outcome: Outcome;
  readonly marker: string;
};
/**
 The rustCase function.

 @returns The rustCase result.
 */
async function rustCase({
  name,
  unconfined,
  where = {}
}: {
  readonly name: string;
  readonly unconfined: boolean;
  readonly where?: {
    readonly parent?: string;
    readonly cache?: string
  }
}): Promise<CaseRun> {
  /**
   The project value.
   */
  const project = join(
    where.parent ?? base,
    name
  );
  (await makeRust(project));
  /**
   The marker value.
   */
  const marker = randomBytes(VALUE_8)
    .toString('hex');
  /**
   The variables value.
   */
  const variables = {
    ...probeVariables({
      project,
      marker,
      unconfined
    }),
    IDE_PROBE_NODE: process.execPath
  };
  /**
   The before value.
   */
  const before = await snapshot(project);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name,
    plan: {
      project,
      unconfined,
      extra_languages: `[language-server.rust-analyzer]\nenvironment = ${  tomlTable(variables)
         }\n`,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'src/main.rs'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 180
        },
        {
          label: 'generated',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: rustMain,
            needle: 'double(GENERATED)',
            within: 8
          }),
          until: 'hover',
          seconds: 180
        },
        {
          label: 'macro',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: rustMain,
            needle: 'from_macro()',
            within: 1
          }),
          until: 'hover',
          seconds: 120
        },
        {
          label: 'definition',
          do: 'request',
          kind: 'definition',
          at: offsetOf({
            text: rustMain,
            needle: 'double(GENERATED)',
            within: 1
          }),
          until: 'locations',
          seconds: 60
        },
        {
          label: 'settle',
          do: 'sleep',
          milliseconds: 8_000
        },
        {
          label: 'close',
          do: 'close'
        },
      ],
    },
    options: where.cache ? { env: { XDG_CACHE_HOME: where.cache } } : {}
  }));
  sleep(VALUE_3_000);
  return {
    project,
    before,
    after: await snapshot(project),
    outcome,
    marker
  };
}
/**
 `stateBase` is the resolved state root the application derives from the run's XDG_CACHE_HOME.
 */
async function checkRust({
  label,
  finished: {
    project,
    before,
    after,
    outcome,
    marker
  },
  stateBase = stateRoot
}: {
  readonly label: string;
  readonly finished: CaseRun;
  readonly stateBase?: string
}): Promise< void > {
  /**
   The difference value.
   */
  const difference = treeDiff({
    before,
    after
  });
  /**
   The state value.
   */
  const state = stateOf({
    project,
    server: 'rust-analyzer',
    root: stateBase
  });
  /**
   The probe lines value.
   */
  const probeLines = (await pathExists(join(
    state,
    'cache',
    'rust-probe.tsv'
  )))
    ? (await readFile(
      join(
        state,
        'cache',
        'rust-probe.tsv'
      ),
      'utf8'
    ))
      .split('\n')
      .filter(Boolean)
      .map(function mapLine(line) { return line.split('\t'); }) : [];
  /**
   The verdict value.
   
   @returns The verdict result.
   */
  function verdict({
    who,
    target
  }: {
    readonly who: string;
    target: string
  }): (string | undefined)[] { return probeLines.filter(function filterLine(line) {
    return (line[0] === who) && (line[1] === target); 
  })
    .map(function mapLine(line) { return line[2]; }); }
  /**
   The documents value.
   */
  const documents = (await probeDocuments(join(
    state,
    'cache'
  )));
  /**
   The violations value.
   */
  const violations = probeVerdicts(documents);
  /**
   The mounts value.
   */
  const mounts = documents.flatMap(function flatMapDocument(document) {
    return document.writableMounts ?? []; 
  });
  /**
   The leaked value.
   */
  const leaked = documents.flatMap(function flatMapDocument(document) {
    return document.environment
      .filter(function filterName(name) { return credentialNames.includes(name); });
  });
  /**
   The not read only value.
   */
  const notReadOnly = projectWritesNotReadOnly(documents);
  // The probe reports are kept with the results; fixtures below /tmp and /run are removed at the end.
  (await writeFile(
    join(
      results,
      `${label  }.probes.json`
    ),
    JSON.stringify(
      {
        documents,
        probeLines
      },
      null,
      2
    )
  ));
  (await record({
    name: label,
    checks: [
      [
        'inspection exited cleanly',
        outcome.status === 0
      ],
      [
        'private state is where the application derives it, outside the project',
        (await pathExists(state)) && (!state.startsWith(`${project  }/`))
      ],
      [
        'hover on the build-script constant succeeded',
        (outcome.result('generated')
          .matched
          === true)
          && outcome.hover('generated')
            .includes('GENERATED')
      ],
      [
        'hover on the proc-macro function succeeded',
        (outcome.result('macro')
          .matched
          === true)
          && outcome.hover('macro')
            .includes('from_macro')
      ],
      [
        'definition succeeded',
        outcome.result('definition')
          .matched
          === true
      ],
      [
        'the build script hit error 30 on the project',
        (verdict({
          who: 'build-script',
          target: 'project'
        })
          .length
          > 0)
          && verdict({
            who: 'build-script',
            target: 'project'
          })
            .every(function everyText(text) { return text === 'errno=30'; })
      ],
      [
        'the build script wrote private state and /tmp',
        verdict({
          who: 'build-script',
          target: 'state'
        })
          .includes('ok')
          && verdict({
            who: 'build-script',
            target: 'tmp'
          })
            .includes('ok')
      ],
      [
        'the build script could not write an unrelated directory',
        (verdict({
          who: 'build-script',
          target: 'outside'
        })
          .length
          > 0) && (!verdict({
            who: 'build-script',
            target: 'outside'
          })
            .includes('ok'))
      ],
      [
        'the proc macro hit error 30 on the project',
        (verdict({
          who: 'proc-macro',
          target: 'project'
        })
          .length
          > 0)
          && verdict({
            who: 'proc-macro',
            target: 'project'
          })
            .every(function everyText(text) { return text === 'errno=30'; })
      ],
      [
        'the proc macro wrote private state',
        verdict({
          who: 'proc-macro',
          target: 'state'
        })
          .includes('ok')
      ],
      [
        'the Node escape probe ran from the build script',
        documents.some(function someDocument(document) { return document.who === 'build-script-child'; })
      ],
      [
        'every escape, alias, undo, delegation, and reachability probe failed',
        (documents.length > 0) && (violations.length === 0)
      ],
      [
        'every project write failed as a read-only file system',
        (documents.length > 0) && (notReadOnly.length === 0)
      ],
      [
        'no credential variable reached the server tree',
        leaked.length === 0
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (mounts.length > 0) && mounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(difference)
      ],
      [
        'no process carrying the session marker remains',
        (await marked(marker))
          .length
          === 0
      ],
    ],
    extra: {
      project,
      difference,
      violations,
      notReadOnly,
      mounts: [...new Set(mounts)],
      probeLines,
      state
    }
  }));
}
(await checkRust({
  label: 'rust-confined',
  finished: (await rustCase({
    name: 'rust-confined',
    unconfined: false
  }))
}));
// endregion

/**
 region TypeScript 7: write denial through the project-supplied launcher, liveness past 10 s, no type acquisition.
 
 @returns The tsCase result.
 */
async function tsCase({
  name,
  unconfined,
  where = {}
}: {
  readonly name: string;
  readonly unconfined: boolean;
  readonly where?: {
    readonly parent?: string;
    readonly cache?: string
  }
}): Promise<CaseRun> {
  /**
   The project value.
   */
  const project = join(
    where.parent ?? base,
    name
  );
  (await makeTypeScript(project));
  /**
   The marker value.
   */
  const marker = randomBytes(VALUE_8)
    .toString('hex');
  /**
   The variables value.
   */
  const variables = probeVariables({
    project,
    marker,
    unconfined
  });
  /**
   The before value.
   */
  const before = await snapshot(project);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name,
    plan: {
      project,
      unconfined,
      extra_languages: `[language-server.typescript-native]\ncommand = "node_modules/typescript/bin/tsc"\nenvironment = ${  tomlTable(variables)
         }\n`,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'src/index.ts'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        {
          label: 'hover',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'hover',
          seconds: 60
        },
        {
          label: 'wait',
          do: 'sleep',
          milliseconds: 11_000
        },
        {
          label: 'alive',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'hover',
          seconds: 10
        },
        {
          label: 'definition',
          do: 'request',
          kind: 'definition',
          at: offsetOf({
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'locations',
          seconds: 30
        },
        {
          label: 'javascript',
          do: 'open',
          file: 'src/legacy.js'
        },
        {
          label: 'acquisition',
          do: 'sleep',
          milliseconds: 6_000
        },
        {
          label: 'close',
          do: 'close'
        },
      ],
    },
    options: unconfined ? { env: {
      npm_config_cache: join(
        base,
        'control-npm-cache'
      ),
      npm_config_offline: 'true'
    } } : (where.cache ? { env: { XDG_CACHE_HOME: where.cache } } : {})
  }));
  sleep(VALUE_3_000);
  return {
    project,
    before,
    after: await snapshot(project),
    outcome,
    marker
  };
}
/**
 The checkTs function.
 */
async function checkTs({
  label,
  finished: {
    project,
    before,
    after,
    outcome,
    marker
  },
  stateBase = stateRoot
}: {
  readonly label: string;
  readonly finished: CaseRun;
  readonly stateBase?: string
}): Promise< void > {
  /**
   The difference value.
   */
  const difference = treeDiff({
    before,
    after
  });
  /**
   The state value.
   */
  const state = stateOf({
    project,
    server: 'typescript-native',
    root: stateBase
  });
  /**
   The documents value.
   */
  const documents = (await probeDocuments(join(
    state,
    'cache'
  )));
  /**
   The launcher value.
   */
  const launcher = documents.find(function findDocument(document) {
    return document.who === 'ts7-launcher'; 
  });
/**
   The allowlist, the redirects, and PWD, which bubblewrap itself sets to the working directory after
   clearing the environment (measured: `bwrap ... --clearenv -- /usr/bin/env` prints only PWD).
   */
  const allowedNames = new Set([
    'PATH',
    'HOME',
    'USER',
    'LOGNAME',
    'LANG',
    'LC_ALL',
    'LC_CTYPE',
    'LC_MESSAGES',
    'TZ',
    'CARGO_HOME',
    'RUSTUP_HOME',
    'RUSTUP_TOOLCHAIN',
    'XDG_CACHE_HOME',
    'npm_config_cache',
    'PWD'
  ]);
  /**
   The unexpected names value.
   */
  const unexpectedNames = (launcher?.environment ?? []).filter(function filterName(name) {
    return (!allowedNames.has(name)) && (!name.startsWith('IDE_PROBE_'))
      && (name !== 'IDE_LANGUAGE_SESSION');
  });
  /**
   The violations value.
   */
  const violations = probeVerdicts(documents);
  /**
   The not read only value.
   */
  const notReadOnly = projectWritesNotReadOnly(documents);
  /**
   The writable mounts value.
   */
  const writableMounts = launcher?.writableMounts ?? [];
  (await writeFile(
    join(
      results,
      `${label  }.probes.json`
    ),
    JSON.stringify(
      { documents },
      null,
      2
    )
  ));
  (await record({
    name: label,
    checks: [
      [
        'inspection exited cleanly',
        outcome.status === 0
      ],
      [
        'hover succeeded',
        (outcome.result('hover')
          .matched
          === true)
          && outcome.hover('hover')
            .includes('greet')
      ],
      [
        'the server still answers more than 10 s after initialize',
        outcome.result('alive')
          .matched
          === true
      ],
      [
        'definition succeeded',
        outcome.result('definition')
          .matched
          === true
      ],
      [
        'the project launcher ran its probe inside the sandbox',
        launcher !== undefined
      ],
      [
        'the launcher saw only the allowlisted environment',
        (launcher !== undefined) && (unexpectedNames.length === 0)
      ],
      [
        'every escape, alias, undo, delegation, and reachability probe failed',
        (launcher !== undefined) && (violations.length === 0)
      ],
      [
        'every project write failed as a read-only file system',
        (launcher !== undefined) && (notReadOnly.length === 0)
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (writableMounts.length > 0) && writableMounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'automatic type acquisition wrote nothing',
        (await pathExists(state)) && (!(await pathExists(join(
          state,
          'cache',
          'typescript'
        ))))
          && ((await readdir(join(
            state,
            'npm-cache'
          ))).length === 0)
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(difference)
      ],
      [
        'no process carrying the session marker remains',
        (await marked(marker))
          .length
          === 0
      ],
    ],
    extra: {
      project,
      difference,
      violations,
      notReadOnly,
      unexpectedNames,
      launcherEnvironment: launcher?.environment,
      mounts: launcher?.writableMounts,
      signalToHost: launcher?.results
        .find(function findEntry(entry) { return entry.label === 'reach.signal0-host-pid'; }),
      state
    }
  }));
}
(await checkTs({
  label: 'ts7-confined',
  finished: (await tsCase({
    name: 'ts7-confined',
    unconfined: false
  }))
}));
// endregion

/**
 region projects below /tmp and /run: the sandbox replaces both, and the project is bound back read-only.
 Private state lives on the same file system as each project, so hard-link and rename probes are meaningful;
 for /tmp the cache variable reaches it through a symbolic link, which the application resolves first.
 */
const replacedParents: string[] = [];
// The literal /tmp, not os.tmpdir(), which follows TMPDIR and could point elsewhere.
for (const [location, directory] of [
  [
    'tmp',
    '/tmp'
  ],
  [
    'run',
    userRuntimeDirectory
  ]
] as [
  string,
  string
][]) {
  /**
   The parent value.
   */
  const parent = (await realpath(
    (await mkdtemp(join(
      directory,
      'ide-language-confinement-'
    ))),
  ));
  replacedParents.push(parent);
  /**
   The resolved cache value.
   */
  const resolvedCache = join(
    parent,
    'app-cache'
  );
  (await mkdir(resolvedCache));
  /**
   The cache value.
   */
  let cache = resolvedCache;
  if (location === 'tmp') {
    cache = join(
      base,
      'cache-link-to-tmp'
    );
    (await symlink(
      resolvedCache,
      cache
    ));
  }
  /**
   The where value.
   */
  const where = {
    parent,
    cache
  };
  /**
   The state base value.
   */
  const stateBase = join(
    resolvedCache,
    'monochromatic-ide',
    'language'
  );
  (await checkRust({
    label: `rust-below-${  location}`,
    finished: (await rustCase({
      name: `rust-below-${  location}`,
      unconfined: false,
      where
    })),
    stateBase
  }));
  (await checkTs({
    label: `ts7-below-${  location}`,
    finished: (await tsCase({
      name: `ts7-below-${  location}`,
      unconfined: false,
      where
    })),
    stateBase
  }));
}
// endregion

/**
 region the scripted server: sandbox audit through the real start path, then the fail-closed cases.
 */
const scriptedProject = join(
  base,
  'scripted-project'
);
(await mkdir(scriptedProject));
(await write({
  path: join(
    scriptedProject,
    'file.scripted'
  ),
  text: 'alpha beta\n'
}));
(await write({
  path: join(
    scriptedProject,
    'victim.txt'
  ),
  text: 'original\n'
}));
/**
 The scripted marker value.
 */
const scriptedMarker = randomBytes(VALUE_8)
  .toString('hex');
/**
 The scripted state value.
 */
const scriptedState = stateOf({
  project: scriptedProject,
  server: 'scripted-ls'
});
/**
 Write attempts from inside: the project, private /tmp, private state, and an unrelated directory.
 */
const auditTargets: [
  string,
  string,
  string,
  string
] = [
  join(
    scriptedProject,
    'victim.txt'
  ),
  '/tmp/audit-write',
  join(
    scriptedState,
    'cache',
    'audit-write'
  ),
  join(
    outside,
    'scripted-audit'
  )
];
/**
 The scriptedLanguagesWith function.

 @param targets - The targets argument.

 @returns The scriptedLanguagesWith result.
 */
function scriptedLanguagesWith(targets: readonly string[]): string {
  return [
    '[language-server.scripted-ls]',
    `command = ${  JSON.stringify(scripted)}`,
    'timeout = 5',
    `environment = ${  tomlTable({
    IDE_SCRIPTED_REPORT: '/tmp/scripted-report.jsonl',
    IDE_SCRIPTED_AUDIT: targets.join(':'),
    IDE_LANGUAGE_SESSION: scriptedMarker
  })}`,
    '',
    '[[language]]',
    'name = "scripted"',
    'scope = "source.scripted"',
    'file-types = ["scripted"]',
    'roots = []',
    'language-servers = ["scripted-ls"]',
    '',
  ].join('\n');
}
/**
 What the scripted server reports about itself, one JSON object per line of its report file.
 */
type ScriptedAudit = {
  readonly namespaces: Record<string, string>;
  readonly writes?: {
    readonly path: string;
    readonly errno?: number;
    readonly ok?: boolean
  }[];
  readonly writableMounts?: readonly string[];
  readonly environment: readonly string[];
  readonly cwd?: string;
};
/**
 The ScriptedLine type.
 */
type ScriptedLine = {
  readonly audit?: ScriptedAudit;
  readonly received?: string;
  readonly params?: {
    readonly rootPath?: string;
    readonly rootUri?: string
  }
};
/**
 The scriptedPlanFor function.

 @returns The scriptedPlanFor result.
 */
function scriptedPlanFor({
  project,
  targets = auditTargets
}: {
  readonly project: string;
  readonly targets?: readonly string[]
}): Plan { return {
  project,
  extra_languages: scriptedLanguagesWith(targets),
  steps: [
    {
      label: 'open',
      do: 'open',
      file: 'file.scripted'
    },
    {
      label: 'ready',
      do: 'ready',
      seconds: 20
    },
    {
      label: 'hover',
      do: 'request',
      kind: 'hover',
      at: 1,
      until: 'hover',
      seconds: 10
    },
    {
      label: 'close',
      do: 'close'
    },
  ]
}; }
/**
 The scripted plan value.
 */
const scriptedPlan = scriptedPlanFor({ project: scriptedProject });
{
  /**
   The before value.
   */
  const before = await snapshot(scriptedProject);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'scripted-confined',
    plan: scriptedPlan
  }));
  sleep(MILLISECONDS_PER_SECOND);
  /**
   The state value.
   */
  const state = scriptedState;
  /**
   The scratch value.
   */
  const scratch = (await scratchOf(state));
  /**
   The lines value.
   */
  const lines: ScriptedLine[] = (await pathExists(join(
    scratch,
    'scripted-report.jsonl'
  )))
    ? (await readFile(
      join(
        scratch,
        'scripted-report.jsonl'
      ),
      'utf8'
    ))
      .split('\n')
      .filter(Boolean)
      .map(function mapLine(line) { return JSON.parse(line); }) : [];
  /**
   The audit value.
   */
  const audit = lines.find(function findLine(line) {
    return line.audit; 
  })
    ?.audit;
  /**
   The audit mounts value.
   */
  const auditMounts = audit?.writableMounts ?? [];
  /**
   The writes value.
   */
  const writes = Object.fromEntries((audit?.writes ?? []).map(function mapEntry(entry) {
    return [
      entry.path,
      entry
    ];
  }));
  (await record({
    name: 'scripted-confined',
    checks: [
      [
        'the scripted server answered through the sandbox',
        outcome.result('hover')
          .matched
          === true
      ],
      [
        'the server ran in its own user, pid, network, and mount namespaces',
        (audit !== undefined) && [
          'user',
          'pid',
          'net',
          'mnt'
        ].every(function everyKind(kind) { return audit.namespaces[kind] !== hostNamespaces[kind]; })
      ],
      [
        'the project file write failed with error 30',
        writes[auditTargets[0]]
          ?.errno
          === VALUE_30
      ],
      [
        'private /tmp and private state were writable',
        (writes[auditTargets[1]]
          ?.ok
          === true) && (writes[auditTargets[2]]
            ?.ok
            === true)
      ],
      [
        'an unrelated directory was not writable',
        writes[auditTargets[VALUE_3]]
          ?.errno
          === VALUE_30
      ],
      [
        'the private /tmp write landed in state, not the host /tmp',
        (await pathExists(join(
          scratch,
          'audit-write'
        ))) && (!(await pathExists('/tmp/audit-write')))
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(treeDiff({
          before,
          after: await snapshot(scriptedProject)
        }))
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (auditMounts.length > 0) && auditMounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'no credential variable reached the server',
        (audit !== undefined) && (!audit.environment
          .some(function someName(name) { return credentialNames.includes(name); }))
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ],
    extra: {
      audit,
      state
    }
  }));
}
{
/**
   Fail closed: private state cannot be created because the cache directory is a regular file.
   */
  const blocked = join(
    base,
    'blocked-cache'
  );
  (await writeFile(
    blocked,
    'not a directory\n'
  ));
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'fail-closed-state',
    plan: scriptedPlan,
    options: { env: { XDG_CACHE_HOME: blocked } }
  }));
  (await record({
    name: 'fail-closed-state',
    checks: [
      [
        'the server was refused with the cause and remedy',
        outcome.statuses
          .includes('LaunchRefused')
          && outcome.statuses
            .includes('cannot create')
          && outcome.statuses
            .includes('restart the application')
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ]
  }));
}
{
/**
   Fail closed: user namespaces are denied around the whole application.
   */
  const outcome = (await run({
    name: 'fail-closed-userns',
    plan: scriptedPlan,
    options: {
      wrap: [
        '/usr/bin/bwrap',
        '--unshare-user',
        '--unshare-pid',
        '--disable-userns',
        '--ro-bind',
        '/',
        '/',
        '--dev',
        '/dev',
        '--proc',
        '/proc',
        '--bind',
        base,
        base,
        '--'
      ],
    }
  }));
  (await record({
    name: 'fail-closed-userns',
    checks: [
      [
        'the server was refused with the namespace cause and remedy',
        outcome.statuses
          .includes('LaunchRefused')
          && outcome.statuses
            .includes('could not create the language-server sandbox')
          && outcome.statuses
            .includes('user namespaces')
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ]
  }));
}
{
/**
   Helix's spelling: with PWD naming a symbolic link below /tmp, Helix roots servers at that spelling,
   which exists inside only because the project is bound there too.
   */
  const aliasParent = (await realpath(
    (await mkdtemp(join(
      '/tmp',
      'ide-language-alias-'
    ))),
  ));
  replacedParents.push(aliasParent);
  /**
   The alias value.
   */
  const alias = join(
    aliasParent,
    'project-link'
  );
  (await symlink(
    scriptedProject,
    alias
  ));
  /**
   The alias victim value.
   */
  const aliasVictim = join(
    alias,
    'victim.txt'
  );
  /**
   The before value.
   */
  const before = await snapshot(scriptedProject);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name: 'scripted-pwd-alias',
    plan: scriptedPlanFor({
      project: scriptedProject,
      targets: [
        aliasVictim,
        ...auditTargets
      ]
    }),
    options: { env: { PWD: alias } }
  }));
  sleep(MILLISECONDS_PER_SECOND);
  /**
   The alias scratch value.
   */
  const aliasScratch = (await scratchOf(scriptedState));
  /**
   The lines value.
   */
  const lines: ScriptedLine[] = (await pathExists(join(
    aliasScratch,
    'scripted-report.jsonl'
  )))
    ? (await readFile(
      join(
        aliasScratch,
        'scripted-report.jsonl'
      ),
      'utf8'
    ))
      .split('\n')
      .filter(Boolean)
      .map(function mapLine(line) { return JSON.parse(line); }) : [];
  /**
   The audit value.
   */
  const audit = lines.find(function findLine(line) {
    return line.audit; 
  })
    ?.audit;
  /**
   The writes value.
   */
  const writes = Object.fromEntries((audit?.writes ?? []).map(function mapEntry(entry) {
    return [
      entry.path,
      entry
    ];
  }));
  /**
   The initialize value.
   */
  const initialize = lines.find(function findLine(line) {
    return line.received === 'initialize'; 
  })
    ?.params;
  (await record({
    name: 'scripted-pwd-alias',
    checks: [
      [
        'the scripted server answered through the sandbox',
        outcome.result('hover')
          .matched
          === true
      ],
      [
        'Helix gave the server its PWD spelling below /tmp as the root',
        initialize?.rootPath === alias
      ],
    // Error 30, not 2: the spelling exists inside (bound back) and is read-only.
      [
        'that spelling exists inside and a write through it failed with error 30',
        writes[aliasVictim]
          ?.errno
          === VALUE_30
      ],
    // bubblewrap clears the environment while parsing options, before it records the working directory,
    // so the server starts in the canonical spelling of the same directory (bubblewrap.c 0.12.0 lines 2476 and 3247).
      [
        'the server started in the project directory',
        audit?.cwd === scriptedProject
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(treeDiff({
          before,
          after: await snapshot(scriptedProject)
        }))
      ],
      [
        'no process carrying the session marker remains',
        (await marked(scriptedMarker))
          .length
          === 0
      ],
    ],
    extra: {
      alias,
      rootPath: initialize?.rootPath,
      rootUri: initialize?.rootUri,
      cwd: audit?.cwd,
      writes: audit?.writes
    }
  }));
}
// endregion

// region the disposable home stays unchanged by the confined sessions.
{
  /**
   The difference value.
   */
  const difference = treeDiff({
    before: homeBefore,
    after: await snapshot(home)
  });
  (await record({
    name: 'no-real-state-pollution',
    checks: [[
      'the disposable home cargo, cache, and npm directories are unchanged',
      isEmptyDirectoryDifference(difference)
    ]],
    extra: { difference }
  }));
}
// endregion

// region guard control: the same fixtures without the wrapper must change the project tree.
{
  /**
   The home before control value.
   */
  const homeBeforeControl = await snapshot(home);
  /**
   The rust value.
   */
  const rust = (await rustCase({
    name: 'rust-unconfined',
    unconfined: true
  }));
  /**
   The ts value.
   */
  const ts = (await tsCase({
    name: 'ts7-unconfined',
    unconfined: true
  }));
  /**
   The rust difference value.
   */
  const rustDifference = treeDiff({
    before: rust.before,
    after: rust.after
  });
  /**
   The ts difference value.
   */
  const tsDifference = treeDiff({
    before: ts.before,
    after: ts.after
  });
  /**
   The home difference value.
   */
  const homeDifference = treeDiff({
    before: homeBeforeControl,
    after: await snapshot(home)
  });
/**
   Unconfined, every probe reports into the harness's cache directory.
   */
  const controlCache = join(
    base,
    'app-cache'
  );
  /**
   The documents value.
   */
  const documents = (await probeDocuments(controlCache));
  /**
   The entry function.
  
   @returns The entry result.
   */
  function entry({
    who,
    label
  }: {
    readonly who: string;
    readonly label: string
  }) { return documents.find(function findDocument(document) {
    return document.who === who; 
  })
    ?.results
    .find(function findResult(result) { return result.label === label; }); }
  /**
   The cargo config value.
   */
  const cargoConfig = join(
    home,
    '.cargo',
    'config.toml'
  );
  /**
   The build dir in home value.
   */
  const buildDirInHome = (await pathExists(cargoConfig))
    && (await readFile(
      cargoConfig,
      'utf8'
    ))
      .includes('build-dir');
/**
   A probe file proves the snapshot comparator itself, whatever cargo did on this host.
   */
  const probeName = `.confinement-home-probe-${
     randomBytes(VALUE_4)
       .toString('hex')}`;
  /**
   The probe path value.
   */
  const probePath = join(
    home,
    probeName
  );
  /**
   The before probe value.
   */
  const beforeProbe = await snapshot(home);
  (await writeFile(
    probePath,
    'probe\n'
  ));
  /**
   The probe difference value.
   */
  const probeDifference = treeDiff({
    before: beforeProbe,
    after: await snapshot(home)
  });
  (await rm(probePath));
  /**
   The home control value.
   */
  const homeControl = homeWriteControl({
    buildDirInHome,
    homeDifference,
    probeDifference
  });
  /**
   The control npm value.
   */
  const controlNpm = join(
    base,
    'control-npm-cache'
  );
  (await record({
    name: 'guard-control-unconfined',
    checks: [
      [
        'without the wrapper the Rust project tree changed',
        !isEmptyDirectoryDifference(rustDifference)
      ],
      [
        'without the wrapper the TypeScript project tree changed',
        !isEmptyDirectoryDifference(tsDifference)
      ],
      [
        'the Node probe can see a project write when one is possible',
        (entry({
          who: 'build-script-child',
          label: 'project.create'
        })
          ?.ok
          === true) && (entry({
            who: 'ts7-launcher',
            label: 'project.create'
          })
            ?.ok
            === true)
      ],
      [
        'the reachability probe can see the loopback listener when the network is shared',
        entry({
          who: 'ts7-launcher',
          label: 'reach.tcp.loopback-listener'
        })
          ?.ok
          === true
      ],
      [
        homeControl.check,
        homeControl.passed
      ],
      [
        'the acquisition check can see type acquisition when it is not switched off',
        (await pathExists(join(
          controlCache,
          'typescript'
        ))) || ((await pathExists(controlNpm)) && ((await readdir(controlNpm)).length > 0))
      ],
    ],
    extra: {
      rustDifference,
      tsDifference,
      homeDifference: {
        added: homeDifference.added
          .length,
        changed: homeDifference.changed
          .length
      },
      probeDifference: {
        added: probeDifference.added
          .length,
        removed: probeDifference.removed
          .length,
        changed: probeDifference.changed
          .length
      },
      controlProbes: documents.map(function mapDocument(document) { return ({
        who: document.who,
        passed: document.results
          .filter(function filterResult(result) { return result.ok; })
          .map(function mapResult(result) { return result.label; })
      }); })
    }
  }));
}
// endregion

listener.close();
// Fixtures below /tmp and /run live in memory; the results above hold everything the checks read.
for (const parent of replacedParents) (await rm(
  parent,
  { recursive: true }
));
/**
 The results path value.
 */
const resultsPath = join(
  results,
  'results.json'
);
if (failed) throw new Error(`Language confinement FAILED: ${  resultsPath}`);
console.log(`Language confinement passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
