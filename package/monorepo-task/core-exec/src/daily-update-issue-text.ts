/**
 The text of the issue the daily update opens for a package that turned red on GitHub after its commits, and of the
 comment that stands in for it.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  GITHUB_CHECK_IDS,
  PUSH_CHECKS_WORKFLOW,
} from './daily-update-github-checks.ts';
import type {
  GithubCheckId,
  LockMove,
  MoveSource,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type { LandedCommit, } from './daily-update-run-types.ts';

/**
 Lines of moved versions an issue lists.
 Measured on the first daily update (commit `d61dc1934a`): across 28 `Cargo.lock` files the median package had 52 moved
 crates and the largest three 206, 124 and 104. A hundred lines of about seventy characters stay far below the 65,536
 characters GitHub accepts, and the entries the first error names come first, so the cap cuts the unrelated ones.
 */
export const MAXIMUM_MOVE_LINES = 100;

/**
 Commits an issue names among those the update did not make.

 The result an issue is written from is read a day after the update, and `main` took 2,922 commits in the day before
 2026-12-25: all of them would pass the 65,536 characters GitHub accepts several times over.
 */
export const LISTED_LANDED_COMMITS = 20;

/**
 The shortest fence a Markdown code block takes.
 */
const SHORTEST_FENCE = '```';

/**
 The label every issue carries: nobody has evaluated an automatic report yet (`doc/agent/triage-labels.md`).
 */
export const REPORT_LABEL = 'needs-triage';

/**
 Words that appear in every report body, which is what a later run searches for before it compares markers.
 */
export const REPORT_SEARCH_PHRASE = 'toolchain daily update report';

/**
 One moved version with the lock it moved in and whether the first error names it.
 */
type MoveEntry = {
  /**
   Lock the version moved in.
   */
  readonly source: string;
  /**
   The move.
   */
  readonly move: LockMove;
  /**
   Whether the first error names the crate or package.
   */
  readonly named: boolean;
};

/**
 Builds the hidden line that names a package, a check and a cause.
 Each field is followed by a fixed word, so the marker of one package is never found inside the marker of another
 whose path starts the same.

 @param package - package directory

 @param task - check task

 @param cause - what names the cause

 @returns the marker

 @example
 ```ts
 issueMarker({ package: 'package/a/b', task: 'rust-lint', cause: 'red-on-github', },);
 ```
 */
export function issueMarker({
  package: packageDirectory,
  task,
  cause,
}: {
  readonly package: string;
  readonly task: string;
  readonly cause: string;
},): string {
  return `<!-- toolchain-daily-update package=${packageDirectory} task=${task} cause=${cause} -->`;
}

/**
 What the hidden marker of a report issue names.
 */
export type ReportMarker = {
  /**
   Repository-relative package folder.
   */
  readonly package: string;
  /**
   The check the report is for.
   */
  readonly check: GithubCheckId;
};

/**
 The start of the marker of a report issue the update opened for a red package.
 */
const REPORT_MARKER_START = '<!-- toolchain-daily-update package=';

/**
 The separator between the package and the check in a report marker.
 */
const MARKER_TASK_SEPARATOR = ' task=';

/**
 The separator before the cause in a report marker.
 */
const MARKER_CAUSE_SEPARATOR = ' cause=';

/**
 The only cause a report marker of a red package carries.
 */
const REPORT_MARKER_CAUSE = 'red-on-github';

/**
 The code point of a space, the highest character a marker field may not hold, control characters lying below it.
 */
const SPACE_CODE_POINT = 32;

/**
 Whether text holds a space or control character, which a marker field cannot.

 @param text - the field text

 @returns whether it has one

 @example
 ```ts
 hasWhitespace('package/a/b'); // false
 hasWhitespace('a b'); // true
 ```
 */
function hasWhitespace(text: string,): boolean {
  for (let at = 0; at < text.length; at += 1) {
    if (text.charCodeAt(at,) <= SPACE_CODE_POINT)
      return true;
  }
  return false;
}

/**
 Whether text is one of the check ids the update reads.

 @param text - the text to check

 @returns whether it is a check id

 @example
 ```ts
 isGithubCheckId('rust-lint'); // true
 ```
 */
function isGithubCheckId(text: string,): text is GithubCheckId {
  return GITHUB_CHECK_IDS.some(function isSame(id: GithubCheckId,): boolean {
    return id === text;
  },);
}

/**
 Reads the update's report marker out of an issue body.

 @param body - the issue body

 @returns the package and check the marker names, absent when no report marker is there or its check is not one the update reads

 @example
 ```ts
 reportMarkerOf('body\n<!-- toolchain-daily-update package=package/a/b task=rust-lint cause=red-on-github -->');
 ```
 */
export function reportMarkerOf(body: string,): Absence<ReportMarker> {
  /**
   Where the report marker begins.
   */
  const start = body.indexOf(REPORT_MARKER_START,);
  if (start === (-1))
    return NOTHING_FOUND;
  /**
   Where that marker ends, when it does.
   */
  const end = body.indexOf(
    ' -->',
    start + REPORT_MARKER_START.length,
  );
  if (end === (-1))
    return NOTHING_FOUND;
  /**
   The marker's fields after its fixed start.
   */
  const fields = body.slice(
    start + REPORT_MARKER_START.length,
    end,
  );
  /**
   Where the package ends and the check begins.
   */
  const taskAt = fields.indexOf(MARKER_TASK_SEPARATOR,);
  if (taskAt <= 0)
    return NOTHING_FOUND;
  /**
   The package folder the marker names.
   */
  const packageDirectory = fields.slice(
    0,
    taskAt,
  );
  /**
   The rest after the task separator.
   */
  const afterTask = fields.slice(taskAt + MARKER_TASK_SEPARATOR.length,);
  /**
   Where the check ends and the cause begins.
   */
  const causeAt = afterTask.indexOf(MARKER_CAUSE_SEPARATOR,);
  if (causeAt <= 0)
    return NOTHING_FOUND;
  /**
   The check and the cause the marker names.
   */
  const check = afterTask.slice(
    0,
    causeAt,
  );
  /**
   The cause after its separator.
   */
  const cause = afterTask.slice(causeAt + MARKER_CAUSE_SEPARATOR.length,);
  if ((cause !== REPORT_MARKER_CAUSE)
    || hasWhitespace(packageDirectory,)
    || hasWhitespace(check,)
    || (!isGithubCheckId(check,)))
    return NOTHING_FOUND;
  return present({
    package: packageDirectory,
    check,
  },);
}

/**
 Writes one moved version as a list line.

 @param entry - the move and whether the first error names it

 @returns the list line

 @example
 ```ts
 moveLine({ source: 'a', move: { name: 'zbus', from: '5', to: '6', }, named: false, },); // '- `zbus` 5 to 6'
 ```
 */
export function moveLine(entry: MoveEntry,): string {
  /**
   What happened to the version.
   */
  const what = entry.move
    .from
    === ''
    ? `added at ${entry.move
      .to}`
    : entry.move
      .to
      === ''
      ? `removed (was ${entry.move
        .from})`
      : `${entry.move
        .from} to ${entry.move
          .to}`;
  return `- \`${entry.move
    .name}\` ${what}${entry.named ? ' (named in the first error)' : ''}`;
}

/**
 Lists every move with its lock and whether the error names it, the named ones first.

 @param moves - moves per lock

 @param errorText - the first error's excerpt

 @returns the entries, named first and otherwise in the order given

 @example
 ```ts
 entriesOf({ moves: [], errorText: '', },); // []
 ```
 */
export function entriesOf({
  moves,
  errorText,
}: {
  readonly moves: readonly MoveSource[];
  readonly errorText: string;
},): readonly MoveEntry[] {
  return moves
    .flatMap(function flatten({
      source,
      moves: inSource,
    },): readonly MoveEntry[] {
      return inSource.map(function withSource(move,): MoveEntry {
        return {
          source,
          move,
          named: errorText.includes(`\`${move.name}\``,) || errorText.includes(`${move.name}::`,),
        };
      },);
    },)
    .toSorted(function namedFirst(
      left,
      right,
    ) {
      return Number(right.named,) - Number(left.named,);
    },);
}

/**
 Writes the section of the body that lists what moved.

 @param moves - moves per lock

 @param errorText - the first error's excerpt, which decides which moves are listed first

 @returns the section's lines

 @example
 ```ts
 movesSection({ moves: [], errorText: '', },); // says that no lock moved
 ```
 */
export function movesSection({
  moves,
  errorText,
}: {
  readonly moves: readonly MoveSource[];
  readonly errorText: string;
},): readonly string[] {
  /**
   Every move, the named ones first.
   */
  const entries = entriesOf({
    moves,
    errorText,
  },);
  if (entries.length === 0) {
    return [
      'No lock of this package moved in the update, so the cause is outside the package\'s locked versions:',
      'a tool or compiler change, or another commit in the same window.',
    ];
  }
  /**
   The moves that fit the cap.
   */
  const shown = entries.slice(
    0,
    MAXIMUM_MOVE_LINES,
  );
  /**
   One block of lines per lock that has a shown move, then the note about moves left out.
   */
  const blocks: (readonly string[])[] = moves.flatMap(function blockOf({ source, },) {
    /**
     Shown moves of this lock.
     */
    const inSource = shown.filter(function isOfSource(entry,) {
      return entry.source === source;
    },);
    return inSource.length === 0 ? [] : [[
      `### ${source}`,
      '',
      ...inSource.map(moveLine,),
    ],];
  },);
  if (entries.length > shown.length) {
    blocks.push([
      `and ${entries.length - shown.length} more moves in the locks; \`git diff\` between the commits lists them.`,
    ],);
  }
  // A blank line separates one block from the next, and none ends the section.
  return blocks.flatMap(function separated(
    block,
    position,
  ) {
    return position === 0 ? block : [
      '',
      ...block,
    ];
  },);
}

/**
 Writes a list of commits as code spans with their subjects, for a report line.

 @param commits - commits that landed during the run

 @returns the list text

 @example
 ```ts
 landedCommitsText([{ commit: 'abc', subject: 'a change', },],); // '`abc` a change'
 ```
 */
export function landedCommitsText(commits: readonly LandedCommit[],): string {
  return commits.map(function one(commit,) {
    return `\`${commit.commit}\` ${commit.subject}`;
  },)
    .join('; ',);
}

/**
 How many backticks a line begins with.

 @param line - the line

 @returns the count

 @example
 ```ts
 leadingBackticks('``code',); // 2
 ```
 */
function leadingBackticks(line: string,): number {
  /**
   How many backticks have been passed.
   */
  let count = 0;
  while (line.charAt(count,) === '`')
    count += 1;
  return count;
}

/**
 A code fence no line of a text can close: longer than every run of backticks that begins a line of it.

 @param text - the text that goes inside

 @returns the fence

 @example
 ```ts
 fenceAround('plain',); // '```'
 ```
 */
export function fenceAround(text: string,): string {
  return text.split('\n',)
    .reduce(
    function longer(
      fence: string,
      line: string,
    ): string {
      /**
       How many backticks begin the line past its indentation.
       */
      const run = leadingBackticks(line.trimStart(),);
      return run < fence.length ? fence : '`'.repeat(run + 1,);
    },
    SHORTEST_FENCE,
    );
}

/**
 The commands that run one check again for one package on GitHub, so nothing is built here.

 @param check - the check

 @param package - the package folder

 @returns the command line

 @example
 ```ts
 rerunCommand({ check: 'package-tests', package: 'package/a/b', },);
 ```
 */
export function rerunCommand({
  check,
  package: packageDirectory,
}: {
  readonly check: GithubCheckId;
  readonly package: string;
},): string {
  // The workflow takes a package list for every check the update reads except the Rust lint.
  /**
   The package input, empty for the check that takes none.
   */
  const packages = check === 'rust-lint' ? '' : ` --field packages=${packageDirectory}`;
  return `gh workflow run ${PUSH_CHECKS_WORKFLOW} --ref main --field checks=${check}${packages}`;
}

/**
 Writes the issue for a package that turned red after the update's commits.

 @param check - the check that fails

 @param package - the package folder

 @param passedCommit - the commit of the push before the update that the check passed the package at

 @param resultCommit - the commit of the push that found it red

 @param logLines - the lines of the job's log that name the failure

 @param updateCommits - commits the update made

 @param moves - what moved, per lock

 @param otherCommits - commits between the two pushes that the update did not make

 @param historyUnavailable - prevents missing history from implying a verified absence of other changes

 @returns the title, body, comment and labels

 @example
 ```ts
 const issue = renderIssue({ check: 'rust-lint', package: 'package/a/b', passedCommit: 'c', resultCommit: 'd', logLines: [], updateCommits: ['d',], moves: [], },);
 ```
 */
export function renderIssue({
  check,
  package: packageDirectory,
  passedCommit,
  resultCommit,
  logLines,
  updateCommits,
  moves,
  otherCommits = [],
  historyUnavailable = false,
}: {
  readonly check: GithubCheckId;
  readonly package: string;
  readonly passedCommit: string;
  readonly resultCommit: string;
  readonly logLines: readonly string[];
  readonly updateCommits: readonly string[];
  readonly moves: readonly MoveSource[];
  readonly otherCommits?: readonly LandedCommit[];
  readonly historyUnavailable?: boolean;
},): RenderedIssue {
  /**
   The hidden line later runs search for.
   */
  const marker = issueMarker({
    package: packageDirectory,
    task: check,
    cause: 'red-on-github',
  },);
  /**
   Commits of the update, written for a list line.
   */
  const commits = updateCommits.map(function quoted(commit,) {
    return `\`${commit}\``;
  },)
    .join(', ',);
  /**
   How many of the other commits are not named.
   */
  const unnamed = otherCommits.length - LISTED_LANDED_COMMITS;
  /**
   Line naming other commits, so the package is not blamed on the update alone.
   */
  const landedLines = otherCommits.length === 0 ? [] : [
    `- Other commits between the two, not made by the update: ${landedCommitsText(otherCommits.slice(
      0,
      LISTED_LANDED_COMMITS,
    ),)}${unnamed > 0 ? `; and ${unnamed} older ones, which \`git log ${passedCommit}..${resultCommit}\` lists` : ''}.`,
  ];
  /**
   The log's lines, or that none names the failure.
   */
  const excerpt = logLines.length === 0 ? 'No line of the job log names this package.' : logLines.join('\n',);
  /**
   The fence around those lines.
   */
  const fence = fenceAround(excerpt,);
  /**
   How to run the check again.
   */
  const rerun = rerunCommand({
    check,
    package: packageDirectory,
  },);
  /**
   Lines of the body.
   */
  const body = [
    `The GitHub check \`${check}\` of \`${packageDirectory}\` turned red after the daily toolchain and dependency update.`,
    'The update is kept, and this issue is the fix-forward report',
    '(`doc/planning/toolchain-always-latest.md`, section "Checking every package after the update").',
    '',
    '## Update',
    '',
    `- Update commits: ${commits}.`,
    `- The check passed the package at \`${passedCommit}\`, pushed before them, and found it red at \`${resultCommit}\`.`,
    ...landedLines,
    ...(historyUnavailable ? ['- The daily update could not check for other commits.',] : []),
    '',
    '## What moved',
    '',
    ...movesSection({
      moves,
      errorText: excerpt,
    },),
    '',
    '## What the job said',
    '',
    `${fence}text`,
    excerpt,
    fence,
    '',
    '## Run the check again on GitHub',
    '',
    '```sh',
    rerun,
    '```',
    '',
    `This is a ${REPORT_SEARCH_PHRASE}.`,
    'A check that was already red before the update is never reported, and a package that stays red adds no comment.',
    '',
    marker,
  ].join('\n',);
  /**
   Text of the comment for an open issue with the same marker.
   */
  const comment = [
    `The same GitHub check (\`${check}\`) turned red again after a daily update.`,
    '',
    `- Update commits: ${commits}.`,
    `- The check passed the package at \`${passedCommit}\` and found it red at \`${resultCommit}\`.`,
    ...landedLines,
    '',
    `${fence}text`,
    excerpt,
    fence,
    '',
    `Run it again: \`${rerun}\``,
  ].join('\n',);
  return {
    marker,
    title: `${packageDirectory}: the GitHub check ${check} fails after the daily update`,
    body,
    comment,
    labels: [REPORT_LABEL,],
  };
}
