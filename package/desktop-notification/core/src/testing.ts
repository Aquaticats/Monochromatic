/**
 Entry for this package's own tests, which run against the built files.

 Other packages do not need it.

 @module
 */

export {
  numberOfShown,
  throwUnlessShown,
  throwUnlessWithdrawn,
} from './answer.ts';
export { requestText, } from './request-text.ts';
export {
  environmentWithOnly,
  LIBRARY_CRATES,
  VARIABLES_OF_THE_BUILD_TASK,
  whatTheLibraryIsBuiltFrom,
} from './what-the-library-is-built-from.ts';
