# The unbounded test waits, one file for each round that pays them

Status:
unapproved and non-final.
The owner declares completion.

This folder is the ledger of the child waits in this crate's test sources that are given no bound yet,
one file for each round of the crate split that pays one,
named after the source folder whose sites it holds or,
where one folder's sites need more than one round,
after the round.
The guard `../every_test_wait_is_bounded_tests.rs` reads every `.txt` file of this folder at run time and fails on a wait
that none of them names,
and on a line whose site the tree no longer holds.
The guard reads the test sources of this crate
and of every library the split lifts whose package stands,
because a wait under a lifted file is the same hazard where the file stands now as where it stood.
The crate split's round 12 counts the entries of every `.txt` file of the folder and names each file that still holds
one,
and reads its work done when none is left and the guard stands.

The level `native/` left this crate's sources on 2026-12-08 (main's `9741d0e94d`),
so no path here spells that level.

## What one file holds

One file holds the sites of one source folder,
and nothing of another:
a file is named after the folder whose sites it holds,
or,
where one folder's sites need more than one round,
after the round that pays them.
A folder whose sites stand in more than one hundred test files takes one file for each round that pays them,
because one file would have put every one of those rounds in one file.

What the folder holds is what the tree still owes,
and on 2026-12-09 it held none:
every folder's file had been paid and deleted,
`process.txt` and `push.txt` and `subvolume.txt` among them,
and the folders `testing/`,
`foundation/`,
`repair/`,
`lock/` and `worktree/` with their sites of the test-folders library paid at the paths those files
stand at now,
so this folder holds this page alone and round 12 of the split reads done.

A round that meets a wait it cannot bound writes one line in this folder in the same commit,
in a file named for the folder or the round,
rather than leaving the guard red or weakening the wait;
a folder whose last file a round paid gets a new file from the round that meets its next wait,
which is the same rule as the one that deletes an emptied file.

A file's name is how the rounds that pay the ledger stay out of one another's way.
It is nothing either reader reads:
both read the folder's lines,
and a line names its own file by the path that file stands at (the first field below).
So a file whose name no longer matches the folder its lines name costs nothing,
which is what lets a later move of a folder cost nothing here.

Each file opens with the notes its lines are read by,
and then one line per site,
four fields cut at the `|`:

```text
# package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded/landing.txt
<the path the file stands at>/<file> | <the function the wait stands in> | <the call that waits> | <why it is not moved yet>
```

- the path of the file that holds the site,
  `/`-separated,
  and written from the level the file stands at,
  which is the one thing a round that moves a folder has to write the new way:
  from `src` for a file of this crate's own sources,
  which is how every line of this ledger was written before the split began lifting folders,
  and from the repository's top level for a file a lift moved into a library's package,
  whose path therefore begins `package/` and names that package's own `core-rust/src`.
  A lifted file's line keeps this spelling for as long as the file stands in the package;
  the guard tells the two spellings apart because this crate's `src` holds no `package` folder,
  so one path never names two files;
- the function the wait stands in,
  as its `fn` declaration names it;
- the call that waits,
  spelled as the scan spells it:
  `.output(`,
  `.status(`,
  `.wait(`,
  `.wait_with_output(`;
- why the site is not moved onto a bounded helper yet.

A line is compared with the tree by its three names and never by the number of the line it happens to sit on,
because an edit above a wait moves its number and a line number would then report a site no change had touched
(issue 6809).
A line is counted for the place it names,
so a wait written into a function a file already counts is a finding.

## Paying a site

An entry is deleted in the same commit that pays its site:
moves the wait onto `real_git_within`,
`output_of_within_bound`,
`wait_within`,
or `passed`.
The guard fails until the entry and the site leave together,
which is what keeps the ledger a list of what the tree still owes.

A site whose bound is nextest's own five minutes is never written here:
it is one line of `BOUNDED_BY_THE_HARNESS` in the guard,
with the record that decided it.

## A round deletes its own file

A round pays one round's sites,
deletes the lines of its own file,
and deletes the file itself once it holds no entry:
an empty file says nothing,
and the folder without it says the same.
The folder's `README.md` stays,
so a tree whose ledger is empty still shows where the ledger stood,
and round 12 reads that state done when the guard stands.

Two rounds that pay two sets of sites never touch a file of one another,
and no round edits the guard to delete a line.

## What the two readers do and do not do

- An entry stands in the file the reader found it in:
  neither reader compares a file's name with the first folder of its lines' paths,
  so a round that puts its lines in another round's file is a convention and not a finding.
- The guard reads a `.txt` file and no other,
  follows a link a file of the folder is,
  and refuses the whole reading with the file's name when a file cannot be read;
  the split command walks the folder's own entries and follows no link,
  so a `README.md`,
  a subfolder,
  a file named `UPPER.TXT`,
  a symlink and a missing folder read differently in the two.
  Nobody has met any of those states,
  and the guard's reading of them is the safe direction,
  one that finds a wait the ledger does not name.
