/* oxlint-disable eslint/no-await-in-loop -- The runner starts containers and samples pressure in step order, each step waiting for the one before. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// containers for stress-native.
import {
  containerBounds,
  diskWeightArguments,
  type ContainerBounds
} from './container-bounds.ts';
import {
  join,
  resolve
} from 'node:path';
import {
  homedir,
  loadavg
} from 'node:os';
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  stat
} from 'node:fs/promises';
import {
  spawnProcess,
  type ProcessResult
} from './async-child-process.ts';
import { registerStopHandlers } from './stress-native-signals.ts';
import { spawn } from 'node:child_process';
import { createWriteStream } from 'node:fs';
import { gpuArguments } from './gpu-arguments.ts';
import {
  PRIVATE_GROUP_OTHER_BITS,
  VALUE_64,
  BYTES_PER_KIBIBYTE,
  options,
  VALUE_60
} from './stress-native.options.ts';
/**
 The limits value.
 */
export const limits: ContainerBounds = containerBounds();
console.error(limits.summary);
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: 0o700
  }
));
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) {
  throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
}
/**
 The logs value.
 */
export const logs: string = (await mkdtemp(join(
  privateRoot,
  'stress-'
)));
/**
 The name value.
 */
export const name: string = `ide-stress-${  process.pid}`;
/**
 The build name value.
 */
export const buildName: string = `ide-stress-build-${  process.pid}`;
/**
 Bound of the container that runs the tests: starving the tests themselves is the only load the tool makes.
 */
export const runBound: string[] = [
  '--memory=2g',
  '--cpus=2',
  '--pids-limit=2048',
  '--ulimit',
  'nofile=4096:4096',
  ...diskWeightArguments()
];
/**
 The image value.
 */
const image = 'localhost/monochromatic/ide';
/**
 The package directory value.
 */
const packageDirectory = resolve('.');
/**
 The root clippy config value.
 */
const rootClippyConfig = resolve(
  packageDirectory,
  '../../../clippy.toml'
);

/**
 The podman function.

 @param args - The args argument.

 @param inherit - The inherit argument.

 @returns The podman result.

 @internal
 */
export async function podman({
  args,
  inherit = false
}: {
  readonly args: readonly string[];
  readonly inherit?: boolean
}): Promise<ProcessResult<string>> { return (await spawnProcess({
  program: 'podman',
  args,
  options: {
    encoding: 'utf8',
    stdio: inherit ? 'inherit' : [
      'ignore',
      'pipe',
      'pipe'
    ],
    maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
      * BYTES_PER_KIBIBYTE
  }
})); }

/**
 Remove both containers; safe to call twice.

 @internal
 */
export async function cleanUp(): Promise<void> {
  (await podman({ args: [
    'rm',
    '--force',
    '--time',
    '0',
    name
  ] }));
  (await podman({ args: [
    'rm',
    '--force',
    '--time',
    '0',
    buildName
  ] }));
}
registerStopHandlers(cleanUp);

/**
 Sentinel returned when no card reports its video memory.
 */
const NO_VIDEO_MEMORY: unique symbol = Symbol('ide-app.stress-native.no-video-memory');
/**
 The video memory of the largest card, read from sysfs, or NO_VIDEO_MEMORY when no card reports it.
 
 @returns The videoMemory result.
 */
async function videoMemory(): Promise< {
  readonly used: number;
  readonly total: number
} | typeof NO_VIDEO_MEMORY > {
  /**
   The best value.
   */
  const best: {
    memory?: {
      readonly used: number;
      readonly total: number
    }
  } = {};
  for (const card of (await readdir('/sys/class/drm'))
    .filter(function filterEntry(entry) { return /^card[0-9]+$/u.test(entry); })) {
    try {
      /**
       The total value.
       */
      const total = Number((await readFile(
        `/sys/class/drm/${card}/device/mem_info_vram_total`,
        'utf8'
      )));
      /**
       The used value.
       */
      const used = Number((await readFile(
        `/sys/class/drm/${card}/device/mem_info_vram_used`,
        'utf8'
      )));
      if ((best.memory === undefined) || (total
        > best.memory
          .total)) {
        best.memory = {
          used,
          total
        };
      }
    } catch (error) {
      // A card without the counters is not the one the tests render on.
    }
  }
  return best.memory ?? NO_VIDEO_MEMORY;
}

/**
 Peak video memory and load average seen while sampling, so a failure can be read against the pressure it met.
 */
export const pressure: {
  vramPeak: number;
  vramTotal: number;
  loadPeak: number;
  samples: number
} = {
  vramPeak: 0,
  vramTotal: 0,
  loadPeak: 0,
  samples: 0
};
/**
 The sample function.

 @internal
 */
export async function sample(): Promise<void> {
  /**
   The memory value.
   */
  const memory = (await videoMemory());
  if (memory !== NO_VIDEO_MEMORY) {
    pressure.vramPeak = Math.max(
      pressure.vramPeak,
      memory.used
    );
    pressure.vramTotal = memory.total;
  }
  pressure.loadPeak = Math.max(
    pressure.loadPeak,
    loadavg()[0] ?? 0
  );
  pressure.samples += 1;
}

/**
 Run one command in a container and wait for it; output goes to `logFile`.
 
@param container - The container argument.
 
@param command - The command argument.
 
@param logFile - The logFile argument.
 
 @returns The execute result.

 @internal
 */
export function execute({
  container,
  command,
  logFile
}: {
  readonly container: string;
  readonly command: readonly string[];
  readonly logFile: string
}): Promise<number> {
  /**
   The execute promise.
   */
  const deferred = Promise.withResolvers<number>();
  /**
   The child value.
   */
  const child = spawn(
    'podman',
    [
      'exec',
      ...limits.environmentArguments,
      container,
      ...command
    ],
    { stdio: [
      'ignore',
      'pipe',
      'pipe'
    ] }
  );
/**
   The log grows while the run goes on, so its progress can be read from outside.
   */
  const log = createWriteStream(logFile);
  child.stdout
    .pipe(
    log,
    { end: false }
    );
  child.stderr
    .pipe(
    log,
    { end: false }
    );
  child.on(
    'close',
    function statusCallback(status) {
      log.end(function endValue() {
        deferred.resolve(status ?? 1); 
      });
    }
  );
  return deferred.promise;
}

/**
 Start a detached container that sleeps until the deadline; builds and tests run in it through `podman exec`.
 
@param container - The container argument.
 
@param bound - The bound argument.

 @internal
 */
export async function startContainer({
  container,
  bound
}: {
  readonly container: string;
  readonly bound: readonly string[]
}): Promise<void> {
  /**
   The started value.
   */
  const started = (await podman({ args: [
    'run',
    '--detach',
    '--rm',
    '--network=none',
    '--name',
    container,
    ...gpuArguments,
    ...bound,
    '--security-opt',
    'label=disable',
    '--volume',
    `${packageDirectory  }:/work`,
    '--volume',
    'ide-cargo:/cargo',
    '--volume',
    `${rootClippyConfig  }:/clippy-conf/clippy.toml:ro`,
    '--env',
    'CLIPPY_CONF_DIR=/clippy-conf',
    '--workdir',
    '/work',
    ...limits.environmentArguments,
    '--env',
    'SLINT_EMIT_DEBUG_INFO=1',
    '--env',
    'HELIX_RUNTIME=/work/target/debug/runtime',
    image,
    'sleep',
    String(options.deadlineMinutes * VALUE_60),
  ] }));
  if (started.status !== 0) {
    throw new Error(`Could not start the container: ${  started.stderr}`);
  }
}
