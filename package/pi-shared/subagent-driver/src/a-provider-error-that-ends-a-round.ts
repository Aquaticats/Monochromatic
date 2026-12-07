/**
 The provider errors a round is resumed for, and the rule that says which rounds they end: the five texts a run ended on that say
 nothing about the round's own work, the six hours within which a resume is answered, the fourth end a person takes, and the line the
 command prints for each answer it gives.

 The rule is the session's own, and it stood in a scratch helper only until this command was written. That helper,
 `~/temp/agent/briefs-script-of-2026-11-29/resume-every-round-a-provider-error-ended-four-kinds.py`, was a file the day-old cleaner
 would have taken with the two it took on 2026-12-02, and the rule stood nowhere else (`gh issue view 6893`). Every text below was
 seen on a live run, and each is the producer's own:

 - `There is no eligible <pool> member:`, the pool finding every member held at once, first seen on 2026-11-30 at 08:51; it says
   nothing about the round, since every member was held for a short while.
 - `429` at the start of the error, a member's refusal handed up after Pi's own retries ran out, seen on 2026-11-30 at 09:15: it says
   the pools were full for as long as the request was asked again.
 - `Completion request failed. Please try again.`, a provider's own sentence, seen on 2026-11-30 at 13:34, 19:02 and 19:05. A summary
   keeps it inside quotation marks, so it is searched for rather than compared whole.
 - `The model did not begin responding in time. Please retry.`, a provider's own sentence, seen on 2026-12-04 at 05:37:13 and
   05:37:14.
 - a status beginning `5`, which a provider answers a server error with.

 A round is resumed at most three times, so its fourth end on one of these errors is left for a person. The writer pool's own cuts are
 not counted against that bound: an end because the pool was full says only that too many rounds asked at once, and on 2026-12-01,
 with one of four members answering, rounds reached their fourth run on pool cuts alone.

 Each text is found by one pass over the error, which is one line a summary holds, and no pattern is used: the lead of the pool's
 refusal, the two statuses and the two sentences are read by character ranges, so what a reader checks is what the code does.

 @module
 */

import { cutByItsError, } from './whether-a-held-batch-may-start-this-pass.ts';

//region The numbers and texts the rule is made of

/**
 The window a round's newest run must have ended inside to be resumed, in seconds: six hours. An older end is a round a session has
 stopped waiting on, and resuming one would spend a writer on work nobody asked for any more.
 */
export const PROVIDER_ERROR_WINDOW_SECONDS = 21_600;

/**
 The count of a round's ends that were no pool cut at which a person takes it: the fourth end is the one left for a person, which is
 three resumes of a round.
 */
export const ENDS_LEFT_FOR_A_PERSON = 4;

/**
 How short an error must be for one of the providers' two sentences to be the whole of it, in characters. The sentence says nothing
 about the round's own work only when the error is that sentence and a little wrapping around it; a long error quoting it says
 something else as well, and is a round a person reads.
 */
export const ERROR_TEXT_CHARACTERS = 80;

/**
 How much of an error the line about a server error quotes, in characters: the head of it is what a reader recognizes the provider
 by, and the whole of a Pi stack does not fit a line.
 */
export const QUOTED_ERROR_CHARACTERS = 90;

/**
 The provider's sentence that a completion request failed and should be tried again, seen on 2026-11-30 at 13:34, 19:02 and 19:05.
 */
const REQUEST_FAILED_TEXT = 'Completion request failed. Please try again.';

/**
 The provider's sentence that the model did not begin responding in time, seen on 2026-12-04 at 05:37:13 and 05:37:14.
 */
const MODEL_STALLED_TEXT = 'The model did not begin responding in time. Please retry.';

/**
 The providers' two sentences that say a request failed to be asked, each an error that says nothing about the round's own work.
 */
export const PROVIDER_ERROR_TEXTS: readonly string[] = [
  REQUEST_FAILED_TEXT,
  MODEL_STALLED_TEXT
];

/**
 The words the pool's own refusal begins with when every member is held at once, as a virtual writer whose every member is held ends
 a run with them (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`).
 */
const HELD_ERROR_LEAD = 'There is no eligible ';

/**
 The words that end the pool's name in that refusal, which stand between the name and the clause about each member.
 */
const HELD_ERROR_TAIL = ' member:';

/**
 The first character of a status a provider answers a server error with.
 */
const SERVER_ERROR_FIRST_CHARACTER = '5';

/**
 The status a member refuses a request for its limit of concurrent requests with.
 */
const OVER_LIMIT_STATUS = '429';

/**
 How many characters a status takes, which is three.
 */
const STATUS_CHARACTERS = 3;

/**
 The lowest character a digit can be.
 */
const LOWEST_DIGIT = '0';

/**
 The highest character a digit can be.
 */
const HIGHEST_DIGIT = '9';

/**
 The lowest character a pool's name can hold.
 */
const LOWEST_POOL_CHARACTER = 'a';

/**
 The highest character a pool's name can hold.
 */
const HIGHEST_POOL_CHARACTER = 'z';

/**
 The one character beside the letters a pool's name holds, which a name such as `writer-pool` carries.
 */
const POOL_WORD_SEPARATOR = '-';

/**
 The character a name's words are joined with in a status, and the one a status is followed by when nothing else follows it.
 */
const THE_EMPTY_TEXT = '';

//endregion The numbers and texts the rule is made of

/**
 Says whether one character is a digit.

 @param character - the character, which is empty text past the end of its text

 @returns whether it is one of the ten digits

 @example
 ```ts
 const digit = isDigit({ character: '4' });
 ```
 */
function isDigit({ character, }: { readonly character: string },): boolean {
  return (character >= LOWEST_DIGIT) && (character <= HIGHEST_DIGIT);
}

/**
 Says whether one character may stand in a pool's name, which is a lower-case letter or the hyphen its words are joined with.

 @param character - the character

 @returns whether a pool's name may hold it

 @example
 ```ts
 const allowed = isPoolCharacter({ character: '-' });
 ```
 */
function isPoolCharacter({ character, }: { readonly character: string },): boolean {
  return (((character >= LOWEST_POOL_CHARACTER) && (character <= HIGHEST_POOL_CHARACTER))
    || (character === POOL_WORD_SEPARATOR));
}

/**
 Says whether one character continues a word, which is what tells a status from the longer number a status is the head of: a word
 is a letter, a digit or the underscore, as a pattern's own word boundary reads it.

 @param character - the character, which is empty text past the end of its text

 @returns whether a word continues with it

 @example
 ```ts
 const ends = isWordCharacter({ character: ' ' });
 ```
 */
function isWordCharacter({ character, }: { readonly character: string },): boolean {
  return isDigit({ character, })
    || ((character >= LOWEST_POOL_CHARACTER) && (character <= HIGHEST_POOL_CHARACTER))
    || ((character >= 'A') && (character <= 'Z'))
    || (character === '_');
}

/**
 Says whether a text begins with a word and that word ends there.

 @param shown - the text, which is one run's error

 @param word - the word its head is read against

 @returns whether the text begins with that whole word

 @example
 ```ts
 const status = beginsWithAWholeWord({ shown: '429: the pool is full', word: '429' });
 ```
 */
function beginsWithAWholeWord({
  shown,
  word,
}: {
  readonly shown: string;
  readonly word: string;
},): boolean {
  if (!shown.startsWith(word,)) {
    return false;
  }
  /**
   The character the word ends before, which is empty text when the word is the whole text.
   */
  const after = shown.charAt(word.length,);
  return (after === THE_EMPTY_TEXT) || (!isWordCharacter({ character: after, }));
}

/**
 Says whether a text begins with a status beginning with `5`, which is a provider's own server error.

 @param shown - the text, which is one run's error

 @returns whether its first three characters are a status and the status ends there

 @example
 ```ts
 const serverError = beginsWithAServerErrorStatus({ shown: '500 Internal Server Error' });
 ```
 */
function beginsWithAServerErrorStatus({ shown, }: { readonly shown: string },): boolean {
  if (!shown.startsWith(SERVER_ERROR_FIRST_CHARACTER)) {
    return false;
  }
  if ((!isDigit({ character: shown.charAt(
    1,
  ), })) || (!isDigit({ character: shown.charAt(
    2,
  ), }))) {
    return false;
  }
  /**
   The character the status ends before.
   */
  const after = shown.charAt(STATUS_CHARACTERS,);
  return (after === THE_EMPTY_TEXT) || (!isWordCharacter({ character: after, }));
}

/**
 Says whether a text begins with the pool's own refusal that every member is held at once.

 @param shown - the text, which is one run's error

 @returns whether the text begins with `There is no eligible <pool> member:`

 @example
 ```ts
 const held = beginsWithAPoolHold({ shown: 'There is no eligible writer-pool member: qwen is held' });
 ```
 */
function beginsWithAPoolHold({ shown, }: { readonly shown: string },): boolean {
  if (!shown.startsWith(HELD_ERROR_LEAD,)) {
    return false;
  }
  /**
   Where the words after the pool's name begin.
   */
  const tail = shown.indexOf(
    HELD_ERROR_TAIL,
    HELD_ERROR_LEAD.length,
  );
  if (tail === (-1)) {
    return false;
  }
  /**
   The pool's name.
   */
  const pool = shown.slice(
    HELD_ERROR_LEAD.length,
    tail,
  );
  if (pool === THE_EMPTY_TEXT) {
    return false;
  }
  for (const character of pool) {
    if (!isPoolCharacter({ character, },)) {
      return false;
    }
  }
  return true;
}

/**
 Which of the five provider errors ended a run, which is what the resume's own sentence is chosen by.
 */
export const PROVIDER_ERROR_KINDS = [
  'held',
  'full',
  'failed',
  'stalled',
  'server-error',
] as const;

/**
 One of the five provider errors a round is resumed for.
 */
export type ProviderErrorKind = (typeof PROVIDER_ERROR_KINDS)[number];

/**
 Reads which of the five provider errors a run ended on, or nothing when its error is none of them.

 The order is the one the resume's sentence is chosen in: a pool that found every member held, then a pool over its limit, then the
 two sentences a provider says of itself, then any other server error. The two sentences must be nearly the whole error
 ({@link ERROR_TEXT_CHARACTERS}), because an error that quotes one and says something else as well is a round a person reads.

 @param modelError - the error a run ended on, or an empty string for a run that named none

 @returns the kind, or an object naming none when the error is no provider's

 @example
 ```ts
 const { kind } = providerErrorKindOf({ modelError: 'There is no eligible writer-pool member: qwen is held' },);
 ```
 */
export function providerErrorKindOf({ modelError, }: { readonly modelError: string },): {
  readonly kind?: ProviderErrorKind
} {
  if (beginsWithAPoolHold({ shown: modelError, },)) {
    return { kind: 'held', };
  }
  if (beginsWithAWholeWord({
    shown: modelError,
    word: OVER_LIMIT_STATUS,
  },)) {
    return { kind: 'full', };
  }
  /**
   The provider's own sentence this error holds, when it holds one and is short enough for it to be the whole error.
   */
  const said = (modelError.length < ERROR_TEXT_CHARACTERS)
    ? PROVIDER_ERROR_TEXTS.find(function saysIt(text,) {
      return modelError.includes(text,);
    },)
    : undefined;
  if (said !== undefined) {
    return { kind: (said === REQUEST_FAILED_TEXT) ? 'failed' : 'stalled', };
  }
  if (beginsWithAServerErrorStatus({ shown: modelError, },)) {
    return { kind: 'server-error', };
  }
  return {};
}

/**
 Reads the sentence a resume gives for why its round ended, which is a clause the prompt reads after "because".

 @param kind - which of the five provider errors ended the run

 @param modelError - the error itself, of which a server error's head is quoted

 @returns the sentence

 @example
 ```ts
 const why = whyOf({ kind: 'full', modelError: '429: the flex pool is full' },);
 ```
 */
export function whyOf({
  kind,
  modelError,
}: {
  readonly kind: ProviderErrorKind;
  readonly modelError: string;
},): string {
  if (kind === 'held') {
    return 'every model provider this run can use was held at the same moment, each for a short while, and the request was given up instead of asked again';
  }
  if (kind === 'full') {
    return 'the model providers this run can use were full, and stayed full for as long as the request was asked again';
  }
  if (kind === 'failed') {
    return 'a model provider answered that the completion request failed and asked for another try, which the run did not get';
  }
  if (kind === 'stalled') {
    return 'a model provider answered that the model did not begin responding in time and asked for another try, which the run did not get';
  }
  /**
   The head of the error, which is what a reader recognizes the provider by.
   */
  const quoted = modelError.slice(
    0,
    QUOTED_ERROR_CHARACTERS,
  );
  return `one of the model providers answered a server error eight times in a row (\`${quoted}\`)`;
}

/**
 Says whether one of a round's ends was the writer pool's own cut, which is an end not counted against the round's three resumes.

 The two texts the gate counts a cut by are read by one test for both questions, and the pool's other refusal is added to them: a
 virtual writer whose every member is held ends a run with a lead that names the pool it holds, which is no pool's own name.

 @param modelError - the error that run ended on, or an empty string for a run that named none

 @returns whether the pool cut that run

 @example
 ```ts
 const cut = endedByAPoolCut({ modelError: 'There is no eligible flex member: qwen is held' },);
 ```
 */
export function endedByAPoolCut({ modelError, }: { readonly modelError: string },): boolean {
  return beginsWithAPoolHold({ shown: modelError, },) || cutByItsError({ modelError, },);
}

/**
 Says whether a round's ends that were no pool cut have reached the count at which a person takes it.

 @param endsThatWereNoPoolCut - how many of the round's ends were neither a provider's own error nor the pool's cut

 @returns whether the round is left for a person

 @example
 ```ts
 const person = leftForAPerson({ endsThatWereNoPoolCut: ENDS_LEFT_FOR_A_PERSON },);
 ```
 */
export function leftForAPerson({ endsThatWereNoPoolCut, }: {
  readonly endsThatWereNoPoolCut: number
},): boolean {
  return endsThatWereNoPoolCut >= ENDS_LEFT_FOR_A_PERSON;
}

//region The lines the command prints

/**
 Reads the line a resumed round is named with, which is the line the loop reads to count its rounds.

 @param name - the round's name

 @param ended - the clock time its newest run ended at

 @param run - the number of that run

 @param uncommitted - how many paths its worktree holds with changes nobody committed, or zero for a worktree that is gone

 @returns the line

 @example
 ```ts
 const line = resumesLineOf({ name: 'a-round', ended: '13:12', run: 2, uncommitted: 3 },);
 ```
 */
export function resumesLineOf({
  name,
  ended,
  run,
  uncommitted,
}: {
  readonly name: string;
  readonly ended: string;
  readonly run: number;
  readonly uncommitted: number;
},): string {
  return `resumes: ${name} | ended ${ended} | run ${String(run,)} | uncommitted ${String(uncommitted,)}`;
}

/**
 Reads the line a round at its fourth end is left for a person with.

 @param name - the round's name

 @returns the line

 @example
 ```ts
 const line = leftForAPersonLineOf({ name: 'a-round' },);
 ```
 */
export function leftForAPersonLineOf({ name, }: { readonly name: string },): string {
  return `left for a person, ended ${String(ENDS_LEFT_FOR_A_PERSON,)} times: ${name}`;
}

/**
 Reads the line a round no batch list names is given, which says it is not resumed.

 @param name - the round's name

 @returns the line

 @example
 ```ts
 const line = noBatchEntryLineOf({ name: 'a-round' },);
 ```
 */
export function noBatchEntryLineOf({ name, }: { readonly name: string },): string {
  return `no batch entry found for ${name}`;
}

/**
 Reads the line a round whose branch was merged with nothing since is given.

 @param name - the round's name

 @param merge - the merge commit's hash, which the line names

 @returns the line

 @example
 ```ts
 const line = mergedAlreadyLineOf({ name: 'a-round', merge: 'abc1234' },);
 ```
 */
export function mergedAlreadyLineOf({
  name,
  merge,
}: {
  readonly name: string;
  readonly merge: string;
},): string {
  return `merged already, nothing since: ${name} (${merge})`;
}

/**
 Reads the line a round with neither a worktree nor a branch is given, which says it is not resumed.

 @param name - the round's name

 @returns the line

 @example
 ```ts
 const line = noWorktreeLineOf({ name: 'a-round' },);
 ```
 */
export function noWorktreeLineOf({ name, }: { readonly name: string },): string {
  return `no worktree and no branch for ${name}`;
}

/**
 Reads the line about a round the service manager cannot say anything about, which leaves the round unnamed.

 A round whose state cannot be read is not resumed: on 2026-12-02 the session's own helper read a failed `systemctl` call as "not
 running", and a live round would have got a second writer on one branch.

 @param name - the round's name

 @param said - what the manager answered, or why it never answered

 @returns the line

 @example
 ```ts
 const line = stateUnreadableLineOf({ name: 'a-round', said: 'it answered "unknown"' },);
 ```
 */
export function stateUnreadableLineOf({
  name,
  said,
}: {
  readonly name: string;
  readonly said: string;
},): string {
  return `its unit's state could not be read, so it is not resumed: ${name} (${said})`;
}

/**
 Reads the line a pass that names no round prints, so that a caller can tell such a pass from one that failed.

 @returns the line

 @example
 ```ts
 const line = nothingToResumeLineOf();
 ```
 */
export function nothingToResumeLineOf(): string {
  return 'nothing to resume';
}

/**
 Reads the line naming the batch list this pass wrote, which the loop reads and hands to the launcher.

 @param batch - the batch list's name, which is its name without the `batch-of-<day>-` prefix and its extension

 @returns the line

 @example
 ```ts
 const line = batchLineOf({ batch: 'rounds-resumed-at-131212-after-a-members-server-errors' },);
 ```
 */
export function batchLineOf({ batch, }: { readonly batch: string },): string {
  return `BATCH ${batch}`;
}

//endregion The lines the command prints
