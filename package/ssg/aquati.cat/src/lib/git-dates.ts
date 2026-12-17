/**
 Git-derived publication and update dates for MDX posts.
 
 Probes `git log --follow` for the commits that changed each post file's
 content, and takes the oldest and the newest of them. A commit that only moved
 the file is dropped by git, and a mechanical commit named in
 `./updated-date-skips.ts` is dropped here, so neither re-dates a post nobody
 rewrote. Falls back to file mtime when the file is untracked or uncommitted.
 When the local repository is a shallow clone, the oldest commit is fetched via
 the GitHub REST API through `gh` because shallow history does not contain it.
 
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
  splitCommitAuthorDate,
  type CommitAuthorDate,
} from './git-dates-history.ts';

/**
 The GitHub REST API fallback for the oldest commit date.
 
 @internal
 */
export { ghApiFirstCommitDate, } from './git-dates-github-api.ts';

/**
 Per-post resolution of publication and update dates from git history.
 
 @internal
 */
export {
  getPostDates,
  resolveGitDatesContext,
  type GitDatesContext,
} from './git-dates-resolution.ts';
