# Owner answers of 2026-12-25 on the overloaded computer

**Written by Claude**,
from the owner's messages between 01:21 and 02:11 and from measurements of that night.
The quoted words are the owner's;
everything else is a reading that they may veto.

## What the owner said

- "Change the 60% rule to 50% and make it explicitly spell out disk (as in `busy`) too."
- "Change the 50% rule to also send out when someeething would push a resource hereee over 75%."
- "It can fit.
  and ccccccccaveman and broken En is allowed."
  So both stand in one rule,
  `LXO` in `AGENTS.md`.
- "Coordinate amongst yourselves to see who is stressing this machine
  and whether what its doing can be offloaded and offload if so and how to prevent recurrence."
  (Letters doubled by the lag are left out here.)
- On the daily update:
  "The daily update compiles stuff?
  That's awful!",
  "I'd rather eliminate crush.",
  "Make sure the daily update (never compiles stuff on this machine)
  (may compile using cloud or gh ci or something)."
- On a worktree add that copied ignored files for 45 minutes:
  "that looks like another defect of our git wrapper.
  Some ops can wait and should be async.
  Some ignored files can't wait;
  but some can."
- Asked whether heavy work is refused,
  noted or left to the rule:
  "B,
  I only said JIT notes work well."
  B was "Warn only":
  the hook that reads shell commands looks at disk,
  memory and processor before a build,
  a test run,
  an emulator,
  a virtual machine or a `git worktree add`,
  and names the `mvm` command to use instead.
  It refuses nothing.
- On the clouds' limits,
  asked at about 02:22:
  "A:
  Processors and one card (Recommended)",
  which is a request to Google for 128 processors over all regions and one graphics card,
  with the owner's account address as the contact,
  confirmed for the Google account that `gcloud` is signed in with.
  Amazon got a request of its own
  ([the page on the AWS backend](../planning/mvm-aws-backend-what-it-needs-and-what-the-owner-decides.md)).
- On subagents:
  "subagents are not to be blocked from starting by the rule,
  because a competent subagent would know to follow the rule too and send work to the cloud."
  So the note before heavy work never comes at the start of a subagent or a Pi run.

## What was found

- Programs waited for the disk 84% of the time at the worst,
  10% at 02:08.
  The load average fell from 190 to 38,
  and what was moved out of memory from 48 to 29 GB.
- Seven sessions were asked and six answered.
  Together they had up to fourteen `git worktree add` at once,
  four Android emulators,
  three test runs,
  two virtual machines and one `journalctl` with a pattern in `--unit`,
  which read 291 GB in two hours because nobody had ended it.
- Every session had the rule in its instructions.
  None had measured before it started,
  and three went on after they had seen a load above 100.
- The worktree adds made themselves slower:
  one answer later than 100 ms sent an add from the clone to Git's own checkout and a copy file by file
  ([issue 7309](https://github.com/Aquaticats/Monochromatic/issues/7309)),
  and a refused clone was compared entry by entry before it was thrown away
  ([issue 7310](https://github.com/Aquaticats/Monochromatic/issues/7310)).
- `IOWeight=1` protects nobody on ZFS,
  whose own threads do the reading and writing.
- The daily update compiled `crush`,
  may compile any tool for which `cargo-binstall` finds no archive,
  and builds and tests the packages it moved.

## What follows

- `crush` left the global plan and lock at 02:05.
- The daily update of that night was stopped at 02:09,
  before its Rust checks.
  The next one starts on 2026-12-26 at 01:10.
- The note before heavy work,
  the daily update without a compiler,
  and the worktree add that returns early are being written.
- Builds and tests of every session go to rented machines by name until `mvm` applies the new rule itself.
