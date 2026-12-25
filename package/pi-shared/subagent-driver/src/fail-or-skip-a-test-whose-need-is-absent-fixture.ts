/**
 What a test needs from its machine and may not find, and what a run does about it: the test fails and names what is missing, and
 is passed over only when the run states, through that need's own variable, that it knows. A test that returned early instead was
 counted as passed although it had checked nothing.

 The shape is the one `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md` took for the Git wrapper's
 tests. A passed-over test is a `[SKIP]` line of the harness, which names the test, what is missing and the variable. As in the
 wrapper, a variable states its absence by being set to anything but the empty text.

 A statement covers an absence only: a test whose need is there runs, whatever the run states.

 @module
 */

//region The variables a run states an absence through

/**
 States that this run has no systemd user manager that answers.
 */
export const USER_MANAGER_ABSENT_VARIABLE = 'PI_SUBAGENT_USER_MANAGER_ABSENT_ACKNOWLEDGED';

/**
 States that this run has no account Podman that answers.
 */
export const PODMAN_ABSENT_VARIABLE = 'PI_SUBAGENT_PODMAN_ABSENT_ACKNOWLEDGED';

/**
 States that this run's Podman image store lacks the image the container test runs.
 */
export const CONTAINER_IMAGE_ABSENT_VARIABLE = 'PI_SUBAGENT_CONTAINER_IMAGE_ABSENT_ACKNOWLEDGED';

/**
 States that this run has no `systemctl` or `systemd-run` in `/usr/bin` to probe.
 */
export const SYSTEM_MANAGER_TOOLS_ABSENT_VARIABLE = 'PI_SUBAGENT_SYSTEM_MANAGER_TOOLS_ABSENT_ACKNOWLEDGED';

//endregion The variables a run states an absence through

//region Failing or skipping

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
 A test needs something its machine does not have, and the run did not state that it knows.
 */
export class NeedAbsentError extends Error {
  /**
   Names what is missing and the statement that passes the test over.

   @param lack - what is missing and its variable
   */
  public constructor(lack: Lack,) {
    super(`this test checked nothing, because ${lack.reason}. Make it available, or set ${lack.variable}=1 to state that this run has none`,);
    this.name = 'NeedAbsentError';
  }
}

/**
 The `skip` and `fn` of a test that needs something of its machine, to be spread into `it`.

 @param lack - what was found missing, or nothing when the test has what it needs

 @param fn - the test's body, which runs only when nothing is missing

 @returns the body itself when nothing is missing, a skip with its reason when the run states the absence, and otherwise a body
 that fails naming what is missing

 @example
 ```ts
 it({ name: 'asks the manager', ...testWithItsNeeds({ ...await managerProbe(), fn: async () => {}, },), },);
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
