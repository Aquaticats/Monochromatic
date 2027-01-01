/**
 What another package's tests use of this one's stand-ins: a repository on this machine that serves what a test gives it,
 and the Gradle of each build that applies the script.

 @module
 */

export {
  gradleProgramOf,
  jdkProgram,
  run,
  type ProgramRun,
} from './gradle-of-a-build.ts';
export { BUILDS, } from './stand-in-gradle-build.ts';
export { pathOf, } from './stand-in-libraries.ts';
export {
  startStandInSite,
  type StandInSite,
} from './stand-in-library-sites.ts';
