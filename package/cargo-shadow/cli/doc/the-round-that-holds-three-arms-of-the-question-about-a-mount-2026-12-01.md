# The round that holds three arms of the question about a mount

Status:
**unapproved and non-final**.
Written by the round that answers issue 6857,
the three arms of `ask_the_kernel` that no control reached;
the owner declares completion.

## What this round answers

Issue 6857:
`ask_the_kernel`
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
merge `37170653dd`,
issue 6842),
decides whether a folder the mount table named still has a file system mounted at it.
Three of its arms decide between keeping a tree and removing it,
and no control reached them:
every refusal of `statx` other than `ENOENT`;
a kernel or file system whose `stx_attributes_mask` does not report the mount-root attribute;
and what the lookup's `AT_NO_AUTOMOUNT` makes of an automount point.
The controls the crate had hand the process a whole answer
(`install_the_answer_about_mounts_now`),
so they stop before the function's own decisions.

Done means,
as the issue words it:

- the decision over what `statx` returned is reachable by a control without a kernel of another age,
  and each of the two "cannot be asked" arms has a control that is red with the arm's answer changed and green with it back;
- the refusal arm is also shown once with a real folder this account may not search,
  in a fixture of the test's own;
- what an automount point answers is established from the kernel's source at a named version or on a rented machine with a real automount,
  and a control or a sentence says which of the two it rests on;
- no behaviour changes,
  and the README and `doc/the-file-system-that-left-during-a-pass-2026-12-01.md` say which arms are held and by what.

This page is the round's report,
one section per step of the brief.
It is written and kept current while the round runs,
and every claim on it about behaviour says what it rests on.

## Step 1: what each arm answers, and what a pass does with the tree

`ask_the_kernel`
(`src/lean_mounts/is_a_file_system_mounted_there_now.rs`,
lines 192 to 257),
makes one `statx` of one folder
(`:202`,
`statx(CWD, folder, AtFlags::NO_AUTOMOUNT, StatxFlags::empty())`),
and turns that answer into `MountedNow`,
which has two words.
`Mounted` means a file system is mounted there now,
or the question could not be answered and the reading stands.
`NotMounted` means the kernel answered that the folder is not the root of any mount now.
Nothing else of the kernel's answer is read.

The three arms this round holds,
each copied from that file:

- the refusal arm
  (`:226`),
  `Err(_) => return MountedNow::Mounted`:
  every refusal other than `ENOENT` answers `Mounted`.
  The comment names the two a reader meets:
  a kernel before `statx` (`ENOSYS`) and a folder this account may not search (`EACCES`).
- the mask arm
  (`:237` to `:242`),
  `if !found.stx_attributes_mask.contains(StatxAttributes::MOUNT_ROOT) { return MountedNow::Mounted; }`:
  a kernel or a file system that does not report the attribute at all answers `Mounted`,
  because a kernel that cannot say "not a mount root" must not be read as having said it.
- the automount arm
  (`:202`),
  the lookup's `AT_NO_AUTOMOUNT`:
  the question neither triggers an automount nor answers about what a trigger would mount.

What a pass then does with a tree whose workspace is below that folder,
read from the source:

- the rule asks the question about the deepest folder the mount table named at or above the path
  (`src/lean_mounts/absence.rs:421`),
  and the walk asks it about every folder above a path it passes over
  (`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:285`).
- `Mounted` means the table's reading stands.
  In the rule that is `Absence::Gone` for the absent path
  (`src/lean_mounts/absence.rs:446`),
  unless the line of a bind mount,
  the register or the record names a folder at or above it.
  In the walk it is `continue`
  (`src/lean_mounts/the_walk_over_the_folders_above_a_path.rs:310`),
  so the folder counts as a mounted file system and the walk goes on above it.
- `Absence::Gone` is the qualification
  (`src/lean_idle_trees/tree_qualification.rs:219` to `:221`),
  whose reason reads "its workspace <path> is gone",
  and the tree goes when its last activity is older than `TREE_IDLE_SECONDS`,
  seven days
  (`src/lean_policy.rs:81`),
  through `src/lean_idle_trees/qualified_tree_removal.rs`.

So each of the three arms,
answering `Mounted`,
makes a workspace that is missing below that folder read as a live file system's missing entry,
and the tree whose ledger names it is removed at the seven-day bar.
The three are one answer by three roads,
and none of the three is a keep of its own:
they are the state the pass had before the question was added.

## Step 2: the shape that makes the decision reachable

(to be written)

## Step 3: the controls, red then green

(to be written)

## Step 4: the refusal arm with a real folder

(to be written)

## Step 5: what an automount point answers

(to be written)

## Step 6: the sentences

(to be written)

## What was run

(to be written)

## What was not verified, what the brief did not decide, and what was not run

(to be written)
