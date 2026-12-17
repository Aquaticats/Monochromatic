/**
 Holds the repaired Markdown documents to CommonMark fence structure.

 A longer opening fence is closed only by a fence delimiter of at least its own length, so a shorter line inside it
 is code content. The linter rule `markdown/non-closing-fence-delimiter` reports a labelled delimiter that cannot
 close an open fence; this control also catches a heading hidden by a shorter unlabelled delimiter or an unclosed
 fence, which that rule does not report. The sections named here must stay headings outside any code block; the
 malformed fences of `doc/limitation/glm.md` had swallowed two of them.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Fence tracking

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Headings that must render outside every fenced code block in each repaired document.
 */
const expectedHeadings: readonly { readonly document: string; readonly headings: readonly string[]; }[] = [
  {
    document: 'doc/limitation/glm.md',
    headings: ['## Em-dashes everywhere', '## Self-inflicted type erasure',],
  },
  {
    document: 'package/test-harness/core/README.md',
    headings: ['## Output format',],
  },
  {
    document: 'package/terminal-exec/cli/README.md',
    headings: ['## Configuration (Linux)',],
  },
];

type Fence = {
  readonly marker: string;
  readonly length: number;
  readonly info: string;
};

const noFence: Fence = {
  marker: '',
  length: 0,
  info: '',
};

/**
 Count the leading spaces a fence delimiter may have, capped at three.
 */
function leadingSpaceCount(line: string,): number {
  if (!line.startsWith(' ',)) {
    return 0;
  }
  if (!line.startsWith('  ',)) {
    return 1;
  }
  if (!line.startsWith('   ',)) {
    return 2;
  }
  return 3;
}

/**
 Read a line as a fence delimiter when it has up to three leading spaces and a marker run of at least three.
 */
function readFence(line: string,): Fence {
  const index = leadingSpaceCount(line,);
  const marker = line[index] ?? '';
  if ((marker !== '`') && (marker !== '~')) {
    return noFence;
  }
  const remainder = line.slice(index,);
  const firstOther = Array.from(remainder,).findIndex(function different(character,): boolean {
    return character !== marker;
  },);
  const length = firstOther === (-1) ? remainder.length : firstOther;
  if (length < 3) {
    return noFence;
  }
  return {
    marker,
    length,
    info: line.slice(index + length,),
  };
}

/**
 Whether a fence delimiter's trailing text is only spaces and tabs, as a closing fence requires.
 */
function blankInfo(info: string,): boolean {
  for (const character of info) {
    if ((character !== ' ') && (character !== '\t')) {
      return false;
    }
  }
  return true;
}

/**
 Whether a fence closes the given open fence.
 */
function closesFence(fence: Fence, open: { readonly marker: string; readonly length: number; },): boolean {
  return (fence.marker === open.marker)
    && (fence.length >= open.length)
    && blankInfo(fence.info,);
}

type OpenFence = {
  readonly marker: string;
  readonly length: number;
};

const noOpenFence: OpenFence = {
  marker: '',
  length: 0,
};

/**
 Headings hidden inside a fenced block, according to CommonMark fence matching.
 */
function hiddenHeadings(markdown: string, headings: readonly string[],): readonly string[] {
  const wanted = new Set(headings,);
  const hidden: string[] = [];
  let open: OpenFence = noOpenFence;
  for (const line of markdown.split('\n',)) {
    const fence = readFence(line,);
    if (open.marker.length === 0) {
      if (fence.marker.length === 0) {
        continue;
      }
      if ((fence.marker === '~') || (!fence.info.includes('`',))) {
        open = {
          marker: fence.marker,
          length: fence.length,
        };
      }
      continue;
    }
    if (closesFence(fence, open,)) {
      open = noOpenFence;
      continue;
    }
    const trimmed = line.trim();
    if (wanted.has(trimmed,)) {
      hidden.push(trimmed,);
    }
  }
  return hidden;
}

//endregion Fence tracking

//region Checks

await describe({
  name: '',
  children: [
    describe({
      name: 'repaired markdown fences',
      children: [
        it({
          name: 'keeps the named sections outside every code block',
          fn: async function check(): Promise<void> {
            const probe = hiddenHeadings('````text\n```text\n## Hidden\n```text\n````\n', ['## Hidden',],);
            expect(probe,).toStrictEqual(['## Hidden',],);
            const unlabelledProbe = hiddenHeadings('````text\nbody\n```\n## Hidden\n````\n', ['## Hidden',],);
            expect(unlabelledProbe,).toStrictEqual(['## Hidden',],);
            const documents = await Promise.all(expectedHeadings.map(async function read(entry,) {
              const markdown = await readFile(join(repositoryRoot, entry.document,), 'utf8',);
              return { ...entry, markdown, };
            },),);
            const failures: string[] = [];
            for (const { document, headings, markdown, } of documents) {
              for (const heading of headings) {
                if (!markdown.split('\n',).some(function has(line,): boolean {
                  return line.trim() === heading;
                },)) {
                  failures.push(`${document}: missing heading ${heading}`,);
                }
              }
              for (const hidden of hiddenHeadings(markdown, headings,)) {
                failures.push(`${document}: heading hidden in a code block: ${hidden}`,);
              }
            }
            expect(failures,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);

//endregion Checks
