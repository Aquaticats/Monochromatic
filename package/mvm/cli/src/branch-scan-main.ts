/**
 The `mvm-scan-a-branch` command: the words it reads, the readers and writers a
 control replaces, and the run that reports what a branch's text holds.

 The command reads three things and prints one line per finding: where it stands,
 which class it is, and nothing of what it matched. It exits with a status of its
 own for a finding, so a round's own script can tell a branch that must be mended
 from a scan that could not be made.

 Which machines are alive comes from a listing, and the listing never reaches a
 file or a printed line: the command reads one it is handed, or makes one through
 `mvm`, and prints the count of names it holds.

 @module
 */

import { parseArgs, } from 'node:util';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  addedLinesIn,
  commitMessageLinesIn,
  newFileNamesIn,
  type ScannedText,
} from './branch-scan-additions.ts';
import {
  namesFromTheBackend,
  namesInAHandedListing,
} from './branch-scan-live-listing.ts';
import {
  classReportOf,
  counted,
  countOfClass,
  readReportOf,
} from './branch-scan-report.ts';
import { placesHoldingLiveNames, } from './branch-scan-tree.ts';
import {
  CLEAN_EXIT_STATUS,
  FINDINGS_EXIT_STATUS,
  formatFinding,
  findingsIn,
  type Finding,
  REFUSING_CLASSES,
} from './branch-scan.ts';
import {
  DEFAULT_BASE_REF,
  DEFAULT_HEAD_REF,
  gitWhatTheBranchAdds,
  type BranchText,
} from './branch-scan-what-a-branch-adds.ts';
import { folderGitReadsRunIn, } from './folder-git-reads-run-in.ts';

/**
 Logger root for the scan, whose lines count what it read and never name it.
 */
const l = tagged({ tag: 'mvm-scan-a-branch', },);

//region The command line

/**
 What the command prints when it is asked how it is used.
 */
const USAGE = `mvm-scan-a-branch: scan what a branch adds for traces a branch may not publish

Usage: mvm-scan-a-branch [--base <ref>] [--head <ref>] [--live-listing <file>] [--backend <kind>]

  --base <ref>         what the branch is read against, origin/main when omitted
  --head <ref>         the side the scan reads, HEAD when omitted
  --live-listing <file>
                       a file of live machine names, one per line; the scan calls
                       no provider when it is given, and prints no name from it
  --backend <kind>     the backend a listing is made through when no file is
                       given, also MVM_BACKEND

Exits 0 when nothing of a refusing class is found, its own status 1 when
something is, and its refusal status 2 when the branch could not be read.
Each finding prints its place and its class, never the text it matched.`;

/**
 What a caller named on the command line.
 */
export type BranchScanArguments = {
  /**
   The backend a listing is made through, absent when the caller named none.
   */
  readonly backend?: string;
  /**
   What the branch is read against.
   */
  readonly base: string;
  /**
   The side the scan reads.
   */
  readonly head: string;
  /**
   Whether the caller asked how the command is used.
   */
  readonly help: boolean;
  /**
   The file of live machine names, absent when the caller handed none.
   */
  readonly liveListingPath?: string;
};

/**
 Reads the command's own words.
 
 @param argv - the words after the command's name
 
 @returns what the caller named, with the defaults filled in
 
 @throws Error when a word is unknown, when a value is missing, or when a word
 that belongs to no command stands alone
 
 @example
 ```ts
 parseBranchScanArguments({ argv: ['--live-listing', 'names.txt'] });
 ```
 */
export function parseBranchScanArguments({
  argv,
}: {
  readonly argv: readonly string[];
},): BranchScanArguments {
  /**
   What node's own parser made of the words: it refuses an unknown word, a missing
   value and a word that belongs to no command, each naming the word.
   */
  const parsed = parseArgs({
    allowPositionals: false,
    args: [...argv,],
    options: {
      backend: { type: 'string', },
      base: { type: 'string', },
      head: { type: 'string', },
      help: { type: 'boolean', },
      'live-listing': { type: 'string', },
    },
    strict: true,
  },);
  /**
   The values the parser found, each named by the word it stood behind.
   */
  const { values, } = parsed;
  /**
   The file the caller handed a listing in, absent when it handed none.
   */
  const liveListingPath = values['live-listing'];
  return {
    base: values.base ?? DEFAULT_BASE_REF,
    head: values.head ?? DEFAULT_HEAD_REF,
    help: values.help === true,
    ...(liveListingPath === undefined ? {} : { liveListingPath }),
    ...(values.backend === undefined ? {} : { backend: values.backend }),
  };
}

//endregion The command line

//region What the run reads and writes

/**
 One place the branch's tree holds a standing machine's name: its file and its line.
 */
type TreePlace = {
  readonly path: string;
  readonly line: number;
};

/**
 Everything the command reads and writes, so a control runs it without a process,
 a repository or a provider.
 */
export type BranchScanDependencies = {
  /**
   Reads the listing a caller handed.
   */
  readonly readHandedListing: (args: { readonly path: string }) => Promise<readonly string[]>;
  /**
   Makes the listing the backend's machines are read from.
   */
  readonly readProviderListing: (args: {
    readonly backend?: string;
  }) => Promise<readonly string[]>;
  /**
   Reads what the branch adds.
   */
  readonly readTheBranch: (args: {
    readonly base: string;
    readonly head: string;
    readonly repo: string;
  }) => Promise<BranchText>;
  /**
   Finds the folder Git reads the repository in, which is the top of the checkout
   the scan was started in: this repository's wrapper refuses a Git command run
   below that top (`./folder-git-reads-run-in.ts`).
   */
  readonly readTheFolderGitReadsIn: (args: {
    readonly folder: string;
  }) => Promise<string>;
  /**
   Reads the places in the branch's tree that hold a standing machine's name, which
   is the one question the diff cannot ask.
   */
  readonly readTheTree: (args: {
    readonly names: readonly string[];
    readonly repo: string;
    readonly revision: string;
  }) => Promise<readonly TreePlace[]>;
  /**
   Writes one line the scan reports.
   */
  readonly writeErr: (line: string) => void;
  /**
   Writes one line of the scan's findings.
   */
  readonly writeOut: (line: string) => void;
};

/**
 The real readers and writers: git, `mvm`'s own backends, and this process's two
 streams.
 */
const DEFAULT_DEPENDENCIES: BranchScanDependencies = {
  readHandedListing: namesInAHandedListing,
  readProviderListing: namesFromTheBackend,
  readTheBranch: gitWhatTheBranchAdds,
  readTheFolderGitReadsIn: folderGitReadsRunIn,
  readTheTree: placesHoldingLiveNames,
  writeErr(line,) {
    console.error(line,);
  },
  writeOut(line,) {
    console.log(line,);
  },
};

//endregion What the run reads and writes

//region Running the scan

/**
 Every finding the branch's added text reports and every place its tree holds a
 standing machine's name, with each place and class printed once.
 
 The two reads overlap: a line the branch adds is a line of its tree too, so a label
 in an added line is found twice. One line per place and class is what a person
 mends, and a repeated line would send them to the same place twice.
 
 @param additions - every piece of the branch's text, as the place it stands at
 
 @param liveNames - every label the listing holds
 
 @param treePlaces - every place the branch's tree holds a standing machine's name
 
 @returns each finding, the diff's first and the tree's after it

 @example
 ```ts
 findingsWithTreePlaces({ additions, liveNames, treePlaces });
 ```
 */
function findingsWithTreePlaces({
  additions,
  liveNames,
  treePlaces,
}: {
  readonly additions: readonly ScannedText[];
  readonly liveNames: readonly string[];
  readonly treePlaces: readonly TreePlace[];
},): readonly Finding[] {
  /**
   The findings the branch's added text reports.
   */
  const fromTheDiff = findingsIn({
    additions,
    liveNames,
  },);
  /**
   The tree's places as findings of the same class, whose text is never read.
   */
  const fromTheTree: readonly Finding[] = treePlaces.map(function asAFinding(place,) {
    return {
      class: 'live-machine-label',
      location: {
        kind: 'tree-line',
        line: place.line,
        path: place.path,
      },
    };
  },);
  /**
   Each place and class found so far, as one key, so no line prints twice.
   */
  const seen = new Set<string>();
  /**
   The findings in the order they are printed.
   */
  const findings: Finding[] = [];
  for (const finding of [
    ...fromTheDiff,
    ...fromTheTree,
  ]) {
    /**
     The place and class the finding stands for.
     */
    const { location, } = finding;
    /**
     Where the place stands, which is the same for an added line and a tree line.
     */
    const place = (location.kind === 'commit-message-line')
      ? `commit:${location.commit}:${String(location.line,)}`
      : `${location.path}:${String((location.kind === 'new-file-name') ? 0 : location.line,)}`;
    /**
     The key this finding is deduplicated by.
     */
    const key = `${finding.class}\t${place}`;
    if (seen.has(key,)) continue;
    seen.add(key,);
    findings.push(finding,);
  }
  return findings;
}

/**
 The labels of every machine that is alive, from the listing a caller handed or the
 one the backend makes.
 
 @param dependencies - the readers to take the listing through
 
 @param parsed - the words the caller gave, which name a file or a backend
 
 @returns every label the listing holds, which no caller prints
 
 @throws Error when a handed file cannot be read, and when no backend can be asked

 @example
 ```ts
 const liveNames = await readTheLiveNames({ dependencies, parsed });
 ```
 */
async function readTheLiveNames({
  dependencies,
  parsed,
}: {
  readonly dependencies: BranchScanDependencies;
  readonly parsed: BranchScanArguments;
},): Promise<readonly string[]> {
  if (parsed.liveListingPath !== undefined) {
    return await dependencies.readHandedListing({ path: parsed.liveListingPath, },);
  }
  if (parsed.backend === undefined) {
    return await dependencies.readProviderListing({},);
  }
  return await dependencies.readProviderListing({ backend: parsed.backend, },);
}

/**
 Runs the scan over the words it was given, and reports what it found.
 
 @param argv - the command's words
 
 @param cwd - the folder the scan was started in, this process's own when omitted;
 the Git reads run at the top of the checkout that folder stands in
 
 @param dependencies - the readers and writers it uses, the real ones when omitted
 
 @returns the status the command ends with
 
 @throws Error when the words name something the command cannot do, and when a
 reader cannot answer, which the caller reports as the refusal status

 @example
 ```ts
 process.exitCode = await runBranchScan({ argv: process.argv.slice(2) });
 ```
 */
export async function runBranchScan({
  argv,
  cwd = process.cwd(),
  dependencies = DEFAULT_DEPENDENCIES,
}: {
  readonly argv: readonly string[];
  readonly cwd?: string;
  readonly dependencies?: BranchScanDependencies;
},): Promise<number> {
  /**
   Logger scoped to this run, so a refusal names the words that asked for it.
   */
  const rl = tagged({
    tag: runBranchScan.name,
    l,
  },);
  /**
   What the caller named.
   */
  const parsed = parseBranchScanArguments({ argv, },);
  if (parsed.help) {
    dependencies.writeOut(USAGE,);
    rl.debug('printed usage',);
    return CLEAN_EXIT_STATUS;
  }
  /**
   The labels of every machine that is alive, which no line of this run repeats.
   */
  const liveNames = await readTheLiveNames({
    dependencies,
    parsed,
  },);
  rl.debug(`${
    counted({
      count: liveNames.length,
      many: 'names',
      one: 'name',
    },)
  } in the listing read`,);
  /**
   The folder Git reads the repository in: the top of the checkout this scan was
   started in, which this repository's wrapper requires a Git command to name.
   */
  const folderGitReadsIn = await dependencies.readTheFolderGitReadsIn({ folder: cwd, },);
  rl.debug(`reading the repository at ${folderGitReadsIn}`,);
  /**
   What the branch adds to its base.
   */
  const branch = await dependencies.readTheBranch({
    base: parsed.base,
    head: parsed.head,
    repo: folderGitReadsIn,
  },);
  /**
   Every piece of the branch's text, as the places a scan reads.
   */
  const additions: readonly ScannedText[] = [
    ...addedLinesIn({ diff: branch.diff, },),
    ...newFileNamesIn({ names: branch.names, },),
    ...commitMessageLinesIn({ log: branch.log, },),
  ];
  /**
   Every place in the branch's tree that holds a standing machine's name, which the
   branch publishes whether or not it adds the line.
   */
  const treePlaces = await dependencies.readTheTree({
    names: liveNames,
    repo: folderGitReadsIn,
    revision: parsed.head,
  },);
  /**
   Everything the branch's text reports, and every tree place beside it, each place
   and class once.
   */
  const findings = findingsWithTreePlaces({
    additions,
    liveNames,
    treePlaces,
  },);
  for (const finding of findings) {
    dependencies.writeOut(formatFinding({
      finding,
      liveNames,
    },),);
  }
  dependencies.writeErr(readReportOf({
    additions,
    range: parsed,
  },),);
  dependencies.writeErr(`branch-scan: ${
    counted({
      count: liveNames.length,
      many: 'machines',
      one: 'machine',
    },)
  } alive in the listing it read`,);
  for (const refusingClass of REFUSING_CLASSES) {
    /**
     How many findings this class holds, which a class with none does not report.
     */
    const count = countOfClass({
      class: refusingClass,
      findings,
    },);
    if (count === 0) continue;
    dependencies.writeErr(classReportOf({
      class: refusingClass,
      findings,
    },),);
  }
  if (findings.length === 0) {
    dependencies.writeErr('branch-scan: nothing of a refusing class',);
    return CLEAN_EXIT_STATUS;
  }
  dependencies.writeErr(`branch-scan: ${
    counted({
      count: findings.length,
      many: 'findings',
      one: 'finding',
    },)
  }`,);
  return FINDINGS_EXIT_STATUS;
}

//endregion Running the scan
