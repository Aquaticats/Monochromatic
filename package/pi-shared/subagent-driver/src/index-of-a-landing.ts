/**
 The landing library surface: the branch selection its `find` text reads and the lock every landing takes, kept in a file
 of its own so the package index stays within its line budget.
 */

export * from './index-of-the-landing-lock.ts';
export {
  BranchSelectionError,
  branchNamedBy,
} from './branch-and-key-of-a-landing.ts';
export {
  type ChecksWorktreeLeftRecord,
  type RecordInFile,
  CHECKS_WORKTREE_PREFIX,
  checksWorktreePathPrefixOf,
  checksWorktreeRecordsFolderOf,
  recordChecksWorktreeLeft,
  recordInFileOf,
} from './a-record-of-a-checks-worktree-left.ts';
export { removeChecksWorktreesOfEndedLandings, } from './the-checks-worktrees-a-failed-removal-left.ts';
export {
  ensurePackageLinksOfChecksWorktree,
  PackageLinksNotRelinkedError,
} from './the-package-links-of-a-checks-worktree.ts';
