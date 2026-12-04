# The eight controls of the sweep and of the is-it-gone question, shown red

Unapproved and non-final:
the owner declares completion.

The merge `30dc304e2d` (2026-12-04) made the sweep of the services of removed worktrees,
and the question whether a service is gone,
read the service's own records.
Eight of the controls that merge carried reached `main` with no log that showed any of them
failing for the reason it exists,
and this repository's rule is that a guard test proves nothing until it is shown to fail,
which is rule `GFP` of `AGENTS.md`.
On 2026-12-04 a round took the release behaviour each of those eight guards away,
one at a time,
and ran that control alone on a rented machine with `--no-fail-fast`.
All eight were red by an assertion,
so no control needed mending and no line of release code changed.

This page records what each control guards,
the fault that made it red,
and the line the assertion stands on,
so that the next reader need not plant the same faults again.
The round's logs were kept under `keep/red-<count>-<control>.log` in its scratch folder,
which expires a day after its last change,
and every panic is quoted below so that nothing rests on those files,
with the instance name one of them carries written as `<instance>`.

Every file and line below is held to the tree by
`check-the-pages-citations.py` in the evidence folder beside this page,
which reads each citation and fails on one that has slipped off its line.
A panic names the line its assertion macro starts on and carries its message inside that macro,
which is how the cited lines of the test files are read.

## `the_sweep_ends_a_service_that_takes_connections_and_greets_nothing`

It guards that the sweep ends the process an instance's note names,
by the signal `stop_units` sends through that process's own descriptor
(`src/native/service/service_units_of_removed_worktrees.rs:199`,
whose answer is the `Ended::Sent | Ended::Gone` match at
`src/native/service/service_ended_through_a_pinned_handle.rs:209`).

The fault skipped that call and answered `true` in its place,
so the sweep reported a service it found and never ended.

Red at `src/native/service/service_units_of_removed_worktrees_tests.rs:1065`,
where the log holds the instance's own name in place of `<instance>`:

```text
assertion `left == right` failed: the sweep ended the service it found: [(<instance>, "a service still answers at this instance's address, and no note of it names a process this command could end")]
```

## `a_worktree_that_came_back_keeps_its_service`

It guards that the ending asks again,
at the instant it acts,
whether the mapped worktree is gone,
and does nothing when the worktree is there
(`src/native/service/service_units_of_removed_worktrees.rs:286`).

The fault inverted that condition,
so a worktree that is there had its service ended.

Red at `src/native/service/service_units_of_removed_worktrees_tests.rs:1128`:

```text
assertion `left == right` failed: the worktree is there again, so nothing was done
  left: Err("a service still answers at this instance's address, and no note of it names a process this command could end")
 right: Ok(false)
```

## `a_note_that_names_no_living_process_is_gone`

It guards that a note counts only when the kernel's birth identity for the number it holds
still equals the note's own identity (`src/native/service/service_is_gone_after_a_stop.rs:188`).

The fault inverted that comparison,
so a note of another birth read as a living service.
The control waited the whole `SERVICE_GONE_AFTER_A_STOP` and then failed.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:92`:

```text
a note of another birth names no service
```

## `an_instance_with_no_record_is_gone`

It guards that the question answers "gone" when none of the three records says a service is there
(`src/native/service/service_is_gone_after_a_stop.rs:104`,
`if !a_service_is_there(...) { return true; }`).

The fault inverted that condition,
so an empty machine was waited on instead of answered.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:71`:

```text
nothing names this instance, so its service is gone
```

## `an_address_that_answers_is_a_service_that_is_there`

It guards that an address the kernel answers for is read as a service that is there,
even when the note beside it names no living process:
the `AddressState::Serves` arm at `src/native/service/service_is_gone_after_a_stop.rs:150`.

The fault moved `AddressState::Serves` into the arm that means nothing is bound,
so a bound address read as gone.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:155`:

```text
a bound address is a service that is there, note or no note
```

## `a_note_that_names_a_living_process_is_not_gone_and_the_wait_is_bounded`

It guards two behaviours:
a note that names a living process is answered "there" (`src/native/service/service_is_gone_after_a_stop.rs:141`),
and the question gives up at `SERVICE_GONE_AFTER_A_STOP`
(`src/native/service/service_is_gone_after_a_stop.rs:109`).

The fault inverted the note's arm,
so a note naming a living process was read as naming none.
The control failed at its first assertion,
before its measurement of the wait could run,
so the second behaviour is not the one this fault reddened.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:112`:

```text
the process the note names is this one
```

## `an_address_this_command_cannot_read_is_not_gone`

It guards that an address whose answer says neither "held" nor "free" is read as "there":
the `AddressState::CannotTell` arm at `src/native/service/service_is_gone_after_a_stop.rs:150`,
which every error other than a refusal or a missing socket gives
(`src/native/service/service_is_gone_after_a_stop.rs:249`).

The fault moved `AddressState::CannotTell` into the arm that means nothing is bound,
so a socket file whose mode this command cannot read through read as a gone instance.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:203`:

```text
an answer this command cannot read keeps the journal
```

## `a_leftover_claim_is_a_gone_instance_and_a_held_one_is_not`

It guards two halves:
a claim file this call can take is a leftover and the instance is gone
(`src/native/service/service_is_gone_after_a_stop.rs:303`),
and a claim another process holds is a service arriving
(`src/native/service/service_is_gone_after_a_stop.rs:305`).

The fault swapped those two answers,
so a leftover read as an arrival and a held claim as a leftover.

Red at `src/native/service/service_is_gone_after_a_stop_tests.rs:263`:

```text
a claim another process holds is a service arriving
```

The first half of this control stayed green with the fault planted,
and the reason is worth knowing:
the probe's own claim removes the leftover file as the claim is dropped,
so the next look of the same question finds no claim file and answers "gone" anyway.
That half therefore holds the leftover claim against the wait,
not against the arm that reads it,
and only the second half reddens when that arm is inverted.

## Showing one of these red again

Plant the fault at the line named above,
keep it out of every pushed branch,
and run one control on a rented machine:

```sh
# package/git-policy/cli: one control, red by its own assertion
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:native:rented:test -- <machine> --no-fail-fast \
  service::service_is_gone_after_a_stop::tests::an_address_that_answers_is_a_service_that_is_there
```

The control answers for itself only when the run's summary line says one test ran and it failed,
which is the line each log of this round holds,
as `1 test run: 0 passed, 1 failed` with the rest of the library skipped.
