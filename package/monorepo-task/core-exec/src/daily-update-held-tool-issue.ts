/**
 The issue that keeps the first night a tool was held, and what a later night says about it instead of opening another.

 The memory of a held tool lives in this repository's tracker, which is where the daily update already keeps a breakage
 it caused: a run searches the open reports for the phrase every one of them carries, finds the one whose hidden marker
 names the same tool, and comments on it instead of opening a second issue
 (`daily-update-issue-publish.ts`). No file the run writes holds a night, so a fresh clone, another checkout and the
 timer's own run all read the same memory.

 @module
 */

import { outcomeWords, } from './daily-update-check-outcome-words.ts';
import { oneIssuePerMarker, } from './daily-update-check-pending-issues.ts';
import { publishIssues, } from './daily-update-issue-publish.ts';
import { heldToolLine, } from './daily-update-held-tool-words.ts';
import {
  REPORT_LABEL,
  REPORT_SEARCH_PHRASE,
} from './daily-update-issue-text.ts';
import type {
  CheckEffects,
  PublishOutcome,
  RenderedIssue,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';
import type { HeldTool, } from './daily-update-update-report.ts';

//region The issue

/**
 The hidden line that names the held tool, which a later night searches the open reports for.

 Each field is followed by a space and the marker's end, so the marker of one tool is never found inside the marker of
 another whose id starts the same.

 @param id - the tool's id

 @returns the marker

 @example
 ```ts
 heldToolMarker({ id: 'node', },); // '<!-- toolchain-daily-update held=node -->'
 ```
 */
export function heldToolMarker({ id, }: { readonly id: string; },): string {
  return `<!-- toolchain-daily-update held=${id} -->`;
}

/**
 Writes the issue for a tool a night held.

 @param tool - the tool and the reason the command printed

 @param groupName - the group whose step held it

 @param commandLabel - the command that held it

 @param updateCommit - the commit the night's group made, empty when nothing landed

 @returns the title, body, comment and labels

 @example
 ```ts
 const issue = renderHeldToolIssue({ tool, groupName: 'repository toolchain', commandLabel: 'pants --no-pantsd run //:chromapm.update', updateCommit: 'abc123', },);
 ```
 */
export function renderHeldToolIssue({
  tool,
  groupName,
  commandLabel,
  updateCommit,
}: {
  readonly tool: HeldTool;
  readonly groupName: string;
  readonly commandLabel: string;
  readonly updateCommit: string;
},): RenderedIssue {
  /**
   The hidden line later runs search for.
   */
  const marker = heldToolMarker({ id: tool.id, },);
  /**
   What the night's commit is, written for a list line.
   */
  const landed = updateCommit === ''
    ? 'no commit: nothing this night moved'
    : `\`${updateCommit}\``;
  /**
   Whether the tool was held because its new version could not be installed rather than because its lookup failed.
   */
  const failedToInstall = tool.heldBy === 'install';
  /**
   Lines of the body.
   */
  const body = [
    failedToInstall
      ? `The daily toolchain update held the tool \`${tool.id}\` back on this night: installing its new version failed, `
        + "so the lock went back to the row it held before and every other tool's new version stayed."
      : `The daily toolchain update held the tool \`${tool.id}\` on this night: its lookup failed, so the lock kept the `
        + 'row it already held for it and every other tool went on',
    ...failedToInstall
      ? []
      : ['(`package/chromapm/cli/README.md`, section "A tool whose lookup fails is held").',],
    '',
    '## Why it is held',
    '',
    '```text',
    tool.reason,
    '```',
    '',
    '## What the lock keeps for it',
    '',
    failedToInstall
      ? `- The lock went back to the row it held before this night for \`${tool.id}\`, alone; every tool that `
        + 'installed keeps its new version.'
      : `- The lock keeps exactly the row it already held for \`${tool.id}\`, its declaration included.`,
    `- A tool the lock has no row for keeps none, and then the plan stays ahead of the lock until a night resolves it, `
      + `which \`chromapm install\` refuses and names \`chromapm update ${tool.id}\` for.`,
    failedToInstall
      ? '- Nothing is retried on this night: the next night resolves the tool from the plan again and tries its install '
        + 'again by itself, because a held row says nothing about what the next night should install.'
      : '- Nothing is retried on this night and no older version is looked for: the next night tries the same lookup again '
        + 'by itself, because a held row says nothing about what the next night should resolve.',
    '',
    '## The night it was held',
    '',
    `- The step: \`${commandLabel}\` of the daily update's group \`${groupName}\`.`,
    `- The night's commit: ${landed}.`,
    '',
    failedToInstall
      ? 'Close this issue when a night installs the tool and moves it.'
      : 'Close this issue when a night resolves the lookup and moves the tool.',
    '',
    `This is a ${REPORT_SEARCH_PHRASE}. The first night a tool is held opens it, and a later night adds a comment to it.`,
    '',
    marker,
  ].join('\n',);
  /**
   Text of the comment for a night that meets the same hold again.
   */
  const comment = [
    failedToInstall
      ? `\`${tool.id}\` is still held back by the daily update: installing its new version failed again, so the lock went `
        + "back to the row it holds for it and every other tool's new version stays."
      : `\`${tool.id}\` is still held by the daily update: its lookup failed again, so the lock kept the row it holds for `
        + 'it and every other tool went on.',
    '',
    '```text',
    tool.reason,
    '```',
    '',
    `- The step: \`${commandLabel}\` of the daily update's group \`${groupName}\`.`,
    `- The night's commit: ${landed}.`,
    '',
    failedToInstall
      ? "This is the first night's issue, so no second one was opened; close it when a night installs the tool."
      : "This is the first night's issue, so no second one was opened; close it when a night resolves the lookup.",
  ].join('\n',);
  return {
    marker,
    title: `toolchain update held ${tool.id}`,
    body,
    comment,
    labels: [REPORT_LABEL,],
  };
}

//endregion The issue

//region Publishing one night's holds

/**
 One tool a report held, with what the issue needs to say about it.
 */
type HeldInReport = {
  readonly tool: HeldTool;
  readonly groupName: string;
  readonly commandLabel: string;
  readonly updateCommit: string;
};

/**
 Every tool the night's reports held, one entry per id, in the order the groups and their commands named them.

 @param reports - what the groups did

 @returns one entry per held tool

 @example
 ```ts
 const held = heldInReports(reports,);
 ```
 */
function heldInReports(reports: readonly GroupReport[],): readonly HeldInReport[] {
  /**
   The first entry per id, so a tool held in two locks is one issue.
   */
  const byId = new Map<string, HeldInReport>();
  for (const report of reports) {
    for (const held of report.heldTools) {
      for (const tool of held.tools) {
        if (byId.has(tool.id,))
          continue;
        byId.set(
          tool.id,
          {
            tool,
            groupName: report.name,
            commandLabel: held.commandLabel,
            updateCommit: report.commit,
          },
        );
      }
    }
  }
  return [...byId.values(),];
}

/**
 Opens an issue for each tool this night held, or comments on the open issue that kept its first night, and tells the
 owner which tools were named for the first time.

 @param effects - the outside world of the update, for the journal

 @param checkEffects - the outside world of the checks, for `gh` and the issues an earlier run kept

 @param reports - what the groups did

 @param problems - where the owner's lines are collected

 @returns what became of each issue, in order; empty when no tool was held

 @example
 ```ts
 const outcomes = await reportHeldTools({ effects, checkEffects, reports, problems, },);
 ```
 */
export async function reportHeldTools({
  effects,
  checkEffects,
  reports,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
},): Promise<readonly PublishOutcome[]> {
  /**
   Every tool the night's reports held.
   */
  const held = heldInReports(reports,);
  if (held.length === 0)
    return [];
  effects.log(`reporting ${held.length} held tool(s) as issue(s)`,);
  /**
   The issue for each held tool.
   */
  const issues = held.map(function issueOf(entry,) {
    return renderHeldToolIssue({
      tool: entry.tool,
      groupName: entry.groupName,
      commandLabel: entry.commandLabel,
      updateCommit: entry.updateCommit,
    },);
  },);
  /**
   What came of publishing them.
   */
  const outcomes = await publishIssues({
    gh: checkEffects.gh,
    issues,
  },);
  /**
   Issues that could not be published, which wait for the next run exactly as a broken package's do.
   */
  const failed = outcomes.filter(function didFail(outcome,) {
    return outcome.action === 'failed';
  },);
  if (failed.length > 0) {
    await checkEffects.writePendingIssues(oneIssuePerMarker([
      ...await checkEffects.readPendingIssues(),
      ...failed.map(function issueOf(outcome,) {
        return outcome.issue;
      },),
    ],),);
  }
  for (const [index, outcome,] of outcomes.entries()) {
    effects.log(
      `held tool issue ${outcome.issue
        .title}: ${outcome.action}${
        outcome.issueNumber === undefined ? '' : ` #${outcome.issueNumber}`
      }${outcome.reason === '' ? '' : ` (${outcome.reason})`}`,
    );
    /**
     The entry this issue was rendered from, absent when the outcomes and the held tools came out of step.
     */
    const entry = held[index];
    /**
     The tool it names, absent for the same reason.
     */
    const tool = (entry === undefined) ? undefined : entry.tool;
    // The owner is told once: on the night the tool's first issue is opened, or the night its publication failed. A second
    // night that meets the same hold comments on that issue and leaves the journal to carry the night, because the tool
    // was already named and a hold that lasts a week would otherwise stand on the desktop every morning.
    if ((outcome.action !== 'commented') && (tool !== undefined)) {
      /**
       The issue's title and what became of it.
       */
      const became = outcomeWords(outcome,);
      problems.push(
        `${outcome.issue
          .title}: ${became}`,
        heldToolLine(tool,),
      );
    }
  }
  return outcomes;
}

//endregion Publishing one night's holds
