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

/**
 Headings hidden inside a fenced block, according to CommonMark fence matching.
 */
function hiddenHeadings(markdown: string, headings: readonly string[],): readonly string[] {
  const wanted = new Set(headings,);
  const hidden: string[] = [];
  let open: { marker: string; length: number; } | null = null;
  for (const line of markdown.split('\n',)) {
    const fence = /^ {0,3}(`{3,}|~{3,})(.*)$/u.exec(line,);
    if (open === null) {
      if (fence === null) {
        continue;
      }
      const marker = (fence[1] as string)[0] as string;
      const info = fence[2] ?? '';
      if (marker === '~' || !info.includes('`',)) {
        open = {
          marker,
          length: (fence[1] as string).length,
        };
      }
      continue;
    }
    const close = /^ {0,3}(`{3,}|~{3,})[ \t]*$/u.exec(line,);
    if (close !== null && (close[1] as string)[0] === open.marker && (close[1] as string).length >= open.length) {
      open = null;
      continue;
    }
    if (wanted.has(line.trim(),)) {
      hidden.push(line.trim(),);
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
            const failures: string[] = [];
            for (const { document, headings, } of expectedHeadings) {
              const markdown = await readFile(join(repositoryRoot, document,), 'utf8',);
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
