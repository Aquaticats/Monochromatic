// What: the one list of GitHub Actions jobs that run this package's tasks on the machine itself.
// Why: these jobs already prepared the machine the way the tasks need, so the tasks use one Cargo cache and build no
// container image. A rented machine that runs every check says the same with a variable, because it is thrown away
// afterwards. A developer's machine and every other job keep the container path. Each Pants target asks here instead of
// naming the jobs itself.

/**
 The GitHub Actions job ids that run this package's tasks on the machine itself.
 */
export const CI_JOBS_RUNNING_WITHOUT_A_CONTAINER: readonly string[] = [
  'rust-lint',
  'rust-tests',
  'tests',
];

/**
 Whether the environment names a CI job that runs this package's tasks on the machine itself, or says so of the machine.

 @param environment - the process variables

 @returns whether the job runs without a container image

 @example
 ```ts
 ciJobRunsWithoutAContainer({ environment: { GITHUB_JOB: 'rust-lint' } }); // true
 ```
 */
export function ciJobRunsWithoutAContainer({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): boolean {
  /**
   The job's name, or empty outside GitHub Actions.
   */
  const job = environment.GITHUB_JOB ?? '';
  return CI_JOBS_RUNNING_WITHOUT_A_CONTAINER.includes(job,) || (environment.RUN_WITHOUT_A_CONTAINER === 'true');
}
