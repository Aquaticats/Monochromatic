# The git wrapper's leftover commit-service unit names a runtime program link that a toolchain update leaves dangling: `status=203/EXEC`, and the first commit after the update is refused

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/service/service_instance.rs` is now `package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_socket_paths_and_unit_names_of_one_service_instance/service_instance.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/the_earlier_releases_unit_files_and_their_markers.rs` is now `package/git-policy/cli/src/names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/the_earlier_releases_unit_files_and_their_markers.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.

Affected:
`monochromatic-git-policy-cli` 0.6.1-alpha.62 on this workstation,
whose unit `monochromatic-git-policy-cli@.service` was written 2026-11-29T05:20 by an earlier release of the same wrapper.
Recorded 2026-12-06T13:06:20-05:00 by a round that met it while committing
(`package/pi-plugin/cost-dismissal`'s `verify:extension`).

## Symptom

A commit after the toolchain moved the wrapper from 0.6.1-alpha.61 to 0.6.1-alpha.62
(`f0d07e1334`,
"chore(toolchain):
the Git wrapper moves to 0.6.1-alpha.62",
installed here at 2026-12-06T12:57) waited ten seconds and was refused,
and the journal of that worktree's service unit holds five of these,
then the start limit:

```text
monochromatic-git-policy-cli@<instance>.service: Unable to locate executable '/run/user/1000/monochromatic-git-policy-cli-bin': No such file or directory
monochromatic-git-policy-cli@<instance>.service: Failed at step EXEC spawning /run/user/1000/monochromatic-git-policy-cli-bin: No such file or directory
monochromatic-git-policy-cli@<instance>.service: Main process exited, code=exited, status=203/EXEC
monochromatic-git-policy-cli@<instance>.service: Failed with result 'exit-code'.
monochromatic-git-policy-cli@<instance>.service: Scheduled restart job, restart counter is at <n>.
monochromatic-git-policy-cli@<instance>.service: Start request repeated too quickly.
monochromatic-git-policy-cli@<instance>.service: Failed with result 'start-limit-hit'.
```

`systemctl --user status` of the unit then reads,
with the worktree's instance name replaced by `<instance>`:

```text
Active: failed (Result: start-limit-hit) since Sun 2026-12-06 12:58:39 EST
Process: 117886 ExecStart=/run/user/1000/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run --journal <state dir>/<instance> --git /usr/bin/git --instance <instance> (code=exited, status=203/EXEC)
```

## What was found

The unit file is the one the manager reads:

```sh
systemctl --user cat monochromatic-git-policy-cli@<instance>.service
# /run/user/1000/systemd/user/monochromatic-git-policy-cli@.service
# Written by the git wrapper for its commit service (monochromatic-git-policy-cli-unit); the wrapper rewrites this file when it changes.
```

Its `ExecStart=` names the runtime link,
not a release:

```text
ExecStart=/run/user/1000/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i
```

That link still pointed into the release folder the update deleted:

```text
/run/user/1000/monochromatic-git-policy-cli-bin -> <home>/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli/0.6.1-alpha.61/monochromatic-git-policy-cli-0.6.1-alpha.61-x86_64-unknown-linux-gnu/monochromatic-git-policy-cli
```

and the toolchain folder holds only the newer release the update unpacked:

```text
0.6.1-alpha.62
current -> 0.6.1-alpha.62
```

`package/git-policy/cli/src/native/service/service_instance.rs:235` names the link,
and nothing in this checkout calls the function that builds its path:

```rust
pub const PROGRAM_LINK: &str = "monochromatic-git-policy-cli-bin";

/// The per-user link the service unit's `ExecStart=` names.
pub fn program_link(runtime_dir: &Path) -> PathBuf {
    return runtime_dir.join(PROGRAM_LINK);
}
```

Two reads say no release on `main` writes that unit file either.
`package/git-policy/cli/src/native/service/the_earlier_releases_unit_files_and_their_markers.rs:16-20` says so:

```rust
//!  Nothing here writes a unit file:
//!  the layer that did is deleted
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  `:134` to `:143`).
```

and that decision says the wrapper's base needs no manager,
and that "no enhancement writes a unit file or asks for a reload".

## Root cause

Measured,
in the order the journal holds it:

1. The alpha.61 service of this worktree retired when a client asked it to
   (`retire requested by a client; this service is release "0.6.1-alpha.61" and exits after its batch`),
   which is what a client of another release asks.
2. The client asked the manager to start the unit the earlier release left,
   and the manager could not exec its `ExecStart=`:
   the runtime link named a release folder the update had deleted,
   so every attempt ended `status=203/EXEC`,
   five times,
   until `start-limit-hit`.
3. The commit was refused after the client's ten-second wait.

The link is not rewritten by anything on `main`,
and the unit file is not rewritten either,
which is why the state survives the update.
What the wrapper does about this state is recorded in
`package/git-policy/cli/doc/the-units-program-link-is-pointed-at-the-running-release-2026-12-06.md`.

Not read:
what path landed the next commits.
The unit stayed `failed` across them,
so they were not landed through it.
Whether some other service answered them,
or the wrapper took a path that needs none,
was not traced in this round.

## Verification

One run,
2026-12-06T12:55 to 13:00,
on `monochromatic-git-policy-cli` 0.6.1-alpha.62:

- The commit that first needed the service after the update was refused,
  after ten seconds,
  with the `203/EXEC` journal above.
- The same commit,
  run again after that `start-limit-hit` at 12:58:39,
  landed at 13:00:41:
  `1c912cf462`,
  "refactor(pi-plugin-cost-dismissal):
  the verification passes the package's lint",
  on branch `fix/pi-plugin-cost-dismissal-verify-extension-runs-a-verification-on-the-shared-host`.
- The three commits after it (`a255666aea`,
  `59479cf03b`,
  `70e6b9941e`) landed with no second attempt.
- The unit's state was still `failed (Result: start-limit-hit)` after each of them,
  and the runtime link still named the deleted alpha.61 folder.

## Verified workaround

Run the same commit again.
The wrapper's client waits for the service,
and the second attempt landed with no other change;
each later commit of that session needed no second attempt.

Observed here,
not proved:
one worktree,
one toolchain update,
one recovery.
Nothing says why a second attempt differs from the first,
and no second meeting of this state was seen,
so where the refusal repeats is not known.

Tradeoff:
the refused attempt costs the client's ten-second wait plus the work it had prepared,
and the recovery is a person noticing a refusal and running the commit again.

## What does not work, and what was not tried

- Not tried:
  `systemctl --user reset-failed` of the two units,
  pointing the runtime link at the current release,
  or deleting the leftover unit files and reloading the manager.
  The round could write nothing outside its worktree,
  and a change of this kind is the coordinating session's to make.
  `doc/troubleshooting/cli-git-service-unit-names-a-removed-program-status-203-exec.md`
  records that recovery for the older single-unit design,
  where running the commit again did not help.
- Not true on this machine:
  "running the commit again reproduces the same state".
  It was the recovery that worked here.
- Not tried:
  waiting for the start limit to expire on its own.
  The unit stayed failed across three commits.

## Upstream filing decision

Nothing to file:
the wrapper is this repository's own tool (`package/git-policy/cli`),
so there is no upstream tracker.
The open question above is the wrapper's own,
and it is recorded here rather than filed.
