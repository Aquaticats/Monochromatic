
import {
  type CargoHome,
  type FetchDecision,
  type HoldsRevision,
  isCratesIoSource,
  isGitSource,
  isUnknownSource,
  isRegistrySource,
  lockPackages,
  NO_INDEX,
  NO_REASON,
  NO_TEXT,
  NOT_A_LOCK,
  onlyRegistryName,
  readRegistryIndex,
  registryCrateMissingFrom,
  SUMMARY_CACHE_VERSION,
  summaryPathOf,
  textOf,
} from './fetch-rust-dependencies-markers.ts';
import {
  isGitPackage,
  isRegistryPackage,
  NO_SOURCE,
  sourceOf,
} from './fetch-rust-dependencies-lock-file.ts';
import {
  defaultHoldsRevision,
  gitCheckoutMissingFrom,
  readReadyGitCheckouts,
} from './fetch-rust-dependencies-git-checkouts.ts';
import { readGitDatabases, } from './fetch-rust-dependencies-git-markers.ts';

export {
  SUMMARY_CACHE_VERSION,
  summaryPathOf,
} from './fetch-rust-dependencies-markers.ts';

//region Judging one lock file

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = readCargoHome;
 ```

 @param cargoHome - The cargoHome input.

 @returns The result of this step.
 */
export async function readCargoHome(cargoHome: string,): Promise<CargoHome> {
  /**
   What `registryName` holds at this step.
   */
  const registryName = await onlyRegistryName(cargoHome,);
  /**
   What `index` holds at this step.
   */
  const index = registryName === NO_SOURCE ? NO_INDEX : await readRegistryIndex({
    cargoHome,
    registryName,
  },);
  /**
   What `gitDatabases` holds at this step.
   */
  const gitDatabases = await readGitDatabases(cargoHome,);
  /**
   What `readyGitCheckouts` holds at this step.
   */
  const readyGitCheckouts = await readReadyGitCheckouts(cargoHome,);
  return {
    ...(registryName === NO_SOURCE ? {} : { registryName, }),
    ...(index === NO_INDEX ? {} : { index, }),
    readyGitCheckouts,
    gitDatabases,
    summaryChecks: new Map(),
    crateChecks: new Map(),
    revisionQuestions: new Map(),
  };
}

/**
 What `value` holds at this step.

 @param source - The source input.

 @returns The result of this step.
 */
function isForeignRegistry(source: string,): boolean {
  return isRegistrySource(source,) && (!isCratesIoSource(source,));
}

/**
 What `value` holds at this step.
 */
type MissingCrate = {
  readonly name: string;
  readonly version: string;
  readonly why: string;
};

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function registryPackageMissing({
  cargoHome,
  home,
  entry,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly entry: {
    readonly name: string;
    readonly version: string
  };
},): Promise<MissingCrate | typeof NO_REASON> {
  /**
   What `why` holds at this step.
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
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function gitPackageMissing({
  cargoHome,
  home,
  entry,
  holdsRevision,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly entry: {
    readonly name: string;
    readonly version: string;
    readonly source?: string
  };
  readonly holdsRevision: HoldsRevision;
},): Promise<MissingCrate | typeof NO_REASON> {
  /**
   What `source` holds at this step.
   */
  const source = sourceOf(entry,);
  if (source === NO_SOURCE)
    return NO_REASON;
  /**
   What `why` holds at this step.
   */
  const why = await gitCheckoutMissingFrom({
    cargoHome,
    home,
    packageName: `${entry.name}-${entry.version}`,
    source,
    holdsRevision,
  },);
  return why === NO_REASON ? NO_REASON : {
    name: entry.name,
    version: entry.version,
    why,
  };
}

/**
 What `value` holds at this step.

 @returns The result of this step.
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
   What `anonymous` holds at this step.
   */
  const [first] = missing;
  if (first === undefined)
    return NO_REASON;
  /**
   What `subject` holds at this step.
   */
  const subject = label === 'registry' ? `${first.name}-${first.version}` : first.name;
  return {
    fetch: true,
    reason: `${String(missing.length,)} of ${String(total,)} ${label} crates not in the cargo home, first ${subject}: ${first.why}`,
  };
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = fetchDecision;
 ```

 @returns The result of this step.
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
   What `packages` holds at this step.
   */
  const packages = lockPackages(lockText,);
  if (packages === NOT_A_LOCK)
    return {
      fetch: true,
      reason: 'the lock file was not understood',
    };
  /**
   What `sources` holds at this step.
   */
  const sources = new Map<string, (typeof packages)[number]>();
  for (const entry of packages) {
    /**
     What `source` holds at this step.
     */
    const source = sourceOf(entry,);
    if (source !== NO_SOURCE)
      sources.set(
        source,
        entry,
      );
  }
  /**
   What `sourceKeys` holds at this step.
   */
  const sourceKeys = [...sources.keys(),];
  /**
   What `registrySources` holds at this step.
   */
  const registrySources = sourceKeys.filter(function isRegistrySourceText(source,) {
    return isRegistrySource(source,);
  },);
  /**
   What `foreignRegistry` holds at this step.
   */
  const foreignRegistry = registrySources.find(function isForeignRegistryText(source,) {
    return isForeignRegistry(source,);
  },);
  if (foreignRegistry !== undefined)
    return {
      fetch: true,
      reason: `the lock file names the registry ${foreignRegistry}, which this reader cannot check`,
    };
  /**
   What `gitSources` holds at this step.
   */
  const gitSources = sourceKeys.filter(function isGitSourceText(source,) {
    return isGitSource(source,);
  },);
  /**
   What `otherSource` holds at this step.
   */
  const otherSource = sourceKeys.find(function isUnknownSourceText(source,) {
    return isUnknownSource(source,);
  },);
  if (otherSource !== undefined)
    return {
      fetch: true,
      reason: `the lock file names a source this reader does not know (${otherSource})`,
    };
  if ((registrySources.length === 0) && (gitSources.length === 0))
    return {
      fetch: false,
      reason: 'it names no crate from a registry or a git repository',
    };
  if ((registrySources.length > 0) && (home.registryName === undefined))
    return {
      fetch: true,
      reason: `the cargo home at ${cargoHome} holds no single crates.io registry folder`,
    };
  /**
   What `registryPackages` holds at this step.
   */
  const registryPackages = packages.filter(function isRegistryLockPackage(entry,) {
    return isRegistryPackage(entry,);
  },);
  /**
   What `registryChecks` holds at this step.
   */
  const registryChecks = await Promise.all(registryPackages.map(async function registryCheck(entry,) {
    return await registryPackageMissing({
      cargoHome,
      home,
      entry,
    },);
  },),);
  /**
   What `registryMissing` holds at this step.
   */
  const registryMissing: MissingCrate[] = [];
  for (const entry of registryChecks) {
    if ((typeof entry) !== 'symbol')
      registryMissing.push(entry,);
  }
  /**
   What `gitPackages` holds at this step.
   */
  const gitPackages = packages.filter(function isGitLockPackage(entry,) {
    return isGitPackage(entry,);
  },);
  /**
   What `gitChecks` holds at this step.
   */
  const gitChecks = await Promise.all(gitPackages.map(async function gitCheck(entry,) {
    return await gitPackageMissing({
      cargoHome,
      home,
      entry,
      holdsRevision,
    },);
  },),);
  /**
   What `gitMissing` holds at this step.
   */
  const gitMissing: MissingCrate[] = [];
  for (const entry of gitChecks) {
    if ((typeof entry) !== 'symbol')
      gitMissing.push(entry,);
  }
  /**
   What `registryReason` holds at this step.
   */
  const registryReason = reasonForMissing({
    label: 'registry',
    total: registryPackages.length,
    missing: registryMissing,
  },);
  if ((typeof registryReason) !== 'symbol')
    return registryReason;
  /**
   What `gitReason` holds at this step.
   */
  const gitReason = reasonForMissing({
    label: 'git',
    total: gitPackages.length,
    missing: gitMissing,
  },);
  if ((typeof gitReason) !== 'symbol')
    return gitReason;
  return {
    fetch: false,
    reason: `all ${String(registryPackages.length + gitPackages.length,)} of its crates are downloaded, unpacked and checked out`,
  };
}

//endregion Judging one lock file

//endregion Judging one lock file
