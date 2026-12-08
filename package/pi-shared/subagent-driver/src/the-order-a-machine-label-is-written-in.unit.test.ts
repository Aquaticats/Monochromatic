/**
 The order a round follows around a rented machine's label: when the label may go into a committed file or a commit message, and what
 a round writes while its machine stands, held sentence by sentence to the rules file every Pi brief carries.

 The order stands in the rule that a branch which rented a machine is scanned, in
 `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`, because the owner's answer it rests on
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`, "A destroyed machine's label may stay in
 evidence") says the label of a machine that is alive goes into no committed file, no record and no issue, and that every label a
 round's added lines, new file names and commit messages hold is set against the provider's listing before the merge.

 A commit is public the moment it is pushed, and a push follows every commit here, so no scan can come before the push a round's own
 commit makes. What keeps a live machine's label out of a pushed commit is therefore the order in which the round writes it, and these
 controls hold each sentence of that order: a later edit that drops it fails here rather than in a branch that disclosed a live
 machine's label.

 Two of them hold the rule's own commands instead: the scan the rule names hands it a listing rather than asking a backend, because
 no command a round may call makes the provider's listing, and the rule names no provider backend option at all.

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
import { RULES_FILE_IN_THE_CHECKOUT, } from '../dist/final/node/index.mjs';

//region The rules file and the paragraph the order stands in

/**
 The rules file every Pi brief carries, read from this control's own place in this checkout.
 */
const RULES_FILE = join(
  fileURLToPath(new URL('../../../../', import.meta.url,),),
  RULES_FILE_IN_THE_CHECKOUT,
);

/**
 The words the rule that holds the order opens with, which is the line the paragraph is read from.
 */
const PARAGRAPH_OPENING = '- A branch that rented a machine is scanned';

/**
 One sentence the order must say, with the requirement it carries.

 `holds` names what the sentence requires in the words a test name reads; `sentence` is the sentence itself, as the rules file
 says it once its lines are joined.
 */
type Requirement = {
  readonly holds: string;
  readonly sentence: string;
};

/**
 Reads the paragraph a rule stands in: from the line that opens that rule to the first line after it that opens another.

 @param rules - the whole of the rules file

 @returns the paragraph's text, with every run of spaces and line breaks as one space

 @throws Error when the file holds no line opening that rule, which is a rules file this control cannot read

 @example
 ```ts
 const paragraph = paragraphOf({ rules });
 ```
 */
function paragraphOf({ rules, }: { readonly rules: string; },): string {
  /**
   The file's lines, which is how the rule's own span is found.
   */
  const lines = rules.split('\n',);
  /**
   The line that opens the rule.
   */
  const opens = lines.findIndex(function opensTheRule(line,) {
    return line.startsWith(PARAGRAPH_OPENING,);
  },);
  if (opens === (-1)) {
    throw new Error(`the rules file holds no line opening ${PARAGRAPH_OPENING}`,);
  }
  /**
   The first line after it that opens another rule, which is where this one ends.
   */
  const ends = lines.findIndex(function opensAnotherRule(line, at,) {
    return (at > opens) && line.startsWith('- ',);
  },);
  /**
   The rule's own lines.
   */
  const rule = ((ends === (-1)) ? lines.slice(opens,) : lines.slice(
    opens,
    ends,
  )).join('\n',);
  return rule
    .split('\n',)
    .flatMap(function wordsOfALine(line,) {
      return line.split(' ',);
    },)
    .filter(function notEmpty(word,) {
      return word !== '';
    },)
    .join(' ',);
}

/**
 Every requirement the order carries, each as the sentence the rules file says and the record it rests on.

 The requirements and their records:

 - a standing machine's label goes into no committed file, no commit message and no issue
   (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2621` to `:2622`, whose list holds "no record
   and no issue", and the scan reads "the lines the messages the branch commits" at `package/mvm/cli/README.md:1525`);
 - the label may be written once `mvm destroy` has answered done and a listing of the round's prefix names no machine
   (the destroy rule at `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:212` to `:218`, the rule that the
   session reads that listing before it merges the branch at `:233` to `:236`, and "a label the listing still holds comes out before
   the merge" at that answer's `:2637`);
 - while the machine stands, evidence and messages name the round's prefix and no label
   (the answer's first requirement, which no placeholder alters: the words that stand for a label are the round's choice);
 - a label the listing still holds comes out before the branch is merged (the answer's `:2631` to `:2637`);
 - what keeps a live label out of a pushed commit is the order, because no scan can precede the push a round's own commit makes, which
   is what `a commit is public the moment it is pushed, and a push follows every commit here` says in the same rules file;
 - the scan a round runs as its own step is the one before its branch is merged, which sets every label against the listing at that
   moment (the answer's `:2631` to `:2637`);
 - the listing the scan reads is the provider's own, answered at that moment (the same answer's words, "set against the provider's
   listing at that moment", at `:2636`);
 - a file the round writes itself is not that listing, because the class needs the provider's answer and the file holds what the round
   put there (`package/mvm/cli/README.md:1669` to `:1674`, where a handed file is read as it stands with no check of where it came
   from, beside the answer's `:2636`);
 - a round that can reach no such listing says the live-label class is unverified, names the session's scan before the merge, and reads
   no clean line of its own (the division of the step in
   `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:241` to `:242` and `:255` to `:257`, and the frames'
   prohibition of a provider call, for example `package/pi-shared/subagent-driver/src/briefs/read-only-round-frame.ts:46`, which stops
   a round making one for itself);
 - no command a round may call makes the provider's listing, because the scan makes one only by asking a backend's `list`, which the
   frames of every brief forbid a round to call (`package/mvm/cli/src/branch-scan-live-listing.ts`, whose `namesFromTheBackend` is the
   only reader that asks a backend, beside that frame line);
 - the scan command the rule names hands the scan a listing instead of asking a backend, which is the mode that calls no provider
   (`package/mvm/cli/src/branch-scan-main.ts`, whose `--live-listing` is that mode, and
   `package/mvm/cli/README.md:1667` to `:1674`);
 - the scan reads the branch's whole tree, so a branch that already carries evidence naming a standing machine is named
   (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:260` to `:262`);
 - every machine gets a name no round has used before, which stays in this rule
   (`package/pi-shared/subagent-driver/README.md:2824` to `:2825` point at it there).
 */
const SENTENCES_THE_ORDER_MUST_SAY: readonly Requirement[] = [
  {
    holds: 'says a standing machine\'s label goes into no committed file, no commit message and no issue',
    sentence: 'While a machine of the round stands, its label goes into no committed file, no commit message and no issue',
  },
  {
    holds: 'says the label may be written once the destroy has answered done and the listing names no machine',
    sentence: 'The label may be written once `mvm destroy` has answered done and a listing of the round\'s prefix names no machine',
  },
  {
    holds: 'says evidence and messages name the round\'s prefix and no label while the machine stands',
    sentence: 'evidence and messages name the round\'s prefix and no label',
  },
  {
    holds: 'says a label the listing still holds comes out before the branch is merged',
    sentence: 'a label such a listing still holds comes out before the branch is merged',
  },
  {
    holds: 'says what keeps a live label out of a pushed commit is the order the round writes it in',
    sentence: 'That order is what keeps a live machine\'s label out of a pushed commit',
  },
  {
    holds: 'says no scan can precede the push a round\'s own commit makes, and a push follows every commit here',
    sentence: 'no scan can precede the push a round\'s own commit makes: a commit is public the moment it is pushed, and a push follows every commit here',
  },
  {
    holds: 'says the scan a round runs as its own step is the one before its branch is merged',
    sentence: 'The scan a round runs as its own step is the one before its branch is merged',
  },
  {
    holds: 'says the listing the scan reads is the provider\'s own, answered at that moment',
    sentence: 'The listing the scan reads is the provider\'s own, answered at that moment',
  },
  {
    holds: 'says a file the round writes itself is not that listing, which needs the provider\'s answer',
    sentence: 'A file the round writes itself is not that listing: it holds what the round put there, and the class needs the provider\'s answer',
  },
  {
    holds: 'says a round that can reach no such listing calls the live-label class unverified, names the session\'s scan before the merge, and reads no clean line of its own',
    sentence: 'A round that can reach no such listing says the live-label class is unverified, names the session\'s scan before the merge as the step that decides it, and reads no clean line of its own',
  },
  {
    holds: 'says no command a round may call makes the provider\'s listing, which the frames forbid a round to call for',
    sentence: 'No command a round may call makes that listing: the scan makes one only by asking a backend\'s own `list` of the provider, and the frames of every brief forbid a round that call',
  },
  {
    holds: 'names the scan a round runs with a listing it hands, and not with a provider backend',
    sentence: 'Run `mise run //package/mvm/cli:scan:branch -- --base origin/main --live-listing <a file that names no machine>`',
  },
  {
    holds: 'keeps what the scan reads of a branch that already carries evidence naming a standing machine',
    sentence: 'It reads the branch\'s whole tree: evidence that names your own machine is named while that machine stands, and it goes quiet once the machine is destroyed',
  },
  {
    holds: 'keeps the rule that every machine gets a name no round has used before',
    sentence: 'Give every machine a name no round has used before',
  },
];

//endregion The rules file and the paragraph the order stands in

await describe({
  name: '',
  children: [
    describe({
      name: 'the order a machine\'s label is written in',
      children: [
        it({
          name: 'stands in the rules file every Pi brief carries, in the rule about a scanned branch',
          fn: async () => {
            /**
             The whole of the rules file.
             */
            const rules = await readFile(RULES_FILE, 'utf8',);
            expect(rules,).toContain('# Rules every Pi brief carries',);
            expect(paragraphOf({ rules, },),).not.toBe('',);
          },
        },),
        ...SENTENCES_THE_ORDER_MUST_SAY.map(function aRequirementOfTheOrder({ holds, sentence, },) {
          return it({
            name: holds,
            fn: async () => {
              /**
               The whole of the rules file.
               */
              const rules = await readFile(RULES_FILE, 'utf8',);
              expect(paragraphOf({ rules, },),).toContain(sentence,);
            },
          },);
        },),
        it({
          name: 'says no scan runs before every push, which is the instruction a public commit has already escaped',
          fn: async () => {
            /**
             The whole of the rules file.
             */
            const rules = await readFile(RULES_FILE, 'utf8',);
            expect(paragraphOf({ rules, },),).not.toContain('before every push',);
          },
        },),
        it({
          name: 'names no provider backend option, which a round may not call',
          fn: async () => {
            /**
             The rule about a scanned branch, as words with no line break in them.
             */
            const paragraph = paragraphOf({ rules: await readFile(RULES_FILE, 'utf8',), },);
            expect(paragraph,).not.toContain('--backend ovh',);
            expect(paragraph,).not.toContain('--backend hetzner',);
          },
        },),
      ],
    },),
  ],
},);
