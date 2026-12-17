/**
 The two bars a program that belongs to an agent crosses before the watch names it as spinning, with the measurements they stand
 on.

 Measured by script from the finished transient scopes in this machine's user journal over 2026-12-16 and 2026-12-17: 16,431
 scopes finished, 10,691 of them building, testing, linting or running a task. The busiest finished build (`mise run build`) ran
 35.8 minutes at 3.48 processors on average, and the longest ran 36.8 minutes at 0.46; the longest test suite ran 190.3 minutes at
 0.22. The highest average of any finished build or test lasting ten minutes or more, and of any finished lint outside the
 incident linters, was 3.60 processors over 15.1 minutes of whole-tree `monochromatic-lint`. A short conformance test averaged
 17.91 processors for 11.5 seconds. The incident linter averaged 16.64 processors for 34.4 minutes, and the four linters together
 held 25 of 30 threads (about 6.25 processors each). Five processors for ten minutes stands above every finished build and test and
 below every one of those linters, because both bars must be passed.

 @module
 */

/**
 The average number of processors a program must use for the watch to name it.
 */
export const BUSY_PROCESSOR_AVERAGE = 5;

/**
 The number of seconds a program must have kept that average before the watch names it: ten minutes.
 */
export const BUSY_PROCESSOR_SECONDS = 600;

/**
 The variable that gives a test or a demonstration bars of its own for the average.
 */
export const BUSY_PROCESSOR_AVERAGE_VARIABLE = 'PI_RUNS_BUSY_PROCESSORS';

/**
 The variable that gives a test or a demonstration a duration of its own.
 */
export const BUSY_PROCESSOR_SECONDS_VARIABLE = 'PI_RUNS_BUSY_SECONDS';

/**
 The two bars one watch judges a program against.
 */
export type BusyProcessBars = {
  /**
   The average number of processors a program must pass.
   */
  readonly averageProcessors: number;

  /**
   The seconds a program must have kept that average.
   */
  readonly seconds: number;
};

/**
 Reads a positive number from the environment, or the shipped default.

 @param environment - the command's own environment

 @param name - the variable's name

 @param fallback - the default when the variable names no positive finite number

 @returns the number, or the default

 @example
 ```ts
 const value = positiveNumberOr({ environment: process.env, name: 'PI_RUNS_BUSY_PROCESSORS', fallback: 5, });
 ```
 */
function positiveNumberOr({
  environment,
  name,
  fallback,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly name: string;
  readonly fallback: number;
},): number {
  /**
   What the environment named, when it named anything.
   */
  const named = environment[name];
  if ((named === undefined) || (named.trim() === '')) {
    return fallback;
  }
  /**
   The number the variable named.
   */
  const value = Number(named,);
  return ((Number.isFinite(value,)) && (value > 0)) ? value : fallback;
}

/**
 Reads the bars the watch uses, from the environment when it names usable values and from the shipped constants otherwise.

 @param environment - the watch command's own environment

 @returns the two bars

 @example
 ```ts
 const bars = busyProcessBarsOf({ environment: process.env, });
 ```
 */
export function busyProcessBarsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): BusyProcessBars {
  return {
    averageProcessors: positiveNumberOr({
      environment,
      name: BUSY_PROCESSOR_AVERAGE_VARIABLE,
      fallback: BUSY_PROCESSOR_AVERAGE,
    },),
    seconds: positiveNumberOr({
      environment,
      name: BUSY_PROCESSOR_SECONDS_VARIABLE,
      fallback: BUSY_PROCESSOR_SECONDS,
    },),
  };
}
