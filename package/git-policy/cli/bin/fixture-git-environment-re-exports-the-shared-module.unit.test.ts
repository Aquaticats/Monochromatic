/**
 Holds this package's fixture Git environment path to the shared module every package imports, so the two names answer
 the one definition instead of drifting apart.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven as sharedEnvironmentACheckChildIsGiven,
  environmentAFixtureChildMayInherit as sharedEnvironmentAFixtureChildMayInherit,
  fixtureGitEnvironment as sharedFixtureGitEnvironment,
  sessionPlaceNames as sharedSessionPlaceNames,
  standingGitProgram as sharedStandingGitProgram,
  standingGitSearchPath as sharedStandingGitSearchPath,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  environmentACheckChildIsGiven,
  environmentAFixtureChildMayInherit,
  fixtureGitEnvironment,
  sessionPlaceNames,
  standingGitProgram,
  standingGitSearchPath,
} from './fixture-git-environment-for-tests.ts';

await describe({
  name: '',
  children: [
    describe({
      name: 'the fixture Git environment of this package',
      children: [
        it({
          name: 're-exports every name from the shared test-harness module, so the two answer one definition',
          fn: async (): Promise<void> => {
            expect(environmentACheckChildIsGiven,).toBe(sharedEnvironmentACheckChildIsGiven,);
            expect(environmentAFixtureChildMayInherit,).toBe(sharedEnvironmentAFixtureChildMayInherit,);
            expect(fixtureGitEnvironment,).toBe(sharedFixtureGitEnvironment,);
            expect(sessionPlaceNames,).toBe(sharedSessionPlaceNames,);
            expect(standingGitProgram,).toBe(sharedStandingGitProgram,);
            expect(standingGitSearchPath,).toBe(sharedStandingGitSearchPath,);
          },
        },),
      ],
    },),
  ],
},);
