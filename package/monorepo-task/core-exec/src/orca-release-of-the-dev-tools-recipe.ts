/**
 Passes on the one Orca release the dev-tools recipe pins.

 The image recipe and GitHub's install step install the same archive, so its version, address and digest stand once, in
 `@monochromatic-dev/mvm-dev-tools-recipe`. Programs of `core-exec` run in a job before any dependency is installed, so
 the file is imported by path rather than by the package's name.

 @module
 */

export { default as orcaRelease, } from '../../../mvm/dev-tools-recipe/src/orca-release.json' with { type: 'json', };
