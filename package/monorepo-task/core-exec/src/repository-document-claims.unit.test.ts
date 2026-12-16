/**
 Guards claims repository documents make about the current tree.

 Each case names the fault it guards against, so a document that drifts back to
 a retired figure, a moved name or a stale link fails its own check by name.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Reading repository documents

/**
 Reads one repository file by its repo-relative path.

 @param relativePath - path from the repository root

 @returns whole file text

 @example
 ```ts
 await repositoryText('doc/todo/README.md');
 ```
 */
async function repositoryText(relativePath: string,): Promise<string> {
  return readFile(new URL(`../../../../${relativePath}`, import.meta.url,), 'utf8',);
}

/**
 Counts the leading Markdown heading markers of one line.

 @param line - line to inspect

 @returns marker count, or zero for a non-heading line

 @example
 ```ts
 headingLevel('## Current Sprint Focus');
 ```
 */
function headingLevel(line: string,): number {
  const nonHash = line.split('',).findIndex(function notHash(character,) {
    return character !== '#';
  },);
  const count = nonHash === (-1) ? line.length : nonHash;
  return line[count] === ' ' ? count : 0;
}

/**
 Reads the section that starts at one heading and ends at the next heading of
 the same or a higher level.

 @param text - whole Markdown document

 @param heading - exact heading line to start at

 @returns heading and its body, or empty string when the heading is absent

 @example
 ```ts
 sectionUnder('## Current Sprint Focus', readme);
 ```
 */
function sectionUnder({ text, heading, }: { readonly text: string; readonly heading: string; },): string {
  const lines = text.split('\n',);
  const start = lines.indexOf(heading,);
  if (start === (-1))
    return '';
  const level = headingLevel(heading,);
  const rest = lines.slice(start + 1,);
  const end = rest.findIndex(function headingAtSameOrHigher(line,) {
    const lineLevel = headingLevel(line,);
    return (lineLevel > 0) && (lineLevel <= level);
  },);
  return [heading, ...(end === (-1) ? rest : rest.slice(0, end,)),].join('\n',);
}

//endregion Reading repository documents

await describe({
  name: '',
  children: [
    it({
      name: 'the todo index dates no active sprint to a month whose work already landed',
      fn: async () => {
        const readme = await repositoryText('doc/todo/README.md',);
        const sprint = sectionUnder({ text: readme, heading: '## Current Sprint Focus', },);
        expect(sprint,).not.toContain('March 2026',);
        expect(sprint,).toContain('### Active development',);
        expect(sprint,).not.toContain('remaining work is concurrency',);
        expect(sprint,).toContain('closed',);
      },
    },),
    it({
      name: 'the true-peak plan calls only policy.rs figures shipped and labels the legacy figures',
      fn: async () => {
        const plan = await repositoryText('doc/planning/music-player-shared-truepeak-core.md',);
        const stageTwo = sectionUnder({
          text: plan,
          heading: '### Stage two evidence and the feasible no-classifier finding',
        },);
        expect(stageTwo,).not.toContain('The shipped margin is `0.8 dB`',);
        expect(stageTwo,).not.toContain('one-fifth proportional coverage',);
        expect(plan,).toContain('PASS1_COVERAGE_FRACTION',);
        expect(plan,).toContain('BONES_EVEN_COVERAGE_FRACTION',);
        expect(plan,).toContain('LEGACY_COVERAGE_FRACTION',);
        expect(plan,).toContain('LEGACY_PROBE_MARGIN_DB',);
        expect(plan,).toContain('report_proportional.rs',);
      },
    },),
    it({
      name: 'the goal stop-hook plan names the shipped model-review exports and their orchestration owner',
      fn: async () => {
        const plan = await repositoryText('doc/planning/pi-goal-stop-hook.md',);
        const section = sectionUnder({
          text: plan,
          heading: '## Shared model-review module',
        },);
        expect(section,).toContain('runStructuredToolRequest',);
        expect(section,).toContain('runStructuredJsonRetries',);
        expect(section,).toContain('structuredReviewSignal',);
        expect(section,).toContain('extractStructuredJson',);
        expect(section,).toContain('package/pi-plugin/goal/src/review-runner.ts',);
        expect(section,).toContain('runGoalReviewerAttempt',);
        expect(section,).toContain('runGoalReviewerPool',);
        const readme = await repositoryText('package/pi-shared/model-review/README.md',);
        expect(readme,).not.toContain('runStructuredReviewAttempt',);
        expect(readme,).not.toContain('runReviewWithFallback',);
        expect(readme,).not.toContain('StructuredReviewContract',);
      },
    },),
  ],
},);
