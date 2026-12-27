/**
 The sentence a person reads when the manager keeps the older copy of a unit: its program-specific parts, the held lines, when the
 written file counts for each lingering answer, and the reload record.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  theOlderWordsSentence,
  type WhatRuns,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 A hand-written stand-in for a held-unit line in the manager's list-units shape,
 the one `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` captures for the plugin unit.
 */
const HELD_LINE = 'example.service loaded active running Example';

/**
 The record of what a reload of this workstation's user manager did, which the sentence cites.
 */
const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

/**
 A program's three parts of the sentence.
 */
const RUNS: WhatRuns = {
  now: 'the service runs again, with the OLDER words the manager holds as it read them',
  consequence: 'the work keeps running under those words',
  written: 'the file this install wrote is read',
};

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: theOlderWordsSentence.name,
      children: [
        it({
          name: 'names the held line, the consequence, the written file and the reload record',
          fn: async () => {
            const sentence = theOlderWordsSentence({
              runs: RUNS,
              heldLines: [ HELD_LINE, ],
              lingering: 'yes',
            },);
            expect(sentence,).toContain(RUNS.now,);
            expect(sentence,).toContain(HELD_LINE,);
            expect(sentence,).toContain(RUNS.consequence,);
            expect(sentence,).toContain(RUNS.written,);
            expect(sentence,).toContain('which is the next boot, or after a reload a person runs with',);
            expect(sentence,).toContain('systemctl --user daemon-reload',);
            expect(sentence,).toContain(RELOAD_RECORD_PATH,);
            expect(sentence,).not.toContain('login',);
          },
        },),
        it({
          name: 'names the login for an account that does not linger',
          fn: async () => {
            const sentence = theOlderWordsSentence({
              runs: RUNS,
              heldLines: [ HELD_LINE, ],
              lingering: 'no',
            },);
            expect(sentence,).toContain('the next login after every session of this account has ended',);
            expect(sentence,).toContain('or the next boot, or after a reload a person runs with',);
          },
        },),
        it({
          name: 'names both cases when the lingering answer is unreadable',
          fn: async () => {
            const sentence = theOlderWordsSentence({
              runs: RUNS,
              heldLines: [ HELD_LINE, ],
              lingering: 'unreadable',
            },);
            expect(sentence,).toContain('if this account does not linger',);
            expect(sentence,).toContain('this machine would not say whether it does',);
          },
        },),
      ],
    },),
  ],
},);
