/**
 Opening sentence of each wording reminder.

 Each reminder starts with one sentence that names its trigger. The decision emits that
 sentence, and the once-per-turn scan in `reminder-history.ts` looks for the same sentence in
 the transcript, so both read it from here and cannot drift apart.

 @module
 */

/**
 Opening sentence of the reminder for an uncertainty phrase.
 
 @param phrase - phrase that matched
 
 @returns the sentence the reminder opens with
 
 @example
 ```ts
 uncertaintyLead('probably'); // 'Your response contains uncertain language ("probably").'
 ```
 */
function uncertaintyLead(phrase: string,): string {
  return `Your response contains uncertain language ("${phrase}").`;
}

/**
 Shared opening sentence of every admitted-gap reminder.
 
 It carries no phrase, so the once-per-turn scan matches it for every member of the family and one
 raised gap quietens the rest of the family for the turn.
 */
const ADMITTED_GAP_LEAD = 'Your reply says a check was skipped.' as const;

/**
 Opening sentence shared by every admitted-gap reminder.
 
 @returns the sentence every admitted-gap reminder opens with
 
 @example
 ```ts
 admittedGapLead(); // 'Your reply says a check was skipped.'
 ```
 */
function admittedGapLead(): string {
  return ADMITTED_GAP_LEAD;
}

/**
 Builds the block reason for an admitted-gap phrase, naming the phrase after its shared opening.
 
 @param phrase - admitted-gap phrase that matched
 
 @returns reminder sentences, the first of which is {@link admittedGapLead}
 
 @example
 ```ts
 admittedGapReminder('i have not rerun')[0]; // 'Your reply says a check was skipped.'
 ```
 */
function admittedGapReminder(phrase: string,): readonly string[] {
  return [
    admittedGapLead(),
    `It matched "${phrase}".`,
    'Run the check now, or say in the reply that it was skipped on purpose and why.',
  ];
}

/**
 Opening sentence of the reminder for an uncited categorical dismissal.

 @param phrase - dismissal phrase that matched

 @returns the sentence the reminder opens with

 @example
 ```ts
 dismissalLead("project doesn't use"); // 'Your response contains an uncited categorical dismissal ("project doesn\'t use").'
 ```
 */
function dismissalLead(phrase: string,): string {
  return `Your response contains an uncited categorical dismissal ("${phrase}").`;
}

/**
 Opening sentence of the reminder for a trailing question to the user.

 @param sentence - the question sentence that matched

 @returns the sentence the reminder opens with

 @example
 ```ts
 questionLead('Want me to commit?'); // 'Your response ends with a question to the user ("Want me to commit?").'
 ```
 */
function questionLead(sentence: string,): string {
  return `Your response ends with a question to the user ("${sentence}").`;
}

export {
  ADMITTED_GAP_LEAD,
  admittedGapLead,
  admittedGapReminder,
  dismissalLead,
  questionLead,
  uncertaintyLead,
};
