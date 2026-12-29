/**
 The variables through which a run states that a live, billed test lacks what it needs, and what such a test says when the run
 did not state it. The rule itself is `testWithItsNeeds` of `package/test-harness/core`: the test fails and names what is
 missing, and is passed over only when its variable is set to anything but the empty text.

 The tasks started by name to make a billed machine (`test.hetzner`, `test.gcloud`, `test.ovh`) always fail without what they
 need: they forward none of the variables of this file. A run that reaches these files another way, such as unit test discovery
 with `--all`, fails too, unless it states the absence.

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
 States that this run has no permission to make a billed Hetzner server.
 */
export const HETZNER_PERMISSION_ABSENT_VARIABLE = 'MVM_HETZNER_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED';

/**
 States that this run has no permission to make a billed OVHcloud instance.
 */
export const OVH_PERMISSION_ABSENT_VARIABLE = 'MVM_OVH_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED';

/**
 States that this run lacks some of the OVHcloud keys.
 */
export const OVH_KEYS_ABSENT_VARIABLE = 'MVM_OVH_KEYS_ABSENT_ACKNOWLEDGED';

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
  return `No machine was made. A test.<backend> task always fails here; a run that reaches this file another way may set ${variable}=1 to state that it knows`;
}
