/**
 Commits whose dates never bump a post's `updated` date.

 A mechanical commit rewrites many files at once and says nothing about any one
 post's content, so the build drops a commit named here wherever it sits in a
 file's history. `getPostDates` reads this list beside its `git log --follow`
 query, in this order:

 1. git drops the commits that only moved the file (status `R`) or made a copy
    of another file (status `C`), because the query asks for added and modified
    paths only (`--diff-filter=AM`), so a pure move needs no entry here.
 2. the build drops every commit whose hash this list holds.
 3. the newest commit left gives `updated`, the oldest gives `published`.

 The list holds hashes alone, and each entry's comment names the commit it
 stands for, so a reader can check an entry with `git show --stat <hash>` and no
 other context.

 One limit comes from git rather than from this list: a commit that both moved
 the file and changed it scores below a pure rename (status `R0xx`; measured
 2026-12-03 in a throwaway repository), so `--diff-filter=AM` drops that commit
 too and its date never reaches `updated`. No content file had such a commit as
 its newest content change on 2026-12-03.

 @module
 */

/**
 Commit hashes the build drops from a post's history, as full 40-hex strings.

 Each entry is one mechanical commit the project recorded in the decisions file
 (`TODO.site-update-decisions-and-open-questions.md`, "Decisions of the seventh
 round", on the updated date counting content only).
 */
export const UPDATED_DATE_SKIP_HASHES: readonly string[] = [
  // The bulk rename of `packages/` to `package/` (2026-07-15, 9,312 files).
  // Every content file was an exact rename, so `--diff-filter=AM` drops this
  // commit from each file's newest content change on its own (measured
  // 2026-12-03 over every file under `src/content`); it is listed as well, so
  // the date stays gone however git's similarity detection scores a rename.
  'ece5b7553f59a25b25ca0e4a83327a3cc64f32aa',
  // The repository-wide documentation and lint rewrite of 2026-06-29, which
  // re-wrapped lines nobody wrote; it is the newest content change of eleven of
  // the thirty-six files under `src/content` (measured 2026-12-03).
  'f096c5f4a93d414a868de0736bc28975dfb9dbbd',
  // The 2026-06-29 restore of files an earlier commit had emptied, which
  // re-added content nobody had written then; it is the newest content change
  // of four of those files.
  '503a2ce20ecb19c4668206ec02a3a3e02625ca29',
  // Four commits of December 2026 that changed how content is written and no
  // word of it (`git show --word-diff` names none for the first three). Without
  // them here the front page opened with two quizzes and the MDX sample page,
  // ahead of the portfolio (seen 2026-12-17 in a build before its publishing).
  // Top-level Markdown lines start at the left margin.
  'e3b388c1a39b3a0a2e2dd07f946619a8aecb18ba',
  // Lines an old hard wrap had cut are joined.
  '20ee878b73b50af7e45d86fd28c9f51c5b3494a5',
  // A short line of the Catalan Morph Apply page is joined.
  'e6a14f06e9c7588d4cfa971ed99a05f24abda751',
  // Dashes in four explanations of the tagline quiz became commas.
  'c705464b3c413760a639c3f4b4853e408eb5514f',
  // Two line breaks of the tagline quiz moved from before a closing quotation
  // mark to after it.
  'eaa7e388421ec58c0cc362394be163e1a39a60e5',
  // `72c435aedf` is absent on purpose: `git show --stat` shows it touched
  // `README.md` and no content file, so it can date no post.
];

/**
 The same hashes as a set.
 
 Built once here, so a post's history is filtered by one lookup per commit
 rather than by a scan of the list for each one.
 */
export const UPDATED_DATE_SKIP_HASH_SET: ReadonlySet<string> = new Set(
  UPDATED_DATE_SKIP_HASHES,
);
