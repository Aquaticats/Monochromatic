/**
 Guards claims repository documents make about the current tree.

 Each case names the fault it guards against, so a document that drifts back to
 a retired figure, a moved name or a stale link fails its own check by name.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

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
async function repositoryText(repoRelativePath: string,): Promise<string> {
  return readFile(new URL(`../../../../${repoRelativePath}`, import.meta.url,), 'utf8',);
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

/**
 Lists every Markdown file under a repository folder.

 @param relativeFolder - folder path from the repository root

 @returns absolute paths of its Markdown files

 @example
 ```ts
 await markdownFilesUnder('doc/planning');
 ```
 */
async function markdownFilesUnder(relativeFolder: string,): Promise<string[]> {
  const root = new URL(`../../../../${relativeFolder}`, import.meta.url,).pathname;
  const entries = await readdir(root, { withFileTypes: true, },);
  const nested = await Promise.all(entries.map(async function oneEntry(entry,) {
    const absolute = join(root, entry.name,);
    if (entry.isDirectory())
      return markdownFilesUnder(`${relativeFolder}/${entry.name}`,);
    return entry.name.endsWith('.md',) ? [absolute,] : [];
  },),);
  return nested.flat().toSorted();
}

/**
 Resolves the repository root path the module-relative URL points at.

 @param entryPath - absolute path under the repository

 @returns path relative to the repository root

 @example
 ```ts
 relativePath('/repo/doc/planning/a.md');
 ```
 */
function relativePath(absolutePath: string,): string {
  return relative(new URL('../../../../', import.meta.url,).pathname, absolutePath,);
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
    it({
      name: 'doc/planning keeps retired owner links only in records that carry the move note',
      fn: async () => {
        const files = await markdownFilesUnder('doc/planning',);
        const violations = (await Promise.all(files.map(async function checkFile(file,) {
          const text = await readFile(file, 'utf8',);
          const noted = text.includes('Aquaticats/Monochromatic',)
            && text.includes('2026-10-15',);
          return (text.includes('Aquaticat/Monochromatic',) && (!noted)) ? relativePath(file,) : '';
        },),)).filter(function nonEmpty(path,) { return path !== ''; },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'the five ad-hoc troubleshooting topics record the sections they lack',
      fn: async () => {
        const topics = [
          'pi-provider-credential-loading',
          'oxlint-prefer-readonly-retained-closure',
          'showify-promise-inspection',
          'rust-hash-crate-build-and-test-quirks',
          'qt-qml-listview-fast-scroll-recycling',
        ];
        const required = ['Symptom', 'Root cause', 'Verification', 'Verified workarounds', 'What does not work', 'Upstream filing decision'];
        const violations = (await Promise.all(topics.map(async function checkTopic(topic,) {
          const text = await repositoryText(`doc/troubleshooting/${topic}.md`,);
          const missing = required.filter(function absent(section,) {
            return !text.includes(`## ${section}`,);
          },);
          if (missing.length === 0)
            return '';
          const firstHeading = text.indexOf('\n## ',);
          const opening = firstHeading === (-1) ? text : text.slice(0, firstHeading);
          const recorded = opening.includes('Recorded exemption',)
            && missing.every(function named(section,) { return opening.includes(section,); },);
          return recorded ? '' : topic;
        },),)).filter(function nonEmpty(topic,) { return topic !== ''; },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'the troubleshooting index lists the ripgrep quirk only under the record that documents it',
      fn: async () => {
        const readme = await repositoryText('doc/troubleshooting/README.md',);
        const bashSection = sectionUnder({ text: readme, heading: '### [Bash and CLI](bash.md)', },);
        expect(bashSection,).not.toContain('rg `--glob`',);
        const quickLinks = sectionUnder({ text: readme, heading: '## Quick Links', },);
        expect(quickLinks,).toContain('(rg.md',);
      },
    },),
  ],
},);
