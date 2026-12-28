/**
 Readers of the log lines a red release check keeps: nextest's `FAIL` and `Summary` lines, and the gate's stage and
 PID-namespace control lines.

 @module
 */

/**
 Split a log into lines, without the carriage return some runners keep.

 @param text - log text

 @returns the lines
 */
function linesOf(text: string): readonly string[] {
  return text.split('\n')
    .map(function withoutCarriageReturn(line) {
      return line.replaceAll(
        '\r',
        '',
      );
    });
}

/**
 Red test names of a nextest log, in the order its `FAIL` lines name them, each once.

 A nextest line after its timestamp reads `FAIL [ 0.3s] ( 617/3411) <binary> <test>`, with an optional trailing note in
 parentheses when the binary did not finish a share. The test name is what follows the binary's token; a line without
 that token keeps its whole text.

 @param text - a nextest log or job log

 @returns the red test names, without duplicates

 @example
 ```ts
 parseNextestFailures('     FAIL [ 0.3s] (1/2) crate a::test\n');
 ```
 */
export function parseNextestFailures(text: string): readonly string[] {
  /**
   Names seen so far, in order.
   */
  const names: string[] = [];
  for (const line of linesOf(text)) {
    /**
     What follows the test's position on a nextest fail line.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one nextest FAIL line with fixed bracketed duration and position, read from a bounded run log; bounded character classes with no nested repetition.
    const match = /FAIL\s+\[\s*[^\]]*\]\s*\(\s*[^)]*\)\s*(?<rest>.*)$/u.exec(line);
    if (match === null)
      continue;
    /**
     The match's capture groups.
     */
    const { groups } = match;
    /**
     The captured text before trimming.
     */
    const captured = groups === undefined ? '' : (groups.rest ?? '');
    /**
     The line's text without any trailing note in parentheses.
     */
    let rest = captured.trim();
    /**
     Where a trailing note in parentheses starts.
     */
    const noteAt = rest.indexOf(' (');
    if (noteAt !== (-1))
      rest = rest.slice(
        0,
        noteAt
      )
        .trim();
    /**
     Where the binary's token ends.
     */
    const spaceAt = rest.indexOf(' ');
    /**
     The test name, which is everything after the binary's token when one is there.
     */
    const name = (spaceAt === (-1) ? rest : rest.slice(spaceAt + 1)).trim();
    if ((name !== '') && (!names.includes(name)))
      names.push(name);
  }
  return names;
}

/**
 The last `Summary` line of a nextest log, without its `Summary` keyword and duration, or an empty text when it has none.

 @param text - a nextest log or job log

 @returns what the last summary said, such as `3411 tests run: 3407 passed, 4 failed, 0 skipped`

 @example
 ```ts
 parseNextestSummary('     Summary [ 88.1s] 2 tests run: 1 passed, 1 failed\n');
 ```
 */
export function parseNextestSummary(text: string): string {
  /**
   The last summary line's text.
   */
  let summary = '';
  for (const line of linesOf(text)) {
    /**
     What follows the `Summary` keyword and its bracketed duration.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one nextest Summary line with a fixed bracketed duration, read from a bounded run log; linear character classes.
    const match = /Summary\s+\[[^\]]*\]\s*(?<rest>.*)$/u.exec(line);
    if (match !== null) {
      /**
       The match's capture groups.
       */
      const { groups } = match;
      /**
       The captured text before trimming.
       */
      const captured = groups === undefined ? '' : (groups.rest ?? '');
      summary = captured.trim();
    }
  }
  return summary;
}

/**
 Red stages and PID-namespace control tests named by the gate's log.

 @param text - `rented-gate.log`

 @returns the red test names and stage names, each list without duplicates, in log order

 @example
 ```ts
 parseGateFailures('1798450624 stage compile: 267.8 s, status 100\n');
 ```
 */
export function parseGateFailures(text: string): {
  readonly tests: readonly string[];
  readonly stages: readonly string[];
} {
  /**
   Red test names.
   */
  const tests: string[] = [];
  /**
   Red stage names.
   */
  const stages: string[] = [];
  for (const line of linesOf(text)) {
    /**
     The line without its leading Unix timestamp.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one gate log line's fixed leading Unix timestamp; fixed repetition over one short line.
    const withoutTimestamp = line.replace(
      /^\d+\s+/u,
      '',
    );
    /**
     A PID-namespace control that failed.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one gate log line naming a failed control with its note in parentheses; lazy class bounded by the first parenthesis.
    const control = /^PID NAMESPACE CONTROL FAILED:\s*(?<name>.+?)\s*\(/u.exec(withoutTimestamp);
    if (control !== null) {
      /**
       The control's capture groups.
       */
      const { groups: controlGroups } = control;
      /**
       The captured control name before trimming.
       */
      const captured = controlGroups === undefined ? '' : (controlGroups.name ?? '');
      /**
       The control test's name.
       */
      const name = captured.trim();
      if ((name !== '') && (!tests.includes(name)))
        tests.push(name);
      continue;
    }
    /**
     A stage's report or refusal.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one gate log line naming a stage and its report; two bounded character classes separated by a colon.
    const stage = /^stage (?<name>[^:]+):\s*(?<detail>.*)$/u.exec(withoutTimestamp);
    if (stage === null)
      continue;
    /**
     The stage's capture groups.
     */
    const { groups: stageGroups } = stage;
    /**
     The captured stage name before trimming.
     */
    const capturedName = stageGroups === undefined ? '' : (stageGroups.name ?? '');
    /**
     The captured stage detail before trimming.
     */
    const capturedDetail = stageGroups === undefined ? '' : (stageGroups.detail ?? '');
    /**
     Stage name.
     */
    const name = capturedName.trim();
    /**
     Everything the line says after the stage's name.
     */
    const detail = capturedDetail.trim();
    /**
     The status the line names, when it names one.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: the fixed word `status` and one signed integer on a gate stage line; linear.
    const status = /status\s+(?<code>-?\d+)\b/u.exec(detail);
    /**
     Whether the refusal phrase names a stage that is not green.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one refusal phrase among a fixed set of words on a gate stage line; alternation of fixed literals.
    const refusalPhrase = /not green|never began|left no|failed|error/iu.test(detail);
    /**
     The status match's capture groups.
     */
    const statusGroups = status === null ? undefined : status.groups;
    /**
     The status code the line names.
     */
    const code = statusGroups === undefined ? undefined : statusGroups.code;
    /**
     Whether this line marks the stage red.
     */
    const red = code === undefined
      ? refusalPhrase
      : Number(code) !== 0;
    if (name === '')
      continue;
    if (!red)
      continue;
    if (stages.includes(name))
      continue;
    stages.push(name);
  }
  return {
    tests,
    stages,
  };
}
