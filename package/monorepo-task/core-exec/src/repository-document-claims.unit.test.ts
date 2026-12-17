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


//region Relative-position pointers

/**
 Strips surrounding punctuation from one lowercase prose word.

 @param word - raw word from a split line

 @returns lowercase word without leading or trailing punctuation

 @example
 ```ts
 cleanProseWord('(above,');
 ```
 */
function cleanProseWord(word: string,) {
  const trimChars = '.,;:!?()[]';
  const lower = word.toLowerCase();
  return (function trimEnds() {
    let start = 0;
    let end = lower.length;
    while ((start < end) && trimChars.includes(lower[start] ?? '')) start += 1;
    while ((end > start) && trimChars.includes(lower[end - 1] ?? '')) end -= 1;
    return lower.slice(start, end,);
  })();
}

/**
 Says whether a prose line points at another place by relative position.

 @param line - one Markdown line outside code fences

 @returns true when the line uses an above/below style positional pointer

 @example
 ```ts
 lineHoldsRelativePointer('the harness above');
 ```
 */
function lineHoldsRelativePointer(line: string,): boolean {
  const words = line.toLowerCase().split(' ',).map(function clean(word,) {
    return cleanProseWord(word,);
  },);
  const pointerVerbs = new Set([
    'see', 'listed', 'described', 'quoted', 'recorded', 'stated', 'mentioned',
    'decision', 'section', 'paragraph', 'option', 'fallback',
  ]);
  const nounPointers = new Set([
    'line', 'entry', 'paragraph', 'section', 'table', 'matrix', 'list',
    'change', 'draft', 'mechanism', 'option', 'fallback',
  ]);
  for (let index = 0; index < words.length; index += 1) {
    const word = words[index];
    const next = words[index + 1];
    const before = words[index - 1] ?? '';
    const beforeBefore = words[index - 2] ?? '';
    const isAboveOrBelow = ((word === 'above') || (word === 'below'));
    if (isAboveOrBelow && pointerVerbs.has(before))
      return true;
    if (isAboveOrBelow && nounPointers.has(before) && (beforeBefore === 'the'))
      return true;
    if ((word === 'out') && (before === 'written') && ((next === 'above') || (next === 'below')))
      return true;
    if (((word === 'previous') || (word === 'next')) && (next === 'section'))
      return true;
    if (((word === 'earlier') || (word === 'later')) && (next === 'in') && (words[index + 2] === 'this')) {
      const target = words[index + 3] ?? '';
      if (((target === 'section') || (target === 'document')) || (target === 'file'))
        return true;
    }
  }
  return false;
}

//endregion


/**
 Says whether one troubleshooting prose line points by document-relative position.

 @param line - one Markdown line outside code fences

 @returns true when the line uses an above/below style positional pointer

 @example
 ```ts
 lineHoldsTroubleshootingPointer('quoted above.');
 ```
 */
function lineHoldsTroubleshootingPointer(line: string,): boolean {
  const words = line.toLowerCase().split(' ',).map(function clean(word,) {
    return cleanProseWord(word,);
  },);
  const directVerbs = new Set([
    'see', 'seen', 'listed', 'described', 'quoted', 'recorded', 'stated',
    'mentioned', 'verified', 'shown', 'named',
  ]);
  const pointNouns = new Set([
    'line', 'entry', 'paragraph', 'section', 'table', 'matrix', 'list',
    'change', 'draft', 'mechanism', 'option', 'fallback', 'command', 'harness',
    'error', 'rule',
  ]);
  const determinants = new Set([
    'the', 'this', 'that', 'these', 'those', 'each', 'every', 'a', 'an',
  ]);
  for (let index = 0; index < words.length; index += 1) {
    const word = words[index];
    const next = words[index + 1] ?? '';
    if ((word === 'above') || (word === 'below')) {
      const before = words[index - 1] ?? '';
      if (directVerbs.has(before))
        return true;
      if ((before === 'out') && (words[index - 2] === 'written'))
        return true;
      if ((words[index - 2] === 'build') && ('0123456789'.includes(before.slice(0, 1))))
        return true;
      for (let back = 1; back <= 1; back += 1) {
        const candidate = words[index - back] ?? '';
        if (!pointNouns.has(candidate))
          continue;
        for (let detBack = 1; detBack <= 2; detBack += 1) {
          if (determinants.has(words[index - back - detBack] ?? ''))
            return true;
        }
      }
    }
    if (((word === 'previous') || (word === 'next')) && (next === 'section'))
      return true;
    if (((word === 'earlier') || (word === 'later')) && (next === 'in') && (words[index + 2] === 'this')) {
      const target = words[index + 3] ?? '';
      if (((target === 'section') || (target === 'document')) || (target === 'file'))
        return true;
    }
  }
  return false;
}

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
 Reads one Markdown document as lines with fenced blocks blanked while line
 numbers stay in place.

 @param text - whole Markdown document

 @returns lines outside fences, with fenced lines replaced by empty strings

 @example
 ```ts
 visibleMarkdownLines('# title\n```\ncode\n```');
 ```
 */
function visibleMarkdownLines(text: string,): string[] {
  const state = { inFence: false, };
  return text.split('\n',).map(function visibleLine(line,) {
    const trimmed = line.trimStart();
    const delimiter = trimmed.startsWith('```',) || trimmed.startsWith('~~~',);
    if (delimiter) {
      state.inFence = !state.inFence;
      return '';
    }
    return state.inFence ? '' : line;
  },);
}

/**
 Measures the backtick run that starts at one position.

 @param text - text holding the run

 @param start - index of its first backtick

 @returns count of backticks in the run

 @example
 ```ts
 backtickRunLength('```x', 0);
 ```
 */
function backtickRunLength(text: string, start: number,): number {
  for (let end = start; end < text.length; end += 1) {
    if (text[end] !== '`')
      return end - start;
  }
  return text.length - start;
}

/**
 Finds the closing backtick run of one open code span.

 @param text - text holding the span

 @param start - index to search from

 @param runLength - backtick count the closing run needs

 @returns index of the closing run, or -1 when none matches

 @example
 ```ts
 findClosingBacktick('a `b`', 3, 1);
 ```
 */
function findClosingBacktick(text: string, start: number, runLength: number,): number {
  for (let cursor = start; cursor < text.length;) {
    if (text[cursor] !== '`') {
      cursor += 1;
      continue;
    }
    const otherLength = backtickRunLength(text, cursor,);
    if (otherLength === runLength)
      return cursor;
    cursor += otherLength;
  }
  return -1;
}

/**
 Finds code spans that cross a line boundary in one Markdown text.

 @param text - Markdown text with fences already blanked

 @returns zero-based line indexes where a cross-line code span starts

 @example
 ```ts
 crossLineCodeSpanLines('a `b\nc` d');
 ```
 */
function crossLineCodeSpanLines(text: string,): number[] {
  const found: number[] = [];
  for (let index = 0; index < text.length;) {
    if ((text[index] === '\\') && (text[index + 1] === '`')) {
      index += 2;
      continue;
    }
    if (text[index] !== '`') {
      index += 1;
      continue;
    }
    const runLength = backtickRunLength(text, index,);
    const closing = findClosingBacktick(text, index + runLength, runLength,);
    if (closing === (-1)) {
      index += runLength;
      continue;
    }
    const span = text.slice(index, closing,);
    if (span.includes('\n',))
      found.push(text.slice(0, index,).split('\n',).length - 1,);
    index = closing + runLength;
  }
  return found;
}

/**
 Replaces every code-span character with a placeholder while keeping lines.

 @param text - Markdown text whose code spans are masked

 @returns characters with code spans masked as `x`

 @example
 ```ts
 maskCodeSpans('a `b` c');
 ```
 */
function maskCodeSpans(text: string,): string[] {
  const chars = text.split('',);
  for (let index = 0; index < chars.length;) {
    if (chars[index] !== '`') {
      index += 1;
      continue;
    }
    const runLength = backtickRunLength(text, index,);
    const closing = findClosingBacktick(text, index + runLength, runLength,);
    if (closing === (-1)) {
      index += runLength;
      continue;
    }
    for (let position = index; position < closing; position += 1) {
      if (chars[position] !== '\n')
        chars[position] = 'x';
    }
    index = closing + runLength;
  }
  return chars;
}

/**
 Finds bold delimiters stranded at the start of a line in one Markdown text.

 @param text - Markdown text with fences blanked and code spans single-line

 @returns zero-based line indexes where a delimiter starts a line followed by whitespace

 @example
 ```ts
 boldClosersAtLineStart('**open\n** close');
 ```
 */
function boldClosersAtLineStart(text: string,): number[] {
  const lines = maskCodeSpans(text,).join('',).split('\n',);
  const found: number[] = [];
  for (const [lineIndex, line,] of lines.entries()) {
    const trimmed = line.trimStart();
    if (!trimmed.startsWith('**',))
      continue;
    const next = trimmed.charAt(2,);
    if ((trimmed.length === 2) || (next === ' ') || (next === '\t'))
      found.push(lineIndex,);
  }
  return found;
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
    it({
      name: 'troubleshooting prose keeps bold closers and code spans on their text line',
      fn: async () => {
        const files = await markdownFilesUnder('doc/troubleshooting',);
        const violations = (await Promise.all(files.map(async function checkSpans(file,) {
          const text = await readFile(file, 'utf8',);
          const visible = visibleMarkdownLines(text,).join('\n',);
          const bold = boldClosersAtLineStart(visible,);
          const code = crossLineCodeSpanLines(visible,);
          return (bold.length > 0) || (code.length > 0) ? relativePath(file,) : '';
        },),)).filter(function nonEmpty(path,) { return path !== ''; },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'the tui rename checklist closes each bold question on its own line',
      fn: async () => {
        const text = await repositoryText('doc/troubleshooting/pi-extensions-pi-tui-rename.md',);
        expect(text,).toContain('**Will they likely fix it?**',);
        expect(text,).toContain('**Have we prototyped a minimal fix compatible with their architecture?**',);
      },
    },),
    it({
      name: 'troubleshooting prose names headings instead of relative positions',
      fn: async () => {
        const files = await markdownFilesUnder('doc/troubleshooting',);
        const violations = (await Promise.all(files.map(async function checkFile(file,) {
          const text = await readFile(file, 'utf8',);
          const lines = visibleMarkdownLines(text,);
          const hit = lines.find(function pointer(line,) {
            const trimmed = line.trim();
            if (trimmed.startsWith('`',) && trimmed.endsWith('`',))
              return false;
            return lineHoldsTroubleshootingPointer(line,);
          },);
          return hit === undefined ? '' : relativePath(file,);
        },),)).filter(function nonEmpty(path,) { return path !== ''; },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'doc/handover prose names headings instead of relative positions',
      fn: async () => {
        const files = await markdownFilesUnder('doc/handover',);
        const violations = (await Promise.all(files.map(async function checkFile(file,) {
          const text = await readFile(file, 'utf8',);
          const lines = visibleMarkdownLines(text,);
          const hit = lines.find(function pointer(line,) {
            return lineHoldsRelativePointer(line,);
          },);
          return hit === undefined ? '' : relativePath(file,);
        },),)).filter(function nonEmpty(path,) { return path !== ''; },);
        expect(violations,).toEqual([],);
      },
    },),
    it({
      name: 'the test-harness proposal names the packages that exist after the category elimination',
      fn: async () => {
        const proposal = await repositoryText('doc/planning/test-harness-execution-architecture.md',);
        expect(proposal,).toContain('`module-async-time` is now `@monochromatic-dev/async-time-core` at `package/async-time/core`');
        expect(proposal,).toContain('`module-test` is now `@monochromatic-dev/test-harness-core` at `package/test-harness/core`');
        expect(proposal,).toContain('`module-logger` is now `@monochromatic-dev/logger-core` at `package/logger/core`');
      },
    },),
    it({
      name: 'the dry audit states how its seven-claimed client config section actually lists nine files',
      fn: async () => {
        const dry = await repositoryText('doc/audit/dry.md',);
        expect(dry,).toContain('the heading says seven,');
        expect(dry,).toContain('while the text and list below name nine files:');
        expect(dry,).toContain('two byte-identical and seven differing');
      },
    },),
    it({
      name: 'the dry audit notes the figma directory that never existed and where the figma configs are now',
      fn: async () => {
        const dry = await repositoryText('doc/audit/dry.md',);
        expect(dry,).toContain('`package/figma/penpot` never existed');
        expect(dry,).toContain('`package/figma/to-penpot`');
        expect(dry,).toContain('both packages now ship only `rolldown.node.config.ts`');
      },
    },),
    it({
      name: 'the consistency audit maps the paused, deprecated and renamed packages its record cites',
      fn: async () => {
        const consistency = await repositoryText('doc/audit/consistency.md',);
        expect(consistency,).toContain('`package/dev-script/inference-canary` is now `package-paused/dev-script/inference-canary`');
        expect(consistency,).toContain('`package/dev-script/inference-canary-viewer` is now `package-paused/dev-script/inference-canary-viewer`');
        expect(consistency,).toContain('`package/desktop-daemon/editord` is now `package-paused/desktop-daemon/editord`');
        expect(consistency,).toContain('`package/audit/oph-common-look-and-feel` is now `package-deprecated/audit/oph-common-look-and-feel`');
        expect(consistency,).toContain('`package/webapp-search/ai-tree` is now `package-paused/webapp-search/ai-tree`');
        expect(consistency,).toContain('`package/webapp-productivity/done-h-css-test` was renamed to `package/webapp-productivity/done`');
        expect(consistency,).toContain('and is now `package/done/app`');
      },
    },),
    it({
      name: 'the watch-restart README points at the current troubleshooting, editord save and handover paths',
      fn: async () => {
        const readme = await repositoryText('package/watch-restart/cli/README.md',);
        expect(readme,).not.toContain('repo-root `TROUBLESHOOTING.mise-watch.md`');
        expect(readme,).toContain('`doc/troubleshooting/mise-watch.md`');
        expect(readme,).not.toContain('`package/desktop-daemon/editord/src/server/operations/save.ts`');
        expect(readme,).toContain('`package-paused/desktop-daemon/editord/src/server/operations/save.ts`');
        expect(readme,).not.toContain('see `HANDOVER.custom-dev-server-watcher.md`');
        expect(readme,).toContain('`package-paused/desktop-daemon/editord/HANDOVER.custom-dev-server-watcher.md`');
      },
    },),
    it({
      name: 'the extract-refactor guardrail plan carries the paused path, live config file and surviving rule',
      fn: async () => {
        const plan = await repositoryText('doc/planning/extract-refactor-guardrail.md',);
        expect(plan,).toContain('every path under `package/module/es/` is now under `package-paused/module/es/`');
        expect(plan,).toContain('`file-enforcer.config.ts` is now `file-enforcer.config.jsonc`');
        expect(plan,).toContain('rule `CM6` carries the manual type-check instruction');
      },
    },),
    it({
      name: 'the generalize-ssg audit carries the current SSG path, category and root-file citations',
      fn: async () => {
        const audit = await repositoryText('doc/audit/generalize-ssg-plan.md',);
        expect(audit,).toContain('`package/webapp-content/` was eliminated');
        expect(audit,).toContain('`package/webapp-content/ssg` never existed');
        expect(audit,).toContain('`package/webapp-content/messages-demo` is now `package-paused/webapp-content/messages-demo`');
        expect(audit,).toContain('is now `package/ssg/aquati.cat`');
        expect(audit,).toContain('`mise.toml:172,391` are now at `mise.toml:550`');
        expect(audit,).toContain('`mise.toml:619` no longer holds a `PATH` entry');
        expect(audit,).toContain('`.config/mise/conf.d/20-env.toml`');
        expect(audit,).toContain('`mise-bin-list`');
        expect(audit,).toContain('`pnpm-workspace.yaml:243,309,313` are now at lines 323,');
        expect(audit,).toContain('352 and 360 when this note was written');
      },
    },),
  ],
},);
