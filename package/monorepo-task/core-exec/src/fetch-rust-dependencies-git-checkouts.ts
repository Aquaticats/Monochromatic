/**
 Runs Cargo's git checkout checks: whether a database holds a locked revision under git, and whether a finished
 checkout of that revision is present.

 Cargo names a checkout folder after the abbreviated revision (at least seven digits, longer when seven are ambiguous),
 and writes its `.cargo-ok` only after the checkout reset finishes. The revision question goes to git under a ceiling;
 at the ceiling the answer is no and the package is fetched rather than waiting forever.
 */

import spawn, { SubprocessError, } from 'nano-spawn';
import { join, } from 'node:path';

import {
  type CargoHome,
  type GitDatabase,
  type HoldsRevision,
  entriesOf,
  GIT_CHECKOUT_MARKER,
  GIT_QUESTION_CEILING_MILLISECONDS,
  NO_REASON,
  NO_STAT,
  SHORTEST_GIT_CHECKOUT_NAME,
  statOf,
} from './fetch-rust-dependencies-lock-file.ts';
import { gitSourceOf, } from './fetch-rust-dependencies-git-markers.ts';

/**
 Asks git whether a database holds a revision, under the ceiling that turns a slow or stuck git into a fetch.

 @param databaseFolder - absolute Cargo git database folder

 @param revision - revision to look for

 @returns true when git finds the revision; false on a failed exit or the ceiling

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
        `--git-dir=${databaseFolder}`,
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
    if (error instanceof SubprocessError) return false;
    throw error;
  }
}

/**
 Answers whether a git database holds a revision, memoized per database and revision for one pass.

 @param home - Cargo-home facts and this pass's memo

 @param databaseFolder - absolute Cargo git database folder

 @param revision - revision to look for

 @param holdsRevision - injectable question; a custom one bypasses the pass memo

 @returns true when the database holds the revision

 */
async function databaseHoldsRevision({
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
   Memo key of this database and revision pair.
   */
  const key = `${databaseFolder} ${revision}`;
  /**
   Question already asked in this pass, if any.
   */
  const existing = home.revisionQuestions
    .get(key,);
  if (existing !== undefined) return await existing;
  /**
   Question this call starts and records for later callers.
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
 Tells whether one ready checkout folder's abbreviated name fits a revision.

 @param abbreviation - checkout folder name, an abbreviation of the revision

 @param revision - full locked revision

 @returns true when the revision starts with the abbreviation of at least seven digits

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
 Tells whether one database has a ready checkout matching a revision.

 @param home - Cargo-home facts

 @param database - database whose checkouts are read

 @param revision - full locked revision

 @returns true when a checkout folder matches the revision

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
   Ready checkout abbreviations recorded for this database.
   */
  const abbreviations = home.readyGitCheckouts
    .get(database.folder,);
  if (abbreviations === undefined) return false;
  return [...abbreviations,].some(function matches(name,) {
    return checkoutMatchesRevision({
      abbreviation: name,
      revision,
    },);
  },);
}

/**
 Tells why the git checkout a lock file names is not ready in the Cargo home, or that it is.

 @param cargoHome - absolute Cargo home

 @param home - Cargo-home facts

 @param packageName - crate name and version, for the reason text

 @param source - lock-file git source text

 @param holdsRevision - injectable revision question

 @returns the reason, or the present marker

 @internal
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
   Parsed source, or why this reader cannot use it.
   */
  const gitSource = gitSourceOf(source,);
  if ((typeof gitSource) === 'symbol') return `${packageName} names a git source this reader does not understand`;
  /**
   Repository name, normalized URL and locked revision of the source.
   */
  const {
    repository,
    revision,
    url,
  } = gitSource;
  /**
   Abbreviated revision naming Cargo's checkout folder.
   */
  const abbreviation = revision.slice(
    0,
    SHORTEST_GIT_CHECKOUT_NAME,
  );
  /**
   Databases recorded for this repository name.
   */
  const databases = home.gitDatabases
    .get(repository,)
    ?? [];
  /**
   Databases whose recorded fetch URL matches this source.
   */
  const matching = databases.filter(function sameUrl(database,) {
    return database.upstreamUrls
      ?.has(url,)
      === true;
  },);
  if (matching.length === 0) return `${packageName} has no git database of ${url}`;
  /**
   Matching database with a ready checkout of the revision, if one exists.
   */
  const ready = matching.find(function hasCheckout(database,) {
    return databaseHasCheckout({
      home,
      database,
      revision,
    },);
  },);
  if (ready === undefined) return `${packageName} has no ready checkout of ${url} at ${abbreviation}`;
  return await databaseHoldsRevision({
    home,
    databaseFolder: join(
      cargoHome,
      'git',
      'db',
      ready.folder,
    ),
    revision,
    holdsRevision,
  },) ? NO_REASON : `${packageName} has a git database of ${url} that does not hold ${abbreviation}`;
}

/**
 The default question a git database asks: whether git finds the revision there.

 @param question - database folder and revision to ask git about

 @returns true when git finds the revision

 @internal
 */
export async function defaultHoldsRevision(question: {
  readonly databaseFolder: string;
  readonly revision: string;
}): Promise<boolean> {
  return await askGitForRevision(question,);
}

/**
 Reads the ready Cargo git checkouts, grouped by database folder name with their revision abbreviations.

 @param cargoHome - absolute Cargo home

 @returns database folder name to the set of checkout folder abbreviations

 @internal
 */
export async function readReadyGitCheckouts(cargoHome: string,): Promise<Map<string, Set<string>>> {
  /**
   Ready checkout abbreviations grouped by database folder name.
   */
  const readyGitCheckouts = new Map<string, Set<string>>();
  /**
   Checkout database folders under `git/checkouts`.
   */
  const checkoutEntries = await entriesOf(join(
    cargoHome,
    'git',
    'checkouts',
  ),);
  /**
   One entry per finished checkout, or an empty text when its marker is absent.
   */
  const pairs = await Promise.all(checkoutEntries.map(async function revisionRuns(checkoutEntry,) {
    /**
     Revision folders inside this database's checkouts folder.
     */
    const revisionEntries = await entriesOf(join(
      cargoHome,
      'git',
      'checkouts',
      checkoutEntry.name,
    ),);
    return await Promise.all(revisionEntries.map(async function revisionRun(revisionEntry,) {
      /**
       Marker metadata; its existence is Cargo's promise that the checkout reset finished.
       */
      const markerStat = await statOf(join(
        cargoHome,
        'git',
        'checkouts',
        checkoutEntry.name,
        revisionEntry.name,
        GIT_CHECKOUT_MARKER,
      ),);
      return markerStat === NO_STAT ? '' : {
        database: checkoutEntry.name,
        abbreviation: revisionEntry.name,
      };
    },),);
  },),);
  for (const pair of pairs.flat()) {
    if (pair === '') continue;
    /**
     Abbreviation set being built for this database.
     */
    const abbreviations = readyGitCheckouts.get(pair.database,) ?? new Set<string>();
    abbreviations.add(pair.abbreviation,);
    readyGitCheckouts.set(
      pair.database,
      abbreviations,
    );
  }
  return readyGitCheckouts;
}
