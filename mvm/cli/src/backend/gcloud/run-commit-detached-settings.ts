/**
 Settings and small helpers of the detached Google Cloud stream: the SSH
 keep-alive options, the bounded time without a record, and the last-lines
 reader used in a give-up sentence.

 @module
 */

//region Constants

/**
 Environment variable overriding the bounded time without a record before the
 stream gives up, in milliseconds, for tests; invalid or non-positive values
 keep the default.
 */
export const GCLOUD_STREAM_GIVE_UP_ENV = 'MVM_GCLOUD_STREAM_GIVE_UP_MS';

/**
 Bounded time without a record before the stream gives up, in milliseconds.

 Two minutes matches the measured SSH readiness bound of 120 seconds
 (31.335 s first answer times 3.8, `run-commit-ssh-ready.ts`): once the machine
 answers readiness, a stream attempt that carries no record for that long is
 not waited on for ever.
 */
const STREAM_GIVE_UP_MS = 120_000;

/**
 Seconds between OpenSSH's own signs of life, which keep a silent streamed
 command's session from looking idle to a relay on the way.

 Measured against a silent Amazon Session Manager session with
 `ServerAliveInterval=30` and `ServerAliveCountMax=20` that held for 4,200
 seconds on this computer (`ssh-through-session.ts` on
 `feat/mvm-cli-aws-makes-reaches-and-ends-a-machine`), so this computer's
 firewall ends no silent connection as such, and against three silent Google
 Cloud sessions that broke off after 19 to 21 minutes on 2026-12-25, whose
 `gcloud compute ssh` call passed no keep-alive option.
 */
const STREAM_ALIVE_INTERVAL_SECONDS = 15;

/**
 Unanswered signs of life after which a streamed connection is taken as dead:
 three messages of fifteen seconds, so a dead connection is noticed within 45
 seconds while a silent command keeps its session open.
 */
const STREAM_ALIVE_COUNT_MAX = 3;

/**
 Lines of SSH standard error kept for a give-up sentence.
 */
const LAST_STDERR_LINES = 8;

/**
 Characters of SSH standard error kept for a give-up sentence.
 */
const LAST_STDERR_CHARACTERS = 2_000;

//endregion Constants

//region Helpers

/**
 Reads the bounded time without a record from {@link GCLOUD_STREAM_GIVE_UP_ENV}
 or the default.

 @returns milliseconds

 @example
 ```ts
 streamGiveUpMs(); // 120_000 without the variable
 ```
 */
export function streamGiveUpMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_STREAM_GIVE_UP_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : STREAM_GIVE_UP_MS;
}

/**
 The OpenSSH options a streamed connection passes to keep a silent command's
 session alive and to notice a dead one.

 @returns OpenSSH option tokens

 @example
 ```ts
 const options = streamSshKeepAliveOptions();
 ```
 */
export function streamSshKeepAliveOptions(): readonly string[] {
  return [
    '-o',
    `ServerAliveInterval=${String(STREAM_ALIVE_INTERVAL_SECONDS,)}`,
    '-o',
    `ServerAliveCountMax=${String(STREAM_ALIVE_COUNT_MAX,)}`,
  ];
}

/**
 Keeps the last lines of one attempt's standard error, bounded in lines and
 characters, for a final give-up message.

 @param text - standard error read so far

 @returns its last non-empty lines

 @example
 ```ts
 lastStderrLines('a\nb\n'); // 'a\nb'
 ```
 */
export function lastStderrLines(text: string,): string {
  /**
   Non-empty trimmed lines.
   */
  const lines = text.split('\n',)
    .map(function trimmed(line,) {
      return line.trimEnd();
    },)
    .filter(function present(line,) {
      return line.trim() !== '';
    },);
  return lines.slice(-LAST_STDERR_LINES,)
    .join('\n',)
    .slice(-LAST_STDERR_CHARACTERS,);
}

//endregion Helpers
