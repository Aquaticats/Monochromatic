/**
 Commits whose dates never bump a post's `updated` date.

 A mechanical commit that changes characters across many files at once says
 nothing about any one post's content, so the build drops a commit named here
 wherever it sits in a file's history. Commits that change only white space and
 line breaks need no entry: the build compares each revision's words outside
 fenced code blocks, and a commit whose words did not change is dropped by
 itself. `getPostDates` reads this list after its `git log --follow` query, in
 this order:

 1. git drops the commits that only moved the file (status `R`) or made a copy
    of another file (status `C`), because the query asks for added and modified
    paths only (`--diff-filter=AM`), so a pure move needs no entry here either.
 2. the build drops every commit whose hash this list holds.
 3. the build compares each remaining revision's words with its parent's, and
    drops commits that changed only white space outside fenced code blocks.
 4. the newest commit left gives `updated`; the oldest commit of the file,
    whatever it changed, gives `published`.

 The list holds hashes alone, and each entry's comment names the commit it
 stands for and what it changed, so a reader can check an entry with
 `git show --stat <hash>` and no other context.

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
  // The repository-wide documentation and lint pass of 2026-06-29, which
  // emptied four posts, rewrote parts of Magicbread and the MDX sample, and
  // re-wrapped lines others did not write; it changes characters in twelve
  // files under `src/content` (measured 2026-12-17 with the word comparison
  // over every file it touched).
  'f096c5f4a93d414a868de0736bc28975dfb9dbbd',
  // The 2026-06-29 restore of files the earlier commit had emptied, which
  // re-added the four posts' content; it is the newest content change of those
  // four files.
  '503a2ce20ecb19c4668206ec02a3a3e02625ca29',
  // The tagline quiz's four explanations replace em-dashes with commas in
  // `guess-the-tagline.mdx`, and one rewords its closing phrase.
  'c705464b3c413760a639c3f4b4853e408eb5514f',
  // Two line breaks of the tagline quiz moved from before a closing quotation
  // mark to after it, so a space changed its place between two characters.
  'eaa7e388421ec58c0cc362394be163e1a39a60e5',
];

/**
 The same hashes as a set.
 
 Built once here, so a post's history is filtered by one lookup per commit
 rather than by a scan of the list for each one.
 */
export const UPDATED_DATE_SKIP_HASH_SET: ReadonlySet<string> = new Set(
  UPDATED_DATE_SKIP_HASHES,
);
