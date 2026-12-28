// Saying that the machine this recipe runs on is the throwaway guest of the ZFS add suite.

import {
  spawnSync,
} from 'node:child_process';

//region The GitHub runner guard

/**
 The environment variable GitHub Actions sets in every job.
 */
export const GITHUB_ACTIONS_VARIABLE: string = 'GITHUB_ACTIONS';

/**
 The environment variable that says whether the job's runner is GitHub's own or self-hosted.
 */
export const RUNNER_ENVIRONMENT_VARIABLE: string = 'RUNNER_ENVIRONMENT';

/**
 The value a GitHub-hosted runner answers for {@link RUNNER_ENVIRONMENT_VARIABLE}.
 */
export const GITHUB_HOSTED_RUNNER_ENVIRONMENT: string = 'github-hosted';

/**
 Why this machine must not be used as the suite's guest, or empty text when it may.

 @param env - the environment the run reads
 
 @param existingPools - every pool imported on this machine

 @returns the refusal in words, or empty text when this is a throwaway GitHub runner with no pool yet

 @example
 ```ts
 refusalOfThisMachine({ env: {}, existingPools: [] });
 ```
 */
export function refusalOfThisMachine({
  env,
  existingPools,
}: {
  readonly env: Readonly<Record<string, string | undefined>>;
  readonly existingPools: readonly string[];
},): string {
  if (env[GITHUB_ACTIONS_VARIABLE] !== 'true')
    return `this machine can be the guest only on a GitHub runner: ${GITHUB_ACTIONS_VARIABLE} is not 'true'`;
  if (env[RUNNER_ENVIRONMENT_VARIABLE] !== GITHUB_HOSTED_RUNNER_ENVIRONMENT)
    return `this machine can be the guest only on a GitHub-hosted runner: ${RUNNER_ENVIRONMENT_VARIABLE} is not '${GITHUB_HOSTED_RUNNER_ENVIRONMENT}'`;
  if (existingPools.length > 0)
    return `this machine is not a throwaway guest: it already has pools (${existingPools.join(', ',)})`;
  return '';
}

/**
 Every pool imported on this machine, or none when `zpool` is missing or names none.

 @returns the pool names, one per imported pool

 @example
 ```ts
 existingPoolsOnThisMachine();
 ```
 */
export function existingPoolsOnThisMachine(): readonly string[] {
  /**
   The pool listing the kernel reader answered, kept whole because its exit status decides emptiness.
   */
  const result = spawnSync(
    'zpool',
    [
      'list',
      '-H',
      '-o',
      'name',
    ],
    { encoding: 'utf8', },
  );
  if ((result.error) || (result.status !== 0))
    return [];
  return result.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function hasName(name: string,): boolean {
      return name.length > 0;
    },);
}

/**
 Refuse to use this machine as the suite's guest unless it is a throwaway GitHub runner with no pool yet.

 @param env - the environment the run reads
 
 @param existingPools - every pool imported on this machine

 @throws Error naming the fact that refused

 @example
 ```ts
 assertThisMachineIsAThrowawayGitHubRunner({ env: process.env });
 ```
 */
export function assertThisMachineIsAThrowawayGitHubRunner({
  env = process.env,
  existingPools = existingPoolsOnThisMachine(),
}: {
  readonly env?: Readonly<Record<string, string | undefined>>;
  readonly existingPools?: readonly string[];
} = {},): void {
  /**
   The guard answer in words, empty only when this machine may be the guest.
   */
  const refusal = refusalOfThisMachine({
    env,
    existingPools,
  },);
  if (refusal !== '')
    throw new Error(refusal,);
}

//endregion The GitHub runner guard

//region The distribution module check

/**
 The shell lines that check the running kernel's own ZFS module and its type information.

 @returns shell lines for one machine script

 @example
 ```ts
 thisMachineModuleStep();
 ```
 */
export function thisMachineModuleStep(): readonly string[] {
  return [
    'set -eu',
    'if test ! -s /sys/module/zfs/version; then echo "zfs add step 10: /sys/module/zfs/version is missing or empty" >&2; exit 1; fi',
    'if test ! -f /sys/kernel/btf/zfs; then echo "zfs add step 10: /sys/kernel/btf/zfs is missing" >&2; exit 1; fi',
    'echo "zfs add step 10: this machine runs zfs $(cat /sys/module/zfs/version)"',
  ];
}

//endregion The distribution module check
