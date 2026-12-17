#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Check at the user boundary that a reader that stops reading the IDE's log does not freeze the window,
// and observe the defect it replaced as the guard control.
//
// Two builds come from one disposable package copy: the sources as they are, and the same sources with the
// log written synchronously from the logging thread (the writer swapped for plain standard output, where the
// log goes). Each runs in the repository's nested compositor with every record of the application on
// (`RUST_LOG=ide_app=debug,monochromatic_ide=debug`, the fixed level before 2026-10-06); a bare `debug` would
// add every library's records, about twelve times the startup log, without changing what is measured.
// The IDE's standard output goes to a FIFO that this script opens and never reads, so once the kernel's
// pipe buffer is full every write to it blocks. While keys move the caret, the script photographs the
// compositor's screen over and over (`screenshot`, which composites the latest frame the IDE committed, on the GPU)
// and records when the picture changes. A caret that moves, or blinks, redraws the window, and the redraw happens
// on the window's event loop, so a blocked event loop leaves the picture still. The IDE also stamps each key it
// handles in its own log, and the longest pause between two of those stamps is the second account of the same
// stall. After the measurement the FIFO is drained, so the log's gap warning, if any, can be read, and the IDE is quit.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import { createHash } from 'node:crypto';
import { constants } from 'node:fs';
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
  endedWithin
} from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { containerBounds } from './container-bounds.ts';
import { withoutColourSequences } from './language-log-records.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_30 value used by this script.
 */
const VALUE_30 = 30;
/**
 The VALUE_5 value used by this script.
 */
const VALUE_5 = 5;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_10_000 value used by this script.
 */
const VALUE_10_000 = 10_000;
/**
 The VALUE_120_000 value used by this script.
 */
const VALUE_120_000 = 120_000;
/**
 The VALUE_120 value used by this script.
 */
const VALUE_120 = 120;
/**
 The VALUE_200 value used by this script.
 */
const VALUE_200 = 200;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_40 value used by this script.
 */
const VALUE_40 = 40;
/**
 The VALUE_50 value used by this script.
 */
const VALUE_50 = 50;
/**
 The VALUE_12 value used by this script.
 */
const VALUE_12 = 12;
/**
 The BYTE_BUFFER_SIZE value used by this script.
 */
const BYTE_BUFFER_SIZE = 65_536;
/**
 The VALUE_20 value used by this script.
 */
const VALUE_20 = 20;
/**
 The VALUE_500 value used by this script.
 */
const VALUE_500 = 500;
/**
 The VALUE_30_000 value used by this script.
 */
const VALUE_30_000 = 30_000;
/**
 The VALUE_27 value used by this script.
 */
const VALUE_27 = 27;
/**
 The VALUE_220 value used by this script.
 */
const VALUE_220 = 220;
/**
 The VALUE_5_000 value used by this script.
 */
const VALUE_5_000 = 5_000;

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
/**
 The disposable function.

 @returns The disposable result.
 */
async function disposable({
  value,
  what
}: {
  readonly value: string;
  readonly what: string
}): Promise< string > {
  /**
   The resolved value.
   */
  const resolved = (await realpath(value));
  if ((!resolved.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(resolved))
    .isDirectory())) throw new Error(`${what  } must be a disposable directory below ${
       privateRoot}`);
  return resolved;
}
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await disposable({
  value: process.env
    .usage_cache,
  what: 'Target cache'
}));
/**
 The cargo home value.
 */
const cargoHome = process.env
  .usage_cargo ? (await disposable({
    value: process.env
      .usage_cargo,
    what: 'Cargo home copy'
  })) : 'ide-cargo';
/**
 The seconds value.
 */
const seconds = Number(process.env
  .usage_seconds
  ?? VALUE_30);
if ((!Number.isInteger(seconds)) || (seconds < VALUE_5)) throw new Error('seconds must be a whole number of at least 5');
/**
 The origin value.
 */
const origin = process.cwd();
/**
 Memory-backed storage for the live session files (see `session`).
 */
const TMPFS_MAGIC = 0x01_02_19_94;
/**
 The configured live root value.
 */
const configuredLiveRoot = process.env
  .XDG_RUNTIME_DIR;
if ((!configuredLiveRoot) || (((await stat(configuredLiveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(configuredLiveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session files');
/**
 The live root value.
 */
const liveRoot: string = configuredLiveRoot;
await demandCurrentCompositor();
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-log-stall-'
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
  profile: 'debug'
});
console.log(`LOG_STALL_ARTIFACT=${
   artifact
   } load=${
   (await readFile(
    '/proc/loadavg',
    'utf8'
  ))
    .trim()}`);

/**
 region builds
 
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
    `ide-${  label}`
  );
  (await copyFile(
    join(
      cache,
      'debug',
      'monochromatic-ide'
    ),
    binary
  ));
  return binary;
}
/**
 The replaceOne function.

 @returns The replaceOne result.
 */
function replaceOne({
  text,
  before,
  after
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string
}): string {
  /**
   The start value.
   */
  const start = text.indexOf(before);
  if (start === (-1)) throw new Error(`Mutation source anchor is absent: ${  before}`);
  if (text.includes(
    before,
    start + before.length
  )) throw new Error(`Mutation source anchor is ambiguous: ${  before}`);
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 The native path value.
 */
const nativePath = join(
  source,
  'src/native/start.rs'
);
/**
 The native value.
 */
const native = (await readFile(
  nativePath,
  'utf8'
));
/**
 One build of the IDE and what the session measured about it; the session fills the measured fields in.
 */
type Variant = {
  readonly name: string;
  readonly binary: string;
  windowShown?: boolean;
  lastStartupError?: string;
  windowAfterMs?: number | null;
  exit?: {
    readonly code: number | null;
    readonly signal: NodeJS.Signals | null
  } | { killed: boolean };
  exitAfterQuitMs?: number;
  leftovers?: readonly string[];
  drainedBytes?: number;
  forcedByCompositor?: boolean;
  keysHandled?: number;
  measured?: {
    readonly from: string;
    readonly to: string
  } | null;
  longestInputPauseMs?: number | null;
  probes?: [
    number,
    string
  ][];
  gapWarnings?: readonly string[];
  readonly keys?: number;
  readonly photographs?: number;
  readonly pictureChanges?: number;
  readonly longestStillMs?: number | null;
};
/**
 The variants value.
 */
const variants: Variant[] = [{
  name: 'background-writer',
  binary: (await build('background-writer'))
}];
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {
      (await writeFile(
        nativePath,
        native
      )); 
    }
  };

  (await writeFile(
    nativePath,
    replaceOne({
      text: native,
      before: 'logging::install(logging::filter(""), log_writer, None)?;',
      after: 'drop(log_writer);\n    logging::install(logging::filter(""), std::io::stdout, None)?;'
    })
  ));
  variants.push({
    name: 'synchronous-writer',
    binary: (await build('synchronous-writer'))
  });

}
// endregion

/**
 region session
 */
const project = join(
  artifact,
  'project'
);
(await mkdir(project));
/**
 The file value.
 */
const file = join(
  project,
  'view.txt'
);
(await writeFile(
  file,
  `${Array.from(
    { length: 400 },
    function _Callback(
    _,
    index
  ) { return `line ${  index
     } of a file whose caret moves while the log is not read`; }
  )
    .join('\n')
     }\n`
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
 The private font cache is built once before the first session; otherwise the first window waits for it
 (38 s once at a load average of 90) and the two variants would start under different conditions.
 */
const fontWarmup = (await spawnProcess(
  'fc-list',
  [],
  {
    env: {
      ...process.env,
      FONTCONFIG_FILE: fontConfig,
      XDG_CACHE_HOME: join(
        artifact,
        'cache'
      )
    },
    stdio: [
      'ignore',
      'ignore',
      'pipe'
    ],
    encoding: 'utf8'
  }
));
if (fontWarmup.status !== 0) throw new Error(`fc-list failed while building the private font cache: ${  fontWarmup.stderr}`);
/**
 One control command with a bound: the compositor answers whatever the hosted IDE does, so an answer that does not
 come in 10 s is a failure of the compositor, not a stall of the IDE.
 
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
  /**
   The bound value.
   */
  const bound = { signal: AbortSignal.timeout(VALUE_10_000) };
  {
    /**
     The  finally cleanup value.
     */
    using _finallyCleanup = {
      [Symbol.dispose]() {

        socket.destroy();
  
      }
    };

    await once(
      socket,
      'connect',
      bound
    );
    socket.write(`${line  }\n`);
    /**
     The anonymous value.
     */
    const [response] = await once(
      socket,
      'data',
      bound
    );
    return String(response)
      .trim();
  
  }
}
/**
 The picture the compositor shows now, as a hash of the PNG it composited. Every call writes the same file.
 
 @returns The pictureHash result.
 */
async function pictureHash({
  socketPath,
  path
}: {
  readonly socketPath: string;
  readonly path: string
}): Promise<string> {
  /**
   The response value.
   */
  const response = await control({
    socketPath,
    line: `screenshot ${  path}`
  });
  if (!response.startsWith('ok')) throw new Error(`screenshot was refused: ${  response}`);
  return createHash('sha256')
    .update((await readFile(path)))
    .digest('hex');
}

/**
 The longest distance between two neighbouring edges, or null when there are fewer than two.
 
@param edges - The edges argument.
 
 @returns The longestGap result.
 */
function longestGap(edges: number[]): number | null {
  return edges.length > 1 ? Math.max(...edges.slice(1)
    .map(function mapAt(
      at,
      index
    ) { return at - (edges[index] ?? at); })) : null;
}

/**
 The session function.

 @param variant - The variant argument.

 @returns The session result.
 */
async function session(variant: Variant): Promise<Variant> {
  /**
   The directory value.
   */
  const directory = join(
    artifact,
    variant.name
  );
  (await mkdir(directory));
/**
   Live files go to memory-backed storage: an append to a busy disk can block for many seconds, which
   would stall the compositor's own logging and blur what is measured. They are copied to the artifact after.
   */
  const live = (await mkdtemp(join(
    liveRoot,
    `ide-log-stall-${  variant.name
       }-`
  )));
  /**
   The fifo value.
   */
  const fifo = join(
    live,
    'stdout.fifo'
  );
  if ((await spawnProcess(
    'mkfifo',
    [
      '--mode=600',
      fifo
    ]
  ))
    .status
    !== 0) throw new Error(`mkfifo failed for ${  fifo}`);
/**
   Opened for reading and writing so the open does not wait for a writer; nothing is read until the drain.
   */
  const unread = await open(
    fifo,
    'r+'
  );
  /**
   The socket path value.
   */
  const socketPath = join(
    live,
    'control.sock'
  );
  /**
   The compositor log path value.
   */
  const compositorLogPath = join(
    live,
    'compositor.log'
  );
  /**
   The compositor log value.
   */
  const compositorLog = await open(
    compositorLogPath,
    'w'
  );
  /**
   The environment value.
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
    IDE_STALL_FIFO: fifo,
    IDE_STALL_RUST_LOG: 'ide_app=debug,monochromatic_ide=debug'
  };
  if (runtime) environment.HELIX_RUNTIME = runtime;
  delete environment.RUST_LOG;
/**
   Only the IDE's standard output goes to the FIFO, and only the IDE gets RUST_LOG; the compositor logs to a file.
   The compositor hands its own standard streams to the program it hosts, so the redirection happens in a shell
   that then becomes the IDE (`exec`); redirecting the compositor itself would stall the compositor too.
   */
  const launcher = [
    '/bin/sh',
    '-c',
    'RUST_LOG="$IDE_STALL_RUST_LOG" exec "$0" "$@" >"$IDE_STALL_FIFO"',
    variant.binary,
    project,
    '--file',
    file
  ];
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
      ...launcher
    ],
    {
      env: environment,
      stdio: [
        'ignore',
        compositorLog.fd,
        compositorLog.fd
      ]
    }
  );
  /**
   The exited value.
   */
  const exited = new Promise<{
    readonly code: number | null;
    readonly signal: NodeJS.Signals | null
  }>(function doneCallback(done) { host.on(
    'exit',
    function codeCallback(
      code,
      signal
    ) {  done({
      code,
      signal
    }); }
  ); });
/**
   [milliseconds into the measurement, picture hash] for each photograph, and the times the picture changed.
   */
  const probes: [
    number,
    string
  ][] = [];
  /**
   The changes value.
   */
  const changes: number[] = [];
  /**
   The picture path value.
   */
  const picturePath = join(
    live,
    'picture.png'
  );
  /**
   The keys value.
   */
  let keys = 0;
  /**
   The measured from value.
   */
  let measuredFrom: number | undefined;
  /**
   The measured to value.
   */
  let measuredTo: number | undefined;
  /**
   The started value.
   */
  const started = performance.now();
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {

/**
     Drain the FIFO so the IDE can write again, then quit it; the drained text holds any gap warning.
     A non-blocking descriptor is read in a timer: a blocking read of a FIFO that this script also holds open
     for writing would never return and keep the script alive after its work.
     */
        const drained: Buffer[] = [];
    /**
     The drain fd value.
     */
        const drainHandle = await open(
          fifo,
          constants.O_RDONLY | constants.O_NONBLOCK
        );
    /**
     The drain once value.
     */
        const drainOnce = async function valueCallback(): Promise<void> {
      /**
       The buffer value.
       */
          const buffer = Buffer.alloc(BYTE_BUFFER_SIZE);
          for (;;) {
            let count: number;
            try {
              count = (await drainHandle.read(
                buffer,
                0,
                buffer.length,
                null
              )).bytesRead;
            } catch (error) { if ((Error.isError(error,)) && ('code' in error)
              && (error.code === 'EAGAIN')) return; throw error; }
            if (count === 0) return;
            drained.push(
              Buffer.from(buffer.subarray(
                0,
                count
              )),
            );
          }
        };
    /**
     The draining value.
     */
        const draining = setInterval(
          function drainTick() { void drainOnce(); },
          VALUE_20
        );
        await wait(VALUE_500);
    /**
     The quit at value.
     */
        const quitAt = performance.now();
        try {
          await control({
            socketPath,
            line: 'quit'
          });
        } catch (error) {
      // The session cannot be asked to quit; a signal is the only way to end it.
          console.error(`the session did not accept its quit request: ${  Error.isError(error,) ? error.message : String(error)}`);
          host.kill('SIGTERM');
        }
    // The compositor gets time to stop its private bus; a forced kill leaves that bus behind.
        if (await endedWithin(
          exited,
          VALUE_30_000
        )) {
          variant.exit = await exited;
        } else {
          host.kill('SIGTERM');
          if (await endedWithin(
            exited,
            VALUE_10_000
          )) variant.exit = await exited;
          else {
            host.kill('SIGKILL');
            variant.exit = { killed: true };
          }
        }
        variant.exitAfterQuitMs = Math.round(performance.now() - quitAt);
        clearInterval(draining);
        await drainOnce();
        await drainHandle.close();
        await unread.close();
        await compositorLog.close();
    // Processes the compositor started for this session (its private bus) must be gone with it.
        variant.leftovers = (await spawnProcess(
          'pgrep',
          [
            '--full',
            `monochromatic-nested-wayland-session-${  host.pid  }-`
          ],
          { encoding: 'utf8' }
        ))
          .stdout
          .trim()
          .split('\n')
          .filter(Boolean);
        for (const pid of variant.leftovers) (await spawnProcess(
          'kill',
          [pid]
        ));
    /**
     The text value.
     */
        const text = withoutColourSequences(Buffer.concat(drained)
          .toString());
        (await writeFile(
          join(
            directory,
            'ide-log-drained.log'
          ),
          text
        ));
        (await copyFile(
          compositorLogPath,
          join(
            directory,
            'compositor.log'
          )
        ));
        (await rm(
          live,
          {
            recursive: true,
            force: true
          }
        ));
        variant.drainedBytes = Buffer.concat(drained)
          .length;
        variant.forcedByCompositor = (await readFile(
          join(
            directory,
            'compositor.log'
          ),
          'utf8'
        ))
          .includes('forcing shutdown');
/**
     The IDE stamps each key it handles on the window's thread; the longest pause between two of them inside
     the measured interval is the window's own account of how long it could not handle input.
     */
        const handled = text.split('\n')
          .filter(function filterLine(line) { return line.includes('monochromatic_ide::native::input:'); })
          .map(function mapLine(line) { return Date.parse(line.slice(
            0,
            VALUE_27
          )); })
          .filter(function filterAt(at) { return (at >= (measuredFrom ?? Infinity)) && (at <= (measuredTo ?? (-Infinity))); });
        variant.keysHandled = handled.length;
        variant.measured = (measuredFrom === undefined) || (measuredTo === undefined) ? null : {
          from: new Date(measuredFrom).toISOString(),
          to: new Date(measuredTo).toISOString()
        };
/**
     The interval's start and end count as edges, so a window that stops handling keys for good shows that pause too.
     */
        const edges = (measuredFrom === undefined) || (measuredTo === undefined) ? [] : [
          measuredFrom,
          ...handled,
          measuredTo
        ];
        variant.longestInputPauseMs = longestGap(edges);
        variant.probes = probes;
        variant.gapWarnings = text.split('\n')
          .filter(function filterLine(line) { return line.includes('were not written because the log output did not accept them'); })
          .map(function mapLine(line) { return line.slice(
            0,
            VALUE_220
          ); });
  
      }
    };

/**
     The compositor lists the IDE's window once the IDE has committed its first frame. A loop that is blocked
     before that never maps a window, which counts as a window that never showed, not as a setup failure.
     */
    const ready = performance.now() + VALUE_120_000;
    variant.windowShown = false;
    while (performance.now() < ready) {
      if (host.exitCode !== null) throw new Error(`${variant.name  }: the compositor exited early; inspect ${
         directory}`);
      try {
        /**
         The windows value.
         */
        const windows = await control({
          socketPath,
          line: 'windows'
        });
        if (windows.startsWith('ok') && (!/^ok 0\b/.test(windows))) {
          variant.windowShown = true;
          break;
        }
      } catch (error) {
        // The control socket does not exist yet, or the compositor is not answering; the loop's own deadline decides.
        variant.lastStartupError = (Error.isError(error,) ? error.message : String(error)).slice(
          0,
          VALUE_120
        );
      }
      await wait(VALUE_200);
    }
    variant.windowAfterMs = variant.windowShown ? Math.round(performance.now() - started) : null;
/**
     Keys come at a steady pace whether or not the IDE answers; each caret move logs debug records.
     */
    const end = performance.now() + (seconds
      * MILLISECONDS_PER_SECOND);
    measuredFrom = Date.now();
    /**
     The down value.
     */
    let down = true;
    /**
     The typing value.
     */
    const typing = (async function valueCallback() {
      while (variant.windowShown && (performance.now() < end)) {
        /**
         The response value.
         */
        const response = await control({
          socketPath,
          line: `key ${  down ? 'down' : 'up'}`
        });
        if (response.startsWith('ok')) keys += 1;
        if ((keys % VALUE_40)
          === 0) down = !down;
        await wait(VALUE_50);
      }
    })();
/**
     The first photograph opens the measurement, so a picture that never changes shows as no change at all.
     */
    let lastHash = variant.windowShown ? await pictureHash({
      socketPath,
      path: picturePath
    }) : undefined;
    if (lastHash !== undefined) probes.push([
      0,
      lastHash.slice(
        0,
        VALUE_12
      )
    ]);
    while (variant.windowShown && (performance.now() < end)) {
      await wait(VALUE_200);
      /**
       The at value.
       */
      const at = Date.now() - measuredFrom;
      /**
       The hash value.
       */
      const hash = await pictureHash({
        socketPath,
        path: picturePath
      });
      probes.push([
        at,
        hash.slice(
          0,
          VALUE_12
        )
      ]);
      if (hash !== lastHash) changes.push(at);
      lastHash = hash;
    }
    await typing;
    measuredTo = Date.now();
  
  }
/**
   The longest time the picture stood still, counted from the start of the measurement and to its end, so a picture
   that stops changing for good shows that stillness too. The resolution is one photograph, about 200 ms.
   */
  const stillEdges = (measuredFrom === undefined) || (measuredTo === undefined) ? [] : [
    0,
    ...changes,
    measuredTo - measuredFrom
  ];
  Object.assign(
    variant,
    {
      keys,
      photographs: probes.length,
      pictureChanges: changes.length,
      longestStillMs: longestGap(stillEdges),
    }
  );
  return variant;
}
// endregion

/**
 The results value.
 */
const results: Variant[] = [];
for (const variant of variants) {
  results.push(await session(variant));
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
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
/**
 The anonymous value.
 */
const [current, synchronous] = results;
if ((current === undefined) || (synchronous === undefined)) throw new Error('The check measures two builds; a build is missing from the results');
/**
 Two accounts of the window's thread: the longest pause between two keys it handled (its own records,
 stamped when handled), and the longest time the compositor's picture of the window stood still while the caret
 moved. A pause or a still picture of 5 s counts as a stall. A busy host can delay single redraws by seconds,
 so a stall needs 5 s, and slower answers are recorded in results.json but do not decide the check.
 
@param item - The item argument.
 
 @returns The describe result.
 */
function describe(item: Variant): string {
  return `${item.keysHandled  } keys handled, longest pause ${
   item.longestInputPauseMs
   } ms; window shown: ${
   item.windowShown}`;
}
/**
 The describePicture function.

 @param item - The item argument.

 @returns The describePicture result.
 */
function describePicture(item: Variant): string {
  return !item.windowShown ? 'no window was mapped in 120 s, so no photograph was taken' : `${item.pictureChanges  } picture changes in ${
   item.photographs
   } photographs, longest still ${
   item.longestStillMs
   } ms`;
}
/**
 The stalled function.

 @param item - The item argument.

 @returns The stalled result.
 */
function stalled(item: Variant): boolean {
  return (!item.windowShown) || (item.keysHandled === 0)
    || ((item.longestInputPauseMs ?? 0) >= VALUE_5_000);
}
/**
 The stillPicture function.

 @param item - The item argument.

 @returns The stillPicture result.
 */
function stillPicture(item: Variant): boolean {
  return (!item.windowShown) || (item.longestStillMs === null)
    || ((item.longestStillMs ?? 0) >= VALUE_5_000);
}
/**
 The checks value.
 */
const checks: [
  string,
  boolean
][] = [
  [
    `with the background writer, the window kept handling input (${  describe(current)
       })`,
    !stalled(current)
  ],
  [
    `with the background writer, the picture kept changing (${  describePicture(current)
       })`,
    !stillPicture(current)
  ],
  [
    `with the synchronous writer, the window stopped handling input (${  describe(synchronous)
       })`,
    stalled(synchronous)
  ],
  [
    `with the synchronous writer, the picture stood still (${  describePicture(synchronous)
       })`,
    stillPicture(synchronous)
  ],
  [
    'no process the compositor started outlived it',
    results.every(function everyItem(item) { return item.leftovers
      ?.length
      === 0; })
  ],
];
for (const [check, passed] of checks) console.log((passed ? 'PASS ' : 'FAIL ') + check);
/**
 The results path value.
 */
const resultsPath = join(
  artifact,
  'results.json'
);
(await writeFile(
  resultsPath,
  JSON.stringify(
    {
      load: (await readFile(
        '/proc/loadavg',
        'utf8'
      ))
        .trim(),
      results,
      checks
    },
    null,
    2
  )
));
if (!checks.every(function everyValue([, passed]) {
  return passed; 
})) throw new Error(`Log stall check FAILED: ${  resultsPath}`);
console.log(`Log stall check passed: ${  resultsPath}`);
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
