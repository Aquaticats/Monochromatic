/**
 The lines one rented branch check prints from a step's output, in the scratch script's own fields and Python spacing.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 One step that made the run red, as the scratch script kept it.
 */
export type RedStep = {
  /**
   The action word, such as `check` or `test:binary`.
   */
  readonly what: string;
  /**
   The filter words the action was given.
   */
  readonly words: readonly string[];
};

/**
 The lines of a red step's output that name an error or a refusal.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the three fixed spellings a compiler or refusal writes cannot be combined by one string API; input: one line of one step's output; backtracking: three literal alternatives, so no repetition nests
const ERROR_LINE = /(?:^error|rror:|refus)/u;

/**
 The words a landing log line is kept by, as the scratch script filtered them.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the words are a fixed list of verdict words and the substring rror, which no single string API matches; input: one line of a landing log; backtracking: every alternative is a literal, so no repetition nests
const LANDING_LOG_LINE = /(?: exit |LANDED|RED|NOT|STOPPED|rror)/u;

/**
 Every line of a landing log with its own ending, as Python's `splitlines(True)` gives them.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why: lines with their endings are one greedy line body followed by either a newline or the end, which split loses the endings of; input: one landing command's combined output; backtracking: one line-bounded class and one fixed alternation, so no repetition nests
const A_LINE_WITH_ITS_ENDING = /[^\n]*\n|[^\n]+$/gu;

/**
 How many characters one error excerpt line keeps.
 */
const ERROR_LINE_WIDTH = 260;

/**
 How many characters of the joined error excerpt a red step prints.
 */
const ERROR_EXCERPT_WIDTH = 1_500;

/**
 How many characters one landing log line keeps.
 */
const LANDING_LINE_WIDTH = 330;

/**
 How many trailing characters of the joined landing summary are printed.
 */
const LANDING_SUMMARY_WIDTH = 2_600;

/**
 Nextest's longest failure list one step line prints.
 */
const PRINTED_FAILURES = 8;

/**
 One string as Python's `repr` writes it.

 @param value - the text to write

 @returns the quoted literal Python's `repr` writes
 */
function pythonStringReprOf({ value, }: { readonly value: string; },): string {
  /**
   Whether the literal uses double quotes, which Python chooses when the text holds a single quote and no double quote.
   */
  const useDouble = value.includes('\'',) && (!value.includes('"',));
  /**
   The quote character the literal uses.
   */
  const quote = useDouble ? '"' : '\'';
  /**
   The escaped body.
   */
  const body = value
    .replaceAll(
    '\\',
    String.raw`\\`,
    )
    .replaceAll(
    quote,
    `\\${quote}`,
    )
    .replaceAll(
    '\n',
    String.raw`\n`,
    )
    .replaceAll(
    '\r',
    String.raw`\r`,
    )
    .replaceAll(
    '\t',
    String.raw`\t`,
    );
  return `${quote}${body}${quote}`;
}

/**
 A list of strings as Python's `repr` writes it.

 @param items - the strings the list holds

 @returns the list literal

 @example
 ```ts
 pythonListReprOf({ items: ['Summary',], }); // "['Summary']"
 ```
 */
export function pythonListReprOf({ items, }: { readonly items: readonly string[]; },): string {
  return `[${items.map(function one(item: string,): string {
    return pythonStringReprOf({ value: item, },);
  },)
    .join(', ',)}]`;
}

/**
 One failure tuple as Python's `repr` writes it.

 @param red - one red step

 @returns the tuple literal
 */
function pythonRedTupleOf({ red, }: { readonly red: RedStep; },): string {
  /**
   The values the tuple holds: the action and its filter words.
   */
  const items = [
    red.what,
    ...red.words,
  ];
  /**
   The comma Python writes after the one value of a one-value tuple.
   */
  const oneValueComma = items.length === 1 ? ',' : '';
  return `(${items.map(function one(item: string,): string {
    return pythonStringReprOf({ value: item, },);
  },)
    .join(', ',)}${oneValueComma})`;
}

/**
 The line the command prints when one or more steps were red.

 @param red - every red step, in the order the steps were recorded

 @returns the sentence `NOT LANDED, red at Beam:` and the Python tuple list of the red steps

 @example
 ```ts
 redMessageOf({ red: [{ what: 'test', words: ['',], },], }); // "NOT LANDED, red at Beam: [('test', '')]"
 ```
 */
export function redMessageOf({ red, }: { readonly red: readonly RedStep[]; },): string {
  return `NOT LANDED, red at Beam: [${red.map(function one(step: RedStep,): string {
    return pythonRedTupleOf({ red: step, },);
  },)
    .join(', ',)}]`;
}

/**
 The time one step line starts with, in the local clock's hours, minutes and seconds.

 @param date - the moment the line is printed

 @returns the time as `HH:MM:SS`

 @example
 ```ts
 timeTextOf({ date: new Date(2026, 0, 1, 9, 5, 7), }); // '09:05:07'
 ```
 */
export function timeTextOf({ date, }: { readonly date: Date; },): string {
  return [
    String(date.getHours(),)
      .padStart(
      2,
      '0',
      ),
    String(date.getMinutes(),)
      .padStart(
      2,
      '0',
      ),
    String(date.getSeconds(),)
      .padStart(
      2,
      '0',
      ),
  ].join(':',);
}

/**
 The one line a step prints, in the scratch script's own fields and spacing.

 @param time - the local time text the line begins with

 @param machine - the machine slot, `r1` or `r2`

 @param what - the action word, such as `check` or `test:binary`

 @param filterWords - the filter words the action was given

 @param status - the action's exit status

 @param seconds - how many whole seconds the call took

 @param summaryLines - every summary sentence the output carried

 @param failed - every failure name its output named

 @param newFailed - the failure names no known pattern excused

 @returns the line, without its newline

 @example
 ```ts
 stepLineOf({ time: '09:05:07', machine: 'r1', what: 'check', filterWords: [], status: 0, seconds: 12, summaryLines: [], failed: [], newFailed: [], });
 ```
 */
export function stepLineOf({
  time,
  machine,
  what,
  filterWords,
  status,
  seconds,
  summaryLines,
  failed,
  newFailed,
}: {
  readonly time: string;
  readonly machine: string;
  readonly what: string;
  readonly filterWords: readonly string[];
  readonly status: number;
  readonly seconds: number;
  readonly summaryLines: readonly string[];
  readonly failed: readonly string[];
  readonly newFailed: readonly string[];
},): string {
  /**
   The last summary sentence as a one-item list, or nothing when the step printed none.
   */
  const summaryText = summaryLines.length === 0
    ? ''
    : pythonListReprOf({ items: [summaryLines.at(-1,) ?? '',], },);
  /**
   The known-failure count, printed only when the output named a failure at all.
   */
  const failedKnownText = failed.length === 0
    ? ''
    : `failed and known: ${String(failed.length - newFailed.length,)}`;
  return [
    time,
    machine,
    what,
    ...filterWords,
    '| exit',
    String(status,),
    `after ${String(seconds,)} s |`,
    summaryText,
    failedKnownText,
    pythonListReprOf({ items: newFailed.slice(
      0,
      PRINTED_FAILURES,
    ), },),
  ].join(' ',);
}

/**
 The short excerpt a red step prints: its error and refusal lines, each cut to a fixed width, and the last part of the
 joined lines.

 @param text - the masked output of the step

 @returns the excerpt, empty text when no line matched

 @example
 ```ts
 errorExcerptOf({ text: 'error: test run failed\n' }); // 'error: test run failed'
 ```
 */
export function errorExcerptOf({ text, }: { readonly text: string; },): string {
  /**
   The error lines, each cut to its own width.
   */
  const lines = text.split('\n',)
    .filter(function namesAnError(line: string,): boolean {
      return ERROR_LINE.test(line,);
    },)
    .map(function cut(line: string,): string {
      return line.slice(
        0,
        ERROR_LINE_WIDTH,
      );
    },);
  return lines.join('\n',)
    .slice(-ERROR_EXCERPT_WIDTH,);
}

/**
 The part of a landing log the command prints after its heading: lines that name an exit, a verdict or an error, each
 cut to its own width, and the trailing part of their join.

 @param text - the landing command's combined output

 @returns the filtered summary

 @example
 ```ts
 landingSummaryOf({ text: 'jobs exit 0 \nother\nLANDED topic\n', }); // 'jobs exit 0 \nLANDED topic\n'
 ```
 */
export function landingSummaryOf({ text, }: { readonly text: string; },): string {
  /**
   Every line with its own line ending, as Python's `splitlines(True)` gives them.
   */
  const lines = text.match(A_LINE_WITH_ITS_ENDING,) ?? [];
  return lines
    .filter(function isKept(line: string,): boolean {
      return LANDING_LOG_LINE.test(line,);
    },)
    .map(function cut(line: string,): string {
      return line.slice(
        0,
        LANDING_LINE_WIDTH,
      );
    },)
    .join('',)
    .slice(-LANDING_SUMMARY_WIDTH,);
}
