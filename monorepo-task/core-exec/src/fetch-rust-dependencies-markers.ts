/**
 Reads the crates.io registry side of the Cargo home: its index summaries, cached tarballs and unpack markers.

 A registry is only crates.io here, because Cargo names the folders it caches a registry in after that registry and a
 lock file naming any other one cannot be checked against the one folder. The offline reader needs the registry's
 `config.json`, one cached summary per crate whose first byte is Cargo's cache version, and the crate's `.crate`; the
 unpacked source folder is not required, but when it exists its `.cargo-ok` marker must be present and known.
 */

import { join, } from 'node:path';

import {
  type CargoHome,
  type RegistryIndex,
  CRATES_IO_FOLDER_PREFIXES,
  CRATES_IO_SOURCES,
  entriesOf,
  firstByteOf,
  INDEX_CONFIG_FILE,
  NO_BYTE,
  NO_REASON,
  NO_SOURCE,
  NO_STAT,
  NO_TEXT,
  SPARSE_SUMMARY_FOLDER,
  statOf,
  SUMMARY_CACHE_VERSION,
  textOf,
  REGISTRY_UNPACK_MARKER,
  REGISTRY_UNPACK_MARKER_CONTENT,
} from './fetch-rust-dependencies-lock-file.ts';

/**
 Length at which a crate name moves to its own shard directory in the index.
 */
const THREE_CHAR_NAME_LENGTH = 3;
/**
 End offset of the second shard pair in a long crate name.
 */
const FOUR_CHAR_SHARD_END = 4;

/**
 Tells whether a lock source names a registry.

 @param source - lock-file source text

 @returns true for a source starting `registry+`

 @internal
 */
export function isRegistrySource(source: string,): boolean {
  return source.startsWith('registry+',);
}

/**
 Tells whether a lock source names a git repository.

 @param source - lock-file source text

 @returns true for a source starting `git+`

 @internal
 */
export function isGitSource(source: string,): boolean {
  return source.startsWith('git+',);
}

/**
 Tells whether a lock source is neither a registry nor a git repository.

 @param source - lock-file source text

 @returns true when this reader has no rule for the source

 @internal
 */
export function isUnknownSource(source: string,): boolean {
  return (!isRegistrySource(source,)) && (!isGitSource(source,));
}

/**
 Tells whether a registry source is one of crates.io's two recorded spellings.

 @param source - lock-file source text

 @returns true for crates.io's git-protocol and sparse registries

 @internal
 */
export function isCratesIoSource(source: string,): boolean {
  return CRATES_IO_SOURCES.has(source,);
}

/**
 Builds a crate's path inside a registry index as Cargo shards it, lowercased.

 @param name - crate name

 @returns index-relative summary path, such as `ab/cd/abcdef`

 @internal
 */
export function summaryPathOf(name: string,): string {
  /**
   Lowercased crate name, because Cargo matches index paths case-insensitively.
   */
  const lowercased = name.toLowerCase();
  if (lowercased.length === 1) return `1/${lowercased}`;
  if (lowercased.length === 2) return `2/${lowercased}`;
  if (lowercased.length === THREE_CHAR_NAME_LENGTH) return `3/${lowercased.slice(
    0,
    1,
  )}/${lowercased}`;
  return `${lowercased.slice(
    0,
    2,
  )}/${lowercased.slice(
    2,
    FOUR_CHAR_SHARD_END,
  )}/${lowercased}`;
}

/**
 Finds the one crates.io cache folder in the Cargo home, or reports that this reader cannot name exactly one.

 @param cargoHome - absolute Cargo home

 @returns the folder name, or the no-source marker when zero or several match

 @internal
 */
export async function onlyRegistryName(cargoHome: string,): Promise<string | typeof NO_SOURCE> {
  /**
   Cache folder directory entries to classify.
   */
  const entries = await entriesOf(join(
    cargoHome,
    'registry',
    'cache',
  ),);
  /**
   Directory names among those entries that start with a crates.io folder prefix.
   */
  const cratesIoNames = (await Promise.all(entries.map(async function directoryName(entry,) {
    /**
     Entry metadata, used to keep only directories.
     */
    const folderStat = await statOf(join(
      cargoHome,
      'registry',
      'cache',
      entry.name,
    ),);
    return (folderStat !== NO_STAT) && folderStat.isDirectory() ? entry.name : '';
  },),)).filter(function isCratesIo(name,) {
    return (name !== '') && CRATES_IO_FOLDER_PREFIXES.some(function prefixMatches(prefix,) {
      return name.startsWith(prefix,);
    },);
  },);
  return (cratesIoNames.length === 1) && (cratesIoNames[0] !== undefined) ? cratesIoNames[0] : NO_SOURCE;
}

/**
 Reads the registry index's folder facts needed by the offline checks.

 @param cargoHome - absolute Cargo home

 @param registryName - the one crates.io cache folder name

 @returns the index paths and whether its config and sparse summary folder exist

 @internal
 */
export async function readRegistryIndex({
  cargoHome,
  registryName,
}: {
  readonly cargoHome: string;
  readonly registryName: string;
},): Promise<RegistryIndex> {
  /**
   Folder Cargo writes for this registry's index.
   */
  const indexFolder = join(
    cargoHome,
    'registry',
    'index',
    registryName,
  );
  /**
   Config and summary-folder stats, read together.
   */
  const [indexConfig, summaryStat] = await Promise.all([
    statOf(join(
      indexFolder,
      INDEX_CONFIG_FILE,
    ),),
    statOf(join(
      indexFolder,
      SPARSE_SUMMARY_FOLDER,
    ),),
  ],);
  return {
    indexFolder,
    summaryFolder: join(
      indexFolder,
      SPARSE_SUMMARY_FOLDER,
    ),
    indexConfigPresent: (indexConfig !== NO_STAT) && (indexConfig.size > 0),
    sparseSummary: (summaryStat !== NO_STAT) && summaryStat.isDirectory(),
  };
}

/**
 Tells why one crate's summary is missing from the index, or that it is present.

 @param index - registry index facts

 @param name - crate name, for the reason text

 @param summaryPath - crate's index-relative path

 @returns the reason, or the present marker

 */
async function summaryEntryMissing({
  index,
  name,
  summaryPath,
}: {
  readonly index: RegistryIndex;
  readonly name: string;
  readonly summaryPath: string;
},): Promise<string | typeof NO_REASON> {
  if (index.sparseSummary) {
    /**
     Cache-format byte at the front of the sparse summary file.
     */
    const cacheVersion = await firstByteOf(join(
      index.summaryFolder,
      summaryPath,
    ),);
    if (cacheVersion === NO_BYTE) return `no cached summary of ${name} in the cargo home's registry index`;
    if (cacheVersion !== SUMMARY_CACHE_VERSION)
      return `its cached summary of ${name} has cache version ${String(cacheVersion,)}, not ${String(SUMMARY_CACHE_VERSION,)}`;
    return NO_REASON;
  }
  return (await statOf(join(
    index.indexFolder,
    summaryPath,
  ),)) === NO_STAT ? `no cached summary of ${name} in the cargo home's registry index` : NO_REASON;
}

/**
 Tells why the index cannot give the offline reader one crate's summaries, or that it can.

 @param home - Cargo-home facts and this pass's memo

 @param name - crate name

 @returns the reason, or the present marker when the index can answer

 @internal
 */
export async function indexSummaryMissingFrom({
  home,
  name,
}: {
  readonly home: CargoHome;
  readonly name: string;
},): Promise<string | typeof NO_REASON> {
  /**
   Answer already memoized for this crate in the pass.
   */
  const cached = home.summaryChecks
    .get(name,);
  if (cached !== undefined) return cached;
  /**
   Registry index facts, absent when the home had no single crates.io folder.
   */
  const { index, } = home;
  if ((home.registryName === undefined) || (index === undefined)) return NO_REASON;
  /**
   Index-relative shard path of this crate's summary.
   */
  const summaryPath = summaryPathOf(name,);
  /**
   Why the index cannot serve this crate, or the present marker.
   */
  const missing = !index.indexConfigPresent
    ? `no ${INDEX_CONFIG_FILE} in the cargo home's registry index`
    : await summaryEntryMissing({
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
 Tells why one registry crate is not completely in the Cargo home, or that it is.

 @param cargoHome - absolute Cargo home

 @param home - Cargo-home facts

 @param name - crate name

 @param version - locked version

 @returns the reason, or the present marker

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
   The one crates.io cache folder name; absent when no registry was found.
   */
  const { registryName, } = home;
  if (registryName === undefined) return NO_REASON;
  /**
   Crate-version stem shared by tarball and source folder names.
   */
  const packageName = `${name}-${version}`;
  /**
   Metadata of the cached `.crate` file, which offline resolution also needs even when unpacked.
   */
  const tarball = await statOf(join(
    cargoHome,
    'registry',
    'cache',
    registryName,
    `${packageName}.crate`,
  ),);
  if (tarball === NO_STAT) return `no ${packageName}.crate in the cargo home`;
  if (tarball.size === 0) return `an empty ${packageName}.crate in the cargo home`;
  /**
   Unpacked source folder Cargo creates when it finishes unpacking.
   */
  const sourceFolder = join(
    cargoHome,
    'registry',
    'src',
    registryName,
    packageName,
  );
  /**
   Unpack completion marker text, absent when the folder is absent or unpacking.
   */
  const marker = await textOf(join(
    sourceFolder,
    REGISTRY_UNPACK_MARKER,
  ),);
  if (marker === NO_TEXT) {
    return (await statOf(sourceFolder,)) === NO_STAT
      ? NO_REASON
      : `${packageName} is unpacking or half unpacked`;
  }
  return marker.trim() === REGISTRY_UNPACK_MARKER_CONTENT
    ? NO_REASON
    : `${packageName} has an unpack marker this reader does not know`;
}

/**
 Tells why one registry crate the lock file names is not in the Cargo home, or that it is present.

 @param cargoHome - absolute Cargo home

 @param home - Cargo-home facts and this pass's memo

 @param name - crate name

 @param version - locked version

 @returns the reason, or the present marker

 @internal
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
   Memo key distinguishing crate versions.
   */
  const key = `${name}@${version}`;
  /**
   Answer already memoized for this crate version in the pass.
   */
  const cached = home.crateChecks
    .get(key,);
  if (cached !== undefined) return cached;
  /**
   Why the index summary is missing, or the present marker when it is there.
   */
  const summary = await indexSummaryMissingFrom({
    home,
    name,
  },);
  /**
   Why the crate is missing, or the present marker.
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
