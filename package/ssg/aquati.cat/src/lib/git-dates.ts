/**
 Git-derived publication and update dates for MDX posts.
 
 Probes `git log --follow` for the commits that changed each post file's
 content. The oldest commit gives `published` whatever it changed. A commit
 that only moved the file is dropped by git, a commit whose revision changed
 only white space and line breaks outside fenced code blocks is dropped by the
 word comparison, and a mechanical commit named in `./updated-date-skips.ts` is
 dropped here, so none of them re-dates a post nobody rewrote. The newest commit
 left gives `updated`, or the first commit's date when none is left. Falls back
 to file mtime when the file is untracked or uncommitted. When the local
 repository is a shallow clone, the commit list and any missing blob text come
 from the GitHub REST API through `gh` so the answer matches a full clone.
 
 Authorship note: dev previews of pre-commit posts will show mtime-based
 dates; first commit snaps both dates to commit author timestamps.
 Authoring without committing is undefined behavior.
 */

/**
 The absent sentinel of git and GitHub probes.
 
 @internal
 */
export { ABSENT, } from './git-dates-command.ts';

/**
 Reads the UTC offset an ISO-8601 timestamp was written in.
 
 @internal
 */
export { authorOffsetMinutes, } from './git-dates-time.ts';

/**
 Repository probes: HEAD commit, shallow status, and GitHub origin slug.
 
 @internal
 */
export {
  detectShallow,
  getHeadSha,
  githubSlugFromRemoteUrl,
} from './git-dates-probes.ts';

/**
 Local git commit history and the skip-list filter.
 
 @internal
 */
export {
  dropSkippedCommits,
  gitLogChanges,
  splitCommitAuthorDate,
  type CommitAuthorDate,
  type GitFileChange,
} from './git-dates-history.ts';

/**
 The GitHub REST API fallback for the oldest commit date.
 
 @internal
 */
export {
  ghApiCommitHistory,
  ghApiFileTextAtCommit,
  ghApiFirstCommitDate,
  type GhApiCommit,
} from './git-dates-github-api.ts';

/**
 Per-post resolution of publication and update dates from git history.
 
 @internal
 */
export {
  getPostDates,
  getPostDatesForFiles,
  resolveGitDatesContext,
  type GitDatesContext,
} from './git-dates-resolution.ts';

/**
 Word comparison that keeps fenced code block white space as content.
 
 @internal
 */
export {
  textChangedWords,
  wordsOutsideCodeBlocks,
} from './git-dates-words.ts';
