/**
 The answer of the stand-in `gh` for a repository with no open issues, kept apart from the fixture's world so the
 daily update fixture stays inside its line budget.

 @module
 */

import type {
  GhRequest,
  GhResult,
} from '../dist/final/node/testing.mjs';

/**
 Answers a `gh` call the way a repository with no open issues does.

 @param request - the call

 @returns an empty list for `issue list`, a created-issue address for `issue create`, success for the rest

 @example
 ```ts
 answerLikeAnEmptyTracker({ args: ['issue', 'list',], stdin: '', },).stdout; // '[]'
 ```
 */
export function answerLikeAnEmptyTracker(request: GhRequest,): GhResult {
  if (request.args[1] === 'list') {
    return {
      exitCode: 0,
      stdout: '[]',
      stderr: '',
    };
  }
  if (request.args[1] === 'create') {
    return {
      exitCode: 0,
      stdout: 'https://github.com/example/repository/issues/501\n',
      stderr: '',
    };
  }
  return {
    exitCode: 0,
    stdout: '',
    stderr: '',
  };
}
