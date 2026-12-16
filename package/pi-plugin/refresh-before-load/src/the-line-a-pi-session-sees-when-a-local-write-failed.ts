/**
 Turns what `file-enforcer write --outputs local` answered into the one line a person sees, or silence for a healthy
 run.

 `file-enforcer` prints JSON lines on standard output, with its failures as `type: "error"` events
 (`package/file-enforcer/core-rust/src/event.rs`), so a diagnostic is read from there first and standard error is the
 fallback.

 @module
 */

import type {
  LocalGeneratedFilesRun,
} from './running-file-enforcer-write-of-local-outputs.ts';

//region Types

/**
 The first error event `file-enforcer` printed, or that it printed none.
 */
export type ErrorEventLookup =
  | {
    /**
     An error event was found.
     */
    readonly kind: 'found';

    /**
     Its stable diagnostic code, or the empty string when the event names none.
     */
    readonly code: string;

    /**
     Its message, or its own line when the event names none.
     */
    readonly message: string;
  }
    | {
    /**
     No line on standard output was an error event.
     */
      readonly kind: 'no-error';
    };

//endregion Types

/**
 Turns newline, carriage return and tab characters into spaces and trims the ends, so a line stays one line.

 @param text - the text to make one line

 @returns the text without a line break, trimmed

 @example
 ```ts
 oneLine('first\nsecond'); // 'first second'
 ```
 */
function oneLine(text: string,): string {
  return text
    .replaceAll(
    '\n',
    ' ',
    )
    .replaceAll(
    '\r',
    ' ',
    )
    .replaceAll(
    '\t',
    ' ',
    )
    .trim();
}

/**
 Reads the first error event `file-enforcer` printed, whose message names what went wrong.

 @param stdout - what the program printed on standard output, JSON lines only

 @returns the first error event's message and code, or that it printed none

 @example
 ```ts
 errorEventIn({ stdout: '{"type":"error","code":"config-syntax","message":"…"}\n' });
 ```
 */
export function errorEventIn({ stdout, }: { readonly stdout: string; },): ErrorEventLookup {
  for (const line of stdout.split('\n',)) {
    /**
     The line without padding.
     */
    const trimmed = line.trim();
    if (trimmed === '')
      continue;
    /**
     What this line parsed to, when it is JSON.
     */
    const parsed = parsedJsonOf({ text: trimmed, },);
    if (parsed.kind === 'not-json')
      continue;
    if ((typeof parsed.value) !== 'object')
      continue;
    if (parsed.value === null)
      continue;
    if ((!('type' in parsed.value)) || (parsed.value
      .type
      !== 'error'))
      continue;
    /**
     The diagnostic code, when the event names one.
     */
    const code = (('code' in parsed.value) && ((typeof parsed.value
      .code) === 'string'))
      ? parsed.value
        .code
      : '';
    /**
     The diagnostic message, when the event names one.
     */
    const message = (('message' in parsed.value) && ((typeof parsed.value
      .message) === 'string'))
      ? parsed.value
        .message
      : trimmed;
    return {
      kind: 'found',
      code,
      message,
    };
  }
  return { kind: 'no-error', };
}

/**
 Parses one line as JSON, telling a syntax error apart from a value.

 @param text - the line to parse

 @returns the parsed value, or that the line was not JSON

 @example
 ```ts
 parsedJsonOf({ text: '{"type":"error"}' });
 ```
 */
function parsedJsonOf({ text, }: { readonly text: string; },):
  | {
    readonly kind: 'json';
    readonly value: unknown;
  }
    | { readonly kind: 'not-json'; } {
  try {
    return {
      kind: 'json',
      value: JSON.parse(text,),
    };
  }
  catch (error) {
    if (error instanceof SyntaxError)
      return { kind: 'not-json', };
    throw error;
  }
}

/**
 Takes the first non-empty line of a text, so a failure stays one readable line.

 @param text - what a program printed

 @returns the first non-empty trimmed line, or the empty string

 @example
 ```ts
 firstNonEmptyLine({ text: '\nfirst\nsecond' }); // 'first'
 ```
 */
function firstNonEmptyLine({ text, }: { readonly text: string; },): string {
  for (const line of text.split('\n',)) {
    /**
     The line without padding.
     */
    const trimmed = line.trim();
    if (trimmed !== '')
      return trimmed;
  }
  return '';
}

/**
 Builds the one line a person sees for a run that did not succeed, and the empty string for a healthy run.

 @param root - the checkout the write ran in

 @param run - what the write answered

 @returns one line naming the checkout and what failed, or the empty string when the run was clean

 @example
 ```ts
 warningLineOf({ root: '/repo', run: { ran: true, status: 0, stdout: '', stderr: '' } }); // ''
 ```
 */
export function warningLineOf({
  root,
  run,
}: {
  readonly root: string;
  readonly run: LocalGeneratedFilesRun;
},): string {
  if (run.ran && (run.status === 0))
    return '';
  if (!run.ran) {
    return oneLine(
      `Local generated files in ${root} may be older than their sources: ${run.problem}.`
        + ' Install file-enforcer and run `file-enforcer write --outputs local` in that folder.',
    );
  }
  /**
   The first diagnostic `file-enforcer` printed, which its JSON lines carry.
   */
  const diagnostic = errorEventIn({ stdout: run.stdout, },);
  /**
   What the failed run said, falling back to the streams when it printed no diagnostic.
   */
  const reason = diagnostic.kind === 'found'
    ? `${diagnostic.message}${diagnostic.code === '' ? '' : ` [${diagnostic.code}]`}`
    : (firstNonEmptyLine({ text: run.stderr, })
      || firstNonEmptyLine({ text: run.stdout, })
      || 'it printed nothing');
  return oneLine(
    `Local generated files in ${root} may be older than their sources:`
      + ` \`file-enforcer write --outputs local\` ended with status ${String(run.status,)}: ${reason}.`
      + ' Run `file-enforcer write --outputs local` in that folder to see every message and repair it.',
  );
}
