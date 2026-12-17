
import { join, } from 'node:path';

import {
  CRATES_IO_FOLDER_PREFIXES,
  CRATES_IO_SOURCES,
  type CargoHome,
  type GitDatabase,
  type RegistryIndex,
  entriesOf,
  firstByteOf,
  INDEX_CONFIG_FILE,
  MAX_GIT_REVISION_LENGTH,
  REGISTRY_UNPACK_MARKER,
  REGISTRY_UNPACK_MARKER_CONTENT,
  SPARSE_SUMMARY_FOLDER,
  isGitRevision,
  isHexText,
  NO_BYTE,
  NO_INDEX,
  NO_REASON,
  NO_SOURCE,
  NO_STAT,
  NO_TEXT,
  statOf,
  SUMMARY_CACHE_VERSION,
  textOf,
} from './fetch-rust-dependencies-marker-reads.ts';

/**
 What `THREE_CHAR_NAME_LENGTH` holds at this step.
 */
const THREE_CHAR_NAME_LENGTH = 3;
/**
 What `FOUR_CHAR_SHARD_END` holds at this step.
 */
const FOUR_CHAR_SHARD_END = 4;
/**
 What `TWO_CHAR_SHARD_END` holds at this step.
 */
const TWO_CHAR_SHARD_END = 2;
/**
 What `TWO_CHAR_NAME_LENGTH` holds at this step.
 */
const TWO_CHAR_NAME_LENGTH = 2;

export {
  isGitPackage,
  isRegistryPackage,
  lockPackages,
  NOT_A_LOCK,
  sourceOf,
} from './fetch-rust-dependencies-lock-file.ts';

export {
  type CargoHome,
  type FetchDecision,
  type GitDatabase,
  type HoldsRevision,
  entriesOf,
  firstByteOf,
  INDEX_CONFIG_FILE,
  MAX_GIT_REVISION_LENGTH,
  REGISTRY_UNPACK_MARKER,
  REGISTRY_UNPACK_MARKER_CONTENT,
  SPARSE_SUMMARY_FOLDER,
  isGitRevision,
  isHexText,
  NO_INDEX,
  NO_REASON,
  NO_SOURCE,
  NO_STAT,
  NO_TEXT,
  statOf,
  SUMMARY_CACHE_VERSION,
  textOf,
} from './fetch-rust-dependencies-marker-reads.ts';

//region Lock files and registry markers

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isRegistrySource;
 ```

 @param source - The source input.

 @returns The result of this step.
 */
export function isRegistrySource(source: string,): boolean {
  return source.startsWith('registry+',);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isGitSource;
 ```

 @param source - The source input.

 @returns The result of this step.
 */
export function isGitSource(source: string,): boolean {
  return source.startsWith('git+',);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isUnknownSource;
 ```

 @param source - The source input.

 @returns The result of this step.
 */
export function isUnknownSource(source: string,): boolean {
  return (!isRegistrySource(source,)) && (!isGitSource(source,));
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isCratesIoSource;
 ```

 @param source - The source input.

 @returns The result of this step.
 */
export function isCratesIoSource(source: string,): boolean {
  return CRATES_IO_SOURCES.has(source,);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = summaryPathOf;
 ```

 @param name - The name input.

 @returns The result of this step.
 */
export function summaryPathOf(name: string,): string {
  /**
   What `lowercased` holds at this step.
   */
  const lowercased = name.toLowerCase();
  if (lowercased.length === 1)
    return `1/${lowercased}`;
  if (lowercased.length === TWO_CHAR_NAME_LENGTH)
    return `2/${lowercased}`;
  if (lowercased.length === THREE_CHAR_NAME_LENGTH)
    return `3/${lowercased.slice(
      0,
      1,
    )}/${lowercased}`;
  return `${lowercased.slice(
    0,
    TWO_CHAR_SHARD_END,
  )}/${lowercased.slice(
    TWO_CHAR_SHARD_END,
    FOUR_CHAR_SHARD_END,
  )}/${lowercased}`;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = onlyRegistryName;
 ```

 @param cargoHome - The cargoHome input.

 @returns The result of this step.
 */
export async function onlyRegistryName(cargoHome: string,): Promise<string | typeof NO_SOURCE> {
  /**
   What `cacheRoot` holds at this step.
   */
  const cacheRoot = join(
    cargoHome,
    'registry',
    'cache',
  );
  /**
   What `entries` holds at this step.
   */
  const entries = await entriesOf(cacheRoot,);
  /**
   What `names` holds at this step.
   */
  const names = await Promise.all(entries.map(async function directoryName(entry,) {
    /**
     What `folderStat` holds at this step.
     */
    const folderStat = await statOf(join(
      cacheRoot,
      entry.name,
    ),);
    return (folderStat !== NO_STAT) && folderStat.isDirectory() ? entry.name : '';
  },),);
  /**
   What `cratesIoNames` holds at this step.
   */
  const cratesIoNames: string[] = [];
  for (const name of names) {
    if ((name !== '') && CRATES_IO_FOLDER_PREFIXES.some(function isCratesIo(prefix,) {
      return name.startsWith(prefix,);
    },))
      cratesIoNames.push(name,);
  }
  /**
   What `anonymous` holds at this step.
   */
  const [only] = cratesIoNames;
  return (cratesIoNames.length === 1) && (only !== undefined) ? only : NO_SOURCE;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = readRegistryIndex;
 ```

 @returns The result of this step.
 */
export async function readRegistryIndex({
  cargoHome,
  registryName,
}: {
  readonly cargoHome: string;
  readonly registryName: string;
},): Promise<RegistryIndex> {
  /**
   What `indexFolder` holds at this step.
   */
  const indexFolder = join(
    cargoHome,
    'registry',
    'index',
    registryName,
  );
  /**
   What `summaryFolder` holds at this step.
   */
  const summaryFolder = join(
    indexFolder,
    SPARSE_SUMMARY_FOLDER,
  );
  /**
   What `indexConfig` holds at this step.
   */
  const indexConfig = await statOf(join(
    indexFolder,
    INDEX_CONFIG_FILE,
  ),);
  /**
   What `summaryStat` holds at this step.
   */
  const summaryStat = await statOf(summaryFolder,);
  return {
    indexFolder,
    summaryFolder,
    indexConfigPresent: (indexConfig !== NO_STAT) && (indexConfig.size > 0),
    sparseSummary: (summaryStat !== NO_STAT) && summaryStat.isDirectory(),
  };
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function sparseSummaryMissing({
  index,
  name,
  summaryPath,
}: {
  readonly index: RegistryIndex;
  readonly name: string;
  readonly summaryPath: string;
},): Promise<string | typeof NO_REASON> {
  /**
   What `cacheVersion` holds at this step.
   */
  const cacheVersion = await firstByteOf(join(
    index.summaryFolder,
    summaryPath,
  ),);
  if (cacheVersion === NO_BYTE)
    return `no cached summary of ${name} in the cargo home's registry index`;
  if (cacheVersion !== SUMMARY_CACHE_VERSION)
    return `its cached summary of ${name} has cache version ${String(cacheVersion,)}, not ${String(SUMMARY_CACHE_VERSION,)}`;
  return NO_REASON;
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function rawSummaryMissing({
  index,
  name,
  summaryPath,
}: {
  readonly index: RegistryIndex;
  readonly name: string;
  readonly summaryPath: string;
},): Promise<string | typeof NO_REASON> {
  /**
   What `raw` holds at this step.
   */
  const raw = await statOf(join(
    index.indexFolder,
    summaryPath,
  ),);
  return raw === NO_STAT ? `no cached summary of ${name} in the cargo home's registry index` : NO_REASON;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = indexSummaryMissingFrom;
 ```

 @returns The result of this step.
 */
export async function indexSummaryMissingFrom({
  home,
  name,
}: {
  readonly home: CargoHome;
  readonly name: string;
},): Promise<string | typeof NO_REASON> {
  /**
   What `cached` holds at this step.
   */
  const cached = home.summaryChecks
    .get(name,);
  if (cached !== undefined)
    return cached;
  /**
   What `anonymous` holds at this step.
   */
  const {index} = home;
  if ((home.registryName === undefined) || (index === undefined))
    return NO_REASON;
  /**
   What `summaryPath` holds at this step.
   */
  const summaryPath = summaryPathOf(name,);
  /**
   What `missing` holds at this step.
   */
  const missing = !index.indexConfigPresent
    ? `no ${INDEX_CONFIG_FILE} in the cargo home's registry index`
    : index.sparseSummary
      ? await sparseSummaryMissing({
        index,
        name,
        summaryPath,
      },)
      : await rawSummaryMissing({
        index,
        name,
        summaryPath,
      },);
  home.summaryChecks
    .set(
    name,
    missing,
    );
  return missing;
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function registryFilesMissing({
  cargoHome,
  home,
  name,
  version,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly name: string;
  readonly version: string;
},): Promise<string | typeof NO_REASON> {
  /**
   What `anonymous` holds at this step.
   */
  const {registryName} = home;
  if (registryName === undefined)
    return NO_REASON;
  /**
   What `packageName` holds at this step.
   */
  const packageName = `${name}-${version}`;
  /**
   What `tarball` holds at this step.
   */
  const tarball = await statOf(join(
    cargoHome,
    'registry',
    'cache',
    registryName,
    `${packageName}.crate`,
  ),);
  if (tarball === NO_STAT)
    return `no ${packageName}.crate in the cargo home`;
  if (tarball.size === 0)
    return `an empty ${packageName}.crate in the cargo home`;
  /**
   What `sourceFolder` holds at this step.
   */
  const sourceFolder = join(
    cargoHome,
    'registry',
    'src',
    registryName,
    packageName,
  );
  /**
   What `marker` holds at this step.
   */
  const marker = await textOf(join(
    sourceFolder,
    REGISTRY_UNPACK_MARKER,
  ),);
  if (marker === NO_TEXT) {
    return await statOf(sourceFolder,) === NO_STAT
      ? NO_REASON
      : `${packageName} is unpacking or half unpacked`;
  }
  return marker.trim() === REGISTRY_UNPACK_MARKER_CONTENT
    ? NO_REASON
    : `${packageName} has an unpack marker this reader does not know`;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = registryCrateMissingFrom;
 ```

 @returns The result of this step.
 */
export async function registryCrateMissingFrom({
  cargoHome,
  home,
  name,
  version,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly name: string;
  readonly version: string;
},): Promise<string | typeof NO_REASON> {
  /**
   What `key` holds at this step.
   */
  const key = `${name}@${version}`;
  /**
   What `cached` holds at this step.
   */
  const cached = home.crateChecks
    .get(key,);
  if (cached !== undefined)
    return cached;
  /**
   What `summary` holds at this step.
   */
  const summary = await indexSummaryMissingFrom({
    home,
    name,
  },);
  /**
   What `missing` holds at this step.
   */
  const missing = summary === NO_REASON
    ? await registryFilesMissing({
      cargoHome,
      home,
      name,
      version,
    },)
    : summary;
  home.crateChecks
    .set(
    key,
    missing,
    );
  return missing;
}

//endregion Lock files and registry markers

//region Cargo home reads

//endregion Cargo home reads
