// setup for inspect-log-stall.
import {
  containerBounds,
  type ContainerBounds
} from './container-bounds.ts';
import {
  join,
  sep
} from 'node:path';
import { homedir } from 'node:os';
import {
  copyFile,
  mkdtemp,
  realpath,
  stat,
  statfs
} from 'node:fs/promises';
import { demandCurrentCompositor } from './nested-compositor.ts';
import { pathExists } from './async-file-system.ts';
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
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_10_000 value used by this script.
 */
export const VALUE_10_000 = 10_000;
/**
 The VALUE_120_000 value used by this script.
 */
export const VALUE_120_000 = 120_000;
/**
 The VALUE_120 value used by this script.
 */
export const VALUE_120 = 120;
/**
 The VALUE_200 value used by this script.
 */
export const VALUE_200 = 200;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
export const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_40 value used by this script.
 */
export const VALUE_40 = 40;
/**
 The VALUE_50 value used by this script.
 */
export const VALUE_50 = 50;
/**
 The VALUE_12 value used by this script.
 */
export const VALUE_12 = 12;
/**
 The BYTE_BUFFER_SIZE value used by this script.
 */
export const BYTE_BUFFER_SIZE = 65_536;
/**
 The VALUE_20 value used by this script.
 */
export const VALUE_20 = 20;
/**
 The VALUE_500 value used by this script.
 */
export const VALUE_500 = 500;
/**
 The VALUE_30_000 value used by this script.
 */
export const VALUE_30_000 = 30_000;
/**
 The VALUE_27 value used by this script.
 */
export const VALUE_27 = 27;
/**
 The VALUE_220 value used by this script.
 */
export const VALUE_220 = 220;
/**
 The VALUE_5_000 value used by this script.
 */
export const VALUE_5_000 = 5_000;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
export const containerLimits: ContainerBounds = containerBounds();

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
if (((process.env
  .usage_cache
  === undefined) || (process.env
    .usage_cache
    === ''))) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
export const cache: string = (await disposable({
  value: process.env
    .usage_cache,
  what: 'Target cache'
}));
/**
 The cargo home value.
 */
export const cargoHome: string = ((process.env
  .usage_cargo
  !== undefined) && (process.env
    .usage_cargo
    !== '')) ? (await disposable({
      value: process.env
        .usage_cargo,
      what: 'Cargo home copy'
    })) : 'ide-cargo';
/**
 The seconds value.
 */
export const seconds: number = Number(process.env
  .usage_seconds
  ?? VALUE_30);
if ((!Number.isInteger(seconds)) || (seconds < VALUE_5)) throw new Error('seconds must be a whole number of at least 5');
/**
 The origin value.
 */
export const origin: string = process.cwd();
/**
 Memory-backed storage for the live session files (see `session`).
 */
const TMPFS_MAGIC = 0x01_02_19_94;
/**
 The configured live root value.
 */
const configuredLiveRoot = process.env
  .XDG_RUNTIME_DIR;
if (((configuredLiveRoot === undefined) || (configuredLiveRoot === '')) || (((await stat(configuredLiveRoot)).mode & PRIVATE_GROUP_OTHER_BITS) !== 0)
  || ((await statfs(configuredLiveRoot)).type !== TMPFS_MAGIC)) throw new Error('XDG_RUNTIME_DIR must name a private memory-backed directory for the live session files');
/**
 The live root value.
 */
export const liveRoot: string = configuredLiveRoot;
await demandCurrentCompositor();
/**
 The artifact value.
 */
export const artifact: string = (await mkdtemp(join(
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
