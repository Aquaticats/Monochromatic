
import spawn, { SubprocessError, } from 'nano-spawn';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { join, } from 'node:path';

import {
  type CargoHome,
  entriesOf,
  type GitDatabase,
  type HoldsRevision,
  isGitRevision,
  isHexText,
  GIT_CHECKOUT_MARKER,
  GIT_QUESTION_CEILING_MILLISECONDS,
  SHORTEST_GIT_CHECKOUT_NAME,
  NO_REASON,
  NO_SOURCE,
  NO_STAT,
  statOf,
  textOf,
} from './fetch-rust-dependencies-marker-reads.ts';
import {
  type GitSource,
  gitSourceOf,
} from './fetch-rust-dependencies-git-markers.ts';

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
async function askGitForRevision({
  databaseFolder,
  revision,
}: {
  readonly databaseFolder: string;
  readonly revision: string;
},): Promise<boolean> {
  try {
    await spawn(
      'git',
      [
        `--git-dir=${  databaseFolder}`,
        'cat-file',
        '-e',
        revision,
      ],
      {
        stdin: 'ignore',
        stdout: 'ignore',
        stderr: 'ignore',
        timeout: GIT_QUESTION_CEILING_MILLISECONDS,
        killSignal: 'SIGKILL',
      },
    );
    return true;
  }
  catch (error) {
    if (error instanceof SubprocessError)
      return false;
    throw error;
  }
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = databaseHoldsRevision;
 ```

 @returns The result of this step.
 */
export async function databaseHoldsRevision({
  home,
  databaseFolder,
  revision,
  holdsRevision,
}: {
  readonly home: CargoHome;
  readonly databaseFolder: string;
  readonly revision: string;
  readonly holdsRevision: HoldsRevision;
},): Promise<boolean> {
  if (holdsRevision !== askGitForRevision)
    return await holdsRevision({
      databaseFolder,
      revision,
    },);
  /**
   What `key` holds at this step.
   */
  const key = `${databaseFolder} ${revision}`;
  /**
   What `existing` holds at this step.
   */
  const existing = home.revisionQuestions
    .get(key,);
  if (existing !== undefined)
    return await existing;
  /**
   What `question` holds at this step.
   */
  const question = askGitForRevision({
    databaseFolder,
    revision,
  },);
  home.revisionQuestions
    .set(
    key,
    question,
    );
  return await question;
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
function checkoutMatchesRevision({
  abbreviation,
  revision,
}: {
  readonly abbreviation: string;
  readonly revision: string;
},): boolean {
  return revision.startsWith(abbreviation,) && (abbreviation.length >= SHORTEST_GIT_CHECKOUT_NAME);
}

/**
 What `value` holds at this step.

 @returns The result of this step.
 */
function databaseHasCheckout({
  home,
  database,
  revision,
}: {
  readonly home: CargoHome;
  readonly database: GitDatabase;
  readonly revision: string;
},): boolean {
  /**
   What `abbreviations` holds at this step.
   */
  const abbreviations = home.readyGitCheckouts
    .get(database.folder,);
  if (abbreviations === undefined)
    return false;
  return [...abbreviations,].some(function matches(name,) {
    return checkoutMatchesRevision({
      abbreviation: name,
      revision,
    },);
  },);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = gitCheckoutMissingFrom;
 ```

 @returns The result of this step.
 */
export async function gitCheckoutMissingFrom({
  cargoHome,
  home,
  packageName,
  source,
  holdsRevision,
}: {
  readonly cargoHome: string;
  readonly home: CargoHome;
  readonly packageName: string;
  readonly source: string;
  readonly holdsRevision: HoldsRevision;
},): Promise<string | typeof NO_REASON> {
  /**
   What `gitSource` holds at this step.
   */
  const gitSource = gitSourceOf(source,);
  if ((typeof gitSource) === 'symbol')
    return `${packageName} names a git source this reader does not understand`;
  /**
   What `anonymous` holds at this step.
   */
  const {
    repository,
    revision,
    url,
  } = gitSource;
  /**
   What `abbreviation` holds at this step.
   */
  const abbreviation = revision.slice(
    0,
    SHORTEST_GIT_CHECKOUT_NAME,
  );
  /**
   What `databases` holds at this step.
   */
  const databases = home.gitDatabases
    .get(repository,)
    ?? [];
  /**
   What `matching` holds at this step.
   */
  const matching = databases.filter(function sameUrl(database,) {
    return database.upstreamUrls
      ?.has(url,)
      === true;
  },);
  if (matching.length === 0)
    return `${packageName} has no git database of ${url}`;
  /**
   What `ready` holds at this step.
   */
  const ready = matching.find(function hasCheckout(database,) {
    return databaseHasCheckout({
      home,
      database,
      revision,
    },);
  },);
  if (ready === undefined)
    return `${packageName} has no ready checkout of ${url} at ${abbreviation}`;
  /**
   What `databaseFolder` holds at this step.
   */
  const databaseFolder = join(
    cargoHome,
    'git',
    'db',
    ready.folder,
  );
  /**
   What `holds` holds at this step.
   */
  const holds = await databaseHoldsRevision({
    home,
    databaseFolder,
    revision,
    holdsRevision,
  },);
  return holds ? NO_REASON : `${packageName} has a git database of ${url} that does not hold ${abbreviation}`;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = defaultHoldsRevision;
 ```

 @param question - The question input.

 @returns The result of this step.
 */
export async function defaultHoldsRevision(question: {
  readonly databaseFolder: string;
  readonly revision: string;
},): Promise<boolean> {
  return await askGitForRevision(question,);
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = readReadyGitCheckouts;
 ```

 @param cargoHome - The cargoHome input.

 @returns The result of this step.
 */
export async function readReadyGitCheckouts(cargoHome: string,): Promise<Map<string, Set<string>>> {
  /**
   What `readyGitCheckouts` holds at this step.
   */
  const readyGitCheckouts = new Map<string, Set<string>>();
  /**
   What `checkoutEntries` holds at this step.
   */
  const checkoutEntries = await entriesOf(join(
    cargoHome,
    'git',
    'checkouts',
  ),);
  /**
   What `pairs` holds at this step.
   */
  const pairs = await Promise.all(checkoutEntries.map(async function revisionRuns(checkoutEntry,) {
    /**
     What `revisionEntries` holds at this step.
     */
    const revisionEntries = await entriesOf(join(
      cargoHome,
      'git',
      'checkouts',
      checkoutEntry.name,
    ),);
    return await Promise.all(revisionEntries.map(async function revisionRun(revisionEntry,) {
      /**
       What `marker` holds at this step.
       */
      const marker = join(
        cargoHome,
        'git',
        'checkouts',
        checkoutEntry.name,
        revisionEntry.name,
        GIT_CHECKOUT_MARKER,
      );
      /**
       What `markerStat` holds at this step.
       */
      const markerStat = await statOf(marker,);
      return markerStat === NO_STAT ? '' : `${checkoutEntry.name}\t${revisionEntry.name}`;
    },),);
  },),);
  for (const pair of pairs.flat()) {
    if (pair === '')
      continue;
    /**
     What `tab` holds at this step.
     */
    const tab = pair.indexOf('\t',);
    /**
     What `database` holds at this step.
     */
    const database = pair.slice(
      0,
      tab,
    );
    /**
     What `abbreviation` holds at this step.
     */
    const abbreviation = pair.slice(tab + 1,);
    /**
     What `abbreviations` holds at this step.
     */
    const abbreviations = readyGitCheckouts.get(database,) ?? new Set<string>();
    abbreviations.add(abbreviation,);
    readyGitCheckouts.set(
      database,
      abbreviations,
    );
  }
  return readyGitCheckouts;
}

//endregion Git markers
