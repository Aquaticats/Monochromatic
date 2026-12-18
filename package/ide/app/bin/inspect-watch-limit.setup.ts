/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// setup for inspect-watch-limit.
import { containerBounds } from './container-bounds.ts';
import {
  join,
  relative,
  sep
} from 'node:path';
import { homedir } from 'node:os';
import {
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  realpath,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import { demandCurrentCompositor } from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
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
export const VALUE_3 = 3;
/**
 The VALUE_8 value used by this script.
 */
export const VALUE_8 = 8;
/**
 The VALUE_23 value used by this script.
 */
export const VALUE_23 = 23;
/**
 The VALUE_120_000 value used by this script.
 */
export const VALUE_120_000 = 120_000;
/**
 The VALUE_200 value used by this script.
 */
export const VALUE_200 = 200;
/**
 The VALUE_1_500 value used by this script.
 */
export const VALUE_1_500 = 1_500;
/**
 The VALUE_6 value used by this script.
 */
export const VALUE_6 = 6;
/**
 The VALUE_9 value used by this script.
 */
export const VALUE_9 = 9;
/**
 The VALUE_500 value used by this script.
 */
export const VALUE_500 = 500;
/**
 The VALUE_2_000 value used by this script.
 */
export const VALUE_2_000 = 2_000;
/**
 The VALUE_3_000 value used by this script.
 */
export const VALUE_3_000 = 3_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_27 value used by this script.
 */
export const VALUE_27 = 27;
/**
 The VALUE_220 value used by this script.
 */
export const VALUE_220 = 220;
/**
 The VALUE_70_000 value used by this script.
 */
export const VALUE_70_000 = 70_000;
/**
 The VALUE_2_500 value used by this script.
 */
export const VALUE_2_500 = 2_500;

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
if (((process.env
  .usage_cache
  === undefined) || (process.env
    .usage_cache
    === ''))) throw new Error('Provide the disposable Cargo target-cache directory');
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
const cargoHomeOption = process.env
  .usage_cargo;
/**
 The cargo home value.
 */
const cargoHome = ((cargoHomeOption !== undefined) && (cargoHomeOption !== ''))
  ? (await realpath(cargoHomeOption))
  : 'ide-cargo';
if ((cargoHome !== 'ide-cargo') && ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
  .isDirectory()))) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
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
export const folders: number = positive({
  name: 'folders',
  fallback: '12'
});
/**
 The limit value.
 */
export const limit: number = positive({
  name: 'limit',
  fallback: '4'
});
/**
 The seconds value.
 */
export const seconds: number = positive({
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
const requestedLiveRoot = process.env
  .XDG_RUNTIME_DIR;
if (((requestedLiveRoot === undefined) || (requestedLiveRoot === '')) || (((await stat(requestedLiveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(requestedLiveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session log');
/**
 The validated memory-backed runtime directory.
 */
export const liveRoot: string = requestedLiveRoot;
for (const tool of [
  'unshare',
  'nsenter',
  'strace'
]) {
  if ((await spawnProcess({
    program: tool,
    args: ['--version'],
    options: { stdio: 'ignore' }
  }))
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
export const artifact: string = (await mkdtemp(join(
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
const built = (await spawnProcess({
  program: 'podman',
  args: [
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
  options: {
    encoding: 'utf8',
    maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
      * BYTES_PER_KIBIBYTE
  }
}));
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
export const binary: string = join(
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
