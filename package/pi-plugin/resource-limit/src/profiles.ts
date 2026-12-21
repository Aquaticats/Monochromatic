/**
 Resource profiles for an interactive Pi session and its child scopes.
 The values follow the approved profile section of
 `doc/planning/pi-resource-limited-execution.md` and issue 470.
 No extension event or model input can supply a budget.
 */

import { randomUUID, } from 'node:crypto';

//region Fixed budgets

/**
 Session limits apply to the sum of the host and its child scopes.
 The host scope inherits those cgroup settings from the session slice.
 */
export const PROFILES = {
  session: { cpuPercent: 400, highGiB: 8, maxGiB: 12, nofile: 16_384, tasks: 2_048, },
  command: { cpuPercent: 200, highGiB: 2, maxGiB: 4, nofile: 4_096, tasks: 512, },
  process: { cpuPercent: 300, highGiB: 4, maxGiB: 8, nofile: 8_192, tasks: 1_024, },
} as const;

/**
 Names select the fixed hardware budgets.
 */
export type Profile = keyof typeof PROFILES;

/**
 Derive both the slice limits and the child scope arguments from the same policy.

 @param profile - work whose fixed limits are applied

 @returns properties understood by the systemd user manager
 */
export function properties(profile: Profile,): readonly string[] {
  const limit = PROFILES[profile];
  return [
    `MemoryHigh=${limit.highGiB}G`,
    `MemoryMax=${limit.maxGiB}G`,
    'MemorySwapMax=0',
    `CPUQuota=${limit.cpuPercent}%`,
    `TasksMax=${limit.tasks}`,
    'IOWeight=1',
  ];
}

//endregion Fixed budgets

//region Unit names

/**
 A dash denotes a parent slice in systemd, so a generated token has none.
 */
export function launchToken(): string {
  return randomUUID().replaceAll('-', '',);
}

/**
 One terminal owns this slice. A second terminal gets an independent ceiling.

 @param session - identifier assigned to the outer launcher
 */
export function sessionSlice(session: string,): string {
  return `pi-resource-${session}.slice`;
}

/**
 Command and process invocations need distinct scope names even in parallel.

 @param session - identifier of the containing session

 @param profile - kind of child for the scope name

 @param nonce - unique invocation identifier
 */
export function scopeName({
  session,
  profile,
  nonce,
}: {
  readonly session: string;
  readonly profile: Profile;
  readonly nonce: string;
},): string {
  const kind = (profile === 'session') ? 'host' : `${profile}-${nonce}`;
  return `pi-resource-${session}-${kind}.scope`;
}

//endregion Unit names
