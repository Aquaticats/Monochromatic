/**
 Round 5 of the crate split, read out of the plan's placement data: which files go into which crate, and which of them
 name each other through the crate's own paths.

 Step 5's subject is that a library stands alone. The plan's own criterion is that a library file uses no program file and
 that the libraries' uses make no loop
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "with no use of a program file by a library file and no loop"),
 so this reading counts, in a file the plan places in a library, every path the file writes, however its beginning is
 written and however many entries a brace list it writes holds:

 - each path that names a file the plan places in the program, which the criterion forbids;
 - each path that names a file the plan places in a library the plan's dependency order puts below the file's own library,
   which is the direction that order forbids and the one a loop is made of.

 A path that begins `crate::` is read from the crate root, and one that begins `super::` or `self::` is read from the
 module of the file that holds it, which is why a reading of one file needs the place that file stands in. The plan's
 criterion is about the file a use reaches, so a `super::` path that reaches the program breaks it as a `crate::` path
 does.

 A library's files are counted where they stand, which is one of two places
 (`the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`):

 - A library file standing under `package/git-policy/cli/src` is part of the program crate, so its `crate::` path names a
   module of that crate and its `super::` or `self::` path is read from the module of the file that holds it. This is the
   place a library's files stand before its lift.
 - A library file standing in the library's own package, under `package/<job>/core-rust/src`, is part of that library's
   crate, so its `crate::` path names one of the library's own modules and names no other crate at all; it names the
   program only by the program crate's name, `monochromatic_git_policy_cli::`, and it names a library the order puts
   below its own by that library's crate name, `monochromatic_<job>::`.

 A path this reading cannot place is counted apart, and the line reads not done while any of them stands: a use nothing
 can place is a use nothing can prove safe. The line also prints the uses that name a library the order puts above the
 file's own, which the plan lets a library have, and the uses that name the file's own crate, which keep a library
 standing alone. Every count is printed for each beginning a path may carry, so a reader sees what the count covers.

 A lifted library's manifest is read beside its files: a dependency entry whose package is the program's, or a library the
 plan's order puts below the library's own, is one use, whatever key the entry is written under and whatever alias a file
 hides the crate behind. The manifest is the reading that covers every alias at once, because every one of those forms
 needs the manifest to name the package first, and no line of a file can be trusted to: a line
 `extern crate monochromatic_git_policy_cli as program;` and a line `use monochromatic_git_policy_cli as program;` are
 lines no reading of a path follows, and a manifest that renames the dependency as `program` leaves no line of Rust naming
 the crate at all. A file of the program crate's own `src` needs no such reading, because there the program is `crate`,
 so a path reaches it with no alias between and no manifest entry to ask about.

 The plan's dependency order is the one its section "Next" states for the lifts: the test-folders library first, then
 `text-time-and-log-line-formats`, `dependent-version-bump-check` and `talking-to-the-systemd-user-manager`, then
 `parallel-work-within-a-budget`, then `safe-file-saving`, then `starting-and-watching-programs`, then
 `linux-file-and-disk-calls`, then `fix-packages-after-copying-a-folder`, and the program last.
 */

export { roundFive, } from './the-crate-split-rounds-left-round-five-the-reading.ts';
