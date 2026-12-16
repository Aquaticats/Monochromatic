/**
 Re-exports the fixture Git environment from `@monochromatic-dev/test-harness-core`, whose module is the one definition of
 what a throwaway repository's `git` is given. Keeping this file as a re-export lets this package's fixtures keep their
 import path while every other package's tests read the same functions and constants.

 @module
 */
export {
  environmentACheckChildIsGiven,
  environmentAFixtureChildMayInherit,
  fixtureGitEnvironment,
  sessionPlaceNames,
  standingGitProgram,
  standingGitSearchPath,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
