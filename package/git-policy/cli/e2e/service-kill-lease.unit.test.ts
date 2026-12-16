/**
 The lease's one declaration is found by walking the crate's `src` tree and reading every Rust file it holds, and no
 Rust file is named because a split moves one and a fixed path goes stale behind it.

 What:
  Hold this file's own lease (`CLAIM_LEASE_MS`, of `scenario-service-kill-fixture.ts`) to the lease the service's
  sources declare, and hold the scenarios' recovery budget between that lease and the scenario timeout.
 Why:
  The scenario waits the lease plus a margin for a killed service's claims to be run, so a lease this file does not
  match makes that wait too short or too long, and the two numbers stand in a Rust file and a TypeScript one with
  nothing but this test to hold them together.
  The crate's split moved `CLAIM_LEASE` out of the file that held it in `491edec570` (merged as `34a1c31a9b` on
  2026-12-08), and a reading of that one file stayed red on `main` because nothing before a merge starts this package's
  unit tests, so the declaration is read wherever the crate keeps it rather than in the file that held it on the day
  this test was written.
 */
import { readFile, } from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { sourceTreeFiles, } from '../bin/source-tree-files.ts';
import {
  CLAIM_LEASE_MS,
  CLAIM_RECOVERY_BUDGET_MS,
} from './scenario-service-kill-fixture.ts';
import { SCENARIO_TIMEOUT_MS, } from './scenario-model-fixture.ts';

/**
 Milliseconds in a second, for the lease the service spells in seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How the service's source must start the lease's line, after its indentation.
 A commented-out declaration starts with `//` instead, so it is never read as the lease.
 */
const LEASE_HEAD = 'pub const CLAIM_LEASE: Duration = Duration::from_secs(';

/**
 How the lease's line must end.
 */
const LEASE_TAIL = ');';

/**
 What the crate's Rust sources are named by, which is the kind of file a declaration is read from.
 */
const RUST_FILE_SUFFIX = '.rs';

/**
 The crate this test reads, which is the package folder this test stands in.
 */
const THE_CRATE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 The crate's source tree, where a Rust file of the crate stands whatever folder a split moves it into.
 */
const THE_CRATE_SOURCES_FOLDER = join(
  THE_CRATE_FOLDER,
  'src',
);

/**
 One line of the crate's sources that declares the claim lease, with the file it stands in.
 */
type LeaseDeclaration = {
  /**
   The declaring file, as a path from the crate's own folder, so a failure names it and no worktree path.
   */
  readonly file: string;
  /**
   The declaration's line, indentation removed.
   */
  readonly line: string;
};

/**
 A reading of the crate's sources for the lease's declaration.
 */
type LeaseSearch = {
  /**
   Every line the reading met that declares the lease, one entry for each declaring line.
   */
  readonly declarations: readonly LeaseDeclaration[];
  /**
   How many Rust files of the crate's source tree the reading searched.
   */
  readonly filesSearched: number;
};

/**
 Whether a line of Rust source declares the claim lease, in any shape.

 @param line - one line, indentation removed

 @returns true for a line that starts a `CLAIM_LEASE` declaration, `pub` or not
 */
function declaresLease(line: string,): boolean {
  return line.startsWith('pub const CLAIM_LEASE:',) || line.startsWith('const CLAIM_LEASE:',);
}

/**
 The whole seconds a lease declaration states, where it holds the one shape this test reads.

 @param line - one line, indentation removed

 @returns the seconds between the head and the tail, empty where the line holds another shape or no number
 */
function leaseSeconds(line: string,): string {
  if (!(line.startsWith(LEASE_HEAD,) && line.endsWith(LEASE_TAIL,)))
    return '';
  return line.slice(
    LEASE_HEAD.length,
    line.length - LEASE_TAIL.length,
  );
}

/**
 Every line of the crate's Rust sources that declares the claim lease.

 The walk is `sourceTreeFiles`, which enters each folder of the tree once and never descends a link, so a declaration
 is read once wherever the crate keeps it and the `uses/` links beside its folders name no source of their own.

 @returns the declaring lines and how many Rust files the reading searched
 */
async function leaseDeclarations(): Promise<LeaseSearch> {
  /**
   Every Rust file of the crate's source tree, whatever folder a split moved it into.
   */
  const rustFiles = (await sourceTreeFiles({ root: THE_CRATE_SOURCES_FOLDER, },))
    .filter(function isRust(file,) {
      return file.endsWith(RUST_FILE_SUFFIX,);
    },);
  /**
   Every Rust file's declaring lines, read beside the other files so one wait on the kernel serves the whole tree.
   */
  const declaringLines = await Promise.all(rustFiles.map(async function linesOf(rustFile,) {
    /**
     This file's text.
     */
    const source = await readFile(rustFile, 'utf8',);
    return source
      .split('\n',)
      .map(function trimmed(line,) {
        return line.trim();
      },)
      .filter(declaresLease,)
      .map(function declarationOf(line,) {
        return {
          file: relative(THE_CRATE_FOLDER, rustFile,),
          line,
        };
      },);
  },),);
  return {
    declarations: declaringLines.flat(),
    filesSearched: rustFiles.length,
  };
}

/**
 What a reading of the crate's sources found, as the sentence a failure carries: what it searched for, how many
 declaring lines it found, and every file that holds one with its count.

 @param search - the declaring lines the reading met and the count of Rust files it searched

 @returns the sentence naming the search and its finding
 */
function foundSentence(search: LeaseSearch,): string {
  /**
   How many declaring lines each file holds, keyed by the file's path from the crate's folder.
   */
  const countsByFile = new Map<string, number>();
  for (const declaration of search.declarations)
    countsByFile.set(declaration.file, (countsByFile.get(declaration.file,) ?? 0) + 1,);
  /**
   Every file that declared the lease with its count, or a word saying none did.
   */
  const where = countsByFile.size === 0
    ? 'no file'
    : [...countsByFile].map(function withCount([file, count,],) {
      return `${file} (${String(count,)} line(s))`;
    },).join(', ');
  return `searched ${String(search.filesSearched,)} Rust files of the crate's src tree for one line `
    + `${LEASE_HEAD}<n>${LEASE_TAIL} and found ${String(search.declarations.length,)} declaring line(s) in ${where}`;
}

/**
 The lease the service gives a claim, in milliseconds, read from the crate's one declaration of it.

 @returns the lease

 @throws Error when the crate's sources do not declare the lease once, on one line, as
 `pub const CLAIM_LEASE: Duration = Duration::from_secs(<n>);`, naming what the reading searched for and which files
 declared it
 */
async function serviceClaimLease(): Promise<number> {
  /**
   Every declaring line of the crate's sources, and how many Rust files were searched for one.
   */
  const search = await leaseDeclarations();
  /**
   The one declaration, empty where the crate holds none or more than one.
   */
  const declaration = search.declarations.length === 1 ? search.declarations[0] : undefined;
  /**
   The seconds that declaration states, empty where it holds another shape or no number.
   */
  const seconds = declaration === undefined ? '' : leaseSeconds(declaration.line,);
  if ((search.declarations.length !== 1) || (seconds === '')
    || (String(Number(seconds,),) !== seconds))
    throw new Error(`${foundSentence(search,)}; the crate must declare the lease once, on one line, as ${LEASE_HEAD}<n>${LEASE_TAIL}, and scenario-service-kill-fixture.ts holds the number this test compares with`,);
  return Number(seconds,) * MILLISECONDS_PER_SECOND;
}

await describe({
  name: 'the kill scenarios\' claim recovery wait',
  children: [
    it({
      name: 'equals the lease the service gives a claim',
      fn: async () => {
        expect(CLAIM_LEASE_MS,).toBe(await serviceClaimLease(),);
      },
    },),
    it({
      name: 'outlasts the lease and fits in the scenario timeout',
      fn: async () => {
        expect(CLAIM_RECOVERY_BUDGET_MS,).toBeGreaterThan(await serviceClaimLease(),);
        expect(CLAIM_RECOVERY_BUDGET_MS,).toBeLessThan(SCENARIO_TIMEOUT_MS,);
      },
    },),
  ],
},);
