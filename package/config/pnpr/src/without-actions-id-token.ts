//region A child program's environment without GitHub's ID token request

/**
 Overrides that take GitHub's ID token request variables out of a child program's environment,
 for every child that has no business asking GitHub for a token.

 Pass them as the `env` option of `nano-spawn`, which starts a child with `{ ...process.env, ...env }`:
 a name only left out of `env` is still inherited,
 and Node leaves a variable out of the child when its value is `undefined`.
 */
export const WITHOUT_ACTIONS_ID_TOKEN = {
  ACTIONS_ID_TOKEN_REQUEST_URL: undefined,
  ACTIONS_ID_TOKEN_REQUEST_TOKEN: undefined,
} as const;

//endregion A child program's environment without GitHub's ID token request
