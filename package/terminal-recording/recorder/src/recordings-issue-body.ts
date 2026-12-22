/**
 Rendering the weekly recording report body.

 The issue body treats recording text as data: each block is fenced with a
 delimiter longer than any backtick run it holds, mention markers are defanged,
 and long text is cut to a stated length.
 */

import type {
  RecordingReplayResult,
  ReplayReport,
} from './recordings-replay.ts';

/**
 Title of the one weekly recordings issue.
 */
export const README_RECORDINGS_ISSUE_TITLE =
  'Outdated README terminal recordings';

/**
 Hidden marker identifying the issue this check owns.
 */
export const README_RECORDINGS_ISSUE_MARKER =
  '<!-- readme-recordings-weekly-check -->';

/**
 Characters of recording text shown in one issue block.

 One recorded row of a 110-column terminal with its backtick and escape text
 stays readable, while many findings still keep the issue under GitHub's body
 limit. Longer text is cut and the issue states this length.
 */
export const README_RECORDING_ISSUE_TEXT_LIMIT = 500;

/**
 Length of a standard Markdown code fence.
 */
const MINIMUM_FENCE_LENGTH = 3;

/**
 Replacements that keep hostile text from starting a new line or mentioning
 someone inside the rendered issue.
 */
const ISSUE_DATA_REPLACEMENTS: readonly (readonly [
  string,
  string
])[] = [
  [
    '\r',
    String.raw`\r`,
  ],
  [
    '\u2028',
    String.raw`\u2028`,
  ],
  [
    '\u2029',
    String.raw`\u2029`,
  ],
  [
    '@',
    '@\u200B',
  ],
];

/**
 Cuts text to the stated issue length without splitting a surrogate pair.

 @param text - raw text from a recording

 @returns cut text and whether anything was removed
 */
function cutIssueText(text: string,): {
  readonly text: string;
  readonly truncated: boolean;
} {
  /**
   Code points of the raw text.
   */
  const codePoints = Array.from(text,);
  if (codePoints.length <= README_RECORDING_ISSUE_TEXT_LIMIT)
    return {
      text,
      truncated: false,
    };
  return {
    text: codePoints
      .slice(
      0,
      README_RECORDING_ISSUE_TEXT_LIMIT,
      )
      .join('',),
    truncated: true,
  };
}

/**
 Makes hostile recording text safe inside a fenced issue block.

 Backticks stay textual because the fence is lengthened to outrun them, while
 line separators that Markdown could treat as a new line are escaped and every
 `@` gets a zero-width separator so no mention can notify a person.

 @param text - raw text from a recording

 @returns safe display text and whether it was cut
 */
function issueDataText(text: string,): {
  readonly text: string;
  readonly truncated: boolean;
} {
  /**
   Text cut to the stated limit.
   */
  const cut = cutIssueText(text,);
  /**
   Text with line separators and mention markers neutralized.
   */
  const safe = ISSUE_DATA_REPLACEMENTS.reduce(
    function replace(
      current,
      [from, to,],
    ): string {
      return current.replaceAll(
        from,
        to,
      );
    },
    cut.text,
  );
  return {
    text: safe,
    truncated: cut.truncated,
  };
}

/**
 Length of the longest backtick run in text.

 @param text - already neutralized display text

 @returns longest run length
 */
function longestBacktickRun(text: string,): number {
  /**
   Longest and current run lengths after walking the text once.
   */
  const counts = Array.from(text,)
    .reduce(
    function step(
      state,
      character,
    ): {
      readonly longest: number;
      readonly current: number;
    } {
      if (character === '`') {
          /**
           Run length continuing through this character.
           */
        const current = state.current + 1;
        return {
          longest: Math.max(
            state.longest,
            current,
          ),
          current,
        };
      }
      return {
        longest: state.longest,
        current: 0,
      };
    },
    {
      longest: 0,
      current: 0,
    },
    );
  return counts.longest;
}

/**
 Renders one fenced block of recording text as data.

 @param raw - raw text from a recording or error

 @param heading - label above the block

 @returns fenced Markdown block naming whether text was cut
 */
function fencedIssueBlock({
  raw,
  heading,
}: {
  readonly raw: string;
  readonly heading: string;
},): string {
  /**
   Safe display text and its truncation state.
   */
  const data = issueDataText(raw,);
  /**
   Backtick fence longer than any run in the content.
   */
  const fence = '`'.repeat(Math.max(
    MINIMUM_FENCE_LENGTH,
    longestBacktickRun(data.text,) + 1,
  ),);
  /**
   Note appended to the heading when text was cut.
   */
  const note = data.truncated
    ? ` (cut to ${String(README_RECORDING_ISSUE_TEXT_LIMIT,)} characters)`
    : '';
  return [
    `${heading}${note}:`,
    '',
    `${fence}text`,
    data.text,
    fence,
  ].join('\n',);
}

/**
 Whether a result is an outdated recording.

 @param result - replay result

 @returns whether the recording changed
 */
function isChanged(
  result: RecordingReplayResult,
): result is Extract<RecordingReplayResult, { readonly kind: 'changed' }> {
  return result.kind === 'changed';
}

/**
 Whether a result is a recording whose container lacks a requirement.

 @param result - replay result

 @returns whether the container lacked a requirement
 */
function isMissingRequirement(
  result: RecordingReplayResult,
): result is Extract<RecordingReplayResult, { readonly kind: 'missing-requirement' }> {
  return result.kind === 'missing-requirement';
}

/**
 Whether a result is a recording that could not be replayed.

 @param result - replay result

 @returns whether the replay failed
 */
function isUnreplayable(
  result: RecordingReplayResult,
): result is Extract<RecordingReplayResult, { readonly kind: 'unreplayable' }> {
  return result.kind === 'unreplayable';
}

/**
 Renders the changed recording section.

 @param results - outdated recording results

 @returns Markdown lines for the outdated section
 */
function changedSection(
  results: readonly Extract<RecordingReplayResult, { readonly kind: 'changed' }>[],
): readonly string[] {
  /**
   Lines collected for this section.
   */
  const lines: string[] = [
    '## Outdated recordings',
    '',
  ];
  for (const result of results) {
    /**
     First differing line of this recording.
     */
    const { difference, } = result;
    lines.push(
      `### \`${result.packagePath}\`: \`${result.castPath}\``,
      '',
      `Package: \`${result.packagePath}\`. Scenario: \`${result.scenarioPath}\`.`,
      '',
      `First difference: ${difference.region} line ${String(difference.line,)}.`,
      '',
      fencedIssueBlock({
        raw: difference.left,
        heading: 'Committed recording line',
      },),
      '',
      fencedIssueBlock({
        raw: difference.right,
        heading: 'Replayed recording line',
      },),
      '',
    );
  }
  return lines;
}

/**
 Renders the missing-requirement recording section.

 @param results - missing-requirement recording results

 @returns Markdown lines for the missing-requirement section
 */
function missingRequirementSection(
  results: readonly Extract<RecordingReplayResult, { readonly kind: 'missing-requirement' }>[],
): readonly string[] {
  /**
   Lines collected for this section.
   */
  const lines: string[] = [
    '## Recordings whose container lacks a requirement',
    '',
    'These recordings were not compared because the container lacks a facility their scenario asks for.',
    '',
  ];
  for (const result of results) {
    lines.push(
      `### \`${result.packagePath}\`: \`${result.castPath}\``,
      '',
      `Package: \`${result.packagePath}\`. Scenario: \`${result.scenarioPath}\`.`,
      '',
      `Missing ${result.requirementKind}: \`${result.requirementName}\`.`,
      '',
      fencedIssueBlock({
        raw: result.reason,
        heading: 'Reason',
      },),
      '',
    );
  }
  return lines;
}

/**
 Renders the unreplayable recording section.

 @param results - unreplayable recording results

 @returns Markdown lines for the unreplayable section
 */
function unreplayableSection(
  results: readonly Extract<RecordingReplayResult, { readonly kind: 'unreplayable' }>[],
): readonly string[] {
  /**
   Lines collected for this section.
   */
  const lines: string[] = [
    '## Recordings that could not be replayed',
    '',
    'These recordings are reported separately and are not counted as unchanged.',
    '',
  ];
  for (const result of results) {
    lines.push(
      `### \`${result.packagePath}\`: \`${result.castPath}\``,
      '',
      `Package: \`${result.packagePath}\`. Scenario: \`${result.scenarioPath}\`.`,
      '',
      fencedIssueBlock({
        raw: result.reason,
        heading: 'Reason',
      },),
      '',
    );
  }
  return lines;
}

/**
 Renders the full issue body for one replay report.

 @param report - weekly recording check report

 @returns Markdown body with the issue marker, outdated recordings and
   recordings that could not be replayed

 @example
 ```ts
 const body = renderRecordingsIssueBody(report);
 ```
 */
export function renderRecordingsIssueBody(report: ReplayReport,): string {
  /**
   Outdated changed recordings in report order.
   */
  const changed = report.results
    .filter(isChanged,);
  /**
   Recordings whose container lacked a requirement in report order.
   */
  const missingRequirement = report.results
    .filter(isMissingRequirement,);
  /**
   Recordings whose replay failed in report order.
   */
  const unreplayable = report.results
    .filter(isUnreplayable,);
  /**
   Lines of the rendered issue body.
   */
  const lines: string[] = [
    README_RECORDINGS_ISSUE_MARKER,
    '',
    'The weekly check replayed every committed README recording from the current source and compared each replay with its committed `.cast` file.',
    '',
    `Recording text is shown as data, cut to ${String(README_RECORDING_ISSUE_TEXT_LIMIT,)} characters per block, with mentions defanged.`,
    '',
  ];
  if ((changed.length === 0)
    && (missingRequirement.length === 0)
    && (unreplayable.length === 0)) {
    lines.push('All committed README recordings match the current source.',);
    return lines.join('\n',);
  }
  if (changed.length > 0)
    lines.push(...changedSection(changed,),);
  if (missingRequirement.length > 0)
    lines.push(...missingRequirementSection(missingRequirement,),);
  if (unreplayable.length > 0)
    lines.push(...unreplayableSection(unreplayable,),);
  return lines.join('\n',);
}
