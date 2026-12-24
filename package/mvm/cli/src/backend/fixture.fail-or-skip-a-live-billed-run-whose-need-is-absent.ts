/**
 What a live, billed test needs and may not find, and what a run does about it: the test fails and names what is missing. A test
 that compared a constant with itself and returned instead was counted as passed although it had made no machine.

 The tasks started by name to make a billed machine (`test.hetzner`, `test.gcloud`, `test.ovh`) always fail without what they
 need: they forward none of the variables of this file. A run that reaches these files another way, such as unit test discovery
 with `--all`, fails too, and is passed over only when it states through the need's own variable that it knows of the absence. A
 passed-over test is a `[SKIP]` line of the harness, which names the test, what is missing and the variable. A variable states its
 absence by being set to anything but the empty text.

 A statement covers an absence only: a test whose need is there runs, whatever the run states.

 @module
 */

//region The variables a run states an absence through

/**
 States that this run has no Hetzner Cloud token.
 */
export const HCLOUD_TOKEN_ABSENT_VARIABLE = 'MVM_HCLOUD_TOKEN_ABSENT_ACKNOWLEDGED';

/**
 States that this run has no permission to make a billed Google Cloud machine.
 */
export const GCLOUD_PERMISSION_ABSENT_VARIABLE = 'MVM_GCLOUD_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED';

/**
 States that this run lacks some of the OVHcloud keys.
 */
export const OVH_KEYS_ABSENT_VARIABLE = 'MVM_OVH_KEYS_ABSENT_ACKNOWLEDGED';

//endregion The variables a run states an absence through

//region Failing or skipping

/**
 One thing a test needs that was not found.
 */
export type Lack = {
  /**
   What is missing, in words a person can act on.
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
 A live test needs something this run does not have, and the run did not state that it knows.
 */
export class NeedAbsentError extends Error {
  /**
   Names what is missing and the statement that passes the test over.

   @param lack - what is missing and its variable
   */
  public constructor(lack: Lack,) {
    super(
      `this test made no machine and checked nothing, because ${lack.reason}. A test.<backend> task always fails here; a run that reaches this file another way may set ${lack.variable}=1 to state that it knows`,
    );
    this.name = 'NeedAbsentError';
  }
}

/**
 The `skip` and `fn` of a test that needs something of its run, to be spread into `it`.

 @param lack - what was found missing, or nothing when the test has what it needs

 @param fn - the test's body, which runs only when nothing is missing

 @returns the body itself when nothing is missing, a skip with its reason when the run states the absence, and otherwise a body
 that fails naming what is missing

 @example
 ```ts
 it({ name: 'makes a machine', ...testWithItsNeeds({ ...probeTheToken(), fn: async () => {}, },), },);
 ```
 */
export function testWithItsNeeds({
  lack,
  fn,
}: NeedProbe & { readonly fn: () => Promise<void> },): {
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
      throw new NeedAbsentError(lack,);
    },
  };
}

//endregion Failing or skipping
