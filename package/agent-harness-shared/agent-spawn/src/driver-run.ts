/**
 Pi jobs run by the subagent driver already have their own systemd limits
 and a guard against launching a new driver from inside the same job.
 */

/**
 Driver-owned marker inherited by Pi and its command children.
 */
export const NESTED_RUN_VARIABLE = 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING';

/**
 The driver starts the Pi process with this marker and a shared descriptor.
 Starting a separate terminal session would move it out of its assigned unit.

 @param env - current invocation's environment

 @returns whether the driver has already set the resource limits

 @example
 ```ts
 driverOwnsTheRun(process.env);
 ```
 */
export function driverOwnsTheRun(env: Readonly<NodeJS.ProcessEnv>,): boolean {
  return env[NESTED_RUN_VARIABLE] === '1';
}
