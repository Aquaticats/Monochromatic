# The readings the proposal on an owed ignored-state copy rests on

Status:
a record of readings,
unapproved and non-final,
written by the Pi round on 2026-11-29T07:34:12-05:00,
checked at `09fec67cb8`,
whose lines this worktree still holds after merging `62ae383950`.
It is read beside one companion record,
`doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree.md`.
Only the owner declares work complete.
A line here that is not this file's own prose is a tool's own output,
copied from the report of one run.
`…` stands for either the fixture root that run made under its own scratch folder,
which expires a day after the run,
or the tail of an identifier a page cannot hold whole.
Every other character of such a line is the tool's.

## What the fixture was

- One repository of two commits:
  a tracked `tracked.txt`,
  a tracked `.gitignore` holding `build-state/`,
  and nothing else tracked.
- An ignored tree of 20 000 files of 1 024 bytes each in 200 directories under `build-state/`,
  which is 20 201 ignored entries with their directories.
- A second linked worktree at `checkouts/other`,
  made by real Git before any command of the wrapper ran.
  A command there runs the recovery without being the command that fills the add's own worktree.
- The add every scenario kills,
  run in the repository root:

  ```text
  git worktree add --detach checkouts/topic main
  ```

- Every wrapper command ran with `PATH=…/bin:/usr/bin:/bin`,
  where `…/bin/git` is a symbolic link to the arm's own binary.
  Its `HOME`,
  `XDG_RUNTIME_DIR`,
  `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_STATE_HOME` and `TMPDIR`,
  all under the fixture,
  and `DBUS_SESSION_BUS_ADDRESS` was unset,
  so no command of the arm could reach this account's service manager.
- A killed add was started in its own process group,
  and killed with `SIGKILL` to that group,
  which is what a caller's timeout does to a wrapper that outlives it.
- The arms:
  `0.6.1-alpha.56`,
  built in this worktree at `7935651326`,
  whose `--version` printed:
  `monochromatic-git-policy-cli 0.6.1-alpha.56, shadowing git at /usr/bin/git`;
  and `0.6.1-alpha.55`,
  the release this checkout's `toolchain.lock.json` pins,
  as the control.
- The build command was `mise run //package/git-policy/cli:native:build:release`.
- Each scenario began on a repository of its own,
  so nothing a scenario left stood in another's way.
- Every run and every read-only walk ran in its own
  `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.

## The arm that is `main`, `0.6.1-alpha.56`

### A whole add, as the control, and its removal

```text
control: the add exited 0 in 1.975 s
control:   Preparing worktree (detached HEAD 29e2e69)
control:   monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because the tracked files of …/repo-main-control average 10 bytes each, below the 2600 a source with no tracked change needs for the clone to be quicker than Git's own checkout.
control:   monochromatic-git-policy-cli: copied 20201 ignored filesystem entries from "…/repo-main-control" into 1 new worktree.
[control after the add] state folder entries (0): 
[control after the add] stage folders beside the checkouts (0): 
control: the new worktree holds 20000 ignored files in 200 directories
control: the removal exited 0 in 0.551 s
[control after the removal] state folder entries (0): 
[control after the removal] stage folders beside the checkouts (0): 
```

### A kill during staging

The stage folder with a `payload` appeared 0.020 s after the add started,
and the group was killed 0.171 s later,
with 2 files copied.

```text
[staging after the kill] state folder entries (3): 0f7b8482-d340-40ca-a0f5-7574084f4005.add 0f7b8482-d340-40ca-a0f5-7574084f4005.maker 0f7b8482-d340-40ca-a0f5-7574084f4005.stage
[staging after the kill] stage folders beside the checkouts (1): .cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005
[staging after the kill] .cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005 holds: payload registration; payload 2 files in 201 directories
[staging after the kill] 0f7b8482-d340-40ca-a0f5-7574084f4005.add: destination=(hex,430 chars) | source=(hex,398 chars) | phase=planned | running=1631678~linux:545733~pid:[4026531836] | sourceSelection=main-checkout
[staging after the kill] 0f7b8482-d340-40ca-a0f5-7574084f4005.maker: stage=2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d73746167696e672f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d30663762383438322d643334302d343063612d613066352d373537343038346634303035 | pid=1631667 | identity=linux:545732#e3a5152baa5c4ebcbe74921bb86ea809#4026531836#4e544e4124634da9be5313f2729fb536
[staging after the kill] 0f7b8482-d340-40ca-a0f5-7574084f4005.stage: containerHex=(hex,538 chars) | …/repo-main-staging/checkouts/.cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005 | owner=1631667~linux:545732~pid:[4026531836]
staging: wrote a-note-of-the-persons.local.md into .cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005/payload
[staging] the first of 20 commands in the other worktree took 0.017 s
[staging] 20 of 20 commands in the other worktree printed a line
[staging]   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-staging/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
[staging]   monochromatic-git-policy-cli: removed the stage "…/repo-main-staging/checkouts/.cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005" that an interrupted `git worktree add` left behind: the process that made it, process 1631667, is not running (no process of this boot carries its number and the start time its identity names).
[staging] 0 of 5 commands in the main checkout printed a line
[staging after the commands] state folder entries (3): 0f7b8482-d340-40ca-a0f5-7574084f4005.add 0f7b8482-d340-40ca-a0f5-7574084f4005.maker 0f7b8482-d340-40ca-a0f5-7574084f4005.stage
[staging after the commands] stage folders beside the checkouts (0): 
[staging after the commands] 0f7b8482-d340-40ca-a0f5-7574084f4005.add: destination=(hex,430 chars) | source=(hex,398 chars) | phase=planned | running=1631678~linux:545733~pid:[4026531836] | sourceSelection=main-checkout
[staging after the commands] 0f7b8482-d340-40ca-a0f5-7574084f4005.maker: stage=2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d73746167696e672f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d30663762383438322d643334302d343063612d613066352d373537343038346634303035 | pid=1631667 | identity=linux:545732#e3a5152baa5c4ebcbe74921bb86ea809#4026531836#4e544e4124634da9be5313f2729fb536
[staging after the commands] 0f7b8482-d340-40ca-a0f5-7574084f4005.stage: containerHex=(hex,538 chars) | …/repo-main-staging/checkouts/.cli-git-worktree-copy-0f7b8482-d340-40ca-a0f5-7574084f4005 | owner=1631667~linux:545732~pid:[4026531836]
staging: one more command printed 1 line(s)
staging:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-staging/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
```

What this says:

- The first command in another worktree removed the stage folder whole,
  in 0.017 s.
- The `a-note-of-the-persons.local.md` written into its payload went with it.
- The worktree still stood and still owed its copy,
  so the owed line came again from every command while it stood.
  The stage's line is what main ends here,
  not the worktree's.
- The main checkout printed nothing in five commands,
  because a command there runs no recovery unless it creates or is served a `git worktree` command.

### A kill during staging, then the worktree removed

The kill landed 0.175 s after the add started.
The removal ran through the wrapper as `git worktree remove --force checkouts/topic`.

```text
removed-worktree: git worktree remove exited 0 in 0.538 s
removed-worktree:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-removed-worktree/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
removed-worktree:   monochromatic-git-policy-cli: removed the stage "…/repo-main-removed-worktree/checkouts/.cli-git-worktree-copy-245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd" that an interrupted `git worktree add` left behind: the process that made it, process 1632222, is not running (no process of this boot carries its number and the start time its identity names).
removed-worktree: the worktree's folder stands: false
[removed-worktree after the removal] state folder entries (3): 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.add 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.maker 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.stage
[removed-worktree after the removal] stage folders beside the checkouts (0): 
[removed-worktree after the removal] 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.add: destination=(hex,448 chars) | source=(hex,416 chars) | phase=planned | running=1632235~linux:546469~pid:[4026531836] | sourceSelection=main-checkout
[removed-worktree after the removal] 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.maker: stage=2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d72656d6f7665642d776f726b747265652f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d32343532393061362d376138662d343665372d616536652d633639643362396663336664 | pid=1632222 | identity=linux:546468#e3a5152baa5c4ebcbe74921bb86ea809#4026531836#4e544e4124634da9be5313f2729fb536
[removed-worktree after the removal] 245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd.stage: containerHex=(hex,556 chars) | …/repo-main-removed-worktree/checkouts/.cli-git-worktree-copy-245290a6-7a8f-46e7-ae6e-c69d3b9fc3fd | owner=1632222~linux:546468~pid:[4026531836]
[removed-worktree] the first of 20 commands in the other worktree took 0.007 s
[removed-worktree] 1 of 20 commands in the other worktree printed a line
[removed-worktree]   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-removed-worktree/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
[removed-worktree] 0 of 5 commands in the main checkout printed a line
removed-worktree: one more command printed 0 line(s)
```

What this says,
for issue 6557's own case on main:

- The removal command removed the stage and named the dead maker,
  before Git removed the worktree.
- The next command in a linked worktree printed the worktree's line once,
  and settled all three records as it ran.
- The state folder held nothing afterwards,
  and a command after that printed nothing.
- So the line about a worktree that is gone ends on main in the command after the removal,
  not never.
- The person's file in the stage went at the removal.

### A kill during installation

A journal appeared 1.221 s after the add started,
with `"phase":"installing"`,
and its payload whole.

```text
installation: a journal appeared: true; killed 1.221 s after the add started
[installation at the kill] state folder entries (1): 626ee86e-8c57-479b-8bd9-456319c2f86b.1633378~linux:547323~pid:[4026531836].json
[installation at the kill] stage folders beside the checkouts (1): .cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf
[installation at the kill] .cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf holds: payload registration; payload 20000 files in 201 directories
[installation at the kill] 626ee86e-8c57-479b-8bd9-456319c2f86b.1633378~linux:547323~pid:[4026531836].json: {"createdEntries":[],"intendedEntries":[],"destinationRoot":"…/repo-main-installation/checkouts/topic","destinationRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f746f706963","phase":"installing","selectedRoots":["build-state"],"sourceRoot":"…/repo-main-installation","sourceRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e","stageContainer":"…/repo-main-installation/checkouts/.cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf","stageContainerHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d64636134333063382d643265612d343061372d626364302d633938653234353666396266","stageRoot":"…/repo-main-installation/checkouts/.cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf/payload","stageRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d64636134333063382d643265612d343061372d626364302d6339386532343536663962662f7061796c6f6164","version":1}
[installation after the kill] state folder entries (2): 626ee86e-8c57-479b-8bd9-456319c2f86b.1633378~linux:547323~pid:[4026531836].json 626ee86e-8c57-479b-8bd9-456319c2f86b.unfilled
[installation after the kill] stage folders beside the checkouts (1): .cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf
[installation after the kill] .cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf holds: install-log.jsonl payload registration; payload 20000 files in 201 directories
[installation after the kill] 626ee86e-8c57-479b-8bd9-456319c2f86b.1633378~linux:547323~pid:[4026531836].json: {"createdEntries":[],"intendedEntries":[],"destinationRoot":"…/repo-main-installation/checkouts/topic","destinationRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f746f706963","phase":"installing","selectedRoots":["build-state"],"sourceRoot":"…/repo-main-installation","sourceRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e","stageContainer":"…/repo-main-installation/checkouts/.cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf","stageContainerHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d64636134333063382d643265612d343061372d626364302d633938653234353666396266","stageRoot":"…/repo-main-installation/checkouts/.cli-git-worktree-copy-dca430c8-d2ea-40a7-bcd0-c98e2456f9bf/payload","stageRootHex":"2f686f6d652f757365722f74656d702f6167656e742f636c692d6769742d6f7765642d69676e6f7265642d73746174652d636f70792d6f662d612d72656d6f7665642d776f726b747265652d726576697365642d616761696e73742d6974732d676174652d726561642d776974682d776861742d6368616e6765642d73696e63652d616e642d7175657374696f6e732d746861742d7374616e642d616c6f6e652d736372617463682f666978747572652d6d61696e2f7265706f2d6d61696e2d696e7374616c6c6174696f6e2f636865636b6f7574732f2e636c692d6769742d776f726b747265652d636f70792d64636134333063382d643265612d343061372d626364302d6339386532343536663962662f7061796c6f6164","version":1}
[installation after the kill] 626ee86e-8c57-479b-8bd9-456319c2f86b.unfilled: destination=(hex,440 chars) | source=(hex,408 chars) | destinationIdentity=59:21186261:1795953008:599648545 | reason=74686520636f707920646964206e6f742066696e697368 | owner=1633378~linux:547323~pid:[4026531836]
[installation] the first of 20 commands in the other worktree took 0.008 s
[installation] 20 of 20 commands in the other worktree printed a line
[installation]   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-installation/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
[installation]   monochromatic-git-policy-cli: "…/repo-main-installation/checkouts/topic" holds less than "…/repo-main-installation" ignores: the ignored-state copy ended before it finished (the copy did not finish). Nothing in that worktree was changed by this command, and the files it did not receive are still in "…/repo-main-installation". `git worktree remove --force …/repo-main-installation/checkouts/topic` removes that worktree, and running the same `git worktree add` line again copies the ignored state; this line comes again from every command in this repository until that worktree is removed or replaced.
[installation] 0 of 5 commands in the main checkout printed a line
```

The stage stood,
because a pending journal names it and a command resumes that copy from it.
This round did not repeat what a removal does with that state:
the run that would have shown it ended on a record that went out of its own listing while it read,
and this file keeps no line it did not read whole.
The first writing measured that removal and what followed it.
This page does not rest on that measurement,
and it says no more than what is in this file.

### The same add line again, after a kill and a removal

```text
readd: git worktree remove exited 0 in 0.022 s
readd:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-readd/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
readd:   monochromatic-git-policy-cli: removed the stage "…/repo-main-readd/checkouts/.cli-git-worktree-copy-8b271299-1caa-42fb-9e57-5121087ad357" that an interrupted `git worktree add` left behind: the process that made it, process 1636027, is not running (no process of this boot carries its number and the start time its identity names).
readd: the worktree's folder stands: false
readd: the same add line again exited 0 in 1.869 s
readd:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-main-readd/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
readd:   Preparing worktree (detached HEAD cd8f28d)
readd:   monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because the tracked files of …/repo-main-readd average 10 bytes each, below the 2600 a source with no tracked change needs for the clone to be quicker than Git's own checkout.
readd:   monochromatic-git-policy-cli: copied 20201 ignored filesystem entries from "…/repo-main-readd" into 1 new worktree.
readd: the re-added worktree holds 20000 ignored files in 200 directories
[readd after the second add] state folder entries (0): 
[readd after the second add] stage folders beside the checkouts (0): 
[readd] the first of 20 commands in the other worktree took 0.008 s
[readd] 0 of 20 commands in the other worktree printed a line
[readd] 0 of 5 commands in the main checkout printed a line
readd: one more command printed 0 line(s)
```

What this says:

- The re-add's own recovery settled the older claim and its records before Git ran,
  and the copy the add made was whole.
- A person who re-adds at the same path does not meet the proposal's 210.9 s command and a copy of nothing,
  on this build,
  in this shape.

## The arm this checkout runs, `0.6.1-alpha.55`, as the control

The same scenario and the same shape,
on the release whose code the checkout runs today:

```text
staging: a stage folder with a payload appeared: true at 0.036 s; killed 0.187 s after the add started
staging: wrote a-note-of-the-persons.local.md into .cli-git-worktree-copy-f0683850-e07f-4179-a21b-23bc8e9bff6a/payload
[staging] 20 of 20 commands in the other worktree printed a line
[staging]   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-installed-staging/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
[staging]   monochromatic-git-policy-cli: the stage "…/repo-installed-staging/checkouts/.cli-git-worktree-copy-f0683850-e07f-4179-a21b-23bc8e9bff6a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
[staging] 0 of 5 commands in the main checkout printed a line
staging: one more command printed 2 line(s)
```

And with the worktree removed:

```text
removed-worktree: git worktree remove exited 0 in 0.014 s
removed-worktree:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-installed-removed-worktree/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
removed-worktree:   monochromatic-git-policy-cli: the stage "…/repo-installed-removed-worktree/checkouts/.cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
removed-worktree: the worktree's folder stands: false
[removed-worktree after the removal] state folder entries (2): 3d476188-293a-40cb-863e-d5845e6f3726.add 3d476188-293a-40cb-863e-d5845e6f3726.stage
[removed-worktree after the removal] stage folders beside the checkouts (1): .cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726
[removed-worktree after the removal] .cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726 holds: payload registration; payload 3 files in 201 directories
[removed-worktree after the removal] 3d476188-293a-40cb-863e-d5845e6f3726.add: destination=(hex,468 chars) | source=(hex,436 chars) | phase=planned | running=1635489~linux:549360~pid:[4026531836] | sourceSelection=main-checkout
[removed-worktree after the removal] 3d476188-293a-40cb-863e-d5845e6f3726.stage: containerHex=(hex,576 chars) | …/repo-installed-removed-worktree/checkouts/.cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726 | owner=1635475~linux:549357~pid:[4026531836]
[removed-worktree] the first of 20 commands in the other worktree took 0.009 s
[removed-worktree] 20 of 20 commands in the other worktree printed a line
[removed-worktree]   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-installed-removed-worktree/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
[removed-worktree]   monochromatic-git-policy-cli: the stage "…/repo-installed-removed-worktree/checkouts/.cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
[removed-worktree] 0 of 5 commands in the main checkout printed a line
removed-worktree: one more command printed 2 line(s)
removed-worktree:   monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "…/repo-installed-removed-worktree/checkouts/topic" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
removed-worktree:   monochromatic-git-policy-cli: the stage "…/repo-installed-removed-worktree/checkouts/.cli-git-worktree-copy-3d476188-293a-40cb-863e-d5845e6f3726" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
```

That is the pair issue 6557 reports,
on the same fixture,
from the release this checkout runs.
Every command printed it,
and the stage still stood at the end,
with the person's file in it.

## What this checkout holds now

Read-only,
by listing the state folder and the worktree folder,
and by `lstat` of the claim files:

```text
reading at 2026-11-29T07:05:34-05:00
state entries: 505
pending dirs: 477
stage claims: 14
add records: 14
maker records: 0
journals: 0
unfilled records: 0
stage folders: 14
  .pending directories: 477
  .stage claims: 14
  .add records: 14
  other entries: 0
stage folders beside the worktrees: 14
0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.649Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load
0ae4afd5-cc1f-4bb8-abdb-344cd0723e75 phase=planned stage=stands(700) claimWritten=2026-11-27T07:39:47.246Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own
1294c9cf-9856-44a7-b5ce-7ca676b026d7 phase=planned stage=stands(700) claimWritten=2026-11-27T07:39:47.084Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load
306c3089-d1df-4923-8462-640314e827cc phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.645Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load
54a80ea9-49db-47a7-8155-625df7268c37 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:02.016Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure
554aafbf-7f45-433a-a0b2-c714d2db601a phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.669Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing
58455fab-0850-4819-b4aa-8bd4b09487df phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:24.868Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load
7d38c492-4340-48e5-a61f-9c3e96eae863 phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:19.164Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer
8225a120-b602-4679-a573-0be5f64dd082 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:20.501Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load
90772432-ade2-4a9a-aaeb-4166526e3b9f phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.700Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded
ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:24.868Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded
e34a3581-2b9a-4e93-91b4-8ac49576ba91 phase=planned stage=stands(700) claimWritten=2026-11-27T00:56:48.356Z destination=gone /home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26
eb834098-de89-4f39-b7f8-97a6581fc71a phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:17.510Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded
f05a2383-53d1-4f0a-9b2d-d7fcace62016 phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:44.179Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded
destinations gone: 14 of 14
ended at 2026-11-29T07:05:34-05:00
```

Every one of the 14 claims was `phase=planned`,
and every one named a destination that is gone and is no worktree in this repository's registrations.
26 linked worktrees were registered at the same reading.
The fourteen,

```text
0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.649Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load
0ae4afd5-cc1f-4bb8-abdb-344cd0723e75 phase=planned stage=stands(700) claimWritten=2026-11-27T07:39:47.246Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own
1294c9cf-9856-44a7-b5ce-7ca676b026d7 phase=planned stage=stands(700) claimWritten=2026-11-27T07:39:47.084Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load
306c3089-d1df-4923-8462-640314e827cc phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.645Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load
54a80ea9-49db-47a7-8155-625df7268c37 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:02.016Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure
554aafbf-7f45-433a-a0b2-c714d2db601a phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.669Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing
58455fab-0850-4819-b4aa-8bd4b09487df phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:24.868Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load
7d38c492-4340-48e5-a61f-9c3e96eae863 phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:19.164Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer
8225a120-b602-4679-a573-0be5f64dd082 phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:20.501Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load
90772432-ade2-4a9a-aaeb-4166526e3b9f phase=planned stage=stands(700) claimWritten=2026-11-27T07:55:00.700Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded
ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:24.868Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded
e34a3581-2b9a-4e93-91b4-8ac49576ba91 phase=planned stage=stands(700) claimWritten=2026-11-27T00:56:48.356Z destination=gone /home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26
eb834098-de89-4f39-b7f8-97a6581fc71a phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:17.510Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded
f05a2383-53d1-4f0a-9b2d-d7fcace62016 phase=planned stage=stands(700) claimWritten=2026-11-27T07:38:44.179Z destination=gone /home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded
```

The 477 entries the state folder holds beside the claims and the records are directories named
`settlement.lock.<identifier>.pending`.
They are not journals,
because a journal is `<identifier>.<owner>.json`,
and none stood at the reading.
A fifteenth stage folder appeared and went during the readings,
because another session's add was filling one,
which is why every count here carries the instant it was read.

## Each standing stage against the source its record names

Read by name and metadata only,
with no file opened inside any stage folder,
at 2026-11-29T07:05:34-05:00.
`allocatedMiB` is the space the entries take,
which is the figure `du` reports:

```text
.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81 entries=4917 directories=1332 allocatedMiB=59.7 mode=700 modified=2026-11-27T08:16:35.262Z
.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75 entries=4234 directories=1155 allocatedMiB=36.2 mode=700 modified=2026-11-27T08:52:46.279Z
.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7 entries=39472 directories=5133 allocatedMiB=4491.8 mode=700 modified=2026-11-27T08:26:30.527Z
.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc entries=9754 directories=2014 allocatedMiB=155.4 mode=700 modified=2026-11-27T08:16:35.128Z
.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37 entries=28429 directories=3722 allocatedMiB=4891.6 mode=700 modified=2026-11-27T08:18:38.347Z
.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a entries=39443 directories=5133 allocatedMiB=5334.9 mode=700 modified=2026-11-27T08:21:15.461Z
.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df entries=5548 directories=1594 allocatedMiB=572.1 mode=700 modified=2026-11-27T08:15:36.671Z
.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863 entries=15366 directories=2725 allocatedMiB=621.6 mode=700 modified=2026-11-27T08:14:45.818Z
.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082 entries=123 directories=54 allocatedMiB=1.0 mode=700 modified=2026-11-27T08:35:34.402Z
.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f entries=1067 directories=308 allocatedMiB=16.2 mode=700 modified=2026-11-27T08:17:08.431Z
.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e entries=519 directories=160 allocatedMiB=3.2 mode=700 modified=2026-11-27T08:17:02.601Z
.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91 entries=30934 directories=5136 allocatedMiB=5119.8 mode=700 modified=2026-11-27T02:26:16.024Z
.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a entries=39172 directories=5133 allocatedMiB=5332.8 mode=700 modified=2026-11-27T08:21:02.172Z
.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016 entries=2418 directories=679 allocatedMiB=18.5 mode=700 modified=2026-11-27T08:18:44.650Z
total: 14 folders, 221396 entries, 26654.8 MiB allocated
```

Each entry's kind and size against the source that add's record names,
at the same reading:

```text
0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81: holds payload; source stands (/home/user/Monochromatic); 4916 entries compared, 1331 directories, 2 differing in kind or size, 0 absent from the source, 1331 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
0ae4afd5-cc1f-4bb8-abdb-344cd0723e75: holds payload; source stands (/home/user/Monochromatic); 4233 entries compared, 1154 directories, 0 differing in kind or size, 0 absent from the source, 1154 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
1294c9cf-9856-44a7-b5ce-7ca676b026d7: holds payload; source stands (/home/user/Monochromatic); 39471 entries compared, 5132 directories, 68 differing in kind or size, 46 absent from the source, 5128 directories whose mode differs; for example .cache (directory mode 700 against 755); .cache/cargo-shadow (directory mode 700 against 755); .cache/cargo-shadow/crates-io (directory mode 700 against 755)
306c3089-d1df-4923-8462-640314e827cc: holds payload; source stands (/home/user/Monochromatic); 9753 entries compared, 2013 directories, 2 differing in kind or size, 0 absent from the source, 2013 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
54a80ea9-49db-47a7-8155-625df7268c37: holds payload; source stands (/home/user/Monochromatic); 28428 entries compared, 3721 directories, 5 differing in kind or size, 0 absent from the source, 3717 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
554aafbf-7f45-433a-a0b2-c714d2db601a: holds payload; source stands (/home/user/Monochromatic); 39442 entries compared, 5132 directories, 67 differing in kind or size, 46 absent from the source, 5128 directories whose mode differs; for example .cache (directory mode 700 against 755); .cache/cargo-shadow (directory mode 700 against 755); .cache/cargo-shadow/crates-io (directory mode 700 against 755)
58455fab-0850-4819-b4aa-8bd4b09487df: holds payload; source stands (/home/user/Monochromatic); 5547 entries compared, 1593 directories, 2 differing in kind or size, 0 absent from the source, 1592 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
7d38c492-4340-48e5-a61f-9c3e96eae863: holds payload; source stands (/home/user/Monochromatic); 15365 entries compared, 2724 directories, 5 differing in kind or size, 0 absent from the source, 2724 directories whose mode differs; for example .cache (directory mode 700 against 755); .cache/cargo-shadow (directory mode 700 against 755); .cache/cargo-shadow/crates-io (directory mode 700 against 755)
8225a120-b602-4679-a573-0be5f64dd082: holds payload; source stands (/home/user/Monochromatic); 122 entries compared, 53 directories, 0 differing in kind or size, 0 absent from the source, 53 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
90772432-ade2-4a9a-aaeb-4166526e3b9f: holds payload; source stands (/home/user/Monochromatic); 1066 entries compared, 307 directories, 0 differing in kind or size, 0 absent from the source, 307 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e: holds payload; source stands (/home/user/Monochromatic); 518 entries compared, 159 directories, 0 differing in kind or size, 0 absent from the source, 159 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
e34a3581-2b9a-4e93-91b4-8ac49576ba91: holds payload registration; source is gone (/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-files-over-the-line-budget-1); 30932 entries compared, 5135 directories, 0 differing in kind or size, 30932 absent from the source, 0 directories whose mode differs; for example .bash_profile (absent from the source); .bashrc (absent from the source); .browserslistrc.resolved.local.json (absent from the source)
eb834098-de89-4f39-b7f8-97a6581fc71a: holds payload; source stands (/home/user/Monochromatic); 39171 entries compared, 5132 directories, 65 differing in kind or size, 46 absent from the source, 5128 directories whose mode differs; for example .cache (directory mode 700 against 755); .cache/cargo-shadow (directory mode 700 against 755); .cache/cargo-shadow/crates-io (directory mode 700 against 755)
f05a2383-53d1-4f0a-9b2d-d7fcace62016: holds payload; source stands (/home/user/Monochromatic); 2417 entries compared, 678 directories, 0 differing in kind or size, 0 absent from the source, 678 directories whose mode differs; for example .cache (directory mode 700 against 755); .claude (directory mode 700 against 755); .commandcode (directory mode 700 against 755)
```

What this says:

- One stage,
  `e34a3581`,
  names a source that is gone.
  Its 30 932 entries are the only copy of what it holds.
  It is the folder issue 6557 is about,
  and its payload holds notes ending `.local.md`,
  a `mise.local.toml`,
  a `forbidden-strings.append.local.txt` and an `.env.local.json`,
  by name only.
  No file in it was opened.
- Six of the other thirteen hold entries the source no longer holds at the same kind and size.
  The counts are 2,
  5,
  5,
  65,
  67 and 68 entries,
  and 46 are absent from the source in each of three of them.
- Seven hold no such entry:
  `0ae4afd5`,
  `306c3089`,
  `58455fab`,
  `8225a120`,
  `90772432`,
  `ad0a4ae8` and `f05a2383`.
  Together they are 802.6 MiB of the 26 654.8 MiB.
- All thirteen that stand beside a live source have directories whose mode is `700` in the stage and `755`
  in the source,
  because a stage's directories are private until installed.
  A rule that asks for the same mode on a directory therefore keeps all thirteen.
- Whether the seven's files hold the source's bytes was not measured,
  because the walk compared each entry's kind and size only.

That is why a rule asking for three things would remove none of the fourteen folders:
the same type,
the same mode,
and the same bytes.

## The release facts

```text
read at 2026-11-29T07:05:53-05:00
$ git rev-list -n1 monochromatic-git-policy-cli-v0.6.1-alpha.56
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
1a5a5db0a8b64edd40ec7b2658b96d23040e98ce 2026-11-29T11:15:40Z
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
   contains 0f31ac0d9f
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
   contains 6ca683b1f9
monochromatic-git-policy-cli-v0.6.1-alpha.55
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
   does NOT contain 0f31ac0d9f
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6546-awkward-change-list-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6543-slow-lane-controls-arm-fault-points-of-their-own" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6542-merge-recovery-held-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6537-partial-clone-arm-control-reads-no-live-host-figure" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6553-compare-and-replace-control-sorts-its-listing" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6541-replaced-executable-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6540-named-git-reader-control-says-why-it-got-no-answer" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6548-pipe-replaced-file-copy-control-holds-under-load" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6534-trash-removal-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/split-wrapper-worktree-copying-baseline-worktree-copying-2026-11-26" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6533-add-standing-notice-controls-hold-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "/home/user/Monochromatic/.claude/worktrees/pi-issue-6536-older-release-conversion-control-holds-threaded" is still owed; the first command run in that worktree makes it, and this command does not wait for it.
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae0dc7a-ec07-4ffa-a56c-f7d9fe12ad81" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-0ae4afd5-cc1f-4bb8-abdb-344cd0723e75" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-1294c9cf-9856-44a7-b5ce-7ca676b026d7" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-306c3089-d1df-4923-8462-640314e827cc" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-54a80ea9-49db-47a7-8155-625df7268c37" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-554aafbf-7f45-433a-a0b2-c714d2db601a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-58455fab-0850-4819-b4aa-8bd4b09487df" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-7d38c492-4340-48e5-a61f-9c3e96eae863" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-8225a120-b602-4679-a573-0be5f64dd082" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-90772432-ade2-4a9a-aaeb-4166526e3b9f" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-ad0a4ae8-4f10-4bc3-b4e1-cb39936e788e" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-e34a3581-2b9a-4e93-91b4-8ac49576ba91" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-eb834098-de89-4f39-b7f8-97a6581fc71a" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
monochromatic-git-policy-cli: the stage "/home/user/Monochromatic/.claude/worktrees/.cli-git-worktree-copy-f05a2383-53d1-4f0a-9b2d-d7fcace62016" was left by an interrupted `git worktree add` and was not changed: no record of the object its creation made stands beside its claim; remove it yourself once nothing needs it (`btrfs subvolume delete` for a snapshot, `rm -r` otherwise).
   does NOT contain 6ca683b1f9
$ gh release view monochromatic-git-policy-cli-v0.6.1-alpha.56 --repo Aquaticats/Monochromatic --json tagName,publishedAt,isDraft,isPrerelease
{"isDraft":false,"isPrerelease":false,"publishedAt":"2026-11-29T11:22:18Z","tagName":"monochromatic-git-policy-cli-v0.6.1-alpha.56"}
$ grep -n "cargo:monochromatic-git-policy-cli" -A 3 toolchain.lock.json
642:    "cargo:monochromatic-git-policy-cli": {
643-      "request": "github:Aquaticats/Monochromatic@latest",
644-      "version": "0.6.1-alpha.55",
645-      "route": "archive",
```

```text
$ gh release view monochromatic-git-policy-cli-v0.6.1-alpha.56 --repo Aquaticats/Monochromatic
{"isDraft":false,"isPrerelease":false,"publishedAt":"2026-11-29T11:22:18Z","tagName":"monochromatic-git-policy-cli-v0.6.1-alpha.56"}
```

`toolchain.lock.json` names `0.6.1-alpha.55` for `cargo:monochromatic-git-policy-cli`,
so this checkout runs the release without the rule,
while the release with it is published.

## What the owner settled about the fourteen

The owner chose "Let them go (Recommended)",
recorded in one file of `doc/decision`,
`owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The fourteen leftover stage folders go with the wrapper's next install".
That answer covers these fourteen folders and no other,
and the rule for a later folder is still open.
This round copies nothing out of them and deletes none by hand.

## What cannot be measured again

- The fixture's timings and counts above,
  because each needs a built wrapper and a repository of its own,
  and the reports stood in a scratch folder that expires.
  The recipe here rebuilds them.
- The state the checkout held at 2026-11-27,
  when the proposal was written.
  Other sessions' commands settle records while a reading runs,
  and this round's own `git` commands in a linked worktree ran the recovery too.
- A stage the snapshot rung made,
  because a btrfs subvolume and its `.made` record need a btrfs fixture root or a guest,
  and this home is ZFS.
- The ZFS clone route and any subvolume destroy,
  because both need `/dev/zfs` on this host's pool,
  which is not a run's to open.
- A worktree removed with `rm -rf` rather than `git worktree remove`.
- The byte comparison of the seven stages whose entries the source still holds at the same kind and size.
- The 210.9 s command the proposal measured.
  It was one run with no control arm,
  on `0.6.1-alpha.47`,
  and this round did not reproduce it on either arm.
