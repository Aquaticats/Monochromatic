#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Positive control for the inotify watch limit: run the real IDE in the nested compositor inside a disposable
// user namespace whose own watch limit (user.max_inotify_watches) is lowered, so only a few shown folders
// can be watched. The host's limit is never touched; the namespace and its limit end with the session.
// The script expands every folder with real keys, then checks that the IDE logged the limit once, made only a
// few failing watch calls (counted by strace) instead of one per folder per sweep, still listed a file created
// in an unwatched folder through the timers and the safety sweep, retried at once when the tree was scrolled
// (Home moves the selection from the last row to the first), and logged once when the limit was raised.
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
  realpath,
  rm,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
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
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { straceLineMilliseconds } from './strace-timestamp.ts';
import { withoutColourSequences } from './language-log-records.ts';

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
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
/**
 The VALUE_8 value used by this script.
 */
const VALUE_8 = 8;
/**
 The VALUE_23 value used by this script.
 */
const VALUE_23 = 23;
/**
 The VALUE_120_000 value used by this script.
 */
const VALUE_120_000 = 120_000;
/**
 The VALUE_200 value used by this script.
 */
const VALUE_200 = 200;
/**
 The VALUE_1_500 value used by this script.
 */
const VALUE_1_500 = 1_500;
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
 The VALUE_2_000 value used by this script.
 */
const VALUE_2_000 = 2_000;
/**
 The VALUE_3_000 value used by this script.
 */
const VALUE_3_000 = 3_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_27 value used by this script.
 */
const VALUE_27 = 27;
/**
 The VALUE_220 value used by this script.
 */
const VALUE_220 = 220;
/**
 The VALUE_70_000 value used by this script.
 */
const VALUE_70_000 = 70_000;
/**
 The VALUE_2_500 value used by this script.
 */
const VALUE_2_500 = 2_500;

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
 The folders value.
 */
const folders = positive({
  name: 'folders',
  fallback: '12'
});
/**
 The limit value.
 */
const limit = positive({
  name: 'limit',
  fallback: '4'
});
/**
 The seconds value.
 */
const seconds = positive({
  name: 'seconds',
  fallback: '60'
});
if (limit >= (folders
  + 1)) throw new Error('limit must be below the number of shown directories (folders + 1)');

/**
 The IDE logs from the UI thread; a live log on a busy disk would stall it, so it goes to memory-backed storage.
 */
const TMPFS_MAGIC = 0x01_02_19_94;
/**
 The live root value.
 */
const liveRoot = process.env
  .XDG_RUNTIME_DIR;
if ((!liveRoot) || (((await stat(liveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(liveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session log');
for (const tool of [
  'unshare',
  'nsenter',
  'strace'
]) {
  if ((await spawnProcess(
    tool,
    ['--version'],
    { stdio: 'ignore' }
  ))
    .status
    !== 0) throw new Error(`This control needs ${  tool}`);
}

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
  'ide-watch-limit-'
)));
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
  profile: 'debug'
});
console.log(`WATCH_LIMIT_ARTIFACT=${  artifact}`);
/**
 The built value.
 */
const built = (await spawnProcess(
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
    '--bin',
    'monochromatic-ide',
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
    'build.log'
  ),
  (built.stdout ?? '') + (built.stderr ?? '')
));
if (built.error) throw built.error;
if (built.status !== 0) throw new Error(`Build failed; inspect ${  join(
  artifact,
  'build.log'
)}`);
/**
 The binary value.
 */
const binary = join(
  artifact,
  'monochromatic-ide'
);
(await copyFile(
  join(
    cache,
    'debug',
    'monochromatic-ide'
  ),
  binary
));

/**
 Sibling folders of eight files each beside the displayed file, as in the idle-cost measurement.
 */
const project = join(
  artifact,
  'project'
);
for (let index = 0; index < folders; index++) {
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
    'limit fixture\n'
  ));
}
/**
 The displayed value.
 */
const displayed = join(
  project,
  'view.txt'
);
(await writeFile(
  displayed,
  'I am a big cat.\n'
));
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
 The measurement reads the IDE's debug lines; a build that logs warnings by default shows more when RUST_LOG asks.
 */
const environment: NodeJS.ProcessEnv = {
  ...process.env,
  RUST_LOG: 'ide_app=debug,monochromatic_ide=debug',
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
  )
};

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
 Keys are paced: a burst faster than the IDE reads its events overflows the compositor's 4096-byte
 buffer for the client, and libwayland then disconnects the IDE (measured: 'Data too big for buffer').
 */
async function key({
  socketPath,
  name
}: {
  readonly socketPath: string;
  readonly name: string
}): Promise<void> {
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
 The live value.
 */
const live = (await mkdtemp(join(
  liveRoot,
  'ide-watch-limit-'
)));
/**
 The live path value.
 */
const livePath = join(
  live,
  'ide.log'
);
/**
 The lines function.

 @returns The lines result.
 */
async function lines(): Promise< string[] > {
  return withoutColourSequences((await readFile(
    livePath,
    'utf8'
  )))
    .split('\n')
    .filter(Boolean);
}
/**
 The own function.

 @returns The own result.
 */
async function own(): Promise<string[]> {
  return (await lines())
    .filter(function filterLine(line) { return line.includes('ide_app::') || line.includes('monochromatic_ide::'); });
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
 The socket path value.
 */
const socketPath = join(
  artifact,
  'control.sock'
);
/**
 The log value.
 */
const log = await open(
  livePath,
  'w'
);
/**
 The namespace's root writes the namespace's own limit, then becomes the IDE; the host limit is not touched.
 */
const inner = `echo ${  limit
   } > /proc/sys/user/max_inotify_watches && exec "$0" "$@"`;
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
    'unshare',
    '--user',
    '--map-root-user',
    'sh',
    '-c',
    inner,
    binary,
    project,
    '--file',
    displayed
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
 The numbers the control collects; each is set once its measurement has run, and the verdict reads them at the end.
 */
type WatchLimitResults = {
  readonly folders: number;
  readonly limit: number;
  readonly seconds: number;
  observed_seconds?: number;
  limit_warnings?: number;
  directory_failure_warnings?: number;
  warn_lines?: readonly string[];
  watching_lines?: number;
  sweeps_in_window?: number;
  watch_calls_in_window?: number;
  failed_watch_calls_in_window?: number;
  created_file_listed_after_ms?: number | null;
  scroll_retry_lines?: number;
  watch_calls_before_scroll?: number;
  first_watch_call_after_scroll_ms?: number | null;
  raise_status?: number | null;
  raise_error?: string;
  available_again_after_ms?: number | null;
  available_again_lines?: number;
};
/**
 The results value.
 */
const results: WatchLimitResults = {
  folders,
  limit,
  seconds
};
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
      results,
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

  /**
   The leftovers value.
   */
      const leftovers = {
        compositorProcess: host.pid,
        application: binary,
        project
      };
      if (host.exitCode === null) {
        await endSession({
          ask: async function askValue() { return (await control({
            socketPath,
            line: 'quit'
          })); },
          exited,
          kill: function killSignal(signal) { host.kill(signal); },
          leftovers
        });
      } else {
        await sweepSessionLeftovers(leftovers);
      }
      await log.close();
      (await copyFile(
        livePath,
        join(
          artifact,
          'ide.log'
        )
      ));
      (await rm(
        live,
        {
          recursive: true,
          force: true
        }
      ));

    }
  };

/**
   The IDE is the child whose program is the IDE binary after `sh` replaced itself.
   */
  const deadline = performance.now() + VALUE_120_000;
  /**
   The pid value.
   */
  let pid: string | undefined;
  while (!pid) {
    if (host.exitCode !== null) throw new Error(`The compositor exited early; inspect ${  livePath}`);
    if (performance.now() > deadline) throw new Error('The IDE did not start in 120 s');
    /**
     The children value.
     */
    const children = (await spawnProcess(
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
    const matches = await Promise.all(children.map(async function isIdeChild(child) {
      try {
        return (await readFile(
          `/proc/${  child  }/cmdline`,
          'utf8'
        ))
          .split('\0')[0]
          === binary;
      } catch (error) {
        if (!((Error.isError(error,)) && ('code' in error)
          && ((error.code === 'ENOENT') || (error.code === 'ESRCH')))) throw error;
        return false;
      }
    }));
    pid = children[matches.indexOf(true)];
    await wait(VALUE_200);
  }
  while (!(await own())
    .some(function someLine(line) { return line.includes('started inotify file-change watching'); })) {
    if (performance.now() > deadline) throw new Error('The IDE did not start watching in 120 s');
    await wait(VALUE_200);
  }
  await wait(VALUE_1_500);
/**
   Expand every folder with real keys: Tab to the tree, Home, then Right and Down for each row.
 
 @returns The listed result.
 */
  async function listed() {
    return new Set((await own())
      .filter(function filterLine(line) { return line.includes('applied tree directory snapshot') && line.includes('folder-'); })
      .map(function mapLine(line) { return listedDirectoryPath(line); })).size;
  }
  for (let attempt = 0; (attempt < VALUE_6) && ((await listed()) < folders); attempt++) {
    for (const name of [
      'tab',
      'home'
    ]) await key({
      socketPath,
      name
    });
    for (let step = 0; (step < (2
      * ((VALUE_9 * folders)
        + 2))) && ((await listed()) < folders); step++) {
      await key({
        socketPath,
        name: 'right'
      });
      await key({
        socketPath,
        name: 'down'
      });
    }
    await wait(VALUE_500);
  }
  if ((await listed()) < folders) throw new Error(`Only ${  (await listed())
     } of ${
     folders
     } folders were expanded; inspect ${
     livePath}`);
  await wait(VALUE_2_000);
  /**
   The trace path value.
   */
  const tracePath = join(
    artifact,
    'strace.txt'
  );
/**
   Every thread of the IDE, so the watch thread's calls are seen; only the watch calls are recorded.
   */
  const tracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--trace=inotify_add_watch',
      `--output=${  tracePath}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The traced value.
   */
  const traced = once(
    tracer,
    'exit'
  );
  /**
   The observed from value.
   */
  const observedFrom = Date.now();
  /**
   The start lines value.
   */
  const startLines = (await own())
    .length;
  // A file created in the last folder, which sorts last and so waits on the limit.
  await wait(VALUE_3_000);
/**
   The IDE logs canonical paths and the scratch root can be a symlink (the agent scratch lives on another drive),
   so the log is searched by the canonical folder path.
   */
  const unwatched = join(
    (await realpath(project)),
    `folder-${
       String(folders - 1)
         .padStart(
          VALUE_3,
          '0'
        )}`
  );
  /**
   The created at value.
   */
  const createdAt = Date.now();
  (await writeFile(
    join(
      unwatched,
      'created-under-limit.txt'
    ),
    'seen through the sweep\n'
  ));
  await wait((seconds * MILLISECONDS_PER_SECOND)
    - VALUE_3_000);
  tracer.kill('SIGINT');
  await traced;
  /**
   The window value.
   */
  const window = (await own())
    .slice(startLines);
  /**
   The all value.
   */
  const all = (await own());
  /**
   The listing value.
   */
  const listing = all.find(function findLine(line) {
    return line.includes('read directory snapshot') && line.includes(unwatched)
      && line.includes('entries=9')
      && (stampOf(line) >= createdAt);
  });
  /**
   The trace value.
   */
  const trace = (await readFile(
    tracePath,
    'utf8'
  ))
    .split('\n')
    .filter(function filterLine(line) { return line.includes('inotify_add_watch('); });
  results.observed_seconds = Math.round((Date.now() - observedFrom) / MILLISECONDS_PER_SECOND);
  results.limit_warnings = all.filter(function filterLine(line) {
    return line.includes(' WARN ') && line.includes('fs.inotify.max_user_watches'); 
  })
    .length;
  results.directory_failure_warnings = all.filter(function filterLine(line) {
    return line.includes('directory watch failed'); 
  })
    .length;
  results.warn_lines = all.filter(function filterLine(line) {
    return line.includes(' WARN '); 
  })
    .map(function mapLine(line) { return line.slice(
      VALUE_27,
      VALUE_220
    ); });
  results.watching_lines = all.filter(function filterLine(line) {
    return line.includes('watching directory'); 
  })
    .length;
  results.sweeps_in_window = window.filter(function filterLine(line) {
    return line.includes('started the safety reread'); 
  })
    .length;
  results.watch_calls_in_window = trace.length;
  results.failed_watch_calls_in_window = trace.filter(function filterLine(line) {
    return line.includes('ENOSPC'); 
  })
    .length;
  results.created_file_listed_after_ms = listing ? stampOf(listing) - createdAt : null;
  (await save());
/**
   Scrolling retries the watches at once: by now the backoff waits at least 16 s, so a call within a second
   of the key comes from the scroll. The expansion left the selection on the last row, so Home scrolls.
   */
  const scrollTrace = join(
    artifact,
    'strace-scroll.txt'
  );
  /**
   The scroll tracer value.
   */
  const scrollTracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--timestamps=format:unix,precision:ms',
      '--trace=inotify_add_watch',
      `--output=${  scrollTrace}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The scroll traced value.
   */
  const scrollTraced = once(
    scrollTracer,
    'exit'
  );
  await wait(VALUE_1_500);
  /**
   The scrolled at value.
   */
  const scrolledAt = Date.now();
  await key({
    socketPath,
    name: 'home'
  });
  await wait(VALUE_1_500);
  scrollTracer.kill('SIGINT');
  await scrollTraced;
  /**
   The scroll calls value.
   */
  const scrollCalls = (await readFile(
    scrollTrace,
    'utf8'
  ))
    .split('\n')
    .filter(function filterLine(line) { return line.includes('inotify_add_watch('); })
    .map(function mapLine(line) { return straceLineMilliseconds(line); });
  results.scroll_retry_lines = (await own())
    .filter(function filterLine(line) { return line.includes('the tree scrolled while shown folders lack a watch') && (stampOf(line) >= scrolledAt); })
    .length;
  results.watch_calls_before_scroll = scrollCalls.filter(function filterAt(at) {
    return at < scrolledAt; 
  })
    .length;
  results.first_watch_call_after_scroll_ms = scrollCalls.filter(function filterAt(at) {
    return at >= scrolledAt; 
  })
    .map(function mapAt(at) { return at - scrolledAt; })[0]
    ?? null;
  (await save());
/**
   Raise the namespace's limit from inside the namespace, then wait for a retry to watch everything.
   */
  const raised = (await spawnProcess(
    'nsenter',
    [
      '--target',
      String(pid),
      '--user',
      '--preserve-credentials',
      'sh',
      '-c',
      'echo 1000 > /proc/sys/user/max_inotify_watches'
    ],
    { encoding: 'utf8' }
  ));
  results.raise_status = raised.status;
  results.raise_error = (raised.stderr ?? '').trim();
  /**
   The raised at value.
   */
  const raisedAt = Date.now();
/**
   What the IDE logs when a watch was really added again (update_limit in src/change_watch/reconcile.rs).
   */
  const limitEndedLine = 'inotify watch added again';
  // The longest backoff step after one minute under the limit is 64 s; an expansion change would retry at once.
  while (((Date.now() - raisedAt) < VALUE_70_000) && (!(await own())
    .some(function someLine(line) { return line.includes(limitEndedLine); }))) await wait(VALUE_500);
  /**
   The back value.
   */
  const back = (await own())
    .find(function findLine(line) { return line.includes(limitEndedLine); });
  results.available_again_after_ms = back ? stampOf(back) - raisedAt : null;
  results.available_again_lines = (await own())
    .filter(function filterLine(line) { return line.includes(limitEndedLine); })
    .length;
  (await save());

}
console.log(JSON.stringify(
  results,
  null,
  2
));
/**
 The failures value.
 */
const failures: string[] = [];
if (results.limit_warnings !== 1) failures.push(`expected one limit warning, saw ${  results.limit_warnings}`);
if (results.directory_failure_warnings !== 0) failures.push(`per-directory failure warnings: ${  results.directory_failure_warnings}`);
if ((results.created_file_listed_after_ms === null) || ((results.created_file_listed_after_ms ?? 0) > VALUE_2_500)) failures.push('the file in an unwatched folder was not listed within 2.5 s');
if ((results.failed_watch_calls_in_window ?? 0) > 10) failures.push(`too many failing watch calls: ${  results.failed_watch_calls_in_window}`);
if (((results.scroll_retry_lines ?? 0) < 1) || (results.first_watch_call_after_scroll_ms === null)
  || ((results.first_watch_call_after_scroll_ms ?? 0) > MILLISECONDS_PER_SECOND)) failures.push('scrolling did not retry the watches within a second');
if (results.watch_calls_before_scroll !== 0) failures.push(`watch calls in the 1.5 s before the scroll: ${  results.watch_calls_before_scroll}`);
if (results.available_again_lines !== 1) failures.push(`expected one line when watches became available, saw ${  results.available_again_lines}`);
if (failures.length > 0) throw new Error(`Watch-limit control failed: ${  failures.join('; ')
   }; inspect ${
   artifact}`);
console.log(`Watch-limit control passed: ${  artifact}`);
/* oxlint-enable eslint/no-await-in-loop */
