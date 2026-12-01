# A landing selects its index entries in one pass over the entries and the names (issue 6831)

Unapproved and non-final:
the owner declares completion.
This is the report of the round that mends the scan,
with what was read,
what was measured before and after,
what was chosen,
and what is open.

Worktree:
`/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-issue-6831-a-landing-selects-its-index-entries-in-one-pass-over-entries-and-names`,
on the branch `perf/git-policy-cli-issue-6831-a-landing-selects-its-index-entries-in-one-pass-over-entries-and-names`.
The work rests on `main` at `fcec072cb9`,
which is the commit the worktree was made from.

## What `selected` selects, in which order the entries and the names arrive, and who calls it

Read from the source of this branch before any edit.

`selected` (`package/git-policy/cli/src/native/index/index_reset.rs`) answers `true` for an index entry's path
when one name of the change list is that path byte for byte,
or when the path begins with the name and then a `/`:

```rust
if path == name.as_slice()
    || (path.starts_with(name.as_slice()) && path.get(name.len()) == Some(&b'/'))
```

So a name selects the entry whose path is exactly the name,
and it selects every entry below the name taken as a directory.
It is no glob and no prefix match on less than a whole component:
a name `a` selects `a/` and every path under it,
and it selects neither `a.txt` nor `ab/c`,
because the byte after the name is not a `/` in either.
An empty name, or a name ending in `/`, never reaches `selected`: `reset_paths` declines such a name before the scan.

**The order the entries arrive in.**
`selected` is called in a loop over `index.entries` (`reset_paths`),
and that vector is in the index file's own path order,
which is byte order.
Every lookup in the file relies on that order already:
`first_at` binary-searches it,
`take_entries` and `put` take a position from `first_at` and read forward.
Two entries of one path (unmerged stages) stand beside each other in that vector.

**The order the names arrive in.**
`reset_paths` takes `names: &[Vec<u8>]` and does not sort it,
and the three shapes of `IndexPaths` (`service_land_follow_index_reset.rs`) hand it three different orders:

- `IndexPaths::Derived` is `changed_paths` (`index_reset_tree.rs`),
  which sorts its paths and drops the repeats,
  so this list arrives in path order without repeats.
  It is the landing's own change list, and the shape issue 6744 counted.
- `IndexPaths::Listed` is the request's paths,
  handed on by `names_of` (`index_reset_file_names_and_checksums.rs`) in the order the person gave them.
- `IndexPaths::Named` is `named.to_vec()`,
  and one caller hands it the paths a correction committed (`service_prepare_changes_config_and_pathspec_steps.rs`).
  Nothing sorts it either.

So the callee can rely on neither order in the names,
and the selection must not depend on one.

**Every caller.**
`selected` is private to `index_reset.rs`,
and `reset_paths` is its only caller.
`reset_paths` has one production caller and the controls:

- `reset_file` (`index_reset_file_reset.rs`),
  reached as `build_index` (`service_land_follow.rs`) calls
  `reset_in_process`,
  which calls `reset_index_file` (`index_reset_file.rs`),
  which calls `reset_file_guarded`,
  which calls `reset_file`.
  That is the landing's index build, the one step that holds `.git/index.lock`.
- Fourteen call sites in `index_reset_tests.rs`,
  which drive `reset_paths` on an index held in memory.

## The measurement before

Open.
This section holds the scan's own time and comparison count,
for the three shapes issue 6744 used and for a change list ten times as long,
with the unchanged build as the control arm of the same round,
the unchanged build's own spread first,
and every timing as a ratio with its range.

## The one-pass selection and the reason for its bound

Open.

## The two controls, and their red runs

Open.

## The measurement after, as ratios

Open.

## The format check

Open.

## The checks on the rented machine

Open.

## What was not verified, and why

Open.

## What this round chose that the brief did not decide

Open.

## What was not run, and why

Open.

## Processes, units, containers and guests

Open.
