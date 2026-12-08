# The unbounded test waits, one file for each source folder

Status:
unapproved and non-final.
The owner declares completion.

This folder is the ledger of the child waits in this crate's test sources that are given no bound yet,
one file for each source folder under `src/native` that still holds a site.
The guard `../every_test_wait_is_bounded_tests.rs` reads every `.txt` file of this folder at run time and fails on a wait
that none of them names,
and on a line whose site the tree no longer holds.
The crate split's round 12 counts the entries of every `.txt` file of the folder and reads its work done when none is
left and the guard stands.

## What one file holds

One file holds the sites of one source folder,
and nothing of another:
`binary.txt` holds the sites of `src/native/binary/`,
`commit.txt` those of `src/native/commit/`,
and so on down the folder's name.
A file's name is how the rounds that pay the ledger stay out of one another's way.
It is nothing either reader reads:
both read the folder's lines,
and a line names its own file by a path relative to `src/native`.
So a file whose name no longer matches the folder its lines name costs nothing,
which is what lets a later round move this folder with the guards that read it.

Each file opens with the notes its lines are read by,
and then one line per site,
four fields cut at the `|`:

```text
# package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded/landing.txt
</path relative to src/native>/<file> | <the function the wait stands in> | <the call that waits> | <why it is not moved yet>
```

- the path of the file that holds the site,
  relative to `src/native`,
  `/`-separated;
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

A round pays one source folder,
deletes the lines of that folder's file,
and deletes the file itself once it holds no entry:
an empty file says nothing,
and the folder without it says the same.
The folder's `README.md` stays,
so a tree whose ledger is empty still shows where the ledger stood,
and round 12 reads that state done when the guard stands.

Two rounds that pay two folders never touch a file of one another,
and no round edits the guard to delete a line.

## Where this folder goes

The folder stands beside the guard today.
The round that gives the source guards their target folder carries this folder with the other data files the guards read,
as it carries `../items_nameable_from_outside_release.txt` and `../test_children_not_yet_owned.txt`.
