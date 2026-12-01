/**
 One step of a rented gate's own run: its name, its length, and the line every reader takes its figures from.

 The gate on the workstation reports itself through a `systemd` unit's exit-status line and nextest's own summary; a rented
 run has neither, so each of its steps prints one line naming itself, how long it took and the status it ended with. That
 line is what the round's report quotes, and what a person reading the stream compares across two machines.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 The bound one step of this program is given, which is the gate's own hour for each of its two checks.

 Two hours: `native-gate-checks.ts` gives each of its two checks an hour and answers after both, and this run's steps are
 those two one after the other.
 */
export const rentedGateStepDeadlineMilliseconds: number = 7_200_000;

/**
 Milliseconds in one second, which is the unit a step's length is reported in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Hundredths in one whole, which is the precision a printed length keeps.
 */
const HUNDREDTHS_PER_WHOLE = 100;

/**
 One length in seconds, rounded to hundredths so a printed length is a reading rather than a display.

 @param milliseconds - the length, in milliseconds

 @returns the same length in seconds, at two decimal places

 @example
 ```ts
 secondsRounded({ milliseconds: 61_234 }); // 61.23
 ```
 */
export function secondsRounded({ milliseconds, }: { readonly milliseconds: number; },): number {
  /**
   The length in hundredths of a second, which is the unit the rounding happens in.
   */
  /**
   The length in whole seconds, before the rounding.
   */
  const seconds = milliseconds / MILLISECONDS_PER_SECOND;
  /**
   The same length counted in hundredths of a second, which is the unit the rounding happens in.
   */
  const hundredths = seconds * HUNDREDTHS_PER_WHOLE;
  /**
   The length in whole hundredths, which is the reading a person sees.
   */
  const rounded = Math.round(hundredths,);
  return rounded / HUNDREDTHS_PER_WHOLE;
}

/**
 One step of the run: its name, its length, and the status the program it ran exited with.
 */
export type StepReport = {
  /**
   The step's own name, as the report prints it.
   */
  readonly name: string;
  /**
   The step's length in seconds, rounded to hundredths.
   */
  readonly seconds: number;
  /**
   The status the step ended with.
   */
  readonly status: number;
};

/**
 The line one step prints, which is the line every reader of a rented gate's log takes its figures from.

 @param report - the step's own report

 @returns the line, as `stage <name>: <seconds> s, status <status>`

 @example
 ```ts
 stageLineOf({ report: { name: 'suite', seconds: 963.11, status: 1 } });
 ```
 */
export function stageLineOf({ report, }: { readonly report: StepReport; },): string {
  return `stage ${report.name}: ${String(report.seconds,)} s, status ${String(report.status,)}`;
}

/**
 Run one step and report how long it took.

 @param name - the step's own name, as the report prints it

 @param run - the step itself, which answers the status it ended with

 @returns the step's report, after its own line is printed

 @example
 ```ts
 const report = await stepOf({ name: 'suite', run: async () => 0 });
 ```
 */
export async function stepOf({
  name,
  run,
}: {
  readonly name: string;
  readonly run: () => Promise<number>;
},): Promise<StepReport> {
  /**
   The machine's clock when the step started.
   */
  const started = Date.now();
  /**
   The status the step ending with, which a step that could not start throws out of instead.
   */
  const status = await run();
  /**
   The step's report.
   */
  const report: StepReport = {
    name,
    seconds: secondsRounded({ milliseconds: Date.now() - started, }),
    status,
  };
  console.log(stageLineOf({ report, },),);
  return report;
}
