/**
 The `mvm-scan-a-branch` command: what a branch adds to another, scanned for the
 traces a branch may not publish before it is pushed.

 The command reads three things and prints one line per finding: where it stands,
 which class it is, and nothing of what it matched. It exits with a status of its
 own for a finding, so a round's own script can tell a branch that must be mended
 from a scan that could not be made.

 Which machines are alive comes from a listing, and the listing never reaches a
 file or a printed line: the command reads one it is handed, or makes one through
 `mvm`, and prints the count of names it holds. That count is the whole of what a
 reader may know of it.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { parseArgs, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  resolveBackendKind,
  selectBackend,
} from './backend/registry.ts';
import {
  addedLinesIn,
  commitMessageLinesIn,
  newFileNamesIn,
  type ScannedText,
} from './branch-scan-additions.ts';
import {
  CLEAN_EXIT_STATUS,
  FINDINGS_EXIT_STATUS,
  formatFinding,
  findingsIn,
  type Finding,
  REFUSING_CLASSES,
} from './branch-scan.ts';
import { spawn, } from './spawn.ts';

/**
 Logger root for the scan, whose lines count what it read and never name it.
 */
const l = tagged({ tag: 'mvm-scan-a-branch', },);

//region What a branch adds, as git writes it

/**
 One branch's own text, as three answers from git: the lines it adds, the names of
 the files it makes, and the messages of the commits it holds.
 */
export type BranchText = {
  /**
   What `git diff --unified=0` printed for the branch against its base.
   */
  readonly diff: string;
  /**
   What `git diff --name-only --diff-filter=A` printed for the same range.
   */
  readonly names: string;
  /**
   What `git log --format=@%h%n%B` printed for the commits the branch adds.
   */
  readonly log: string;
};

/**
 The base a branch is read against when the caller names none, which is the
 remote's main: a branch is published as what it adds to main.
 */
const DEFAULT_BASE_REF = 'origin/main';

/**
 The side of the range a scan reads when the caller names none.
 */
const DEFAULT_HEAD_REF = 'HEAD';

/**
 How long one git read may take before it is stopped: a branch's diff is read
 inside a round's own command, and a read that hangs holds the round.
 */
const GIT_READ_MILLISECONDS = 120_000;

/**
 Reads what one branch adds to another, through git in the folder named.
 
 @param args - the folder, and the two sides of the range to read
 
 @returns the branch's added lines, new file names and commit messages
 
 @throws Error when git cannot answer, which the command reports as its refusal
 
 @throws Error when the range names a side git does not know
 
 @example
 ```ts
 const branch = await gitWhatTheBranchAdds({ repo: '/work/tree', base: 'origin/main', head: 'HEAD' });
 ```
 */
export async function gitWhatTheBranchAdds({
  base,
  head,
  repo,
}: {
  readonly base: string;
  readonly head: string;
  readonly repo: string;
},): Promise<BranchText> {
  /**
   Logger scoped to this read, so a slow or refused git is attributable.
   */
  const rl = tagged({
    tag: gitWhatTheBranchAdds.name,
    l,
  },);
  rl.debug(`reading what ${head} adds to ${base} in ${repo}`,);
  /**
   The three answers, read at once: git reads one repository, and each read is
   independent of the others.
   */
  const [diff, names, log,] = await Promise.all([
    spawn({
      args: [
        '-C',
        repo,
        'diff',
        '--unified=0',
        '--no-color',
        '--no-ext-diff',
        '--no-textconv',
        `${base}...${head}`,
      ],
      command: 'git',
      deadlineMs: GIT_READ_MILLISECONDS,
      notFoundRemedy: 'install git and put it on PATH',
    },),
    spawn({
      args: [
        '-C',
        repo,
        'diff',
        '--name-only',
        '--no-color',
        '--diff-filter=A',
        `${base}...${head}`,
      ],
      command: 'git',
      deadlineMs: GIT_READ_MILLISECONDS,
      notFoundRemedy: 'install git and put it on PATH',
    },),
    spawn({
      args: [
        '-C',
        repo,
        'log',
        '--format=@%h%n%B',
        `${base}..${head}`,
      ],
      command: 'git',
      deadlineMs: GIT_READ_MILLISECONDS,
      notFoundRemedy: 'install git and put it on PATH',
    },),
  ],);
  return {
    diff,
    log,
    names,
  };
}

//endregion What a branch adds, as git writes it

//region Which machines are alive

/**
 What a line of a listing that is not a name starts with, so a listing a person
 wrote with a note still reads.
 */
const LISTING_COMMENT_PREFIX = '#';

/**
 Reads the listing a caller hands the scan: one machine's name per line, as the
 listing a round saved prints it.
 
 @param args - the file to read
 
 @returns the labels the listing holds, with no empty line and no comment
 
 @throws Error when the file cannot be read, naming the file and why
 
 @example
 ```ts
 await namesInAHandedListing({ path: '/work/tree/live-names.txt' });
 ```
 */
export async function namesInAHandedListing({
  path,
}: {
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The file's text, read once.
   */
  let text: string;
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(`no listing could be read at ${path}: ${caughtValueText(error,)}`,);
  }
  /**
   The labels found so far, in the order the file holds them.
   */
  const names: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     The line without the whitespace around it.
     */
    const name = line.trim();
    if (name === '') continue;
    if (name.startsWith(LISTING_COMMENT_PREFIX,)) continue;
    names.push(name,);
  }
  return names;
}

/**
 Makes the listing the scan reads when it is handed none: every machine the named
 backend reports, by the name a round gave it.
 
 @param args - the backend the caller named, absent when it named none
 
 @returns the labels of every machine the backend's listing holds
 
 @throws Error when no backend is named, which is the refusal every `mvm` command
 gives, and when the backend cannot list its machines
 
 @example
 ```ts
 await namesFromTheBackend({ backend: 'ovh' });
 ```
 */
export async function namesFromTheBackend({
  backend,
}: {
  readonly backend?: string;
},): Promise<readonly string[]> {
  /**
   The backend the caller's word names, or the environment's when it named none.
   */
  const kind = resolveBackendKind(backend,);
  /**
   That backend, loaded with the guard every `mvm` command passes.
   */
  const selected = await selectBackend(kind,);
  /**
   Every machine the backend's listing holds.
   */
  const machines = await selected.list();
  return machines.map(function labelOf(machine,) {
    return machine.name;
  },);
}

//endregion Which machines are alive

//region The command line

/**
 What the scan's own words names a base with, a head with, a listing with, a
 backend with, and what it prints usage for.
 */
const BASE_FLAG = '--base';
const HEAD_FLAG = '--head';
const LIVE_LISTING_FLAG = '--live-listing';
const BACKEND_FLAG = '--backend';
const HELP_FLAG = '--help';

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
 
 @param args - the words after the command's name
 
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
  return {
    base: parsed.values.base ?? DEFAULT_BASE_REF,
    head: parsed.values.head ?? DEFAULT_HEAD_REF,
    help: parsed.values.help === true,
    ...(parsed.values['live-listing'] === undefined
      ? {}
      : { liveListingPath: parsed.values['live-listing'] }),
    ...(parsed.values.backend === undefined ? {} : { backend: parsed.values.backend }),
  };
}

//endregion The command line

//region Running the scan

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
  writeErr(line,) {
    console.error(line,);
  },
  writeOut(line,) {
    console.log(line,);
  },
};

/**
 Counts a number of things, with the word the count takes.
 
 @param args - the count, and the word for one and for many
 
 @returns the count and its word

 @example
 ```ts
 counted({ count: 1, many: 'lines', one: 'line' }); // '1 line'
 ```
 */
function counted({
  count,
  many,
  one,
}: {
  readonly count: number;
  readonly many: string;
  readonly one: string;
},): string {
  return `${String(count,)} ${(count === 1) ? one : many}`;
}

/**
 What the scan reports about one class it found.
 
 @param args - the class, and the findings it holds
 
 @returns the class's count line, which names no place

 @example
 ```ts
 classReportOf({ class: 'address', findings: [] }); // 'branch-scan: address: 0'
 ```
 */
function classReportOf({
  class: refusingClass,
  findings,
}: {
  readonly class: Finding['class'];
  readonly findings: readonly Finding[];
},): string {
  /**
   How many findings the class holds.
   */
  const count = findings.filter(function isOfTheClass(finding,) {
    return finding.class === refusingClass;
  },).length;
  return `branch-scan: ${refusingClass}: ${String(count,)}`;
}

/**
 Runs the scan over the words it was given, and reports what it found.
 
 @param args - the command's words, the folder git reads in, and the readers and
 writers it uses
 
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
  const liveNames = (parsed.liveListingPath === undefined)
    ? await dependencies.readProviderListing({
      ...(parsed.backend === undefined ? {} : { backend: parsed.backend }),
    },)
    : await dependencies.readHandedListing({ path: parsed.liveListingPath, },);
  rl.debug(`${counted({ count: liveNames.length, many: 'names', one: 'name' },)} in the listing read`,);
  /**
   What the branch adds to its base.
   */
  const branch = await dependencies.readTheBranch({
    base: parsed.base,
    head: parsed.head,
    repo: cwd,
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
   Everything the branch's text reports.
   */
  const findings = findingsIn({
    additions,
    liveNames,
  },);
  for (const finding of findings) {
    dependencies.writeOut(formatFinding({
      finding,
      liveNames,
    },),);
  }
  dependencies.writeErr(
    `branch-scan: ${
      [
        counted({
          count: additions.filter(function isAnAddedLine(addition,) {
            return addition.location.kind === 'added-line';
          },).length,
          many: 'added lines',
          one: 'added line',
        },),
        counted({
          count: additions.filter(function isANewFileName(addition,) {
            return addition.location.kind === 'new-file-name';
          },).length,
          many: 'new file names',
          one: 'new file name',
        },),
        counted({
          count: additions.filter(function isAMessageLine(addition,) {
            return addition.location.kind === 'commit-message-line';
          },).length,
          many: 'commit message lines',
          one: 'commit message line',
        },),
      ].join(', ',)
    } of ${parsed.base}...${parsed.head}`,
  );
  dependencies.writeErr(
    `branch-scan: ${counted({ count: liveNames.length, many: 'machines', one: 'machine' },)} alive in the listing it read`,
  );
  for (const refusingClass of REFUSING_CLASSES) {
    /**
     How many findings this class holds, which a class with none does not report.
     */
    const count = findings.filter(function isOfTheClass(finding,) {
      return finding.class === refusingClass;
    },).length;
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
  dependencies.writeErr(
    `branch-scan: ${counted({ count: findings.length, many: 'findings', one: 'finding' },)}`,
  );
  return FINDINGS_EXIT_STATUS;
}

//endregion Running the scan
