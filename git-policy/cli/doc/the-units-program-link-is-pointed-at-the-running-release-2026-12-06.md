# The program link a commit service unit starts its program through is pointed at the release that is running

Recorded 2026-12-06 by the round
`fix/git-policy-cli-a-commit-lands-first-time-when-an-earlier-releases-unit-names-a-program-link-that-leads-nowhere`,
whose report is not part of this page.
Unapproved and non-final:
the owner declares completion.

This page answers the state the record below holds:

- `doc/troubleshooting/git-wrapper-leftover-commit-service-unit-names-a-dangling-program-link.md`,
  where a unit an earlier release left names a program link that a toolchain update left pointing at a release folder it deleted,
  and the first commit after that update was refused.

## What was read on `main` before the change

- The link's name and the function that builds its path are `PROGRAM_LINK` and `program_link`,
  both in `package/git-policy/cli/src/native/service/service_instance.rs`,
  and the record's line numbers hold.
- Nothing on `main` called `program_link`:
  the one reader of `PROGRAM_LINK` was the failure text a person reads for another release's service
  (`package/git-policy/cli/src/native/landing/service_messages.rs`),
  and no release writes a unit file
  (`package/git-policy/cli/src/native/service/the_earlier_releases_unit_files_and_their_markers.rs`,
  the paragraph that says so).
  So the link was pointed by the provisioning layer the decision deleted
  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
  `:134` to `:143`),
  and by nothing since.
- The client asks a manager for no start of a unit:
  the settings it submits a commit with name no watcher of a manager's unit
  (`package/git-policy/cli/src/native/landing/service_commit_input_notes_and_embedded_commit.rs`,
  `managed_client_config`).
  Its one way to make a manager start such a unit is a connection to the address a socket unit holds,
  so a unit whose program cannot be exec'd is seen by the client only as an address that takes connections and greets nothing,
  and the wait ends at the start wait with a refusal.
- The retirement of an earlier release's files does not reach this state:
  it looks for the names the releases before the rename wrote
  (`an_earlier_release_is_there` in
  `package/git-policy/cli/src/native/service/service_server_earlier_release_units.rs`),
  and the leftover unit carries this release's own name,
  which the record's `systemctl --user cat` shows.

## What the wrapper does about it

`package/git-policy/cli/src/native/service/the_program_link_a_service_unit_runs.rs`
points the link at this release's own program,
and the start of a worktree's service calls it before its first connection
(`package/git-policy/cli/src/native/service/service_server_start_by_the_wrapper.rs`,
`start_seamed`,
which is `start_within` since 2026-12-25),
so the manager's start of a unit an earlier release left runs the release that is running now.
Only a link that leads nowhere is written:
a link naming a program is a release that is there,
and a command that rewrote it would move the link away from a release another command is running for no gain.
The link is made whole under a temporary name and renamed onto its own name,
so a manager reading it reads a whole link at every moment.
A link that cannot be pointed is one line of warning and never a failed commit.

The control the round added runs one wrapped commit in that state
(`package/git-policy/cli/src/native/binary/binary_service_program_link_of_a_leftover_unit_tests.rs`):
it writes the two unit files the earlier release wrote,
leaves the link naming a release folder that is not there,
and plays the manager with a stand-in that holds the worktree's address and starts the program the unit's `ExecStart=` names on a connection.
The commit must land on its first attempt,
and the stand-in must record no failed start.

## What rests on what

- The unit texts the control writes are copied from the capture in
  `doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence/the-unit-text-the-slices-and-the-sessions.txt`,
  with the comment lines above them left out.
- The stand-in is not systemd and no claim about systemd rests on it.
  It differs from systemd in one way,
  which its own doc says:
  a manager passes the listening descriptor to the service it starts,
  and the stand-in names the address with `--path` instead,
  because a control cannot tell a child its own process number before that child exists.
- The commit the control makes is served by this release's real program,
  started through the link,
  and the control reads the failure of a start from `Command`'s own refusal,
  which is the exec systemd answers `status=203/EXEC` to.

## What is left open

- A link naming another release's program that is still there is left alone.
  A leftover unit that names such a link starts that release,
  and a client of this release asks it to retire,
  which is the `OtherRelease` ending rather than this one.
  No round has met that state,
  and this page claims nothing about it.
- No real user manager was asked by this round:
  the checks ran on a rented machine with no service manager of the account's own,
  and the stand-in is the whole of what was exercised.
