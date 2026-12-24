/**
 The words printed for one storage: what a person notices first, then the counts.

 @packageDocumentation
 */

/**
 Fields of a result that are times or counts a person can judge, in the order they are printed.
 */
const PRINTED: readonly string[] = [
  'coldListMs',
  'secondColdListMs',
  'warmListMs',
  'clickToSoundWhileMeasuringMs',
  'clickToSoundAfterRestartMs',
  'secondStartStillMeasuring',
  'recordingWhileMeasuring',
  'gaps',
  'underrunLineCount',
  'keyMedianMs',
  'keyMaxMs',
  'keysUnanswered',
  'sweepEndedMs',
  'measured',
  'remeasured',
  'quit',
  'secondQuit',
  'quitOverSilentDrive',
  'facts',
  'fetchedBytesFirstStart',
  'bytesReadByTwoThreads',
  'musicOpensFirstStart',
  'musicOpensSecondStart',
  'fsyncsFirstStart',
  'fsyncsSecondStart',
  'block',
  'waitedOnForList',
  'waitedOnForClick',
  'slowKeys',
];

/**
 Formats one storage's result. No figure is judged: no owner's decision or measurement gives a limit yet.

 @param result - the guest's result
 
 @returns lines ending in a newline

 @example
 ```ts
 describeResult({ storage: 'control', coldListMs: 120, },);
 ```
 */
export function describeResult(result: Readonly<Record<string, unknown>>,): string {
  return [
    `## ${String(result.storage,)}`,
    ...PRINTED.filter(function present(field,): boolean {
      return field in result;
    },)
      .map(function line(field,): string {
        return `${field}: ${JSON.stringify(result[field],)}`;
      },),
    '',
  ].join('\n',);
}
