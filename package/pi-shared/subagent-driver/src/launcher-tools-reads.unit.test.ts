/**
 The reads behind the commands that steer a run and read what it answered, where a command cannot reach them: the line an empty
 note's name is refused with, the note a feed line names without the fields the driver writes, and the line an unmerged round and a
 round whose prompt names no branch each print.

 Every shape here is the shape the package's own writers make: the feed's `inbox` line is written by `src/watch-pi-run.ts`, and the
 record that holds no name is one a tool other than the driver left, which the package's other readers answer the same way.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  NoteNotPublishedError,
  inboxOf,
  noBranchLineOf,
  notesInFeed,
  promptedRoundOf,
  sentNoteLineOf,
  unmergedBranchesOf,
  unmergedLineOf,
  waitingNoteLineOf,
  waitingNotesOf,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: promptedRoundOf.name,
      children: [
        it({
          name: 'reads the round a prompt is named for, and nothing from a resume or from another file',
          fn: async () => {
            expect(promptedRoundOf({ fileName: 'a-round-prompt.md', },),).toEqual({ round: 'a-round', },);
            expect(promptedRoundOf({ fileName: 'a-round-resume-2-a-note-prompt.md', },),).toEqual({},);
            expect(promptedRoundOf({ fileName: 'a-round-1', },),).toEqual({},);
            expect(promptedRoundOf({ fileName: '-prompt.md', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: unmergedLineOf.name,
      children: [
        it({
          name: 'says how many runs ended, in the singular for one and the plural for more',
          fn: async () => {
            expect(unmergedLineOf({
              round: 'a-round',
              branch: 'feat/a',
              summaries: 1,
            },),).toBe('UNMERGED: a-round (feat/a, 1 run ended)',);
            expect(unmergedLineOf({
              round: 'a-round',
              branch: 'feat/a',
              summaries: 2,
            },),).toBe('UNMERGED: a-round (feat/a, 2 runs ended)',);
          },
        },),
      ],
    },),
    describe({
      name: noBranchLineOf.name,
      children: [
        it({
          name: 'names the round whose merge cannot be read at all',
          fn: async () => {
            expect(noBranchLineOf('a-round',),).toContain('a-round: no prompt of it names a branch',);
          },
        },),
      ],
    },),
    describe({
      name: unmergedBranchesOf.name,
      children: [
        it({
          name: 'asks the merge of a finished round only, and names a finished round whose prompt holds no branch',
          fn: async () => {
            /**
             The branches a merge was asked about, which is the reading a round still going must not reach.
             */
            const asked: string[] = [];
            /**
             What the listing answered.
             */
            const listed = await unmergedBranchesOf({
              prompts: ['ended-round-prompt.md', 'working-round-prompt.md', 'no-branch-round-prompt.md', 'notes.txt',],
              branchOf: async function branchOf(round,) {
                return (round === 'no-branch-round') ? {} : { branch: `feat/${round}`, };
              },
              summariesOf: async function summariesOf(round,) {
                return (round === 'working-round') ? 0 : 1;
              },
              mergeOf: async function mergeOf(branch,) {
                asked.push(branch,);
                return {};
              },
            },);
            expect(listed.unmerged,).toEqual([{
              round: 'ended-round',
              branch: 'feat/ended-round',
              summaries: 1,
            },],);
            expect(listed.noBranch,).toEqual(['no-branch-round',],);
            expect(listed.finished,).toBe(2,);
            expect(asked,).toEqual(['feat/ended-round',],);
          },
        },),
        it({
          name: 'lists nothing when every finished round merged',
          fn: async () => {
            /**
             What the listing answered for a round the integration holds.
             */
            const listed = await unmergedBranchesOf({
              prompts: ['a-round-prompt.md',],
              branchOf: async function branchOf() {
                return { branch: 'feat/a-round', };
              },
              summariesOf: async function summariesOf() {
                return 2;
              },
              mergeOf: async function mergeOf() {
                return { merge: 'abc1234', };
              },
            },);
            expect(listed.unmerged,).toEqual([],);
            expect(listed.finished,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: notesInFeed.name,
      children: [
        it({
          name: 'reads the notes and leaves out a line of another kind, an empty line, a line no tool wrote and one entry the feed names nothing in',
          fn: async () => {
            /**
             The feed, whose last line is one the writer has not finished.
             */
            const shown = [
              '',
              JSON.stringify({ t: 1_000, kind: 'turn_start', },),
              JSON.stringify({
                t: 2_000,
                kind: 'inbox',
                file: 'a-note.txt',
                sentAs: 'steer',
                success: true,
                preview: 'go on',
              },),
              JSON.stringify({ t: 3_000, kind: 'inbox', success: false, },),
              'a line no tool wrote',
              '{"t":4',
            ].join('\n',);
            expect(notesInFeed({ shown, },),).toEqual([
              {
                file: 'a-note.txt',
                taken: true,
                sentAs: 'steer',
                preview: 'go on',
                milliseconds: 2_000,
              },
              {
                file: '(no name)',
                taken: false,
                milliseconds: 3_000,
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: waitingNotesOf.name,
      children: [
        it({
          name: 'leaves out every dot name and every entry the feed already names',
          fn: async () => {
            expect(waitingNotesOf({
              entries: ['sent.txt', 'waiting.txt', '.claimed-waiting.txt', '.failed-sent.txt',],
              sent: [{ file: 'sent.txt', taken: true, },],
            },),).toEqual(['waiting.txt',],);
          },
        },),
      ],
    },),
    describe({
      name: sentNoteLineOf.name,
      children: [
        it({
          name: 'prints a note the feed says nothing further about, and the form it was sent in when it says',
          fn: async () => {
            expect(sentNoteLineOf({ file: 'a.txt', taken: true, },),).toBe('TAKEN: a.txt as no form the feed names',);
            expect(sentNoteLineOf({
              file: 'a.txt',
              taken: false,
              sentAs: 'prompt',
              problem: 'the agent is busy',
            },),).toBe('KEPT: a.txt is not taken: the agent is busy',);
          },
        },),
      ],
    },),
    describe({
      name: waitingNoteLineOf.name,
      children: [
        it({
          name: 'names the entry that stands in the inbox with no line in the feed',
          fn: async () => {
            expect(waitingNoteLineOf('a-note.txt',),).toContain('WAITING: a-note.txt stands in the inbox',);
          },
        },),
      ],
    },),
    describe({
      name: inboxOf.name,
      children: [
        it({
          name: 'reads the inbox folder the driver makes under a run folder',
          fn: async () => {
            expect(inboxOf('/runs/a-round-1',),).toBe('/runs/a-round-1/inbox',);
          },
        },),
      ],
    },),
    describe({
      name: NoteNotPublishedError.name,
      children: [
        it({
          name: 'carries the name a caller catches it by',
          fn: async () => {
            expect(new NoteNotPublishedError('a reason',).name,).toBe('NoteNotPublishedError',);
          },
        },),
      ],
    },),
  ],
},);
