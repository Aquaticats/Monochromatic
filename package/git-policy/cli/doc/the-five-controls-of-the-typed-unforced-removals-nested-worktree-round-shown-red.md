# The five controls of the typed unforced removal's nested worktree round, shown red

Written 2026-12-06T08:58:41-05:00 (`date --iso-8601=seconds`).

Unapproved and non-final:
the owner declares completion.

The merge `4252f3f85d` (2026-12-05T01:07:38-05:00) gave a typed unforced `git worktree remove` the question
both automatic routes already asked,
whether a worktree this repository registers stands inside the one the command names,
and a refusal when one does.
Five of that round's controls reached `main` with no log that showed any of them failing for the reason it exists,
and this repository's rule is that a guard test proves nothing until it is shown to fail,
which is rule `GFP` of `AGENTS.md:1686`,
the package guide's section "Show that a guard works" at
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1260`.
On 2026-12-06 a round took the behaviour each of those five guards away,
one at a time,
as an uncommitted edit on a rented machine,
and ran that control alone there with `--no-fail-fast`.
All five were red by an assertion of the control itself,
so no control needed mending and no line of release code changed.

This page records what each control guards,
the fault that made it red,
the line the assertion stands on,
and the panic in its own words,
so that the next reader need not plant the same faults again.
The round's logs are kept under `keep/` in its scratch folder,
which expires a day after its last change,
and every panic is quoted below so that nothing rests on those files.
No panic quoted here carries an instance name;
the executable control's log holds three,
and the log keeps them.
Worktrees a guest made stand as `<the removed worktree>`,
as the logs hold them under a path of their own.

Every file and line below is held to the tree by
`check-the-pages-citations.py` in the evidence folder beside this page,
which reads each citation and fails on one that has slipped off its line.
A panic names the line its assertion macro starts on and carries its message inside that macro,
which is how the cited lines of the test files are read.

## `a_volume_that_holds_a_worktree_of_this_repository_keeps_the_removal_from_going_on`

It guards that the person's own unforced `git worktree remove` refuses a worktree that holds a linked worktree of
this repository,
ending in the refusal's own status,
naming the worktree inside and real Git's own `--force`,
and leaving both worktrees listed and the nested one usable.
The refusal is the ask at
`package/git-policy/cli/src/native/worktree/worktree_remove_the_conditions_before_the_destroy.rs:404`,
before the Git-work proof,
and asked again at `package/git-policy/cli/src/native/worktree/worktree_remove_the_conditions_before_the_destroy.rs:432`,
after it.
Both call one function,
which answers no reason for a forced removal at
`package/git-policy/cli/src/native/worktree/worktree_remove_the_conditions_before_the_destroy.rs:591`
and otherwise asks the reading at
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:78`.
The round ran on the tree of its tip,
`78d4a120d5`,
where the two asks stood in `worktree_remove_when_every_condition_holds.rs`;
`97d7963488` moved them into `worktree_remove_the_conditions_before_the_destroy.rs` on 2026-12-06,
and the line numbers of the faults in this page are those of the round's tree.

The fault took both asks out:
lines 365 to 377 and lines 564 to 571,
the two `if !request.plan.force` guards and their bodies,
were deleted,
so the typed route asked nothing about a worktree inside the one it removes.
A first fault took out the ask at 365 to 377 alone,
and that control reddened only at the `--force` words,
because the second ask at line 565 still refused the removal:
the refusal the control exists for still happened,
so that fault is kept as the log
`the-executables-control-reddened-only-on-the-force-words-with-the-ask-at-366-alone-taken-out.log`
and not as this control's red.
The wider fault is the one that takes the behaviour away.

The assertion stands on
`package/git-policy/cli/src/native/binary/binary_worktree_removal_around_a_volume_tests.rs:667`,
and the log is `keep/red-4-the-executables-volume-control-with-both-asks-taken-out.log`,
one test run of one,
none passed.
The panic,
with the worktree the removal was asked for standing as `<the removed worktree>`:

```text
assertion `left == right` failed: a removal kept for a worktree inside it ends in the refusal's own status: monochromatic-git-policy-cli: removed the worktree <the removed worktree>, and Git no longer lists it, but what someone else put inside it is left where it stands, so the path is still taken:
  - a nested subvolume or another filesystem at <the removed worktree>/.claude/worktrees/inner
The directories that lead to each of them are left too, and every other entry of the worktree was removed. Nothing of what is left was moved, unmounted or deleted.
Move each one out of the directory it stands in. The directories that then hold nothing go from the deepest one up with `rmdir`, which the kernel allows for an empty subvolume root too, and <the removed worktree> is free for `git worktree add` once they are gone. A mount point is released with `umount`, which keeps what is mounted there; a subvolume that is another repository's worktree goes with `git worktree remove <path>` run in that repository, which keeps its branch and refuses while anything there is uncommitted.

  left: Some(0)
 right: Some(1)
```

## `a_worktree_registered_inside_keeps_the_outer_one`

It guards that the reading answers the sentence when a registration names a worktree inside the one a removal takes,
and that the sentence names that worktree and says its `HEAD` is on no branch:
the reading at
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:137`,
the sentence at `package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs:323`,
and the branch-less half of it at `package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs:330`.

The fault emptied the list of registrations a removal takes,
which is the reading's only input:
`return Ok(inside);` at `package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:183` became `return Ok(Vec::new());`,
so every removal was told nothing stands inside it.

The assertion stands on
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs:139`,
and the log is `keep/red-1-a-worktree-registered-inside-keeps-the-outer-one.log`,
one test run of one,
none passed.

```text
a worktree registered inside the one being removed keeps it
```

## `a_registration_that_cannot_be_read_keeps_the_outer_one`

It guards that a registration whose record names no folder of its own keeps the outer worktree,
rather than being read as "nothing inside":
the refusal at `package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:242`,
whose words the reading answers with at
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:105`.

The fault removed that refusal,
lines 242 to 247,
so a record that resolved to the registration's own folder read as a worktree that is not inside the one being removed,
and the answer became "nothing inside".

A first fault wrapped the record's read in `unwrap_or_default` at
`package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:205`,
as though an unreadable record named no worktree,
and the control stayed green:
this control's record is a readable file whose bytes name no folder,
so the read never fails and that fault changes nothing here.
That log is `keep/green-under-a-fault-that-did-not-take-the-behaviour-away-unwrap-or-default.log`,
one test run of one,
passed.
The control is not what was wrong there;
the fault missed the behaviour the control guards.

The assertion stands on
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs:166`,
and the log is `keep/red-2-a-registration-that-cannot-be-read-keeps-the-outer-one.log`,
one test run of one,
none passed.

```text
a registration that cannot be read keeps the outer worktree
```

## `a_worktree_with_no_registration_inside_is_no_reason`

It guards the arm that must not change:
a worktree with nothing registered inside it is removed as before,
which is the `None` the reading answers at
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:118`
when the list of registrations inside is empty at
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:110`.

The fault deleted that `None`,
so an empty list fell through to the sentence at line 136 and every removal of an ordinary worktree was refused:
the fault is over-refusal,
and the control reddens on it.

The assertion stands on
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs:182`,
and the log is `keep/red-3-a-worktree-with-no-registration-inside-is-no-reason.log`,
one test run of one,
none passed.

```text
assertion `left == right` failed: a worktree nothing is registered inside is no reason to keep it
  left: Some("another worktree this repository registers is inside it (), and a removal of this one would take that worktree's files and its own record with it")
 right: None
```

## `a_worktree_registered_inside_keeps_the_outer_one_in_a_reftable_repository`

It guards the same answer over a repository whose reference store is reftable:
the reading must find the record that names the nested worktree there and answer the sentence,
which is the record read at `package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:206`
and the sentence at `package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs:338`.

The fault read the record from the wrong place in the registration's own folder:
`admin.join("gitdir")` at `package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:206` became `admin.join("HEAD")`,
so the reading took the record that names the registration's branch,
or its commit,
for the record that names its worktree.
The fourth round measured that the `gitdir` record stands at the same path in both stores,
so the fault a reftable repository can be given is a record read into the wrong field,
not a record kept somewhere else;
what the store answers is the run's own:
under this fault the reading found nothing inside the worktree being removed,
which is the state this control exists for.

The assertion stands on
`package/git-policy/cli/src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one_tests.rs:262`,
and the log is `keep/red-5-a-worktree-registered-inside-keeps-the-outer-one-in-a-reftable-repository.log`,
one test run of one,
none passed.

```text
a worktree registered inside the one being removed keeps it
```

## Showing one of these red again

Plant the fault at the line named above,
keep it out of every pushed branch,
and run one control on a rented machine,
whose name is the round's own:

```sh
# package/git-policy/cli: one library control, red by its own assertion
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:native:rented:test -- <machine> --no-fail-fast \
  -E 'test(=worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::tests::a_worktree_registered_inside_keeps_the_outer_one)'
```

The executable's control runs on the other target:

```sh
# package/git-policy/cli: the control that starts the built executable against real Git
mise run //package/git-policy/cli:native:rented:test:binary -- <machine> --no-fail-fast \
  -E 'test(=worktree_removal_around_a_volume::a_volume_that_holds_a_worktree_of_this_repository_keeps_the_removal_from_going_on)'
```

The control answers for itself only when the run's summary line says one test ran and it failed,
which is the line each log of this round holds,
as `1 test run: 0 passed, 1 failed` with the rest of the target skipped.
