/**
 Round 2 of the crate split, read from the repository linter alone: the files over the line budget debt ledger item 15
 counts.

 The line reads the program crate's sources and the sources of every library the plan lifts whose package stands at
 `package/<job>/core-rust`, found from the plan's own decision, and it hands the linter all of them in one invocation. So
 a file over the budget is counted wherever it stands, and the count does not fall by the files that leave the crate for a
 package. A package with no manifest is read as not there and adds no path.

 The count is the linter's own `rust/max-lines` findings over those folders, taken with the repository's own
 configuration, so the exemptions that keep test files out of the budget are the project's and not this file's. A
 hand-written count of code lines is not a substitute, which the measuring round of 2026-12-07 said in as many words.

 The linter exits 0 when it finds nothing, 1 when it finds something and 2 when a rule could not run at all, and on this
 repository it exits 2 because `rust/avoidable-closure` cannot link here. That is why the reading is judged by which rule
 a processing failure names and by the rule this round counts, and never by the exit status alone.
 */
import { join, } from 'node:path';

import { liftedLibrariesIn, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  type CrateSources,
  LINT_CONFIGURATION,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import {
  exists,
  manifestStands,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import {
  libraryManifestPathOf,
  libraryPackageFolderOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
import { runCommand, } from './native-verification-process.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The rule whose findings round 2 counts: the linter's own reading of a file's code lines.
 */
const MAX_LINES_RULE = 'rust/max-lines';

/**
 The finding the linter reports when one of its rules could not run at all, which is the linter's own way of saying a
 reading is incomplete rather than a finding about the tree.
 */
const PROCESSING_FAILURE = 'core/processing-failure';

/**
 The ending every Rust source of the folders the linter is handed carries.
 */
const RUST_SOURCE_ENDING = '.rs';

/**
 Minutes the linter may read this package before its deadline ends it.

 The whole-package read of 2026-12-07 took about two minutes by hand on this workstation; this bound stops a hung read
 without waiting for one a person would.
 */
const LINTER_DEADLINE_MINUTES = 30;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 How many bytes of the linter's standard error a refusal prints, which is enough to name the file it could not read.
 */
const REFUSAL_BYTES = 160;

/**
 One finding of the repository linter, as its JSONL output spells it.
 */
type LinterFinding = {
  /**
   The rule that reported it.
   */
  readonly code: string;
  /**
   What it said, which for a processing failure names the rule that could not run.
   */
  readonly message: string;
  /**
   The file it is about.
   */
  readonly filename: string;
};

/**
 What one line of the linter's output held.

 @param line - the line as the linter wrote it

 @returns the finding it holds, and the refusal when the line was not one

 @example
 ```ts
 const read = parsedLineOf('{"code":"rust/max-lines","message":"a","filename":"b"}');
 ```
 */
function parsedLineOf(line: string,): {
  readonly found?: LinterFinding;
  readonly refused?: string;
} {
  try {
    /**
     What the line parsed to, which is a finding only where it holds the three fields one carries.
     */
    const written: unknown = JSON.parse(line,);
    if ((written === null) || ((typeof written) !== 'object'))
      return { refused: 'a line the linter wrote is not a JSON object', };
    if ((!('code' in written)) || ((typeof written.code) !== 'string'))
      return { refused: 'a line the linter wrote names no rule', };
    if ((!('message' in written)) || ((typeof written.message) !== 'string'))
      return { refused: 'a line the linter wrote says nothing', };
    if ((!('filename' in written)) || ((typeof written.filename) !== 'string'))
      return { refused: 'a line the linter wrote names no file', };
    return {
      found: {
        code: written.code,
        message: written.message,
        filename: written.filename,
      },
    };
  }
  catch (error) {
    return {
      refused: Error.isError(error,)
        ? 'a line the linter wrote is not JSON, and it raised an Error'
        : 'a line the linter wrote is not JSON, and it raised a value that is no Error',
    };
  }
}

/**
 Every finding the linter wrote, and the first line of its output that was not one.

 @param written - everything the linter wrote on its standard output

 @returns the findings it named, and the refusal the first unreadable line got

 @example
 ```ts
 const read = findingsIn({ written: '{"code":"rust/max-lines","message":"a","filename":"b"}' });
 ```
 */
function findingsIn({ written, }: {
  readonly written: string;
},): {
  readonly findings: readonly LinterFinding[];
  readonly refused: string;
} {
  /**
   What the reading has found so far.
   */
  const read: {
    readonly findings: LinterFinding[];
    refused: string;
  } = {
    findings: [],
    refused: '',
  };
  for (const line of written.split('\n',)) {
    if (line.trim() === '')
      continue;
    /**
     What this line held.
     */
    const parsed = parsedLineOf(line,);
    if ((parsed.refused !== undefined) && (read.refused === ''))
      read.refused = parsed.refused;
    if (parsed.found !== undefined)
      read.findings
        .push(parsed.found,);
  }
  return read;
}

/**
 One lifted library's package folder, with how many Rust sources stand under it.
 */
type StandingPackage = {
  /**
   The folder the library's crate sits in, which is the path the linter is handed.
   */
  readonly folder: string;
  /**
   How many Rust sources stand under that folder.
   */
  readonly sources: number;
};

/**
 The folders round 2 hands the linter: the program crate's sources, and the crate folder of every library the plan lifts
 whose package stands.

 The plan's decision is `layout-placement/the-libraries-the-split-lifts.json`, read as an answer rather than as a throw. A
 decision that cannot be read leaves the crate as the only folder: the command's other lines are red while that list
 cannot be read, so no lift is read done past it, and a command whose thirteen lines all read done has read the list.

 A library's package stands when a manifest at `package/<job>/core-rust/Cargo.toml` declares a package, which is the test
 every round of this command asks. A package that is not there adds no path, so a tree no lift has reached hands the
 linter the one folder it was handed for so long.

 @param context - repository root whose crate and lifted packages are read

 @returns the folders to hand the linter in one invocation, and how many Rust sources stand under the lifted packages
 among them

 @throws Error when a folder of a standing package cannot be walked

 @example
 ```ts
 const handed = await foldersHandedToTheLinter({ root: '/repo' });
 ```
 */
export async function foldersHandedToTheLinter(context: ReadingContext,): Promise<{
  readonly folders: readonly string[];
  readonly liftedSources: number;
}> {
  /**
   The libraries the plan lifts, which a decision that cannot be read answers as none.
   */
  const { lifted, } = await liftedLibrariesIn(context,);
  /**
   The package of each lifted library that stands, and nothing for the libraries no lift has reached.
   */
  const standing = await Promise.all(lifted.map(async function packageOf(library): Promise<readonly StandingPackage[]> {
    /**
     The manifest this library's package publishes itself with.
     */
    const manifest = libraryManifestPathOf({
      root: context.root,
      library,
    },);
    if (!await manifestStands({ path: manifest, },))
      return [];
    /**
     The folder the library's crate sits in, which the linter reads whole.
     */
    const folder = libraryPackageFolderOf({
      root: context.root,
      library,
    },);
    /**
     The files the folder holds, of which the Rust sources are the ones the linter reads.
     */
    const files = await sourceTreeFiles({ root: folder, },);
    /**
     The Rust sources among them.
     */
    const sources = files.filter(function isRust(file) {
      return file.endsWith(RUST_SOURCE_ENDING,);
    },);
    return [{
      folder,
      sources: sources.length,
    },];
  },),);
  /**
   The packages that stand, in the order the plan lifts them.
   */
  const packages = standing.flat();
  /**
   How many Rust sources the packages that stand hold together.
   */
  const liftedSources = packages
    .reduce(
    function added(
      total,
      one
    ) {
      return total + one.sources;
    },
    0,
    );
  return {
    folders: [
      sourceRootOf(context,),
      ...packages.map(function folderOf(one) {
        return one.folder;
      },),
    ],
    liftedSources,
  };
}

/**
 Round 2, `refactor/git-policy-cli-split-oversized-files`: debt ledger item 15, the files over the line budget.

 A file over the budget is counted wherever it stands: in the program crate's sources before its library is lifted, and in
 `package/<job>/core-rust` after it, which is why one linter run is handed every folder that stands.

 @param root - repository root whose crate is read

 @param lintProgram - program name or path of the repository linter

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when the linter reports no file over the budget

 @example
 ```ts
 const reading = await roundTwo({ root: '/repo', sources });
 ```
 */
export async function roundTwo({
  root,
  lintProgram = 'monochromatic-lint',
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The configuration the linter is handed, which is the repository's own when this root holds one.
   */
  const configuration = join(
    root,
    LINT_CONFIGURATION,
  );
  /**
   Whether that configuration stands, which a fixture supplies for itself.
   */
  const configured = await exists({ path: configuration, },);
  /**
   The folders the linter is handed, and how many Rust sources the lifted packages among them hold.
   */
  const handed = await foldersHandedToTheLinter({ root, },);
  /**
   Every Rust source the linter walked, which is the crate's own and the ones standing in a lifted package.
   */
  const readSources = sources.sources
    .length
    + handed.liftedSources;
  /**
   The folders as a reader opens them from the repository's top level, so a refusal says what was not read.
   */
  const readFolders = handed.folders
    .map(function under(folder) {
      return nameInTree({
        root,
        path: folder,
      },);
    },)
    .join(', ',);
  /**
   What the linter answered.
   */
  const outcome = await runCommand({
    command: lintProgram,
    args: [
      ...configured ? [
        '--config',
        configuration,
      ] : [],
      ...handed.folders,
    ],
    capture: true,
    allowFailure: true,
    deadlineMilliseconds: LINTER_DEADLINE_MINUTES * MILLISECONDS_PER_MINUTE,
  },);
  /**
   The findings the linter wrote, and the first line of its output that was not one.
   */
  const read = findingsIn({ written: outcome.stdout, },);
  /**
   The findings this reading counts.
   */
  const overBudget = read.findings
    .filter(function isOverBudget(finding) {
      return finding.code === MAX_LINES_RULE;
    },);
  /**
   The failures that are this round's own measure, which make the count unknown.
   */
  const thisRuleFailed = read.findings
    .some(function namesThisRule(finding) {
      return (finding.code === PROCESSING_FAILURE)
        && finding.message
          .includes(MAX_LINES_RULE,);
    },);
  /**
   The failures that say one of the linter's rules could not run at all, of which one on stdout is the linter's own answer.
   */
  const processingFailures = read.findings
    .filter(function isProcessingFailure(finding) {
      return finding.code === PROCESSING_FAILURE;
    },);
  /**
   The status the linter ended with, which a reading of its answer needs beside it.
   */
  const {status} = outcome;
  /**
   Whether the linter answered: it did with 0 or 1, and with 2 only when its own output says a rule could not run.

   A linter that ends 2 and writes nothing on its standard output has answered nothing, which is a configuration it could
   not read: reading that as "no file is over the budget" would let the command release work on a tool that never ran.
   */
  const answered = (status === 0)
    || (status === 1)
    || ((status === 2) && (processingFailures.length > 0));
  /**
   The first bytes of what the linter wrote on standard error, which a refusal prints beside its status.
   */
  const refusedText = outcome.stderr
    .trim()
    .split('\n',)
    .at(0,)
    ?? '';
  /**
   What went wrong with the tool itself, or an empty string when it answered.
   */
  const toolFailure = (status === undefined) && (outcome.signal !== undefined)
    ? `${lintProgram} was ended by ${outcome.signal}`
    : !answered
      ? `${lintProgram} ended with status ${String(status,)} and no processing failure on its output, so it `
        + `answered nothing: ${refusedText === '' ? 'it wrote nothing on standard error' : refusedText.slice(
          0,
          REFUSAL_BYTES,
        )}`
      : read.refused !== ''
        ? `${lintProgram} wrote a line that is not a finding: ${read.refused}`
        : thisRuleFailed
          ? `${lintProgram} could not run ${MAX_LINES_RULE}, so the count is unknown`
          : readSources === 0
            ? 'no Rust source stands under the crate or a lifted package, so nothing was read'
            : '';
  /**
   What the line says about the linter's answer: its count of the files over the budget, or that its own failure leaves
   the count unknown, because a clause saying no file is over the budget would be a claim the tool never made.
   */
  const reason = toolFailure === ''
    ? overBudget.length === 0
      ? `${lintProgram} reports no file over the budget in ${readFolders}, and it exited ${String(status,)} with `
        + `${String(read.findings
          .length,)} ${read.findings
            .length
            === 1 ? 'finding' : 'findings'} of every rule`
      : `${String(overBudget.length,)} files are over the code-line budget, and the linter exited ${String(
        status,
      )} with ${String(processingFailures.length,)} ${
        processingFailures.length === 1 ? 'processing failure' : 'processing failures'
      }: ${
        firstFew(overBudget.map(function name(finding) {
          return finding.filename;
        },),)
      }`
    : `${lintProgram} could not answer this reading, so no count of the files over the code-line budget is `
      + `known in ${readFolders}`;
  return {
    number: 2,
    round: 'split-oversized-files',
    done: (toolFailure === '') && (overBudget.length === 0),
    read: {
      count: readSources,
      noun: 'source files',
    },
    reason,
    ...toolFailure === '' ? {} : { toolFailure, },
  };
}
