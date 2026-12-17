#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Measure what the idle IDE costs with expanded folders: CPU time, read system calls, directory listings,
// and log output over a fixed interval, for the shipped safety sweep and for a comparison interval.
// Both builds come from one disposable package copy; only the `SAFETY_SWEEP` constant differs.
// The IDE runs in the repository's nested compositor, so a host Wayland session is required.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { createConnection } from 'node:net';
import { homedir } from 'node:os';
import {
  join,
  relative,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  compositor,
  demandCurrentCompositor,
  endSession,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { containerBounds } from './container-bounds.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { safetySweepDeclaration } from './refresh-policy-sweep.ts';
import { inotifyWatchCount } from './inotify-fdinfo.ts';
import { pressureShares } from './pressure-shares.ts';
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { median } from './median.ts';
import {
  isPrintedDecimal,
  isPrintedWholeNumber,
  reportedColumns
} from './strace-summary.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_200 value used by this script.
 */
const VALUE_200 = 200;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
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
 The VALUE_40 value used by this script.
 */
const VALUE_40 = 40;
/**
 The VALUE_11 value used by this script.
 */
const VALUE_11 = 11;
/**
 The VALUE_12 value used by this script.
 */
const VALUE_12 = 12;
/**
 The VALUE_23 value used by this script.
 */
const VALUE_23 = 23;
/**
 The VALUE_6 value used by this script.
 */
const VALUE_6 = 6;
/**
 The VALUE_9 value used by this script.
 */
const VALUE_9 = 9;
/**
 The VALUE_500 value used by this script.
 */
const VALUE_500 = 500;
/**
 The VALUE_120_000 value used by this script.
 */
const VALUE_120_000 = 120_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_5_000 value used by this script.
 */
const VALUE_5_000 = 5_000;
/**
 The VALUE_5 value used by this script.
 */
const VALUE_5 = 5;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
const containerLimits = containerBounds();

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
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await realpath(process.env
  .usage_cache));
if ((!cache.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cache))
  .isDirectory())) throw new Error(`Target cache must be a disposable directory below ${  privateRoot}`);
/**
 The cargo home value.
 */
let cargoHome = 'ide-cargo';
if (process.env
  .usage_cargo) {
  cargoHome = (await realpath(process.env
    .usage_cargo));
  if ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
    .isDirectory())) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
}
/**
 The profile value.
 */
const profile = process.env
  .usage_profile
  ?? 'debug';
if ((profile !== 'debug') && (profile !== 'release')) throw new Error('profile must be debug or release');
/**
 The positive function.

 @returns The positive result.
 */
function positive({
  name,
  fallback
}: {
  readonly name: string;
  readonly fallback: string
}): number {
  /**
   The value value.
   */
  const value = Number(process.env[`usage_${  name}`] ?? fallback);
  if ((!Number.isInteger(value)) || (value < 1)) throw new Error(`${name  } must be a positive integer`);
  return value;
}
/**
 The compare value.
 */
const compare = positive({
  name: 'compare',
  fallback: '10'
});
/**
 The seconds value.
 */
const seconds = positive({
  name: 'seconds',
  fallback: '60'
});
/**
 The runs value.
 */
const runs = positive({
  name: 'runs',
  fallback: '3'
});
/**
 The folder counts value.
 */
const folderCounts = (process.env
  .usage_folders
  ?? '1,12,100').split(',')
  .map(Number);
if (folderCounts.some(function someCount(count) {
  return (!Number.isInteger(count)) || (count < 1)
    || (count > VALUE_200);
})) throw new Error('folders must be whole numbers from 1 to 200');

/**
 The IDE writes its log from a writer thread, but a log on a busy disk still delays the records this
 measurement times. The live log therefore goes to memory-backed storage and is copied to the artifact after.
 */
const TMPFS_MAGIC = 0x01_02_19_94;
/**
 The live root value.
 */
const liveRoot = process.env
  .XDG_RUNTIME_DIR;
if ((!liveRoot) || (((await stat(liveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(liveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session logs');

/**
 The origin value.
 */
const origin = process.cwd();
await demandCurrentCompositor();
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-idle-cost-'
)));
// build.rs embeds target/crate-licenses.json, which the notices task writes; the disposable target directory needs its copy.
if (!(await pathExists(join(
  cache,
  'crate-licenses.json'
)))) (await copyFile(
  join(
    origin,
    'target/crate-licenses.json'
  ),
  join(
    cache,
    'crate-licenses.json'
  )
));
/**
 The source value.
 */
const source = join(
  artifact,
  'package'
);
(await cp(
  origin,
  source,
  {
    recursive: true,
    filter: function filterPath(path) { return ![
      'target',
      '.git',
      'node_modules'
    ].includes(relative(
      origin,
      path
    )
      .split(sep)[0]
      ?? ''); }
  }
));
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
await bringWhatTheBuildEmbeds({
  origin,
  cache,
  profile
});
console.log(`IDLE_COST_ARTIFACT=${  artifact
   } profile=${
   profile}`);

/**
 Build the shipped interval first, then the comparison interval from the same copy.
 */
const policyPath = join(
  source,
  'src/refresh_policy.rs'
);
/**
 The policy value.
 */
const policy = (await readFile(
  policyPath,
  'utf8'
));
/**
 The shipped value.
 */
const shipped = safetySweepDeclaration(policy);
if (!shipped) throw new Error(`Cannot find the SAFETY_SWEEP constant in ${  policyPath}`);
if (seconds < (VALUE_3
  * Math.max(
    shipped.seconds,
    compare
  ))) throw new Error('seconds must cover at least three safety sweeps of the slower build');
/**
 The build function.

 @param label - The label argument.

 @returns The build result.
 */
async function build(label: string): Promise< string > {
  /**
   The result value.
   */
  const result = (await spawnProcess(
    'podman',
    [
      'run',
      '--rm',
      '--network=none',
      ...containerLimits.limitArguments,
      '--security-opt',
      'label=disable',
      '--volume',
      `${source  }:/work`,
      '--volume',
      `${cache  }:/work/target`,
      '--volume',
      `${cargoHome  }:/cargo`,
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      'localhost/monochromatic/ide',
      'cargo',
      'build',
      '--offline',
      ...(profile === 'release' ? ['--release'] : []),
    ],
    {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
  (await writeFile(
    join(
      artifact,
      `build-${  label
       }.log`
    ),
    (result.stdout ?? '') + (result.stderr ?? '')
  ));
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`Build ${  label
     } failed; inspect ${
     artifact}`);
  /**
   The binary value.
   */
  const binary = join(
    artifact,
    `ide-sweep-${  label}`
  );
  (await copyFile(
    join(
      cache,
      profile,
      'monochromatic-ide'
    ),
    binary
  ));
  return binary;
}
/**
 One build of the IDE with the sweep interval it was compiled with.
 */
type Variant = {
  readonly sweep: number;
  readonly binary: string
};
/**
 The shipped text value.
 */
const shippedText = String(shipped.seconds);
/**
 The shipped variant value.
 */
const shippedVariant: Variant = {
  sweep: shipped.seconds,
  binary: (await build(`${shippedText  }s`))
};
/**
 The variants value.
 */
const variants: Variant[] = [shippedVariant];
if (compare !== shippedVariant.sweep) {
  (await writeFile(
    policyPath,
    policy.replace(
      shipped.text,
      `pub const SAFETY_SWEEP: Duration = Duration::from_secs(${  compare
       });`
    )
  ));
  variants.push({
    sweep: compare,
    binary: (await build(`${compare  }s`))
  });
  (await writeFile(
    policyPath,
    policy
  ));
}

/**
 One fixture per folder count: sibling folders of eight files each beside the displayed file.
 Folders one level below the root keep path resolution as short as in an ordinary project.
 
@param count - The count argument.
 
 @returns The fixture result.
 */
async function fixture(count: number): Promise< {
  readonly project: string;
  readonly file: string
} > {
  /**
   The project value.
   */
  const project = join(
    artifact,
    `project-${  count}`
  );
  for (let index = 0; index < count; index++) {
    /**
     The folder value.
     */
    const folder = join(
      project,
      `folder-${
         String(index)
           .padStart(
            VALUE_3,
            '0'
          )}`
    );
    (await mkdir(
      folder,
      { recursive: true }
    ));
    for (let entry = 0; entry < VALUE_8; entry++) (await writeFile(
      join(
        folder,
        `file-${  entry
         }.txt`
      ),
      'idle fixture\n'
    ));
  }
  /**
   The file value.
   */
  const file = join(
    project,
    'view.txt'
  );
  (await writeFile(
    file,
    'I am a big cat.\n'.repeat(VALUE_40)
  ));
  return {
    project,
    file
  };
}
/**
 The font config value.
 */
const fontConfig = join(
  artifact,
  'fonts.conf'
);
(await writeFile(
  fontConfig,
  '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>'
));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
/**
 The runtime value.
 */
const runtime = (await Promise.all([
  join(
    origin,
    'target/debug/runtime'
  ),
  join(
    cache,
    'debug/runtime'
  )
].map(async function existingPath(path) {
  return (await pathExists(path)) ? path : ''; 
}))).find(function firstNonEmpty(path) {
  return path !== ''; 
});
/**
 The IDE logs warnings only unless RUST_LOG asks for more; this measurement reads its debug records and the
 compositor's close records, and both programs read RUST_LOG.
 */
const environment: NodeJS.ProcessEnv = {
  ...process.env,
  SLINT_BACKEND: 'winit',
  FONTCONFIG_FILE: fontConfig,
  XDG_CONFIG_HOME: join(
    artifact,
    'config'
  ),
  XDG_CACHE_HOME: join(
    artifact,
    'cache'
  ),
  XDG_DATA_HOME: join(
    artifact,
    'data'
  ),
  RUST_LOG: 'nested_wayland_session=info,ide_app=debug,monochromatic_ide=debug'
};
if (runtime) environment.HELIX_RUNTIME = runtime;

/**
 The cpuTicks function.

 @param pid - The pid argument.

 @returns The cpuTicks result.
 */
async function cpuTicks(pid: string): Promise< number > {
  /**
   The stat value.
   */
  const stat = (await readFile(
    `/proc/${  pid
       }/stat`,
    'utf8'
  ));
  /**
   The fields value.
   */
  const fields = stat.slice(stat.lastIndexOf(')') + 2)
    .split(' ');
  return Number(fields[VALUE_11]) + Number(fields[VALUE_12]);
}
/**
 The IDE's inotify watches: one `inotify wd:` line per watch in each inotify descriptor's fdinfo.
 
@param pid - The pid argument.
 
 @returns The inotifyWatches result.
 */
async function inotifyWatches(pid: string): Promise< number > {
  /**
   The fds value.
   */
  const fds = await Promise.all((await readdir(`/proc/${  pid  }/fd`)).map(async function inotifyFd(fd) {
    try {
      return (await readlink(`/proc/${  pid  }/fd/${  fd}`)) === 'anon_inode:inotify' ? fd : '';
    } catch (error) {
      return '';
    }
  }));
  /**
   The counts value.
   */
  const counts = await Promise.all(fds.filter(function present(fd) {
    return fd !== ''; 
  })
    .map(async function watchCount(fd) {
      return inotifyWatchCount({ fdinfo: (await readFile(
        `/proc/${  pid  }/fdinfo/${  fd}`,
        'utf8'
      )) });
    }));
  return counts.reduce(
    function sumCounts(
      total,
      count
    ) { return total + count; },
    0
  );
}
/**
 The counters of /proc/<pid>/io, of which this script reads the two named here.
 */
type ProcessIo = {
  readonly syscr: number;
  readonly rchar: number
};
/**
 The io function.

 @param pid - The pid argument.

 @returns The io result.
 */
async function io(pid: string): Promise< ProcessIo > {
  return Object.fromEntries((await readFile(
    `/proc/${  pid  }/io`,
    'utf8'
  ))
    .trim()
    .split('\n')
    .map(function mapLine(line) { return line.split(': '); })
    .map(function mapKey([key, value]) { return [
      key,
      Number(value)
    ]; })) as ProcessIo;
}
/**
 The ticks per second value.
 */
const ticksPerSecond = Number((await spawnProcess(
  'getconf',
  ['CLK_TCK'],
  { encoding: 'utf8' }
))
  .stdout
  .trim());
/**
 Share of recent time in which some task (`some`) or every task (`full`) waited for the resource.
 
 @returns The pressure result.
 */
async function pressure(): Promise<Record<string, number>> {
  /**
   The shares value.
   */
  const shares = await Promise.all([
    'cpu',
    'io'
  ].map(async function mapResource(resource) { return pressureShares({
    resource,
    text: (await readFile(
      `/proc/pressure/${  resource}`,
      'utf8'
    ))
  }); }));
  /**
   The shares merged into one record.
   */
  const merged: Record<string, number> = {};
  for (const share of shares) {
    for (const [key, value] of Object.entries(share)) merged[key] = value;
  }
  return merged;
}
/**
 The control function.

 @returns The control result.
 */
async function control({
  socketPath,
  line
}: {
  readonly socketPath: string;
  readonly line: string
}): Promise<string> {
  /**
   The socket value.
   */
  const socket = createConnection(socketPath);
  await once(
    socket,
    'connect'
  );
  socket.write(`${line  }\n`);
  /**
   The anonymous value.
   */
  const [response] = await once(
    socket,
    'data'
  );
  socket.end();
  return String(response)
    .trim();
}
/**
 The round function.

 @returns The round result.
 */
function round({
  value,
  digits
}: {
  readonly value: number;
  readonly digits: number
}): number { return Number(value.toFixed(digits)); }
/**
 The distance from each value to the one before it.
 
@param values - The values argument.
 
 @returns The differences result.
 */
function differences(values: number[]): number[] {
  return values.slice(1)
    .map(function mapValue(
      value,
      index
    ) { return value - (values[index] ?? value); });
}
/**
 The stampOf function.

 @param line - The line argument.

 @returns The stampOf result.
 */
function stampOf(line: string): number {
  return Date.parse(`${line.slice(
  0,
  VALUE_23
)  }Z`);
}

/**
 Expand every folder with real key input through the compositor's seat: Tab moves focus from the source
 to the tree, then Right expands a collapsed folder and Down moves on. Late listings shift rows under the
 focused index, which only makes the walk revisit rows, so each round presses twice the final row count.
 */
async function expandAll({
  socketPath,
  logPath,
  count
}: {
  readonly socketPath: string;
  readonly logPath: string;
  readonly count: number
}): Promise<void> {
  /**
   The key value.
   
   @param name - The name argument.
   */
  async function key(name: string): Promise<void> {
    /**
     The response value.
     */
    const response = await control({
      socketPath,
      line: `key ${  name}`
    });
    if (!response.startsWith('ok')) throw new Error(`Key ${  name
       } was refused: ${
       response}`);
    await wait(VALUE_8);
  }
  /**
   The watching value.
   
   @returns The watching result.
   */
  async function watching() {
    return withoutColourSequences((await readFile(
      logPath,
      'utf8'
    )))
      .split('\n')
      .filter(function filterLine(line) { return line.includes('watching directory'); })
      .length;
  }
  for (let attempt = 0; (attempt < VALUE_6) && ((await watching()) < (count
    + 1)); attempt++) {
    // Tab until the tree has focus; while the source has it, these keys only move its caret.
    await key('tab');
    await key('home');
    for (let step = 0; (step < (2
      * ((VALUE_9 * count)
        + VALUE_12))) && ((await watching()) < (count
          + 1)); step++) {
      await key('right');
      await key('down');
    }
    await wait(VALUE_500);
  }
  if ((await watching()) < (count
    + 1)) throw new Error(`Only ${  await watching()
       } of ${
       count + 1
       } folders became watched; inspect ${
       logPath}`);
}

/**
 Run the IDE once, wait until every folder is watched and startup has settled, then call `measure(pid, log)`.
 The result also says whether the compositor had to force the IDE closed, which a stalled IDE causes.
 */
const live = (await mkdtemp(join(
  liveRoot,
  'ide-idle-cost-'
)));
/**
 The session function.

 @returns The session result.
 */
async function session<Value>({
  variant,
  count,
  tag,
  measure
}: {
  readonly variant: Variant;
  readonly count: number;
  readonly tag: string;
  readonly measure: (
    pid: string,
    logPath: string
  ) => Promise<Value>;
}): Promise<{
  readonly value: Value;
  readonly forced_close: boolean
}> {
  /**
   The anonymous value.
   */
  const {
    project,
    file
  } = (await fixture(count));
  /**
   The socket path value.
   */
  const socketPath = join(
    artifact,
    `control-${  tag
       }.sock`
  );
  /**
   The live path value.
   */
  const livePath = join(
    live,
    `ide-${  tag
       }.log`
  );
  /**
   The log path value.
   */
  const logPath = join(
    artifact,
    `ide-${  tag
       }.log`
  );
  /**
   The log value.
   */
  const log = await open(
    livePath,
    'w'
  );
  /**
   The host value.
   */
  const host = spawn(
    compositor,
    [
      '--socket',
      socketPath,
      '--size',
      '1100x660',
      '--color-scheme',
      'dark',
      '--',
      variant.binary,
      project,
      '--file',
      file
    ],
    {
      env: environment,
      stdio: [
        'ignore',
        log.fd,
        log.fd
      ]
    }
  );
  /**
   The exited value.
   */
  const exited = once(
    host,
    'exit'
  );
  /**
   The value value.
   */
  let value: Value;
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {

    /**
     The leftovers value.
     */
        const leftovers = {
          compositorProcess: host.pid,
          application: variant.binary,
          project
        };
        await (host.exitCode === null
          ? endSession({
            ask: async function askValue() { return (await control({
              socketPath,
              line: 'quit'
            })); },
            exited,
            kill: function killSignal(signal) { host.kill(signal); },
            leftovers
          })
          : sweepSessionLeftovers(leftovers));
        await log.close();
        (await copyFile(
          livePath,
          logPath
        ));
        (await rm(livePath));
  
      }
    };

    /**
     The deadline value.
     */
    const deadline = performance.now() + VALUE_120_000;
    /**
     The pid value.
     */
    let pid: string | undefined;
    while (true) {
      if (host.exitCode !== null) throw new Error(`The compositor exited early; inspect ${  logPath}`);
      if (performance.now() > deadline) throw new Error(`The IDE did not start watching its root in 120 s; inspect ${  logPath}`);
/**
       The compositor also starts helpers, and a child that has not replaced itself yet still carries the
       compositor's own command line, so only a child whose program is exactly the IDE binary counts.
       */
      const candidates = (await spawnProcess(
        'pgrep',
        [
          '--parent',
          String(host.pid)
        ],
        { encoding: 'utf8' }
      ))
        .stdout
        .trim()
        .split('\n')
        .filter(Boolean);
      /**
       The matches value.
       */
      const matches = await Promise.all(candidates.map(async function isIdeChild(child) {
        try {
          return (await readFile(
            `/proc/${  child  }/cmdline`,
            'utf8'
          )).split('\0')[0] === variant.binary;
        } catch (error) {
          // A helper can exit between the listing and this read; anything else is a real failure.
          if (!((Error.isError(error,)) && ('code' in error)
            && ((error.code === 'ENOENT') || (error.code === 'ESRCH')))) throw error;
          return false;
        }
      }));
      pid ??= candidates[matches.indexOf(true)];
      /**
       The watching value.
       */
      const watching = withoutColourSequences((await readFile(
        livePath,
        'utf8'
      )))
        .split('\n')
        .filter(function filterLine(line) { return line.includes('watching directory'); })
        .length;
      if (pid && (watching >= 1)) break;
      await wait(VALUE_200);
    }
    await wait(MILLISECONDS_PER_SECOND);
    await expandAll({
      socketPath,
      logPath: livePath,
      count
    });
    await wait(VALUE_5_000);
    value = await measure(
      pid,
      livePath
    );
  
  }
  return {
    value,
    forced_close: withoutColourSequences((await readFile(
      logPath,
      'utf8'
    )))
      .includes('ignored close request')
  };
}

/**
 One sample of the idle IDE over the interval. `rejected` names why the interval cannot be used:
 the IDE logs every safety reread, so a silence longer than one sweep plus a second means the IDE or
 the whole host stood still for part of the interval, and its counts would understate the cost.
 */
type IdleSample = {
  readonly inotify_watches: number;
  readonly cpu_ms_per_s: number;
  readonly read_calls_per_s: number;
  readonly read_bytes_per_s: number;
  readonly listings_per_s: number;
  readonly directories_listed: number;
  readonly sweeps_started: number;
  readonly sweep_gap_median_s: number | null;
  readonly longest_silence_s: number;
  readonly log_lines_per_s: number;
  readonly log_bytes_per_s: number;
  readonly host_load: number;
  readonly pressure_before: Record<string, number>;
  readonly pressure_after: Record<string, number>;
  rejected?: string;
};
/**
 The sample function.

 @param sweep - The sweep argument.

 @returns The sample result.
 */
function sample(sweep: number) {
  return async function pidCallback(
    pid: string,
    logPath: string
  ): Promise<IdleSample> {
  /**
   The before value.
   */
    const before = {
      ticks: (await cpuTicks(pid)),
      io: (await io(pid)),
      log: (await stat(logPath))
        .size,
      at: performance.now(),
      wall: Date.now(),
      load: (await readFile(
        '/proc/loadavg',
        'utf8'
      ))
        .split(' ')[0],
      pressure: await pressure()
    };
    await wait(seconds * MILLISECONDS_PER_SECOND);
  /**
   The elapsed value.
   */
    const elapsed = (performance.now() - before.at) / MILLISECONDS_PER_SECOND;
  /**
   The after value.
   */
    const after = {
      ticks: (await cpuTicks(pid)),
      io: (await io(pid)),
      wall: Date.now(),
      pressure: await pressure()
    };
  /**
   The appended value.
   */
    const appended = withoutColourSequences((await readFile(
      logPath,
      'utf8'
    ))
      .slice(before.log));
  /**
   The lines value.
   */
    const lines = appended.split('\n')
      .filter(Boolean);
  /**
   The own value.
   */
    const own = lines.filter(function filterLine(line) {
      return line.includes('ide_app::') || line.includes('monochromatic_ide::'); 
    });
  /**
   The stamps value.
   */
    const stamps = [
      before.wall,
      ...own.map(stampOf)
        .filter(function checkFinite(value) { return Number.isFinite(value); }),
      after.wall
    ];
  /**
   The silence value.
   */
    const silence = Math.max(...differences(stamps)) / MILLISECONDS_PER_SECOND;
  /**
   The sweeps value.
   */
    const sweeps = own.filter(function filterLine(line) {
      return line.includes('started the safety reread'); 
    })
      .map(stampOf);
  /**
   The gaps value.
   */
    const gaps = differences(sweeps)
      .toSorted(function sortLeft(
        left,
        right
      ) { return left - right; });
  /**
   The listed value.
   */
    const listed = own.filter(function filterLine(line) {
      return line.includes('read directory snapshot'); 
    });
    return {
      inotify_watches: (await inotifyWatches(pid)),
      cpu_ms_per_s: round({
        value: (((after.ticks - before.ticks) * MILLISECONDS_PER_SECOND)
          / ticksPerSecond) / elapsed,
        digits: 2
      }),
      read_calls_per_s: round({
        value: (after.io
          .syscr
          - before.io
            .syscr) / elapsed,
        digits: 1
      }),
      read_bytes_per_s: Math.round((after.io
        .rchar
        - before.io
          .rchar) / elapsed),
      listings_per_s: round({
        value: listed.length / elapsed,
        digits: 2
      }),
      directories_listed: new Set(listed.map(function directoryPath(entry) { return listedDirectoryPath(entry); })).size,
      sweeps_started: sweeps.length,
      sweep_gap_median_s: gaps.length === 0 ? null : round({
        value: (median(gaps) ?? 0) / MILLISECONDS_PER_SECOND,
        digits: 2
      }),
      longest_silence_s: round({
        value: silence,
        digits: 2
      }),
      log_lines_per_s: round({
        value: lines.length / elapsed,
        digits: 1
      }),
      log_bytes_per_s: Math.round(Buffer.byteLength(appended) / elapsed),
      host_load: Number(before.load),
      pressure_before: before.pressure,
      pressure_after: after.pressure,
      ...(silence > (sweep
        + 1) ? { rejected: `the IDE logged nothing for ${  round({
        value: silence,
        digits: 1
      })
         } s, longer than one ${
         sweep
         } s sweep plus 1 s` } : {}),
    };
  };
}

/**
 The `ATTEMPTS` constant.
 */
const ATTEMPTS = 4;
/**
 One measured row of the results file: a sample, or the system call counts of the strace run.
 */
type IdleRow = {
  readonly sweep_s: number;
  readonly folders: number;
  readonly run: number | string;
  readonly attempt?: number;
  readonly forced_close?: boolean;
  readonly calls_per_s?: Record<string, number>;
} & Partial<IdleSample>;
/**
 The results value.
 */
const results: IdleRow[] = [];
/**
 The save function.

 @returns The save result.
 */
async function save() {
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      {
        profile,
        seconds,
        runs,
        variants: variants.map(function mapItem(item) { return item.sweep; }),
        results
      },
      null,
      2
    )
  ));
}
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {

      (await rm(
        live,
        {
          recursive: true,
          force: true
        }
      ));

    }
  };

  for (const count of folderCounts) {
    // Builds alternate within each run, so slow drift of the host load affects both alike.
    for (let run = 1; run <= runs; run++) {
      for (const variant of variants) {
        for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
          /**
           The tag value.
           */
          const tag = `${variant.sweep  }s-${
             count
             }-run${
             run
             }${attempt === 1 ? '' : `-try${  attempt}`}`;
          /**
           The anonymous value.
           */
          const {
            value,
            forced_close
          } = await session({
            variant,
            count,
            tag,
            measure: sample(variant.sweep)
          });
          /**
           The row value.
           */
          const row: IdleRow = {
            sweep_s: variant.sweep,
            folders: count,
            run,
            attempt,
            ...value,
            forced_close
          };
          if (forced_close && (!row.rejected)) row.rejected = 'the IDE did not close when asked, so it had stalled';
          results.push(row);
          (await save());
          console.log(JSON.stringify(row));
          if (!row.rejected) break;
        }
      }
    }
    for (const variant of variants) {
/**
       One further run under strace counts every system call; its CPU time is not comparable and not recorded.
       */
      const tag = `${variant.sweep  }s-${
         count
         }-strace`;
      /**
       The summary path value.
       */
      const summaryPath = join(
        artifact,
        `strace-${  tag
           }.txt`
      );
      /**
       The anonymous value.
       */
      const { value: calls } = await session({
        variant,
        count,
        tag,
        measure: async function measurePid(pid) {
          /**
           The tracer value.
           */
          const tracer = spawn(
            'strace',
            [
              '--follow-forks',
              '--summary-only',
              `--attach=${  pid}`,
              `--output=${  summaryPath}`
            ],
            { stdio: 'ignore' }
          );
          /**
           The done value.
           */
          const done = once(
            tracer,
            'exit'
          );
          /**
           The started value.
           */
          const started = performance.now();
          await wait(seconds * MILLISECONDS_PER_SECOND);
          /**
           The elapsed value.
           */
          const elapsed = (performance.now() - started) / MILLISECONDS_PER_SECOND;
          tracer.kill('SIGINT');
          await done;
          /**
           The counted value.
           */
          const counted: Record<string, number> = {};
          for (const line of (await readFile(
            summaryPath,
            'utf8'
          ))
            .split('\n')) {
            /**
             The row value.
             */
            const row = reportedColumns(line);
            /**
             The seconds value.
             */
            const seconds = row[0] ?? '';
            /**
             The calls value.
             */
            const calls = row[VALUE_3] ?? '';
            /**
             The name value.
             */
            const name = row.at(-1) ?? '';
            if ((row.length >= VALUE_5) && isPrintedDecimal(seconds)
              && isPrintedWholeNumber(calls)) counted[name] = round({
                value: Number(calls) / elapsed,
                digits: 1
              });
          }
          return counted;
        }
      });
      results.push({
        sweep_s: variant.sweep,
        folders: count,
        run: 'strace',
        calls_per_s: calls
      });
      (await save());
      /**
       The shown value.
       */
      const shown = [
        'openat',
        'getdents64',
        'read',
        'statx',
        'newfstatat',
        'readlink',
        'close',
        'write',
        'futex',
        'total'
      ].map(function mapName(name) { return `${name  }=${  calls[name] ?? 0}`; })
        .join(' ');
      console.log(`${JSON.stringify({
        sweep_s: variant.sweep,
        folders: count,
        run: 'strace'
      })  } ${
         shown}`);
    }
  }

}

/**
 Lowest, middle, and highest accepted run per build and folder count; the spread between runs of one
 build is the noise that a difference between builds has to exceed.
 
@param values - The values argument.
 
 @returns The spread result.
 */
function spread(values: number[]): string {
  /**
   The sorted value.
   */
  const sorted = [...values].toSorted(function sortLeft(
    left,
    right
  ) { return left - right; });
  return sorted.length === 0 ? 'none' : [
    sorted[0],
    sorted[Math.floor(sorted.length / 2)],
    sorted.at(-1)
  ].join('/');
}
for (const count of folderCounts) {
  for (const variant of variants) {
    /**
     The all value.
     */
    const all = results.filter(function filterRow(row) {
      return (row.folders === count) && (row.sweep_s === variant.sweep)
        && (row.run !== 'strace');
    });
    /**
     The kept value.
     */
    const kept = all.filter(function filterRow(row) {
      return !row.rejected; 
    });
    console.log([
      'SUMMARY',
      `folders=${  count}`,
      `sweep=${  variant.sweep
         }s`,
      `accepted=${  kept.length}`,
      `rejected=${  all.length - kept.length}`,
      ...([
        'inotify_watches',
        'cpu_ms_per_s',
        'read_calls_per_s',
        'listings_per_s',
        'log_lines_per_s'
      ] as const).map(function mapName(name) { return `${name  }=${
         spread(kept.flatMap(function flatMapRow(row) { return (row[name] === undefined ? [] : [row[name]]); }))}`; })
    ].join(' '));
  }
}
console.log(`Idle cost results: ${  join(
  artifact,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
