# The commit service's `journal/busy` folder, gone under a running service, is made again for the request that needs it

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_a_commit_whose_record_cannot_be_written_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_a_commit_whose_record_cannot_be_written_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/landing/service_land_hung_write_tests.rs` is now `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_hung_write_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `cc9762a824`.
`package/git-policy/cli/src/native/service/service_busy.rs` is now `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_busy.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_busy_tests.rs` is now `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_busy_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_client_send_and_wait.rs` is now `package/git-policy/cli/src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_send_and_wait.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/service/service_server.rs` is now `package/git-policy/cli/src/what_happens_when_you_type_a_command/running_the_background_commit_service_and_the_work_after_each_commit/service_server.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.

Unapproved and non-final:
the owner declares completion.

## What a person saw

A commit refused with a sentence naming its record's folder and the answer the operating system gave there,
while nothing was wrong with the repository:

```text
The commit service could not write its record of this commit, so it was not made. The record of this commit was to be written in <the fixture>/journal/busy, and the operating system answered: No such file or directory. Free space on the disk that holds that folder, or make that folder writable, then run the commit again. Nothing in the repository changed.
```

Two shapes of one state were measured on 2026-12-06.
Through the service's own client,
a commit whose record folder was taken away from a running service ended `Unavailable` with that sentence as its cause.
Through the command a person types,
the same state ended `1` with the same sentence,
and the branch did not move.
The run that first met it was a capped threaded one
(`git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`):
its service answered six admissions `unavailable` at `<the fixture>/journal/busy/<id>.decision`,
each with `No such file or directory`,
and its client ended `MayNotHaveLanded`.

## Where the folder is removed and made, and where both answers went

`package/git-policy/cli/src/native/service/service_busy.rs`,
as `main` held it at `370ccad44a`,
lines 278 to 284:

```rust
    pub fn new(
        journal: PathBuf,
        slow_after: Duration,
    ) -> Arc<Self> {
        let directory: PathBuf = journal.join(DIRECTORY);
        let _removed = std::fs::remove_dir_all(directory.as_path());
        let _made = std::fs::create_dir_all(directory.as_path());
```

The two dropped results are `_removed`,
the answer of `std::fs::remove_dir_all` at line 283,
and `_made`,
the answer of `std::fs::create_dir_all` at line 284.
`new` is called once for each service that starts,
by `package/git-policy/cli/src/native/service/service_server.rs:196`:

```rust
    let board: Arc<LandingBoard> = LandingBoard::new(context.journal.clone(), settings.stuck_after);
```

No other line of the crate removes that folder,
so after `new` returns,
the folder's absence can only come from one of the two answers being a failure that was dropped,
or from a second `LandingBoard` on the same journal,
whose own `remove_dir_all` takes away what the first made.

What each answer can be:

- `remove_dir_all` at line 283:
  `NotFound` is the ordinary first start,
  when no earlier service left anything;
  `EACCES` or `EPERM` when the folder or one inside it lost the account's write permission;
  `EROFS` on a read-only mount;
  `EMFILE` or `ENFILE` when the process's descriptor table is full,
  because the standard library's removal holds one descriptor per directory it walks;
  and `ENOTDIR` when a plain file stands where the folder should be.
- `create_dir_all` at line 284:
  `EACCES`,
  `EROFS`,
  `ENOSPC` and `EDQUOT`;
  `ENOENT` when a parent is gone or is not a directory,
  the journal folder included;
  and `EEXIST` when a plain file stands at the folder's name and is not a directory.

`package/git-policy/cli/src/native/service/service_busy.rs:334` is the only write into that folder for a request:

```rust
    pub(crate) fn decide(
        &self,
        id: &str,
        outcome: &str,
    ) -> std::io::Result<Decision> {
        let decision: PathBuf = self.decision_path(id);
```

Its write,
`write_private_file_unsynced`,
stages the decision beside its name inside that folder,
so a folder that is not there answers `ENOENT` and nothing is decided.
`begin_group` turns that `std::io::Error` into the refusal and its cause,
at `service_busy.rs:469` on `main`,
whose `why` and `cause` the client prints.
No code between `new` and that write looked at the folder again,
so one failed make,
or one removal,
left every request of that service refused for as long as it ran.
The client ends `MayNotHaveLanded` when a later write of the same request is refused or too slow,
at `package/git-policy/cli/src/native/service/service_client_send_and_wait.rs:250` on `main`,
or when the connection broke more than `RECONNECTS` times,
at `:244`,
which is what the 2026-12-06 run's client did after its retries.

## What is established, and what is not

Established by measurement on 2026-12-06,
before the mend:
the folder taken away from a running board,
and the folder that cannot be made because a plain file stands at its name,
each answered the first request with a refusal naming that folder and the system's own answer.
The first of those two states is exactly the state the 2026-12-06 threaded run printed,
`No such file or directory (os error 2), whose kind is NotFound`,
at `<the fixture>/journal/busy/<id>.decision`.

Not established:
which of the two answers was the failure in that run.
Both were dropped,
so no line of that run's log says what the removal or the make met,
and its kept log holds only the six refusals.
A second `LandingBoard` on one journal was not ruled out either:
`a_new_board_removes_what_an_earlier_service_left` in
`package/git-policy/cli/src/native/service/service_busy_tests.rs` shows that a second board removes the first board's folder deliberately,
and a service restarted on one journal does exactly that.

## What the service does now

`package/git-policy/cli/src/native/service/service_busy.rs` changed in two places.
`new` reads both answers:
a removal that fails for any reason other than `NotFound` writes one service warning naming the folder and the answer,
and a make that fails writes one naming the same,
so a folder this service could not clear or make says so when it starts,
instead of leaving every request to fail with nothing said.
`decide` makes the folder again for the one write that answered `NotFound`,
and writes once more,
because every file in that folder is the board's own and no decision of any request removes it.
A folder that still cannot be made is answered with the make's own error,
which `begin_group` already carries to the person as the cause.

What the mending does not do:
it does not retry the whole commit,
it does not lengthen a bound,
and it does not answer a folder that cannot be made as if it had been made.
A file standing at the folder's name is still a refusal,
and its sentence names that file and `Not a directory`.

## The controls

Two are the board's own,
in `package/git-policy/cli/src/native/service/service_busy_tests.rs`.
`a_record_folder_that_was_taken_away_is_made_again_and_one_that_cannot_be_made_is_told`
takes the folder away and demands the request be admitted and its record written,
then puts a plain file at a second board's folder name,
and demands the refusal name that folder with the answer the system gave.

One is the service's,
in `package/git-policy/cli/src/native/landing/service_land_hung_write_tests.rs`.
`a_commit_whose_record_folder_was_taken_away_after_the_service_started_still_lands` starts a service,
waits for its folder,
takes the folder away,
and demands the commit land and the folder be there again.

Two are the command's,
in `package/git-policy/cli/src/native/binary/binary_a_commit_whose_record_cannot_be_written_tests.rs`.
`a_commit_whose_record_folder_was_taken_away_lands_anyway` is the same state through the program a person runs.
`a_commit_whose_record_folder_cannot_be_made_says_its_own_answer` keeps issue 6289's second cause,
a plain file at the folder's name,
whose answer is `Not a directory`.

Each was red before the code it guards,
by its own name,
at a failed assertion:
the two service-side ones against `main`'s code,
and the command's one with `decide`'s repair taken out for one run.

## How to repeat it

On this workstation,
in the package folder:

```sh
# package/git-policy/cli: the board's controls
mise run //package/git-policy/cli:native:test:host -- service::service_busy::tests
```

On a rented machine,
which is where this crate's tests run
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"):

```sh
# package/git-policy/cli, with MVM_BACKEND and MVM_OVH_FLAVOR exported as that section names them
mise run //package/git-policy/cli:native:rented:test -- <the round's label> 'service::service_busy::tests'
mise run //package/git-policy/cli:native:rented:test -- <the round's label> 'landing::service_land'
mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'a_commit_whose_record_cannot_be_written::'
```

The thread shape that first met the state is the module as threads of one process on one processor,
which no task of this package runs:

```sh
# package/git-policy/cli, inside the rented machine, with the environment its action sets
taskset --cpu-list 0 cargo test --locked --offline --features test-only-switches --lib --no-fail-fast landing::service_land -- --test-threads=8
```

## What does not work, and why it is not the mend

- **A longer ceiling,
  or more tries of the whole commit.**
  The refusal comes before anything was decided,
  so a longer wait cannot change it,
  and the project's rule is that a commit never fails,
  which a retry does not by itself deliver.
- **Answering a folder that cannot be made as if it had been made.**
  That would land a commit whose landing record could not be written,
  and a withdrawal would then find no decision to respect.
- **Removing the record's folder on a timer,
  or making it on every request.**
  Every request that made it would hide a real removal,
  and the cheapest repair is the one write that met the absence.

## Upstream filing decision

Nothing to file:
the code is this repository's own,
and no external tool is involved beyond the operating system's `mkdir` and `renameat2`,
whose answers this page quotes through this crate's refusal sentences.
