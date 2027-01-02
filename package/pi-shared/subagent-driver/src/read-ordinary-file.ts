/**
 Reading an ordinary file within a bound, moved to `@monochromatic-dev/installing-a-user-unit-core-ts` so another unit installer
 uses one copy. This file re-exports it for the imports of this package.

 @module
 */

export {
  NotAnOrdinaryFileError,
  type OpenAFile,
  ORDINARY_FILE_READ_MILLISECONDS,
  ReadThatTookTooLongError,
  readOrdinaryFile,
  readOrdinaryFileWithin,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
