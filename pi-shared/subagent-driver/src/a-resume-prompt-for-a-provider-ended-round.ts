/**
 The prompt a round is resumed with after a model provider's error ended its run: why it ended, what its worktree stands at, and what
 it does before going on.

 The words are the session's own, taken from the helper this command replaces, with two things read where the helper typed them: the
 moment the run ended comes from the summary's own mtime, so the day and the zone are the ones that run ended in, and the sentences
 about the standing rules point at the file that holds them as it stands rather than repeating the two the helper added on
 2026-11-30.

 @module
 */

/**
 How many digits a two-digit part of a time has.
 */
const TWO_DIGITS = 2;

/**
 How many minutes an hour holds, which a zone's offset is written in.
 */
const MINUTES_PER_HOUR = 60;

/**
 The zero-based month a date reports that the first month of a year stands one past.
 */
const MONTHS_COUNTED_FROM_ZERO = 1;

/**
 A moment as this machine's own time zone reads it, in the parts a line and a name are written with.
 */
export type LocalMoment = {
  /**
   The day, as `YYYY-MM-DD`.
   */
  readonly day: string;

  /**
   The time of day, as `HH:MM`.
   */
  readonly clock: string;

  /**
   The time of day without its separators, as `HHMMSS`.
   */
  readonly stamp: string;

  /**
   How far this zone stands from UTC, as `+HH:MM` or `-HH:MM`.
   */
  readonly offset: string;
};

/**
 Pads a number to two digits, which every part of a time is written in.

 @param value - the number

 @returns the number as two digits or more

 @example
 ```ts
 const hours = padded(9);
 ```
 */
function padded(value: number,): string {
  return String(value,)
    .padStart(
    TWO_DIGITS,
    '0',
    );
}

/**
 Reads a moment as this machine's own time zone writes it.

 @param milliseconds - the moment, in milliseconds since the epoch

 @returns the day, the clock time, the stamp and the offset

 @example
 ```ts
 const moment = localMomentOf({ milliseconds: Date.now() },);
 ```
 */
export function localMomentOf({ milliseconds, }: { readonly milliseconds: number },): LocalMoment {
  /**
   The moment as a date in this zone.
   */
  const at = new Date(milliseconds,);
  /**
   How far this zone stands east of UTC, in minutes, which is the negative of the distance the date reports.
   */
  const eastMinutes = -at.getTimezoneOffset();
  /**
   That distance without its sign.
   */
  const distance = Math.abs(eastMinutes,);
  /**
   The offset's sign, which a zone west of UTC writes as a minus.
   */
  const sign = (eastMinutes < 0) ? '-' : '+';
  /**
   The month as a reader counts it, which the date reports one lower.
   */
  const month = at.getMonth() + MONTHS_COUNTED_FROM_ZERO;
  return {
    day: `${String(at.getFullYear(),)}-${padded(month,)}-${padded(at.getDate(),)}`,
    clock: `${padded(at.getHours(),)}:${padded(at.getMinutes(),)}`,
    stamp: `${padded(at.getHours(),)}${padded(at.getMinutes(),)}${padded(at.getSeconds(),)}`,
    offset: `${sign}${padded(Math.trunc(distance / MINUTES_PER_HOUR,),)}:${padded(distance % MINUTES_PER_HOUR,)}`,
  };
}

/**
 Reads the prompt a resumed round is given: why its run ended, what its worktree stands at, and what it does before going on.

 @param ended - the clock time and the day its run ended at, with the zone

 @param why - the sentence naming what ended it

 @param where - the sentence naming the worktree and its branch's tip

 @returns the prompt

 @example
 ```ts
 const prompt = resumeAfterAProviderErrorPromptOf({ ended: '13:34 on 2026-11-30 (-05:00)', why, where },);
 ```
 */
export function resumeAfterAProviderErrorPromptOf({
  ended,
  why,
  where,
}: {
  readonly ended: string;
  readonly why: string;
  readonly where: string;
},): string {
  return `Your run ended at ${ended} because ${why}, not because anything of yours failed. Nothing in your task has changed, and nothing asks you to make up for the pause: the task wants the best result.

${where} Your scratch folder kept its \`keep/\` subfolder; if the rest of it is gone, make again whatever you need there.

Before you go on, look at where you stood: \`git status --short\` and \`git log --oneline -n 5\` in your worktree; the diff of what you had not committed; the files under your scratch folder's \`keep/\`; whether any note lies unread in your run folder's \`inbox/\`; and whether any command of yours still runs (stop what you no longer need, by its process number, and only what you started). Then commit what stands, saying in the message if it is unfinished, and merge \`origin/main\` into your branch, since rounds have merged since you started.

Read \`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md\` as it stands on \`origin/main\`: it holds the rules every Pi brief carries, and rules have been added to it since you started.

Then go on with your task from where you stood, and end with the report your brief asks for. Say in the report, in one line, that the run was ended by a provider's error and resumed.
`;
}
