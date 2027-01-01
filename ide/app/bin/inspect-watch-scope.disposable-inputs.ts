// disposable inputs for inspect-watch-scope.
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
  mkdtemp,
  realpath,
  stat
} from 'node:fs/promises';
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_3 value used by this script.
 */
export const VALUE_3 = 3;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;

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
  name,
  value
}: {
  readonly name: string;
  readonly value?: string
}): Promise< string > {
  if ((value === undefined) || (value === '')) throw new Error(`Provide ${  name}`);
  /**
   The path value.
   */
  const path = (await realpath(value));
  if ((!path.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(path))
    .isDirectory())) throw new Error(`${name  } must be a disposable directory below ${
       privateRoot}`);
  return path;
}
/**
 The caches value.
 */
export const caches: {
  shipped: string;
  viewport: string
} = {
  shipped: (await disposable({
    name: 'the shipped-scope target cache',
    ...(process.env
      .usage_cache
      === undefined ? {} : { value: process.env
        .usage_cache })
  })),
  viewport: (await disposable({
    name: 'the viewport-scope target cache',
    ...(process.env
      .usage_viewport_cache
      === undefined ? {} : { value: process.env
        .usage_viewport_cache })
  }))
};
if (caches.shipped === caches.viewport) throw new Error('The two scopes need separate target caches');
/**
 The cargo home value.
 */
export const cargoHome: string = ((process.env
  .usage_cargo
  !== undefined) && (process.env
    .usage_cargo
    !== '')) ? (await disposable({
      name: 'the Cargo home copy',
      ...(process.env
        .usage_cargo
        === undefined ? {} : { value: process.env
          .usage_cargo })
    })) : 'ide-cargo';
/**
 The runs value.
 */
export const runs: number = Number(process.env
  .usage_runs
  ?? '3');
if ((!Number.isInteger(runs)) || (runs < 1)) throw new Error('runs must be a positive integer');

/**
 The origin value.
 */
export const origin: string = process.cwd();
/**
 The artifact value.
 */
export const artifact: string = (await mkdtemp(join(
  privateRoot,
  'ide-watch-scope-'
)));
console.log(`WATCH_SCOPE_ARTIFACT=${  artifact}`);
