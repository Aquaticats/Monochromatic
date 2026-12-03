/**
 The one line per assertion a check prints, and the failure that ends a check
 only after every assertion has been reported.

 A check that stops at its first failure cannot say what else is wrong, and a
 publish that fails on one name should name every divergence it found. So each
 assertion appends a line, the caller prints them all, and the check throws once,
 naming the failures.
 */

/**
 One assertion's result: what was compared, and whether it matched.
 */
export type VerifyLine = {
  readonly ok: boolean;
  readonly message: string;
};

/**
 A check that found at least one failed assertion.

 Carries the failures themselves, so a reader of the error sees what the printed
 lines said.
 */
export class VerifyFailedError extends Error {
  /**
   The assertions that failed, in the order they were reported.
   */
  readonly failures: readonly VerifyLine[];

  /**
   Build one failure from the assertions that did not hold.

   @internal

   @param failures - the failed assertions, each with its own message

   @param checked - how many assertions the check ran, for the message
   */
  constructor(
    failures: readonly VerifyLine[],
    checked: number,
  ) {
    super(
      `${failures.length} of ${checked} assertions failed:\n${
        failures.map(function toLine(line: VerifyLine,) {
          return `  ${line.message}`;
        },)
          .join('\n',)
      }`,
    );
    this.name = 'VerifyFailedError';
    this.failures = failures;
  }
}

/**
 Report one assertion, as the line a reader sees.

 @internal

 @param ok - whether the assertion held

 @param message - what was compared and, when it failed, both values

 @returns the line, tagged so a log of many lines can be read without colour

 @example
 ```ts
 const line = verifyLine({ ok: false, message: 'https://aquati.cat answers no-cache, not public' });
 ```
 */
export function verifyLine(
  {
    ok,
    message,
  }: {
    readonly ok: boolean;
    readonly message: string;
  },
): VerifyLine {
  return {
    ok,
    message: `${ok ? 'ok' : 'FAILED'} ${message}`,
  };
}

/**
 Throw when any of the reported assertions failed.

 @internal

 @param lines - every assertion's result, in the order they were checked

 @throws VerifyFailedError when at least one line failed, naming each

 @example
 ```ts
 assertVerifyLines(lines);
 ```
 */
export function assertVerifyLines(lines: readonly VerifyLine[],): void {
  /**
   The assertions that did not hold.
   */
  const failures = lines.filter(function failed(line: VerifyLine,) {
    return !line.ok;
  },);
  if (failures.length > 0) {
    throw new VerifyFailedError(
      failures,
      lines.length,
    );
  }
}
