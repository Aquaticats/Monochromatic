/**
 Judges one Cargo lock file against the Cargo home without taking Cargo's package-cache lock.

 Every marker read here is stricter than the offline reader and never looser: a missing or suspicious marker, a foreign
 or unknown source, an unreadable lock file, or a git database git cannot answer for yields a fetch. The answer names
 the first missing crate so the run's log says why cargo was started.
 */

import {
  type CargoHome,
  type FetchDecision,
  type HoldsRevision,
  lockPackages,
  NO_INDEX,
  NO_REASON,
  NO_SOURCE,
  NOT_A_LOCK,
  sourceOf,
} from './fetch-rust-dependencies-lock-file.ts';
import {
  isCratesIoSource,
  isGitSource,
  isRegistrySource,
  isUnknownSource,
  onlyRegistryName,
  readRegistryIndex,
  registryCrateMissingFrom,
} from './fetch-rust-dependencies-markers.ts';
import {
  defaultHoldsRevision,
  gitCheckoutMissingFrom,
  readReadyGitCheckouts,
} from './fetch-rust-dependencies-git-checkouts.ts';
import { readGitDatabases, } from './fetch-rust-dependencies-git-markers.ts';

export {
  SUMMARY_CACHE_VERSION,
} from './fetch-rust-dependencies-lock-file.ts';
export { summaryPathOf, } from './fetch-rust-dependencies-markers.ts';

/**
 One missing crate and the reason it is missing, for the fetch summary line.
 */
type MissingCrate = {
  readonly name: string;
  readonly version: string;
  readonly why: string;
};

/**
 Reads the Cargo-home facts one fetch pass shares across its lock files.

 @param cargoHome - absolute Cargo home

 @returns the registry index and git caches plus the pass's empty memos

 @internal
 */
export async function readCargoHome(cargoHome: string,): Promise<CargoHome> {
  /**
   The one crates.io cache folder name, or its absence marker.
   */
  const registryName = await onlyRegistryName(cargoHome,);
  /**
   Registry index facts when one crates.io folder was found.
   */
  const index = registryName === NO_SOURCE ? NO_INDEX : await readRegistryIndex({
    cargoHome,
    registryName,
  },);
  return {
    ...(registryName === NO_SOURCE ? {} : { registryName, }),
    ...(index === NO_INDEX ? {} : { index, }),
    readyGitCheckouts: await readReadyGitCheckouts(cargoHome,),
    gitDatabases: await readGitDatabases(cargoHome,),
    summaryChecks: new Map(),
    crateChecks: new Map(),
    revisionQuestions: new Map(),
  };
}

/**
 Formats the first missing crate of one source kind into the fetch decision, or reports none missing.

 @param label - `registry` or `git`, used in the reason

 @param total - how many crates of this kind the lock names

 @param missing - missing crates of this kind in lock order

 @returns the fetch decision, or the no-reason marker when none are missing

 */
function reasonForMissing({
  label,
  total,
  missing,
}: {
  readonly label: string;
  readonly total: number;
  readonly missing: readonly MissingCrate[];
},): FetchDecision | typeof NO_REASON {
  /**
   First missing crate, which names the log line's subject.
   */
  const [first] = missing;
  if (first === undefined) return NO_REASON;
  /**
   Subject naming one crate: registry crates include their version because names repeat across versions.
   */
  const subject = label === 'registry' ? `${first.name}-${first.version}` : first.name;
  return {
    fetch: true,
    reason: `${String(missing.length,)} of ${String(total,)} ${label} crates not in the cargo home, first ${subject}: ${first.why}`,
  };
}

/**
 Judges one lock file: whether its crates are complete in the Cargo home, and why not when a fetch is needed.

 @param cargoHome - absolute Cargo home

 @param home - Cargo-home facts read for this pass

 @param lockText - whole lock-file text

 @param holdsRevision - injectable revision question

 @returns whether to fetch and the reason shown to the reader

 @internal
 */
export async function fetchDecision({
  cargoHome,
  home,
  lockText,
  holdsRevision = defaultHoldsRevision,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly lockText: string;
  readonly holdsRevision?: HoldsRevision;
},): Promise<FetchDecision> {
  /**
   Package rows parsed from the lock; malformed lock text fetches rather than guesses.
   */
  const packages = lockPackages(lockText,);
  if (packages === NOT_A_LOCK) {
    return {
      fetch: true,
      reason: 'the lock file was not understood',
    };
  }
  /**
   Distinct source texts in lock order, without path packages.
   */
  const sourceKeys = [...new Set(packages.map(function sourceText(entry,) {
    return sourceOf(entry,);
  },)
    .filter(function hasSource(source,): source is string {
      return (typeof source) !== 'symbol';
    },),),];
  /**
   Registry sources in the lock.
   */
  const registrySources = sourceKeys.filter(function registrySource(source,) {
    return isRegistrySource(source,);
  },);
  /**
   First registry this reader cannot check because it is not crates.io.
   */
  const foreignRegistry = registrySources.find(function foreign(source,) {
    return !isCratesIoSource(source,);
  },);
  if (foreignRegistry !== undefined) {
    return {
      fetch: true,
      reason: `the lock file names the registry ${foreignRegistry}, which this reader cannot check`,
    };
  }
  /**
   Git sources in the lock.
   */
  const gitSources = sourceKeys.filter(function gitSource(source,) {
    return isGitSource(source,);
  },);
  /**
   First source that is neither a registry nor a git repository.
   */
  const otherSource = sourceKeys.find(function unknownSource(source,) {
    return isUnknownSource(source,);
  },);
  if (otherSource !== undefined) {
    return {
      fetch: true,
      reason: `the lock file names a source this reader does not know (${otherSource})`,
    };
  }
  if ((registrySources.length === 0) && (gitSources.length === 0)) {
    return {
      fetch: false,
      reason: 'it names no crate from a registry or a git repository',
    };
  }
  if ((registrySources.length > 0) && (home.registryName === undefined)) {
    return {
      fetch: true,
      reason: `the cargo home at ${cargoHome} holds no single crates.io registry folder`,
    };
  }
  /**
   Registry package rows to check.
   */
  const registryPackages = packages.filter(function registryPackage(entry,) {
    return entry.source
      ?.startsWith('registry+',)
      === true;
  },);
  /**
   Registry packages missing from the home.
   */
  const registryMissing = (await Promise.all(registryPackages.map(async function checkRegistry(entry): Promise<MissingCrate | typeof NO_REASON> {
    /**
     Why this registry crate is missing, or the present marker.
     */
    const why = await registryCrateMissingFrom({
      cargoHome,
      home,
      name: entry.name,
      version: entry.version,
    },);
    return why === NO_REASON ? NO_REASON : {
      name: entry.name,
      version: entry.version,
      why,
    };
  },),)).filter(function isMissing(entry,): entry is MissingCrate {
    return (typeof entry) !== 'symbol';
  },);
  /**
   Git package rows to check.
   */
  const gitPackages = packages.filter(function gitPackage(entry,) {
    return entry.source
      ?.startsWith('git+',)
      === true;
  },);
  /**
   Git packages whose database or checkout is missing.
   */
  const gitMissing = (await Promise.all(gitPackages.map(async function checkGit(entry): Promise<MissingCrate | typeof NO_REASON> {
    if (entry.source === undefined) return NO_REASON;
    /**
     Why this git crate is missing, or the present marker.
     */
    const why = await gitCheckoutMissingFrom({
      cargoHome,
      home,
      packageName: `${entry.name}-${entry.version}`,
      source: entry.source,
      holdsRevision,
    },);
    return why === NO_REASON ? NO_REASON : {
      name: entry.name,
      version: entry.version,
      why,
    };
  },),)).filter(function isMissing(entry,): entry is MissingCrate {
    return (typeof entry) !== 'symbol';
  },);
  /**
   Decision from the first missing registry crate, or none.
   */
  const registryReason = reasonForMissing({
    label: 'registry',
    total: registryPackages.length,
    missing: registryMissing,
  },);
  if ((typeof registryReason) !== 'symbol') return registryReason;
  /**
   Decision from the first missing git crate, or none.
   */
  const gitReason = reasonForMissing({
    label: 'git',
    total: gitPackages.length,
    missing: gitMissing,
  },);
  if ((typeof gitReason) !== 'symbol') return gitReason;
  return {
    fetch: false,
    reason: `all ${String(registryPackages.length + gitPackages.length,)} of its crates are downloaded, unpacked and checked out`,
  };
}
