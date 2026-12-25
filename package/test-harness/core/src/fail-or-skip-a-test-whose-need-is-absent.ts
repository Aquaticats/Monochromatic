/**
 What a test needs and may not find, and what a run does about it: the test fails and names what is missing, and is passed
 over only when the run states, through that need's own variable, that it knows. A test that returned early instead was
 counted as passed although it had checked nothing.

 A passed-over test is a `[SKIP]` line of the harness, which names the test, what is missing and the variable. A variable
 states its absence by being set to anything but the empty text. A statement covers an absence only: a test whose need is
 there runs, whatever the run states.

 Each package names its own variables, one for each thing its tests may lack, and says how a run goes on without one.

 @module
 */

/**
 One thing a test needs that was not found.
 */
export type Lack = {
  /**
   What is missing, in words a person can act on, with what was answered when something was asked.
   */
  readonly reason: string;

  /**
   The variable through which a run states that it knows of this absence.
   */
  readonly variable: string;
};

/**
 What a probe of one need answers: nothing when the need is there.
 */
export type NeedProbe = {
  /**
   What is missing, when something is.
   */
  readonly lack?: Lack;
};

/**
 The part of the failure that differs from one package's tests to another's.
 */
type HowToGoOn = {
  /**
   Sentences that say what to do about the absence, given the variable that states it.
   */
  readonly howToGoOn: (variable: string,) => string;
};

/**
 A test needs something this run does not have, and the run did not state that it knows.
 */
export class NeedAbsentError extends Error {
  /**
   Names what is missing and how to go on.

   @param lack - what is missing and its variable

   @param howToGoOn - what the caller says to do about the absence
   */
  public constructor({
    lack,
    howToGoOn,
  }: HowToGoOn & { readonly lack: Lack; },) {
    super(`this test checked nothing, because ${lack.reason}. ${howToGoOn(lack.variable,)}`,);
    this.name = 'NeedAbsentError';
  }
}

/**
 The `skip` and `fn` of a test that needs something of its run, to be spread into `it`.

 @param lack - what was found missing, or nothing when the test has what it needs

 @param howToGoOn - what the failure says to do about an absence the run did not state

 @param fn - the test's body, which runs only when nothing is missing

 @returns the body itself when nothing is missing, a skip with its reason when the run states the absence, and otherwise a body
 that fails naming what is missing

 @example
 ```ts
 it({ name: 'asks the manager', ...testWithItsNeeds({ ...await managerProbe(), howToGoOn, fn: async () => {}, },), },);
 ```
 */
export function testWithItsNeeds({
  lack,
  howToGoOn,
  fn,
}: NeedProbe & HowToGoOn & { readonly fn: () => Promise<void> },): {
  readonly skip: boolean | string;
  readonly fn: () => Promise<void>;
} {
  if (lack === undefined) {
    return {
      skip: false,
      fn,
    };
  }
  if ((process.env[lack.variable] ?? '') !== '') {
    return {
      skip: `${lack.reason}; passed over because ${lack.variable} states that this run knows`,
      fn,
    };
  }
  return {
    skip: false,
    fn: function failForWhatIsMissing(): Promise<void> {
      throw new NeedAbsentError({
        lack,
        howToGoOn,
      },);
    },
  };
}
