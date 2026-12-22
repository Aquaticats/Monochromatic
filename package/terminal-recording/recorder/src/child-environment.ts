/**
 Child process environments without the workflow's issue token.

 Builds, Podman commands and recording terminals must never receive
 `GITHUB_TOKEN`; only the issue reporting request reads it.
 */

/**
 Name of the workflow issue token removed from child environments.
 */
export const GITHUB_TOKEN_VARIABLE = 'GITHUB_TOKEN';

/**
 Copies an environment without `GITHUB_TOKEN`.

 @param environment - environment to copy; defaults to this process's environment

 @returns environment entries with the issue token removed

 @example
 ```ts
 const childEnvironment = environmentWithoutGithubToken(process.env);
 ```
 */
export function environmentWithoutGithubToken(
  environment: NodeJS.ProcessEnv = process.env,
): Record<string, string> {
  /**
   Copied environment entries without the issue token.
   */
  const result: Record<string, string> = {};
  for (const [key, value,] of Object.entries(environment,)) {
    if ((key === GITHUB_TOKEN_VARIABLE) || ((typeof value) !== 'string'))
      continue;
    result[key] = value;
  }
  return result;
}
