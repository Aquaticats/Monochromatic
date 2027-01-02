/**
 The checkout a command runs in, moved to `@monochromatic-dev/installing-a-user-unit-core-ts` so another unit installer uses one
 copy. This file re-exports it for the imports of this package.

 @module
 */

export {
  CHECKOUT_MARKER,
  type CheckoutAndWorktree,
  CheckoutNotFoundError,
  checkoutAndWorktreeOf,
  checkoutFolderOf,
  type GitAnswer,
  GitFolderAboveTheCheckoutError,
  GitFoldersUnreadableError,
  type GitRunner,
  gitFoldersOf,
  gitFoldersTheFilesName,
  gitPathFromAnswer,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
