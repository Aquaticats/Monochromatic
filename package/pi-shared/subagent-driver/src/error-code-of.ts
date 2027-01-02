/**
 The code a failure carries, for the imports of this package.
 It comes from the one package the copy of a run's guard carries for caught values, because this file is part of that copy
 (`names-of-a-runs-own-guard.ts`): a package the copy does not carry would leave every guard of a new run unable to load.

 @module
 */

export { errorCodeOf, } from '@monochromatic-dev/caught-value-core/ts';
