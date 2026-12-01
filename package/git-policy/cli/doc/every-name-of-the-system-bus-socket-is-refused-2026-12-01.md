# Every name of the machine's system bus socket is refused, not one spelling

Round started 2026-12-01T09:53:00-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
Nothing in this document was reviewed by anyone but this round,
and its own second pass would be the same vendor's.

A sentence that names a file under `keep/` points at the fuller record in the round's own scratch folder,
which expires a day after its last change,
so every fact this record needs from one of those files is quoted here as well.
What is open at the time of writing is named in "What is open" at the end.

## The subject

Issue 6813.
`is_the_system_bus` (`package/git-policy/cli/src/native/service/systemd_dbus_session_address.rs`)
compared a socket with the one string `THE_SYSTEM_BUS_SOCKET`,
`/run/dbus/system_bus_socket`,
and `/var/run/dbus/system_bus_socket` and a link that leads to that socket both passed it.
The guard keeps a stop away from the machine's own system manager
(`process/a_service_unit_stopped_through_the_accounts_manager.rs` refuses such a socket by name before it connects),
so a spelling that passes it is a stop that could be asked of that manager.

The same defect is finding L10 of the first page and finding L9 of the second page
of the two reads of `0.6.1-alpha.59`,
and `doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md` says one issue answers both.
That page's Rounds paragraph for each of the two findings says no round of the plan changes this file,
and the two planning documents of the forced removal name neither file nor the function.

## What was found, and what decides the mend

The finding holds on `main` by its source lines,
and a control on the branch fails on the comparison they make:
`is_the_system_bus` answered `socket == Path::new(THE_SYSTEM_BUS_SOCKET)`,
so the answer is about the two texts and nothing else.

Two records decide that the answer must be about the place instead:

- `SPEC.md`,
  in the section "Every wait has a bound",
  says of two names of one folder:
  "Two spellings of one folder are one address there:
  a link,
  a `..` part,
  and a link already on the way,
  which this account has in `/var/run` reaching `/run`,
  all reach the one socket,
  so the file system decides that question and never the two texts."
- `SPEC.md`,
  in "Where the service listens",
  says the service's name carries "the digest of the directory's real path and never of its spelling,
  so two spellings of one runtime directory are one service".

The commit that built the guard says the same in its own words
(`6c993d7dfd`,
2026-11-30T08:14:04-05:00):
"A socket read from `DBUS_SESSION_BUS_ADDRESS` named no manager in particular,
so the removal's stop of a worktree's own units could have asked the machine's system manager.
The module that owns where the session bus listens now tells the two apart:
an address that names the system bus answers no session bus."

So the mend reads the file system and not the two texts.
What the guard refuses is the same socket it refused before;
what changes is which names reach that refusal,
which is the fix's own documented purpose and not a new refusal of a new thing.

## The mend

`the_same_socket(named, socket)` is the whole comparison now,
and `is_the_system_bus` is `the_same_socket(socket, Path::new(THE_SYSTEM_BUS_SOCKET))`.
Its three answers,
in order:

1.  the two texts are equal,
    which is the machine's own name for the socket and needs no file system;
2.  `std::fs::canonicalize` of both names answers and the two places are equal,
   which reads every link and every `..` part,
    `/var/run` reaching `/run` included;
3.  `std::fs::metadata` of both names answers and the device and inode are equal,
   which is one file with two names and no link between them.

A name the file system cannot answer for proves nothing and is not the socket.

The record of what a control may not do holds:
no process-wide state is changed,
the control makes its own fixture through `crate::test_support::fixture`,
and it reads no place of the real machine.

## The control, red and green

`service::systemd_dbus::tests::every_name_that_leads_to_one_socket_answers_as_that_socket` is the control.
It makes one fixture with `run/dbus/system_bus_socket` in it
and asks the comparison about:

- `var/run/dbus/system_bus_socket`,
  where `var/run` is a link to `run`;
- `run/dbus/../dbus/system_bus_socket`;
- a link made in another folder,
  and a link that leads through that link;
- a second name of the one file,
  made with `std::fs::hard_link`;
- a session socket of the fixture's own,
  which must answer no;
- a name nothing stands at,
  which must answer no.

The file at the socket's name is a plain empty file and not a socket:
the comparison reads which file a name reaches and not what the file is,
and the control says so where it makes the file.

Its red is commit `44fb6341cf`,
whose `the_same_socket` body is `main`'s comparison and nothing else,
so every arm that must answer yes fails there and the file-system answer is the only change between the two commits.
What it printed is in `keep/`;
see "The runs" below.

## The runs, and where they happened

This crate's check,
clippy and tests run on a rented machine
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
so nothing of the crate was compiled on the workstation,
and the one machine this round made was called `wn-r1`.
Each call is `mise run //package/git-policy/cli:native:rented:<action> -- wn-r1`,
in its own `systemd-run --user --scope --slice=agent-work.slice`,
with `MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`.

The size the decision fixes was out of stock in `DE1`,
which is the region the create asks first,
and a create that names a size outright stops at the first region that does not have it:
`mvm: no flavor named "c3-16-flex" is in stock in region DE1`,
raised from `regionPlan` rather than walked past as the two stock refusals are.
So the calls name the regions that do have it,
`MVM_OVH_REGIONS="EU-SOUTH-MIL,EU-WEST-PAR,GRA11"`,
which is the way out the round's own rules name ("another region"),
and `mvm --backend ovh sizes --server-type c3-16-flex` was refused the same way,
which is how the stock was read without making anything.
The provider answered 500 to the first call of this round's listing,
and the same call a minute later made the machine,
as `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md` says it will.

Three later calls met the provider's 500 too:
a listing before the green run,
an `exec` at the machine's shared folder,
and a push.
Each was answered by running the same call again and the machine was untouched,
which is what the provider page says happens;
each of those runs' output is kept under `keep/` in the round's scratch folder.

What the calls answered,
each on a tree that holds the last merge of `main` this round made:

- `check` exit `0`,
  its cargo line saying `Finished` with no finding;
- `clippy` exit `0`,
  the same way,
  which is `cargo clippy --locked --offline --all-targets -- -D warnings`;
- `test` on the filter `service::systemd_dbus`:
  `Summary [ 4.027s] 24 tests run: 24 passed, 11934 skipped`,
  which holds the control of issue 6813 and the alpha.58 control beside it;
- `test` on `service::systemd_dbus`,
  `process::a_service_unit_stopped_through_the_accounts_manager`,
  `landing::service_route`,
  `worktree::worktree_removal_stops_units`,
  `invocation::management_service_stop_units_of_removed_worktrees`,
  `service::service_own_socket_of_a_retire_that_served_nothing`,
  `service::service_own_worktree_gone_and_the_stop_of_its_socket` and `source_guard`:
  `Summary [ 20.502s] 325 tests run: 325 passed, 11652 skipped`.

The red run,
before the fix and on the comparison `main` makes:
`Summary [ 0.024s] 1 test run: 0 passed, 1 failed, 11957 skipped`,
and the failing arm is the `var/run` one.

`mise run //package/git-policy/cli:format:rust -- --check` exits `0`,
and the repository's linter over the two files this branch changed names no line this round wrote.

The branch rode five merges of `main` while it worked,
and the calls above were run again on the tree of the fifth:
`check` and `clippy` exit `0`,
and the test filter answers `Summary [ 21.587s] 326 tests run: 326 passed, 11688 skipped`
(one more than the fourth merge's 325,
which is a control another round's merge added to a module the filter names).
None of the five merges changed a line of the two files this record is about.

## What this record does not verify

- The change is read,
  not met by a real address variable:
  no test points `DBUS_SESSION_BUS_ADDRESS` at `/var/run/dbus/system_bus_socket` and runs a removal,
  because a stop that reached that socket would ask the machine's own system manager.
  What is proved is the comparison itself,
  on names made in a fixture,
  and the two callers of it are unchanged lines.
- The third comparison (`std::fs::metadata` device and inode) is proved on one file with two names in one fixture;
  it is not proved across a bind mount of `/run`,
  which no test of this crate makes.
- The two planning documents the brief names do not mention this file,
  so nothing there needed changing and nothing there was checked beyond that silence.

## What is open

- Whether the machine's own private socket,
  `/run/systemd/private`,
  should be refused by name as well.
  It is not the system bus,
  the mode of the file refuses this account's connection
  (`srwx------ root root`),
  and no record decides that the tool should refuse it.
  A round that answers it changes what the tool refuses,
  which is the owner's to decide.
- Whether `SPEC.md` and `README.md` should carry a passage about the guard at all.
  Neither mentioned it before this round and neither says anything now untrue of it;
  the guard itself was merged without one (`6c993d7dfd`).
- Whether `mvm` should walk past a region that does not have a size a create named outright;
  it refuses instead,
  which is what made this round name its regions.
  That is `package/mvm/cli`'s question and not this crate's.
