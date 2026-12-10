# The folder and its one file carry the same name, and clippy's module-inception rule

Unapproved and non-final:
the owner declares completion.
Round 7 of the crate split wrote this page at 2026-12-10,
after the rented Clippy run stopped on the shape it describes.

## The shape

Three folders of `package/git-policy/cli/src/` hold a file of the folder's own name:

- `linux_file_and_disk_calls/file_operations_that_never_follow_a_link/file_operations_that_never_follow_a_link.rs`
- `waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/environment_variables_for_git_children.rs`
- `the_background_commit_helper/the_unit_files_an_earlier_release_left/the_unit_files_an_earlier_release_left.rs`

Each folder's index declares that file as a module of the folder's name,
and `clippy::module_inception` (a `style` lint,
so `-D warnings` makes it an error) refuses a module named like the module
that holds it.

## Why the names stand

The placement data names the target folder and the file,
and in these three cases it names the same text for both:
`doc/planning/cli-git-source-layout-groups.json`,
the rows of
`fs_beneath`,
`environment_variables_for_git_children` and `the_unit_files_an_earlier_release_left`,
and `layout-placement/decided/` for the rows a rule cannot place.
Renaming the file would rename a module every `crate::` path in the crate spells,
which is a change of the placement data and of those paths,
not a change this round may make while it moves the tree.

## What stands instead

Each of the three declarations carries a scoped `#[allow(clippy::module_inception)]` with a comment naming this page,
so the rule stays an error everywhere else in the crate.
The three sites are named above,
and the allow goes when a round renames the file in the placement data.

## What a reader can check

`rg -n 'allow\(clippy::module_inception\)' package/git-policy/cli/src` names the three,
and each stands directly above the `mod` line it allows.
