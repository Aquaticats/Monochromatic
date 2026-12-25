/**
 The variables through which a run states that a test of this package lacks what it needs of its machine, and what such a test
 says when the run did not state it. The rule itself is `testWithItsNeeds` of `package/test-harness/core`: the test fails and
 names what is missing, and is passed over only when its variable is set to anything but the empty text.

 The shape is the one `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md` took for the Git wrapper's
 tests.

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

/**
 States that the `git` on this run's `PATH` is not this repository's wrapper, so no commit service starts.
 */
export const GIT_WRAPPER_ABSENT_VARIABLE = 'PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED';

//endregion The variables a run states an absence through

/**
 What the failure of a test says to do about an absence the run did not state.

 @param variable - the variable that states this absence

 @returns the sentences that follow what is missing

 @example
 ```ts
 it({ name: 'asks', ...testWithItsNeeds({ ...probe(), howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {}, },), },);
 ```
 */
export function howToGoOnWithoutAnAbsentNeed(variable: string,): string {
  return `Make it available, or set ${variable}=1 to state that this run has none`;
}
