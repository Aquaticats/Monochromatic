# How Sonnet 5.6 does as a writer

The owner made Sonnet the writer on 2026-12-23,
partly to test it
([the decision](../decision/sonnet-writes-and-deepseek-reviews.md)).
This page collects what each finished run showed,
from every session that starts one.

## What to write down for a run

Add a section when the run has ended,
named after its task,
with the date.
Say:

- the package and what was asked;
- the minutes it took,
  and whether it ended by itself or was stopped at its hour;
- whether everything that was asked is there,
  checked in the diff and not in its report;
- what its report said that the diff or a check did not bear out;
- what the session found when it read the diff,
  and what a review at a gate found later;
- how often the work went back before it landed.

A run that went badly belongs here as much as one that went well.

### What "checked" covers

Nobody reads every line of every run here,
so "every claim that was checked held" is no statement about the rest.
For the runs of the session on the Git wrapper,
`cargo-shadow` and `mvm` on 2026-12-23 it means:
the session read the main source file of the change and the list of changed files,
it saw the package's checks pass on the merged result,
and where a provider was involved it ran the thing for real.
It did not read the tests line by line,
and it did not repeat the runs with a guard taken out.
What a review at a gate finds later is added to the run it belongs to.

## Runs

### The daily update renews the CachyOS container, 2026-12-23

- **Asked:**
  `mvm --backend podman update` treats the baked CachyOS image like the Ubuntu one
  (`package/mvm/cli`),
  only when one stands,
  and a failure of one system does not stop the other.
- **Time:**
  7 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  in one new file of its own and six tests that run the real command.
  It wrote the tests first and committed them red.
- **Report against diff:**
  every claim that was checked held.
  It took each of six guards out and kept a log of the test that failed.
  It named what the stand-in made up,
  and that the tests need an x86-64 host.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The release wait starts a build without a machine again, 2026-12-23

- **Asked:**
  issue 7263,
  in `package/crate-release/cli`:
  start the failed part of a run again when GitHub had no machine for a job,
  and leave every other failure alone.
- **Time:**
  14 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It works from GitHub's recorded answer about the real run
  and not from an invented one,
  and goes by the number of the attempt,
  so an old answer is never taken for the new one.
- **Report against diff:**
  every claim that was checked held.
  It listed sixteen guards with the test that fails without each,
  and said which case it had never seen
  (a person who cancels a job that still waits for a machine)
  and what it only knew from memory.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The ledger of container starts is complete again, 2026-12-23

- **Asked:**
  bring the list in `package/container-limit/core` up to date for twelve files,
  each with the role its code shows,
  and give the limits to a start that lacks them.
- **Time:**
  8 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the line that decides each role.
  It found a container of the ZFS tests that set only one of the two forms of the disk weight,
  and repaired it.
- **Report against diff:**
  every claim that was checked held.
  It asked for a look at the one thing that deserved it:
  it had added an exemption to the check,
  for made-up test data that a file missing from the list had been hiding.
  The exemption is as narrow as it said and has a test of its own.
  It also said that a comment alone satisfies one marker.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The descriptor test hands the number it asks for, 2026-12-23

- **Asked:**
  repair one test of `package/cargo-shadow/cli` that failed only at GitHub,
  because a program before it had left a descriptor open,
  and say whether its neighbors have the same trouble.
- **Time:**
  9 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  and the failure from GitHub was made to happen here first,
  with the same words.
- **Report against diff:**
  every claim that was checked held.
  It named three neighbors that fail the same way,
  with what makes each fail,
  said which four red tests it had not compared with the old code,
  and that its first try at one guard had proved nothing.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Three more descriptor tests hold the numbers they ask for, 2026-12-23

- **Asked:**
  the same repair for three neighbors of the descriptor test in `package/cargo-shadow/cli`.
- **Time:**
  34 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with one shared helper.
  Its first version went red once in a run with threads;
  it found out why (a program's pipe is closed a moment after its answer was sent),
  made that happen every time with a planted delay,
  and repaired it.
- **Report against diff:**
  every claim that was checked held.
  It named a fourth test of the kind.
- **Found by the session:**
  nothing to send back.
  The fourth test went to the same agent,
  with the request to search the package once more.
  It found two others,
  one of them a test that had been passing here without checking anything,
  because this computer has no `dash`;
  it proved that one in a container.
- **Rounds:**
  two,
  the second one 25 minutes.

### A missing folder keeps only the nightly it pinned, 2026-12-23

- **Asked:**
  in `cargo-shadow lean run`,
  a workspace that cannot be read keeps the nightly it was last seen to pin and no other;
  in a second message,
  bring two finished branches of other agents into this one.
- **Time:**
  45 minutes,
  the merges and the whole suite included.
- **Done:**
  everything that was asked.
  The combined test showed that remembering pins alone was not enough,
  because a removed worktree is also a registered checkout,
  and it repaired that path too.
- **Report against diff:**
  every claim that was checked held.
  It says that the first pass after the release may still retire nothing,
  and why.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### pacman runs a package's hooks in a container, 2026-12-23

- **Asked:**
  an install in a CachyOS container `mvm` makes runs the package's hooks.
- **Time:**
  22 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the narrowest option,
  chosen from pacman's source and not from its error message.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  It named as untested that the image for Beam has the same fault;
  a real container there showed that it did.
- **Rounds:**
  one.

### A service that cannot see every program removes nothing, 2026-12-23

- **Asked:**
  three findings of the release review of the Git wrapper:
  a commit service in a container forgets a removal it should leave queued.
- **Time:**
  1 hour 42 minutes in one run,
  which was more than one task of an hour.
- **Done:**
  everything that was asked;
  every handler that looks at programs before it removes something is handed the answer,
  so it cannot be forgotten.
  It added a switch for tests unasked and asked for it to be checked;
  it exists only in builds for tests,
  and stays.
- **Report against diff:**
  every claim that was checked held.
  It names the guard it overrode (a restore of files `cargo fmt` had changed)
  and the 6 GB folder it could not remove.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A conflicting merge runs beside unrelated edits, 2026-12-23

- **Asked:**
  `git merge` in a linked worktree runs beside files somebody has staged,
  and only the real conflict is left.
- **Time:**
  2 hours 34 minutes in two rounds.
- **Done:**
  everything that was asked.
  In the second round it found that its first version lost the first word typed after `merge`,
  which all its tests had hidden because each typed an option there,
  and said so in the first paragraph.
- **Report against diff:**
  every claim that was checked held;
  each report lists what no test covers.
- **Found by the session:**
  that a kill at one step left an `index.lock` which would have refused every later commit;
  the first report had named the step under "gaps".
- **Rounds:**
  two.

### Doctor lists clones that are still settling, 2026-12-23

- **Asked:**
  `doctor` names every worktree clone that settles for longer than a pass takes,
  with the room it holds and the way on.
- **Time:**
  1 hour 20 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  the limit derived from the service's own waits.
- **Report against diff:**
  not read by the session yet;
  it waits for the release after `0.6.1-alpha.139`,
  because another branch changes the same records.
- **Rounds:**
  one.

### What the release review of 0.6.1-alpha.139 found, 2026-12-23

- **Asked:**
  four agents repaired what a reviewer of another vendor found in one part each:
  settling a clone,
  the steps of an add,
  removal and the service,
  Git 2.98 and the gate.
  Three were the authors of the parts,
  resumed with their context.
- **Time:**
  45 to 77 minutes each.
- **Done:**
  every finding was checked first and held.
  Two answers were better than the request:
  a notice is checked against its clone whenever it is read,
  so no way of ending can be forgotten,
  and one function destroys an add's origin snapshot and always clears what depends on it first.
- **Report against diff:**
  every claim that was checked held.
  One names a switch for tests it had committed by mistake and taken out again;
  a search found none left.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one each.

### The clean-up forgets and judges in one pass, 2026-12-23

- **Asked:**
  what one `cargo-shadow lean run` finds out about mount points counts in that same run;
  in a second message,
  also when a worktree goes away after the run began.
- **Time:**
  52 minutes in two rounds.
- **Done:**
  everything that was asked;
  asking about a path before the record is corrected ends the program,
  so a later change cannot bring the old order back unseen.
- **Report against diff:**
  every claim that was checked held.
  It says first what protection is gone,
  and names the exact conflict with a branch another agent was working on.
- **Found by the session:**
  that the first brief asked too little:
  two real passes showed that a worktree removed in the middle of a run froze the clean-up again.
- **Rounds:**
  two.

### A finished bake is not lost to a slow shutdown, 2026-12-23

- **Asked:**
  a libvirt image that is baked is not thrown away because its machine shuts down slowly.
- **Time:**
  61 minutes in two rounds.
- **Done:**
  everything that was asked,
  with different ends for Linux and Windows and the reason for each.
  Its test of Ctrl-C found a fault that was there before:
  an interrupted `run-commit` could save the disk of a machine that had just been cut off.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  that a person waiting for `run-commit` must not wait 35 minutes for a guest that hangs,
  which the report had named as open.
- **Rounds:**
  two.

### A worktree add starts again in seconds, 2026-12-23

- **Asked:**
  an add of a worktree that has to start again throws its first copy away in seconds,
  and a kill at any step loses nothing.
- **Time:**
  3 hours 16 minutes,
  with two additions from the session:
  a merge of the branch it builds on,
  and the question why a real add ended with "busy".
  The first round alone was too large for one run of an hour.
- **Done:**
  the copy is thrown away in under a second instead of seven to eight.
  It read the journal of the snapshot timer and found that a snapshot had held the real copy.
  It built the removal of such a snapshot unasked,
  said so first,
  and asked for a check;
  the session kept it.
- **Report against diff:**
  every claim that was checked held.
  It names a gap against the request,
  two test failures it could not explain,
  and the one guard it could not show red.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  three.

### An image that is gone is not reported as kept, 2026-12-23

- **Asked:**
  the Podman step of `cargo-shadow lean run` does not say that it keeps an image that is gone.
- **Time:**
  15 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  by the exit status of `podman image exists` instead of a sentence.
- **Report against diff:**
  every claim that was checked held;
  why the images were gone is named as an inference.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Each CachyOS machine has a pacman key of its own, 2026-12-23

- **Asked:**
  no image `mvm` bakes hands the same private pacman key to every machine.
- **Time:**
  34 minutes in two rounds.
- **Done:**
  the first round made a key at every start of a container,
  said that its cost was not measured because AppArmor refused it,
  and did not go around the refusal.
  Measured by the session it was six seconds,
  so the second round makes the key while the image is built and deletes the private half.
- **Report against diff:**
  every claim that was checked held.
  It found that CachyOS's published container images hold a private key,
  and showed with a signed package that ours does not trust it.
- **Found by the session:**
  the cheaper way.
- **Rounds:**
  two.

### CachyOS with the dev tools at Google Cloud, 2026-12-23

- **Asked:**
  `mvm create --image cachyos` at Google Cloud boots a stored image with the dev tools,
  and starts a plain machine and a bake when there is none.
- **Time:**
  53 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  and a fault it needed gone:
  the readiness probe always logged in as `ubuntu`.
  It found that pacman's keyring holds a private key,
  which the brief had not named.
- **Report against diff:**
  every claim that was checked held.
  Its list of five things only a real machine can show was right,
  and all five held on real machines.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The gate says which Git it tested, 2026-12-23

- **Asked:**
  the log of the wrapper's gate names the Git release inside the container of the tests,
  before the first test starts.
- **Time:**
  22 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  from one place for both ways to run the gate.
  It put four controls after the build of the image,
  because the line had to come before them,
  and asked for that to be checked.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A refused removal names every program, 2026-12-23

- **Asked:**
  a refused `git worktree remove` lets the person find every program that is in the way.
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  everything that was asked;
  the sentence stays short and the command it prints holds every number.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Mount points that are gone for good are forgotten, 2026-12-23

- **Asked:**
  `cargo-shadow lean run` forgets a mount point when nothing on the computer can mount something there again.
- **Time:**
  42 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with 21 guards each shown to be needed.
  Its first sentence says that it was never run against the real list.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  A dry run on the real list named the 482 mounts the report had counted.
- **Rounds:**
  one.

### A plain bake waits as long as its guest works, 2026-12-23

- **Asked:**
  the bake of a plain Linux template in `package/mvm/cli` ends when its guest has finished or failed,
  and never because 120 seconds went by.
- **Time:**
  56 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It looked into three throwaway guests and found that Fedora's guest agent starts confined and cannot report,
  so a longer wait alone would not have repaired that bake.
- **Report against diff:**
  every claim that was checked held.
  It said that an Alpine guest's agent had never answered in its own trial;
  the session's Alpine guest answered at once,
  twice.
- **Found by the session:**
  nothing to send back.
  Four real bakes ended well;
  Ubuntu's setup took 282 seconds,
  which the old limit would have thrown away.
- **Rounds:**
  one.

### A review is told where the whole change is, 2026-12-23

- **Asked:**
  the brief of a review in `package/pi-shared/subagent-driver` names the range and the file with its diff.
- **Time:**
  15 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with a list of the files read that a program can compare.
- **Report against diff:**
  one remark did not hold:
  it said that the Git wrapper had put a notice in front of a file's content.
  The notice goes to standard error,
  and the agent had written both streams into the file.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Room is made by many hands, 2026-12-23

- **Asked:**
  `cargo-shadow lean run` removes young build folders faster when room is short.
- **Time:**
  131 minutes with three additions that the session sent after it had begun:
  a finding of the release review,
  a merge with two other branches,
  and a test that failed under load.
- **Done:**
  everything that was asked.
  It measured that reading the process table was most of the time and repaired that first.
  Old and new ran in turns:
  2.7 to 8.7 times as many folders a minute.
- **Report against diff:**
  every claim that was checked held.
  It says that the rate on real folders is not measured,
  and names four guards it did not show failing.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  with the additions.

### The last closure in the wrapper goes, 2026-12-23

- **Asked:**
  no avoidable closure is left in `package/git-policy`.
- **Time:**
  27 minutes,
  ended by itself.
- **Done:**
  the one in the wrapper itself.
  The brief was wrong about the rest:
  1,576 warnings of the same rule stand in the three test packages,
  which it counted,
  left alone and put into the first sentence of its report.
- **Report against diff:**
  every claim that was checked held.
  It corrected the brief:
  the tests that use the stop are unit tests and no guest tests.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### No image at Beam older than a day is used, 2026-12-23

- **Asked:**
  `mvm --backend beam-container create --image cachyos-plain` starts from an image built less than 24 hours ago.
- **Time:**
  19 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with no lock.
  When one removed guard left every test green,
  it found the second check that covered it and wrote the missing case.
- **Report against diff:**
  every claim that was checked held.
  It passed on three remarks about the session's own work,
  one of which corrected this page.
- **Found by the session:**
  nothing to send back.
  Three creates at the real Beam did what the tests said.
- **Rounds:**
  one.

### A command that removes a worktree is no evidence of work in it, 2026-12-23

- **Asked:**
  eleven tests that a whole gate of `package/git-policy/cli` had found red,
  green by one right rule.
  The change that broke them came from DeepSeek,
  before the writers were swapped.
- **Time:**
  49 minutes,
  ended by itself.
- **Done:**
  all eleven.
  The brief guessed at the cause for nine of them and was wrong;
  it found the real one (the wrapper counted its own command line) and showed it by runs of the old and the new program.
- **Report against diff:**
  every claim that was checked held.
  Its first lines name what is not clean:
  the case with `sudo` was not run,
  and one other test failed on a permission.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A nightly a workspace pins outlives its build folder, 2026-12-23

- **Asked:**
  `cargo-shadow lean run` keeps every nightly that a workspace still on the computer pins.
- **Time:**
  39 minutes for the first round.
- **Done:**
  everything that was asked,
  with a decision of its own that it put up for checking:
  a folder whose workspace cannot be written down stays.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  that decision.
  On a full drive nothing can be written down,
  so nothing would have been removed.
  It went back to the same agent.
- **Rounds:**
  two,
  the second one running at 2026-12-23T19:10-05:00.

### The choosing provider knows where CachyOS runs, 2026-12-23

- **Asked:**
  `mvm --backend local-beam-gcloud` asks only places that can make a named image.
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  everything that was asked;
  each backend says for itself what it cannot make.
  It also found that the offer for Beam's container dropped the image's name.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The dev-tools helper at Google has an end, 2026-12-23

- **Asked:**
  the machine that bakes the dev-tools image is deleted by Google when its program is gone.
- **Time:**
  38 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  against a stand-in only.
  Its first sentence says which assumption only a real machine can confirm.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  The real bake confirmed the assumption the report had named,
  and the image from it boots clean.
- **Rounds:**
  one.

### No step takes an unread process table for an empty one, 2026-12-23

- **Asked:**
  three steps of `cargo-shadow lean run` keep a thing when the process table could not be read.
  A release review by DeepSeek had found it by reading.
- **Time:**
  28 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It made the defect happen first (all ten controls red on the old code),
  then changed the type of the answer,
  so that code which forgets the case does not compile.
  It found a second listing with the same defect in the toolchain step.
- **Report against diff:**
  every claim that was checked held.
  It named four failing tests outside its change,
  and for which of them it had not looked at the code before its change.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Two bakes at once each have a machine of their own, 2026-12-23

- **Asked:**
  two bakes of libvirt templates in `package/mvm/cli` never touch each other's machine.
- **Time:**
  27 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with one departure it put at the top of its report:
  the host name inside the guest stays as it was,
  because it is part of what a template holds.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  The brief had described the defect wrongly,
  and the session corrected it on the way;
  the agent confirmed the correction from the code.
- **Rounds:**
  one.

### A settling clone is proven on a real pool, 2026-12-23

- **Asked:**
  run the live test of a repair that another agent had written in `package/git-policy/cli`,
  on a real ZFS pool in a guest,
  and repair what it shows.
- **Time:**
  67 minutes,
  asked for its report after an hour.
- **Done:**
  the test passes,
  and goes red when the proof before the destroy is taken out.
  It killed the service between the steps,
  which showed a clone that would have been stuck for ever,
  and repaired that.
- **Report against diff:**
  every claim that was checked held.
  Its first sentence says that the last commit has not run on a pool.
- **Found by the session:**
  nothing it had not named.
  One of its open points went back to it.
- **Rounds:**
  two,
  the second one 16 minutes.

### The lost tests of the tree listing come back, 2026-12-23

- **Asked:**
  account for each of 93 tests that a rewrite of `package/cargo-shadow/cli` had dropped,
  and bring back those whose behaviour still exists.
- **Time:**
  22 minutes,
  ended by itself.
- **Done:**
  16 are back,
  each shown red with its guard broken,
  9 were covered already,
  and 68 went with the behaviour they were about,
  each named with the reason.
- **Report against diff:**
  every claim that was checked held.
  It said that no guard was broken for the 9 covered ones.
- **Found by the session:**
  nothing to send back.
  Of the three findings it reported,
  one was a question of how long the survey takes,
  which a run of the same day had already measured.
- **Rounds:**
  one.

### The daily update renews the CachyOS guest, 2026-12-23

- **Asked:**
  the daily update of `package/mvm/cli` renews the CachyOS templates that stand on the computer.
- **Time:**
  34 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with fifteen guards each shown to be needed.
  It opened its report with the two points where the work may fall short of the task.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  Its remark that every bake uses one machine name was confirmed in the code and became a task.
- **Rounds:**
  one.

### CachyOS in a Beam container, 2026-12-23

- **Asked:**
  `mvm --backend beam-container create --image cachyos-plain` starts a container that is CachyOS.
- **Time:**
  19 minutes for the first round.
- **Done:**
  everything that was asked,
  against a stand-in only.
  The real build at Beam then failed where the report had said it might:
  Beam's builder adds Python with `apt-get`,
  which CachyOS does not have.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  the real failure,
  with its log,
  which went back to the same agent.
- **Rounds:**
  two,
  the second one 10 minutes.
  The build then worked at the real Beam at once.

### CachyOS at Google Cloud, 2026-12-23

- **Asked:**
  `mvm --backend gcloud create --image cachyos-plain` starts a machine that runs CachyOS,
  which Google does not offer (`package/mvm/cli`).
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  against a stand-in only.
  The first run on real machines worked without a change:
  the image in 248 seconds,
  then a machine with login,
  `sudo` and `pacman`,
  and a second one in 42 seconds.
- **Report against diff:**
  every claim that was checked held.
  It listed what only a real machine could show,
  and said that its expected time was borrowed from another image.
- **Found by the session:**
  nothing it had not named.
  One of its own findings went back to it:
  the helper machine had no end of its own.
  Doing that,
  it found in Google's documentation that stopping a machine clears its end,
  and changed how the image is made so that nothing is stopped.
  A second real run worked at once.
- **Rounds:**
  two.

### Every rented machine of the Git wrapper has an end, 2026-12-23

- **Asked:**
  the rented checks of `package/git-policy/cli.container-tests` tell Google when to delete their machine,
  the way the gate did since that afternoon.
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  and more than that:
  it ran the real script between the two programs and found that the script dropped the option without a word.
  The gate it was told to copy had never told Google anything,
  although its tests were green and the session had reported it as finished.
- **Report against diff:**
  every claim that was checked held.
  The machine that was running at that moment had no deletion time,
  as the report said it would.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A build folder goes whole after a day, 2026-12-23

- **Asked:**
  bring a branch of two earlier agents in `package/cargo-shadow/cli` to a state that can be released:
  seven points on a cleanup that deletes data without asking.
- **Time:**
  52 minutes,
  ended by itself.
- **Done:**
  all seven points.
  From Cargo's source it showed that a build that finds everything fresh leaves no trace at all,
  so the rule could have removed a folder in daily use,
  and it made the shim leave a stamp.
  Two guards the brief took for granted did not exist;
  it added both.
- **Report against diff:**
  every claim that was checked held.
  It said in its first lines what was not green and why,
  and named ninety-three lost tests and a rule that would take hours,
  neither of which it had been asked about.
- **Found by the session:**
  nothing it had not named itself.
  Two of its own findings became tasks for others.
- **Rounds:**
  one.

### Android's launch uses the levels in the music folder, 2026-12-23

- **Asked:**
  seven points in `package/music-player/android-app`:
  one owner of the library in the chosen folder,
  its levels at the launch without the key store,
  its list where the media index has nothing,
  every walk handed over,
  the notification for a folder that cannot be written,
  and nothing on the main thread that waits.
  Another run changed the facade it builds on at the same time,
  so it worked against a description.
- **Time:**
  29 minutes,
  ended by itself.
- **Done:**
  six of the seven points whole.
  The seventh lacked one line:
  the message for Android's media library was written and tested,
  and nothing called it.
- **Report against diff:**
  what it claimed held.
  It named twelve guards with the test that fails without each,
  said that it had not written its tests first,
  which calls no test reaches,
  and what the facade beside it still has to bring.
  It listed the message for the media library among what was built
  and did not say that it has no caller.
- **Found by the session:**
  that missing call,
  by searching for the callers of each new function.
- **Rounds:**
  one;
  the session added the call and its test.

### Android's native owner of the library in the music folder is whole, 2026-12-23

- **Asked:**
  nine points in `package/music-player/android-app`,
  each a fault read in the present code:
  memory read after it was freed when a folder is closed,
  waits that never end,
  milliseconds taken for nanoseconds,
  a provider asked on the caller's thread,
  the exact error of a failed write,
  and recording levels and the last place.
- **Time:**
  34 minutes,
  ended by itself.
- **Done:**
  all nine points,
  in Rust and Kotlin.
  It replaced the raw pointer by a number in a table instead of guarding the pointer.
  It mended two faults that nobody had named:
  all folders shared one set of notes,
  and a cache folder made late would have been made twice.
- **Report against diff:**
  every claim that was checked held.
  It said that it had not reproduced the read of freed memory,
  and which native entries no test reaches.
- **Found by the session:**
  nothing to send back.
  The report itself named the most important finding:
  the shared rule compared file times exactly,
  so no level of the desktop would have counted on a phone.
  It left the rule alone because it decides what counts as the same file,
  and proposed the mend;
  the session made it.
- **Rounds:**
  one.

### The Android engine's tests run on the host, 2026-12-23

- **Asked:**
  bring two tests that no check ever ran to the host,
  test what else a person would hear break,
  and have a test that never runs noticed
  (`package/music-player/android-app/rust`).
- **Time:**
  24 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
- **Report against diff:**
  every claim that was checked held.
  It said that one of its own tests had stayed green without its guard,
  and how it was put right.
- **Found by the session:**
  nothing to send back.
  The run named four older faults of the engine and did not mend them,
  as it was told;
  reading the code confirmed each.
- **Rounds:**
  one.

### On Android a measured level goes only into the music folder, 2026-12-23

- **Asked:**
  seven points in `package/music-player/android-app`:
  what is measured and what is known go by the folder's file while it can be written,
  with the private cache behind it and nobody waiting.
- **Time:**
  44 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the callers of each new function.
  It did not bring the README up to date,
  and said so.
- **Report against diff:**
  every claim that was checked held.
  Most of its tests came after the code,
  against the brief,
  which it said.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### On Android the last track and position stand in the music folder, 2026-12-23

- **Asked:**
  seven points in the same package,
  after the pattern that desktop already had.
- **Time:**
  45 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  also a fault of the brief:
  it asked for the position by the second,
  and the run built it and wrote that this saves a file each second.
  The session made it once a minute.
- **Report against diff:**
  every claim that was checked held.
  It warned that its answers and those of the run beside it might be taken for one another;
  they are not,
  and a test now says so.
- **Found by the session:**
  the merge lacked one function in the other run's stand-in.
- **Rounds:**
  one.

### On desktop no look at the drive holds up the music, 2026-12-23

- **Asked:**
  every call to the drive off the thread that keeps the sound going,
  for a rescan,
  a change of files and the opening of a folder
  (`package/music-player/desktop-app`);
  and,
  in the middle of the run,
  to count file system calls by thread instead of trusting times from this machine's SSD.
- **Time:**
  64 minutes,
  ended by itself a little after its hour.
- **Done:**
  everything that was asked,
  with a list of every such call and what became of it.
  With the calls slowed for its own process a rescan had held the thread for 10.8 s
  and holds it for 0.2 ms now.
- **Report against diff:**
  every claim that was checked held.
  It named what it had left open:
  that thread still waits for the cache's own thread in three places,
  and that one can touch the drive.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A seek starts at the frame asked for, 2026-12-23

- **Asked:**
  five points in `package/music-player`,
  both apps:
  a seek that lands exactly in every format,
  the levels that follow from it,
  and a track without any sound counted as unplayable.
- **Time:**
  44 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It compared each format with a decode from the start,
  and found by that a defect in symphonia's MP4 reader,
  which has a troubleshooting document now.
- **Report against diff:**
  every claim that was checked held.
  It said which check had not run,
  and that one of its tests had passed without its guard until it was made stricter.
- **Found by the session:**
  nothing to send back.
  Counting reads instead of trusting times brought up a fault older than the run:
  the estimate of a long MP3 reads gigabytes out of a few megabytes.
- **Rounds:**
  one.

### Android's engine survives a lost sound output, 2026-12-23

- **Asked:**
  three faults of `package/music-player/android-app`'s engine,
  without a phone.
- **Time:**
  45 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the steps that only a phone can show.
- **Report against diff:**
  every claim that was checked held.
  It told of a mishap of its own:
  its helper had restored two files from text the output filter had shortened,
  which it saw,
  put right before any commit,
  and named the logs that do not count because of it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Every fsync of the music player earns its place, 2026-12-23

- **Asked:**
  each fsync in three packages gone or with the reason beside it that holds,
  and proof that a power loss at any moment leaves a store that opens and says nothing false.
- **Time:**
  39 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  Its model of a power loss found four faults older than the task,
  among them a private cache that deleted all its levels after one.
- **Report against diff:**
  every claim that was checked held.
  It answered two readings of the brief with a reason why they do not hold,
  and was right in both.
  It edited the design document,
  which the brief forbade;
  the lines were right and stayed.
- **Found by the session:**
  one hole in the same place:
  a start reads what the system still holds in memory,
  so the manifest it protects may not be on the disk while the forced one gets overwritten.
  The session added the failing test and the fix.
- **Rounds:**
  one.

### The desktop app tried on imitated storage, 2026-12-23

- **Asked:**
  a command that runs the release app on slow storages in a virtual machine,
  and a report on what a person would notice.
  In the middle of the run the owner's three extremes came on top.
- **Time:**
  51 minutes,
  ended by itself.
- **Done:**
  the command and figures for nine storages.
  Not done,
  and said in its first line:
  SMB,
  a disk that really sleeps,
  a second run of each storage;
  the phone over MTP was read about only,
  as the brief allowed.
- **Report against diff:**
  every claim that was checked held,
  and it told its guesses from what it had seen.
- **Found by the session:**
  nothing to send back.
  Reading the code confirmed the causes of four of its findings.
- **Rounds:**
  one.

### A folder that cannot be read is not an empty one, 2026-12-23

- **Asked:**
  on desktop no track leaves the list because a drive gave no answer,
  with four places named and others to be found
  (`package/music-player/desktop-app`).
- **Time:**
  55 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  in one function that every walk uses,
  and five more places of the kind.
- **Report against diff:**
  every claim that was checked held.
  It rejected three readings of the brief with reasons that hold.
  It told that parts of its brief had been cut:
  it had read the file through the shell,
  whose display shortens long lines.
- **Found by the session:**
  each track was compared with every silent folder,
  the square of a large library on the controller's thread when a drive goes in the middle of a walk;
  mended by the session.
  A prompt says now that a brief is read with the Read tool.
- **Rounds:**
  one.

### An answer costs the desktop player only what changed, 2026-12-23

- **Asked:**
  on the controller's thread of `package/music-player/desktop-app` an answer from the music folder costs time only for
  what changed,
  and the thread waits for no other.
- **Time:**
  47 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  and four more places of the kind.
  An answer after one batch had taken 2.5 s of that thread at a million tracks and takes about 25 µs at any size now.
- **Report against diff:**
  every claim that was checked held.
  Its first line names what still grows with the library in code it was told to keep out of,
  and it says how much of the sources it had read.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Neither the start nor the quit of the desktop player waits for the drive, 2026-12-23

- **Asked:**
  the window comes and goes at once whatever the drive does,
  and a start without the drive forgets nothing
  (`package/music-player/desktop-app`).
  In the middle of the run the owner approved the words on the screen.
- **Time:**
  44 minutes,
  ended by itself.
- **Done:**
  everything but the run on imitated storage,
  which its first line says.
- **Report against diff:**
  every claim that was checked held.
  It found by a guard run that its tests of the quit had not been part of the build,
  and named four things without a test.
- **Found by the session:**
  a place whose track name cannot be sealed kept an older track's name with the new position;
  the merge lacked a function that another run had removed.
- **Rounds:**
  one.

### Each track is measured once and the music goes first, 2026-12-23

- **Asked:**
  one read for each file,
  as many readers as the storage bears,
  and a stop at once when something is to be heard.
- **Time:**
  51 minutes,
  ended by itself.
- **Done:**
  the code and its tests with a drive in memory.
  The number of readers was tried with made-up rates only,
  as its first line says.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### What plays is read ahead into memory, 2026-12-23

- **Asked:**
  one read of the playing file for everything that needs its bytes,
  the next track after it,
  and an outage that is not heard.
- **Time:**
  51 minutes,
  ended by itself.
- **Done:**
  all of it but the opening,
  which still waits on the player's thread for the first pieces,
  and the run on imitated storage;
  its first line says both.
  The estimate of a ten-minute MP3 reads 9.6 MB where it had read 1.65 GB.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  it left one marked place for the other run's sign,
  as asked;
  the session joined the two.
- **Rounds:**
  one.

### Android's answers carry only what changed, 2026-12-23

- **Asked:**
  an answer of the native side about the music folder must not grow with the library
  (`package/music-player/android-app`).
- **Time:**
  36 minutes,
  ended by itself.
- **Done:**
  all of it.
  A look without a change carried twice the library and carries nothing;
  a batch of 32 new levels carries 32.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A test click that reaches no window is refused, 2026-12-23

- **Asked:**
  the nested compositor answered "ok" to a click before the window had drawn
  (`package/nested-wayland-session/cli`).
- **Time:**
  46 minutes,
  ended by itself.
- **Done:**
  all of it,
  and the end-to-end suite that had relied on such clicks and on pictures of nothing now waits for the window.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android opens each file only as often as needed, 2026-12-24

- **Asked:**
  count and explain the opens of each music file through the folder's provider
  (3 to 7 at the first measuring,
  2 at an unchanged restart),
  bring them down to one and none,
  and find out why a second facts file appeared after a kill
  (`package/music-player/android-app`,
  `truepeak-core`).
- **Time:**
  22 minutes,
  ended by itself.
- **Done:**
  all of it,
  counted in the JVM suite;
  its first lines say that nothing ran on a device
  and that the changed JNI functions were compiled and run by no test.
  The second file was a fault of the appending and is mended for both players.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Variants of the player without tracks, 2026-12-24

- **Asked:**
  built pictures of ways to show a player without tracks and a missing sound output,
  and one page to choose from
  (`package/music-player/desktop-app`).
- **Time:**
  14 minutes for the first page;
  then 11 and 7 minutes for two more rounds.
- **Done:**
  all of it each time,
  with every element's position measured in both states from the second round on.
- **Report against diff:**
  every claim that was checked held.
- **Found by the owner:**
  words across the fold's crease and uneven letter spacing in the first page.
  The brief had named neither the rule on the crease nor the renderer to draw with.
- **Found by the session:**
  a word alone on a line,
  and the phone's crease width used on the desktop,
  which had moved the track titles by 7 px.
- **Rounds:**
  three,
  the second because of the brief.

### The imitated storage code without a linter error, 2026-12-24

- **Asked:**
  about 126 linter errors gone from `package/music-player/desktop-e2e`
  without moving a measured moment.
- **Time:**
  19 minutes,
  ended by itself.
- **Done:**
  all of it,
  and 739 warnings,
  because the shared configuration fails on a warning too.
- **Report against diff:**
  not read line by line,
  because the formatter had touched the whole folder;
  the next run of the bench is the check.
- **Found by itself:**
  it ran a guest program on this machine to see whether its imports load,
  under a permission flag that did not hold,
  and made 316,141 empty files in `/var/tmp`,
  which it removed and reported.
- **Rounds:**
  one.

### A folder that refuses or hangs still shows its list and levels on Android, 2026-12-24

- **Asked:**
  three faults of the second emulator test mended
  (`package/music-player/android-app`).
- **Time:**
  22 minutes,
  then 25 for a second round.
- **Done:**
  all of it.
  It found that the emulator report's guess about one of the causes was wrong,
  and named the storing of track names in clear text as a point to check.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  the names in clear text went against the plan,
  the list was kept for folders that need none,
  and in the second round an opening's whole answer stayed in memory.
- **Rounds:**
  two.

### Desktop messages told by the system, 2026-12-24

- **Asked:**
  what came about by itself leaves the window and becomes a system notification
  (`package/music-player/desktop-app`).
- **Time:**
  35 minutes for the first round.
- **Done:**
  all that the code allows;
  its first line says which message has no code that detects it.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  on macOS and Windows,
  where the package has no notifications,
  the messages were shown nowhere;
  the report had said so,
  and the brief had not said what to do then.
- **Found by the owner:**
  the second round's substitute in the window,
  which the session had asked for,
  went around people who had switched notifications off;
  the third round took it out again.
- **Rounds:**
  three,
  the second and third 17 and 7 minutes,
  both because of the session's briefs.

### The private cache sleeps while the folder holds the levels, 2026-12-24

- **Asked:**
  a list of a million tracks that comes at once,
  because nothing waits for the private cache while the music folder holds the levels
  (`package/music-player/desktop-app`).
- **Time:**
  48 minutes,
  then 51 for a second round.
- **Done:**
  all of it.
  At a million files the list stands 3.8 s after a restart;
  before,
  none had come in three minutes.
- **Report against diff:**
  every claim that was checked held.
  It named its own regression for read-only folders,
  a commit with the wrong name,
  and four situations it had not measured.
- **Found by the session:**
  nothing beyond what the report named;
  the regression was sent back and mended.
- **Rounds:**
  two.

### Android messages told by the system, 2026-12-24

- **Asked:**
  what came about by itself becomes a system notification,
  a line under the title says that there is no sound output,
  and the page without tracks is compared with the desktop's new look
  (`package/music-player/android-app`).
- **Time:**
  26 minutes,
  ended by itself;
  one point of the brief was withdrawn on the way.
- **Done:**
  all of it.
  Its first lines say that nothing ran on a device and which wiring has no test.
- **Report against diff:**
  every claim that was checked held.
- **Found by itself:**
  a page that calls a folder "checked completely" when it could not be read,
  a fault from before,
  which it left alone and reported.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The desktop player without tracks, 2026-12-24

- **Asked:**
  build the look the owner chose for a player without tracks and for a missing sound output
  (`package/music-player/desktop-app`).
- **Time:**
  77 minutes,
  ended by itself,
  over the hour it was given.
- **Done:**
  all of it,
  driven in the real app and measured against the chosen pictures;
  its first line names two situations it had not driven.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  an unquoted `>` in an image command had made an empty file in the main checkout
  and enlarged some of its comparison pictures.
- **Rounds:**
  one,
  and a short one for the pictures.

### The Android app asks for nothing it does not need, 2026-12-24

- **Asked:**
  the prompt for the music only when pressed,
  two permissions taken out,
  and a test that keeps the next one out
  (`package/music-player/android-app`);
  one point was changed and one added while it ran.
- **Time:**
  34 minutes,
  ended by itself.
- **Done:**
  all of it,
  with the libraries' behavior without the permissions read in their sources.
  It did not use the approved words for a folder that cannot be read,
  because the app cannot know which of the two is true,
  and said so.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Pages for permissions on Android and on the desktop, 2026-12-24

- **Asked:**
  a page in Settings that says what each permission is for and whether it is allowed on Android,
  and the same page empty on the desktop;
  two runs.
- **Time:**
  34 and 35 minutes,
  both ended by themselves.
- **Done:**
  all of it in both,
  each with pictures and with guards seen failing.
- **Report against diff:**
  every claim that was checked held in both.
- **Found by itself:**
  the desktop run had damaged a file by writing filtered command output back into it,
  as the session had done an hour before,
  and restored it;
  rule BOP now names the trap.
- **Rounds:**
  one each.

### Songs in a trash folder are no tracks, desktop and Android, 2026-12-24

- **Asked:**
  the trash folders of the systems left out wherever the player lists a folder,
  in two runs,
  Android after the desktop with the same names.
- **Time:**
  33 minutes on the desktop and 19 on Android,
  both ended by themselves.
- **Done:**
  all of it;
  the Android run read in Android's sources which of its own trashed files a folder walk shows
  and left them out too.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one each.

### The Undo message holds its time while it has the focus on Android, 2026-12-24

- **Asked:**
  why a test about the keyboard's focus failed,
  and a mend of whichever was at fault.
- **Time:**
  21 minutes,
  ended by itself.
- **Done:**
  all of it:
  the test's fault,
  shown with a control,
  and written up.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Messages in the desktop window are read whole, 2026-12-24

- **Asked:**
  no message cut off at any window size,
  with pictures before and after.
- **Time:**
  41 minutes,
  ended by itself.
- **Done:**
  all of it for a single message;
  it named by itself that several at once can reach over the buttons in the smallest window.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
  It said itself that a wrong command had opened windows on the owner's desktop for a moment.
- **Rounds:**
  one.

### No turn of the desktop controller walks the whole library, 2026-12-24

- **Asked:**
  six situations in which the controller's work must not grow with the library,
  with a counter and a measurement at a million files.
- **Time:**
  95 minutes,
  past the hour of the brief,
  mostly release builds and runs with a million files.
- **Done:**
  the counter reads zero in all six;
  its first line said that three turns still grow in time,
  and one cause was not found.
- **Report against diff:**
  every claim that was checked held,
  the spread between runs included.
- **Found by the session:**
  a rescan whose list changed in the meantime walks the folder again,
  without a bound while files keep coming;
  a run of its own mends it.
- **Rounds:**
  one.

### The Android app opens into the player itself, 2026-12-24

- **Asked:**
  the separate start screen gone,
  the message where the tracks will be,
  and nothing moving when they come,
  with pictures of every form.
- **Time:**
  30 minutes,
  then 29 and 12 for what came back,
  all ended by themselves.
- **Done:**
  all of it;
  its last round added a small rule by itself,
  said so,
  and showed the test that needed it.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  from the pictures an arrow without a word,
  a lone line and lines ending in one letter;
  the word the session then asked for made two buttons move,
  which the run reported with numbers and the session took back.
- **Rounds:**
  three.

### A folder the system denies is named as denied, 2026-12-24

- **Asked:**
  gone,
  silent and denied told apart in one place on the desktop,
  with what each keeps.
- **Time:**
  47 minutes,
  then 26 for what came back,
  both ended by themselves.
- **Done:**
  all of it,
  with the choice about a missing file in a folder that is there made and explained.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  each unread file was opened again on the thread that fills the sound's buffer;
  taken out in the second round,
  with a test in which opening never returns.
- **Rounds:**
  two.

### A package that tells when a drive is to be ejected, 2026-12-24

- **Asked:**
  one crate for Linux,
  macOS and Windows,
  tried for real on each with disks of its own.
- **Time:**
  33 minutes,
  ended by itself.
- **Done:**
  all of it,
  and it named by itself what Linux cannot give.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  a reader of the mount table that the neighboring run was building as a package at the same time;
  the session had told both to stay apart.
  Its control on Windows had left the laptop asking for a restart,
  which it reported.
- **Rounds:**
  one.

### The player tried on a real Mac and a real Windows laptop, 2026-12-24

- **Asked:**
  two reports from the owner's own machines,
  within written limits.
- **Time:**
  36 minutes on the Mac and 48 on the laptop,
  both ended by themselves.
- **Done:**
  most of it,
  each naming what it had not tried.
- **Report against diff:**
  every claim that was checked held;
  one finding on the Mac came from the trial's own set-up,
  which the player's log showed and the report did not say.
- **Found by the session:**
  on the Mac a trial made the player list the owner's own drives for six seconds,
  against the limits;
  the run put that first in its report.
- **Rounds:**
  one each.

### Android opens songs from another app, 2026-12-25

- **Asked:**
  to let the Android player open songs another app hands over,
  in their real folder where it was given one,
  and to try on an emulator first what apps really send.
- **Time:**
  an hour and eight minutes for this last part,
  ended by itself.
- **Done:**
  took the captured intents as test fixtures,
  opened the deepest given folder that holds all songs,
  kept the read permission with the playback service,
  and found on the emulator that a rescan replaced the opened songs
  and that the second of two shared songs never started.
- **Report against diff:**
  held.
  It also found a fault that was on main before it:
  the place in a song is lost at the second restart.
- **Found by the session:**
  three comments that had moved away from their code.
- **Rounds:**
  more than one,
  the trial and the building apart.

### A million songs in the running Android app, 2026-12-25

- **Asked:**
  to find in the running app where the memory goes at 100,000 and at a million songs.
- **Time:**
  three hours and five minutes,
  ended by itself.
- **Done:**
  wrote a test tool that serves a million invented songs without storing them,
  measured every step at three sizes,
  showed that 100,000 songs hold and a million do not,
  and named what fills the memory at each of six steps from heap dumps.
- **Report against diff:**
  held.
  It said which figures come from one run,
  which from a raised limit,
  and what it did not trace.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### What notifications are for, said while the system asks, 2026-12-25

- **Asked:**
  to say what notifications are for while the system's question waits,
  and to put every message into the right half where a window has two.
- **Time:**
  an hour and 19 minutes for this last part,
  ended by itself.
- **Done:**
  moved the sentence into the right half,
  and beside the dialog in a short window,
  took 15 pictures on a rented emulator,
  and found that Android tells a wrong width in split screen,
  which put messages into the left half.
- **Report against diff:**
  held.
  It named the one state in which the sentence covers a part of the deck,
  and the contrast that stays too low for small text.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  more than one,
  because the owner moved the messages after the first pictures.

### The folder walk on a busy Mac, 2026-12-25

- **Asked:**
  to make the walk ask many folders at once on a busy machine too,
  since its tests failed on macOS and held up the release.
- **Time:**
  two hours and 24 minutes,
  ended by itself.
- **Done:**
  made the old code fail in 19 of 20 runs on the Mac at background priority,
  gave the search a rule for rates that jump,
  mended a test that trusted a fixed sleep,
  and compared fixed counts with the search on an imitated hard disk and a distant share.
- **Report against diff:**
  held.
  It said that the Mac got 40 runs instead of 100,
  and that the walk still asks a distant share for one folder at a time.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The player that stood still and did not quit, 2026-12-25

- **Asked:**
  to find why the player once stood still in a slow trial and could not be quit,
  and to mend what is the player's own.
- **Time:**
  three hours and 47 minutes,
  ended by itself.
- **Done:**
  could not make it happen by slowness alone in 126 runs,
  stopped the programs around the player instead,
  and got both signs back:
  winit waits without end for a compositor that has stopped,
  and the position stands while the sound server does.
  It let a quit from outside end the player after two seconds.
- **Report against diff:**
  held.
  It said that the old standstill itself never came back,
  and which part was its guess.
- **Found by the session:**
  one comment in front of the wrong line,
  and a conflict in the tests with another job.
- **Rounds:**
  one.

### Measuring with every core while the phone charges, 2026-12-25

- **Asked:**
  to let the charging job on Android measure with several cores while nobody uses the phone or the player is the only app visible,
  without the playing song ever waiting.
- **Time:**
  an hour and 44 minutes,
  ended by itself.
- **Done:**
  asked Android for every sign it gives without a permission,
  let the threads come and go during a run,
  put the job's reads into turns behind what is heard,
  kept job and service from measuring side by side,
  and showed 16 rules failing without their line.
- **Report against diff:**
  held.
  It worked the gain out from old measurements and said so.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The desktop opens songs named from outside, 2026-12-25

- **Asked:**
  to let the desktop player take any number of songs and folders from a file manager,
  open the folder that holds them all,
  and leave the person's own folder and place alone.
- **Time:**
  five hours and 50 minutes in two parts,
  much of it waiting for rented machines.
- **Done:**
  split the rule for the common folder into a crate of its own with a table of cases for Android,
  asked each drive on its own thread,
  showed 16 rules failing without their line,
  and measured what opening a whole home folder costs.
- **Report against diff:**
  held.
  It named what it had decided itself,
  each open to a veto.
- **Found by the session:**
  two comments that described older code,
  and two conflicts with `main`.
- **Rounds:**
  two.

### How Windows gets to know the player, 2026-12-25

- **Asked:**
  to try every way by which Windows learns the player's name and file types,
  to compare them,
  and to draft the question to the owner;
  later also to look at less motion with the real setting.
- **Time:**
  two hours and 36 minutes,
  ended by itself.
- **Done:**
  installed Windows 11 on a rented host,
  tried an installer,
  the registry,
  two kinds of packages,
  winget and scoop,
  each put in and taken out again,
  and found that a plain shortcut is enough for the name in the media panel.
  Less motion passed all five points in Windows' own Settings.
- **Report against diff:**
  held.
  It lists what it did not try.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  with the look at less motion added on the way.

### The round button at the deck's usual place on Android, 2026-12-25

- **Asked:**
  to put the round button and the opened deck where the deck always stands,
  and later the messages into the right half of a window with two halves.
- **Time:**
  five hours and five minutes in several parts,
  much of it waiting for the emulator and for rented machines.
- **Done:**
  made the opened deck the one deck of the tall window,
  proved it pixel by pixel,
  followed the system's three motion scales,
  and showed 25 rules failing without their line.
- **Report against diff:**
  held.
  It said itself that the change did not make the code clearly smaller.
- **Found by the session:**
  two comments that no longer said what stood under them,
  mended by the session.
- **Rounds:**
  several,
  each after an answer of the owner.

### A part of the queue for other apps, and Next in shuffle, 2026-12-25

- **Asked:**
  to show other Android apps a part of a very long queue instead of all of it,
  and then to find out whether Next from outside the app works at the end of a shuffle history.
- **Time:**
  about two hours in two parts,
  ended by itself.
- **Done:**
  published a thousand rows for a queue of a million,
  then proved with a real media controller that Next in shuffle was broken on `main`,
  and mended it by letting it call the player's own Next.
- **Report against diff:**
  held.
- **Found by the session:**
  one orphaned comment and the question about shuffle,
  which the session asked after reading the first part.
- **Rounds:**
  two.

### Less motion on every desktop system, 2026-12-25

- **Asked:**
  to make the player follow the system's wish for less motion on Linux,
  macOS and Windows,
  where only the big movement goes and the small animations stay.
- **Time:**
  an hour and 33 minutes,
  ended by itself.
- **Done:**
  wrote one module for each system,
  found in Slint's source why Windows would lose the small animations too,
  ran the suites on all three systems,
  and showed each guard failing without its line.
- **Report against diff:**
  held.
  It named that no real setting was switched with a running player,
  and that one linter rule could not run.
- **Found by the session:**
  one comment in `Cargo.toml` that had slipped above the wrong table,
  moved by the session.
- **Rounds:**
  one.

### The Flatpak with media keys and drives in real desktops, 2026-12-25

- **Asked:**
  to try the player's Flatpak in GNOME and Plasma with the system's media keys and panels,
  and to let it hear that the drive of the opened folder is being ejected.
- **Time:**
  six hours and five minutes in two parts,
  much of it waiting for a guest and for rented machines,
  ended by itself.
- **Done:**
  found in the guest that the permission alone did nothing,
  because a folder from the file dialog lies below the document portal,
  asked the portal for the real path,
  showed the eject with and without the mend and the permission,
  and wrote down what each desktop does.
- **Report against diff:**
  held.
  It named that the last build seen in the guest is older than the last change of the code.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A message that came late and a sentence nobody understood, 2026-12-25

- **Asked:**
  to mend an Android test that had failed once on GitHub,
  and to say in plain words why a folder cannot be shown.
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  made the message come early and late on purpose,
  so the one failure of GitHub came back with the same numbers,
  and saw behind it a fault of the app:
  an old error could appear over a new attempt.
- **Report against diff:**
  held.
- **Found by the session:**
  one sentence,
  reworded by the session.
- **Rounds:**
  one.

### The desktop pauses when headphones are pulled out, 2026-12-25

- **Asked:**
  to pause the desktop player when the output that plays is pulled out,
  as the owner decided,
  on every system,
  without a sound from the speakers.
- **Time:**
  five hours and 25 minutes in two parts,
  ended by itself.
- **Done:**
  found what tells a pulled plug from a changed output in PipeWire's own reports,
  put the decision into the shared package where it needs no sound card to be tested,
  counted the samples that reached the second output before and after,
  and removed each rule to see its test fail.
- **Report against diff:**
  held.
  It named what was never tried:
  real headphones,
  and Windows and macOS beyond compiling.
- **Found by the session:**
  two slips in the text,
  the Mac not compiled,
  and the whole suite not run after the last rewrites.
- **Rounds:**
  two.

### The even headline break moved into the shared text package, 2026-12-25

- **Asked:**
  to move the rule that breaks a headline into even lines out of the desktop app into `paired-text`,
  with nothing a person sees changed.
- **Time:**
  one hour and 14 minutes,
  most of it waiting for rented machines,
  ended by itself.
- **Done:**
  looked for other code that does the same before moving it,
  gave the public names their edges,
  moved with history,
  measured what the unused code costs Android's build in alternating pairs,
  and advised against a feature for it.
- **Report against diff:**
  held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The folder pane composes only the names near the screen, 2026-12-25

- **Asked:**
  to make the folder pane of the Android app hold only the names near the screen,
  which the plan said it did not.
- **Time:**
  two hours and 25 minutes,
  two hours of it beside other runs,
  ended by itself.
- **Done:**
  found that main had the mend for a day already and that the plan was out of date,
  changed no code of the app,
  measured old and new against each other with heap,
  time and 300 pictures,
  and left a test that fails on the old pane.
- **Report against diff:**
  held.
- **Found by the session:**
  nothing to send back.
  The brief was wrong:
  it took the plan for the code,
  and the first look at the code was left to the run.
- **Rounds:**
  one.

### The desktop player's media controls looked at in a Windows guest, 2026-12-25

- **Asked:**
  what a person sees and does with the media panel,
  the keys and the notifications on Windows,
  in a guest and not on the owner's laptop,
  and the player's name and icon in the panel.
- **Time:**
  three hours and 17 minutes,
  ended by itself.
- **Done:**
  everything a guest can show,
  with pictures,
  a control for the claim that a short notification does not flash,
  and the code it had written for the name taken back once the guest showed that it does nothing.
- **Report against diff:**
  held.
  It named what was injected and not typed,
  and which Windows the pictures are of.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The deck of the desktop player as a round button in a short window, 2026-12-25

- **Asked:**
  decision D162:
  the deck becomes a round button in a short window and opens in its usual place,
  with the motion of the owner's video and a page for the owner.
  The owner's correction of the opened deck's place arrived while it ran.
- **Time:**
  three hours,
  and 47 minutes for the second round,
  each ended by itself.
- **Done:**
  everything that was asked,
  the correction included,
  with the geometry checked at every millisecond of the motion,
  the frames of an opening counted,
  and tall windows compared with the build before to the pixel.
  The owner approved the page.
- **Report against diff:**
  held in both rounds.
  It named the one place where a pointer could not close the deck and left it to the owner,
  though the owner's sentence already answered it.
- **Found by the session:**
  in the smallest window the open deck covered the top row,
  so nothing was left beside it to press;
  sent back,
  and mended with a fault of the keyboard found on the way.
  It closed a browser session that another run was using,
  and said so.
- **Rounds:**
  two.

### A start with a million songs fits the heap of a phone, 2026-12-25

- **Asked:**
  steps of `package/music-player/design/plan-a-million-tracks-on-android.md`:
  a start with a kept folder holds one list of songs,
  shown by a test at a million.
- **Time:**
  two hours and 18 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  each of its mends undone once with a test seen failing,
  and what it did not reach named with figures
  (the folder pane,
  a second list of other songs,
  one changed file).
- **Report against diff:**
  held.
  It marked what was computed and not measured,
  and gave the one step that became slower.
- **Found by the session:**
  one sentence of the plan without its joining word;
  corrected by hand.
- **Rounds:**
  one.

### The next missing piece of a held file is found without looking at each held one, 2026-12-25

- **Asked:**
  `next_wanted` in `package/file-read-ahead/core-rust` no longer walks the held pieces,
  shown by the known-red growth test turning green,
  built on the owner's Mac.
- **Time:**
  58 minutes,
  ended by itself.
- **Done:**
  everything that was asked:
  held pieces are also kept as runs of neighbours,
  and a test plays a thousand invented courses and compares each choice with the way of looking it replaced.
  It weighed three other forms and said why each was not taken.
- **Report against diff:**
  held.
  It named by itself what it had not measured (`make_room` still walks the held pieces it chooses among).
- **Found by the session:**
  one comment naming twice as many courses as the test plays;
  corrected by hand.
- **Rounds:**
  one.

### The release suite and the smoke test on Alpine, 2026-12-24

- **Asked:**
  two failures seen only on GitHub.
- **Time:**
  about 159 minutes,
  509 tool calls,
  a history of 366,000 tokens.
- **Done:**
  it asked whether the sound or only its log line was missing,
  and found the test's first song to have no sound at all.
  The container tasks mount the whole folder now,
  so a new crate needs no line.
- **Report against diff:**
  it says what a rootful container does not show,
  and that arm64 was not tried.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  well past the size at which a run is to be handed over.

### The deck as a round button on Android, 2026-12-24

- **Asked:**
  the desktop's design,
  and the owner's choices made while it ran.
- **Time:**
  about 150 minutes in three runs,
  a history of up to 284,000 tokens each.
- **Done:**
  every rule was seen failing without its code,
  and nothing of the motion lays the page out again.
- **Report against diff:**
  it lists what a tap or a screen reader does not do.
- **Found by the session:**
  the opened controls stood as a floating card in the middle of the window,
  which the owner turned down at first sight:
  they belong where the deck always stands.
  The brief of the session had said "at the bottom" and no more.
- **Rounds:**
  two hand-overs.

### The media keys on the Mac, 2026-12-24

- **Asked:**
  the controls to be tried without a key pressed or a panel looked at.
- **Time:**
  about 40 minutes,
  376 tool calls,
  a history of 314,000 tokens.
- **Done:**
  it called the registered commands from inside the player,
  found that a position that is none ends the program,
  and mended it with a test seen failing without each part.
- **Report against diff:**
  it opens its report with its own breach.
- **Found by the session:**
  its trial left a visible window on the owner's screen for minutes,
  since a signed build ignored what hid it.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### The media keys on Windows, 2026-12-24

- **Asked:**
  the controls to be started once the window has a handle,
  and a trial on the owner's laptop.
- **Time:**
  about 59 minutes,
  337 tool calls,
  a history of 295,000 tokens.
- **Done:**
  it read and pressed the controls from a second process
  and compared with the build before.
- **Report against diff:**
  it reports its own three mistakes in full.
- **Found by the session:**
  it let the real player post notifications on the laptop,
  deleted a registry key without having looked whether it was there before,
  and formatted hundreds of files that were not its own,
  which it took back.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### What the Android app held for every song beside its list, 2026-12-24

- **Asked:**
  about eight places,
  each with a copy or an object of its own.
- **Time:**
  about 73 minutes for the second half,
  140 tool calls,
  a history of 99,000 tokens.
- **Done:**
  it took a start from 1,215 bytes a song to 138,
  kept a control for almost every place,
  and put its numbers beside the older ones in the plan.
- **Report against diff:**
  it says plainly that the passing peaks were not met and why.
- **Found by the session:**
  two comments that said something false,
  mended by the session.
- **Rounds:**
  one,
  and it stayed small.

### A quick quit that lost the place, 2026-12-24

- **Asked:**
  a test that had failed twice on slow machines,
  and the question whether a person can lose something.
- **Time:**
  about 44 minutes,
  376 tool calls,
  a history of 331,000 tokens.
- **Done:**
  it held the write back until the test failed with the same words,
  cleared the player of that fault,
  and found two others beside it that did lose something:
  the playback mode and the place of a folder named at the start.
- **Report against diff:**
  it says which earlier guess was wrong,
  and which standstill it could not explain.
- **Found by the session:**
  its report speaks of a lost volume,
  which no person can set;
  the session passed that on to the owner without looking.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### The deck as a round button, and its motion, 2026-12-24

- **Asked:**
  a motion to be measured from a video,
  a component of the app's own parts,
  and a page for the owner.
- **Time:**
  about 94 minutes,
  586 tool calls,
  a history of 400,000 tokens.
- **Done:**
  it measured the video's motion to within one percent,
  found the round clip to work with and without a graphics card,
  and made the controls fit where today they do not.
  The owner decided from its page at once.
- **Report against diff:**
  it says what it redid after its last look at the page,
  and what the next run has to take care of.
- **Found by the session:**
  the session first took the page for older than its recordings,
  which was wrong.
- **Rounds:**
  one,
  well past the size at which a run is to be handed over.

### The desktop app answers the media keys, 2026-12-24

- **Asked:**
  a package to be wired into the app,
  and no trial on the owner's session bus.
- **Time:**
  about 79 minutes,
  298 tool calls,
  a history of 327,000 tokens.
- **Done:**
  it found a better place for the feed than the plan had,
  took 15 rules out one after another,
  and drove the real player on a private bus.
  It named one tool that would have taken the owner's media keys.
- **Report against diff:**
  it says which run failed and why it takes that for a slow machine,
  marked as an inference,
  and that the Mac was neither compiled nor tried.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### Undo by keyboard, and the folder button as an icon, 2026-12-24

- **Asked:**
  two of the owner's answers of the evening,
  in both apps.
- **Time:**
  about 51 minutes,
  287 tool calls,
  a history of 324,000 tokens.
- **Done:**
  both rules in both apps,
  each seen failing when taken out,
  and a header of Android that had never followed the old rule.
  Its pictures come from the real window.
- **Report against diff:**
  it says that its first commits do not compile alone,
  though two that stand alone were asked for,
  and which calls no test drives.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### The release's tests pass on Windows, 2026-12-24

- **Asked:**
  three failures of a release run,
  each to be told apart into app or test.
- **Time:**
  about 41 minutes,
  300 tool calls,
  a history of 257,000 tokens.
- **Done:**
  it made each failure happen on purpose,
  the race by holding the test to four,
  two and one processors,
  and found a real fault in the app behind the one that looked like a test too strict.
- **Report against diff:**
  it says what it left out on the laptop and why,
  and that arm64 is not shown.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The rest of letting a drive go, 2026-12-24

- **Asked:**
  three points left over,
  each to be shown by a test first.
- **Time:**
  about 51 minutes,
  283 tool calls,
  a history of 328,000 tokens.
- **Done:**
  two faults nobody had named:
  FFmpeg was counted only after it had started,
  and a walk went on opening folders of a drive that was leaving.
  It read three projects' sources to show that Linux gives no earlier notice,
  and left that point alone.
- **Report against diff:**
  it reports a test of another part that failed once,
  and says what it guesses and what it measured.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### Gradle on a rented machine loads from a mirror, 2026-12-24

- **Asked:**
  one init script in the right place,
  with proof on a real machine.
- **Time:**
  about 38 minutes,
  120 tool calls,
  a history of 158,000 tokens.
- **Done:**
  it changed the order of the repositories it was given,
  so that a refusal cannot end a build for a library that another one holds,
  and proved the mirror by reading the cache of the machine.
- **Report against diff:**
  it names what the mirror does not cover,
  and a test of another part that failed once.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A package for media controls, with the Linux side, 2026-12-24

- **Asked:**
  a library read before use,
  a package with its rules,
  tests on a private bus,
  two troubleshooting pages.
- **Time:**
  about 41 minutes,
  544 tool calls,
  a history of 329,000 tokens.
- **Done:**
  it read the library whole before building on it,
  took each of 32 rules out once and saw a test fail each time,
  and found by that a fault in one of its own tests.
- **Report against diff:**
  it says what it did not read line by line,
  that Windows was only compiled and macOS not,
  and where it left the plan.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one,
  past the size at which a run is to be handed over.

### Android keyring notices only when true, 2026-12-24

- **Asked:**
  three notices,
  each to be shown false first and then mended.
- **Time:**
  about 29 minutes,
  152 tool calls,
  a history of 186,000 tokens.
- **Done:**
  two mended,
  the third shown to be impossible on Android and left alone.
  Four of 34 tests seen failing without the mends.
- **Report against diff:**
  it names the calls in `PlaybackService` that no test drives,
  and a case it only read.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Found songs show while a folder is slow, 2026-12-24

- **Asked:**
  songs already found must not wait for the next folder.
- **Time:**
  about 53 minutes,
  271 tool calls,
  a history of 238,000 tokens.
- **Done:**
  it found a second cause the brief had wrong:
  the window lists only when the songs have doubled.
  It counted the lists it causes,
  187 without its bound where 12 were allowed.
- **Report against diff:**
  it corrects the brief,
  says the test named there passed in its own run,
  and names the one start where a silent folder still shows nothing.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A plan for media keys on three systems, 2026-12-24

- **Asked:**
  one page to build from,
  every library read in its source,
  with small programs on a private bus.
- **Time:**
  about 14 minutes,
  243 tool calls,
  a history of 256,000 tokens.
- **Done:**
  it found a library nobody here knew,
  counted how often each wakes a paused player,
  and saw that a second copy of the player would take the first one off the bus.
- **Report against diff:**
  it says what it did not run,
  and marks each choice as its own.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The track menu of Android keeps its song, 2026-12-24

- **Asked:**
  the menu acts on the song it was opened on,
  and a look at every other place that keeps a row number.
- **Time:**
  about 19 minutes.
- **Done:**
  four tests seen failing with the neighbour played,
  and a mend of a few lines.
  Seven other places are judged one by one.
- **Report against diff:**
  it names the one lookup that walks the list on the main thread.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The kept list of Android never later than today, 2026-12-24

- **Asked:**
  the first rows as early as on main,
  the whole list as soon as it is read,
  measured in turns.
- **Time:**
  about 79 minutes.
- **Done:**
  the walk shows its rows at once and the kept list takes their place.
  At 20,000 songs the whole list stands after 2.9 s and not 11.8,
  the last place after 3.0 and not 12.1,
  medians of five.
- **Report against diff:**
  it says that two of five starts were later with their first row,
  that 100,000 songs were not measured,
  and that folders in the media index never use this way.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  three,
  two of them by handover.

### The last round on the Windows laptop, 2026-12-24

- **Asked:**
  one commit,
  every package,
  and a restart with a folder saved in other upper and lower case.
- **Time:**
  about 57 minutes.
- **Done:**
  2,235 desktop tests pass.
  The restart it was asked to try showed a real fault:
  every song of that folder stood in the list twice.
- **Report against diff:**
  it names which commit saw which tests,
  and that its own setup had failed the first runs.
- **Found by the session:**
  the comparison went by path,
  which it had itself named as open for macOS.
  The session put the comparison in that the player already had,
  and asked the Mac once whether it holds there.
- **Rounds:**
  one,
  and a mend by the session.

### The folder pane of Android composes what is seen, 2026-12-24

- **Asked:**
  no more names composed than stand on the screen,
  the same picture,
  and how long the pane stays empty at first.
- **Time:**
  about 105 minutes in this run,
  after 36 in the one before.
- **Done:**
  65 names composed and not 100,000,
  with 90 pictures the same pixel for pixel and a control that differs.
  Asked for the empty moment,
  it measured it,
  and mended it at 10,000 folders.
- **Report against diff:**
  it names two slow turns it cannot explain,
  and a test that fails on main too.
- **Found by the session:**
  nothing in its own change.
  The session mended the test on main.
- **Rounds:**
  two,
  by handover.

### The keyring notices only when they are true, 2026-12-24

- **Asked:**
  two messages that could show for the wrong folder,
  read in the code and shown by nothing.
- **Time:**
  about 60 minutes.
- **Done:**
  both were real and are shown by tests.
  The window now knows whether the open folder needs the keyring at all,
  which also takes down the line in Settings and spares a needless prompt.
- **Report against diff:**
  it says that one of its tests had waited ten minutes for a write nobody was sure to make,
  and which commit the whole suite had not seen.
- **Found by the session:**
  nothing to send back.
  The session ran the linter of the package,
  which the run had left out.
- **Rounds:**
  one.

### The last round on the Mac, 2026-12-24

- **Asked:**
  one commit,
  every package,
  the trash tests on disk images of their own,
  and the kept folders cleared.
- **Time:**
  about 14 minutes.
- **Done:**
  2,250 desktop tests and twelve packages pass.
  One test was at fault on macOS:
  the system tells of folders made just before the watch began.
- **Report against diff:**
  it says of its own new test that it does not show what it was asked for on a Mac,
  and why.
- **Found by the session:**
  the format check it had named as failing;
  the files came from an earlier run,
  and the session formatted them.
- **Rounds:**
  one.

### A click names its song, 2026-12-24

- **Asked:**
  one row number that can mean another song by the time it arrives.
- **Time:**
  about 52 minutes for the last part,
  440 tool calls,
  a history of 326,000 tokens at the end.
- **Done:**
  it found the worse way into the same state by itself:
  a menu left open while a list arrives,
  and with it the wrong song in the trash.
  Every command with a row number now carries the song.
- **Report against diff:**
  it lists what it left alone,
  what it only read,
  and one exit line its log had garbled.
- **Found by the session:**
  nothing to send back.
  One question about a refused press was settled by reading.
- **Rounds:**
  one,
  over the limit for one history:
  it was asked to finish and did.

### A walk reads several folders at once, the failed test and the last round, 2026-12-24

- **Asked:**
  the cause of one failed test,
  main brought in,
  the whole suite.
- **Time:**
  about 28 minutes.
- **Done:**
  the test was at fault:
  it took the name of an unfinished file for the finished one.
  It showed that by slowing the write,
  and mended a second test with the same wait.
- **Report against diff:**
  it says which exit code its log had lost and what it only read.
- **Found by the session:**
  one fault,
  by reading the whole diff before the merge:
  after a restart that asks for a folder under a name no listing has,
  the walk never ended.
  No test had met it.
  The session wrote the test and the mend.
- **Rounds:**
  three,
  and a mend by the session.

### The kept list of Android within a moment, 2026-12-24

- **Asked:**
  the whole list within a second at 20,000 songs.
- **Time:**
  about 65 minutes,
  722 tool calls,
  a history of 265,000 tokens at the end.
- **Done:**
  it found that the longest part was no work for each song:
  the file was read in small pieces,
  and Android opens it anew for each.
  1.8 to 3.5 s now,
  3.0 to 11.1 before.
- **Report against diff:**
  it says first that the goal is not met,
  and what a person sees meanwhile.
- **Found by the session:**
  the goal of one second was the session's and had no ground:
  what counts is that nothing comes later than today.
  The next run has that as its goal.
- **Rounds:**
  two,
  a third is under way.

### A song on a cloud drive plays on without a cache, 2026-12-24

- **Asked:**
  the version the session had chosen,
  brought onto main,
  and the name of the thread that reads the same song at once.
- **Time:**
  the last run about 35 minutes,
  after a handover.
- **Done:**
  the click sounds after 447 ms and not after 921,
  medians of seven rounds in turns.
  It found that a second reader slipped in while the song was being opened,
  and closed that window with a test seen failing.
- **Report against diff:**
  it marks what it only infers,
  says that the slow runs are not explained,
  and names the Android suite as not run.
- **Found by the session:**
  nothing to send back.
  The session read the whole diff before the merge.
- **Rounds:**
  three,
  two of them by handover.

### Nothing on Android copies the whole library, 2026-12-24

- **Asked:**
  no object for every song from the installed list on,
  and a heap test that goes the app's way.
- **Time:**
  the second run about 32 minutes,
  after a handover.
- **Done:**
  plans of a measuring hold places and not strings,
  54.5 MB before and under 1 after at 100,000 songs;
  views and walks cross into Rust in runs.
  It says itself that the task is not whole and lists what still holds something for every song.
- **Report against diff:**
  the numbers hold.
  It named the runs of the background check as a gain and not what they cost:
  every look ends in a write,
  so one write had become one for every 512 songs.
- **Found by the session:**
  that fault,
  and only after the merge:
  the session had merged with a third of the diff unread.
  It mended the fault itself.
- **Rounds:**
  two,
  and a mend by the session.

### A walk reads several folders at once, the measuring of local drives, 2026-12-24

- **Asked:**
  whether local drives get slower,
  a bench that ended too early,
  and the whole suite.
- **Time:**
  the second run about 32 minutes,
  after a handover.
- **Done:**
  five rounds in turns show no slower rows and no slower keys;
  it found that the bench took the end of a small measuring for the end of the large one.
- **Report against diff:**
  it put "not yet ready to merge" first,
  for one test that failed once on a rented machine and passed 350 times here.
- **Found by the session:**
  nothing to send back.
  A fresh run looks for the cause of the failed test.
- **Rounds:**
  two,
  a third is under way.

### One added song in a million holds nothing up, 2026-12-24

- **Asked:**
  a fault the session had read out of a test that failed.
- **Time:**
  about 80 minutes,
  with a stop by the usage limit between.
- **Done:**
  there was no fault:
  the test had timed the wrong thread.
  It changed the test and not the player,
  and gave the bars a run on a release build in which they count.
- **Report against diff:**
  it contradicted its brief with numbers,
  and says what it did not measure.
- **Found by the session:**
  nothing to send back.
  The session had told the owner of a freeze that did not exist and took it back.
- **Rounds:**
  one.

### A quit that is quick, 2026-12-24

- **Asked:**
  the window gone at once,
  and nothing lost that a person would miss.
- **Time:**
  about two hours in two rounds,
  with a stop by the usage limit between.
- **Done:**
  the window goes after 30 ms on a distant share,
  570 before;
  it found that the toolkit hides a window only once its loop has ended.
- **Report against diff:**
  the first round had built a second place for levels.
  The session took it out,
  because another run had made it needless.
- **Found by the session:**
  once,
  by a decision of the session and not for a fault.
- **Rounds:**
  two.

### The message about the last track only when it is true, 2026-12-24

- **Asked:**
  a message that came at a wrong moment,
  cause unknown.
- **Time:**
  about 50 minutes,
  with a stop by the usage limit between.
- **Done:**
  the message comes when a track stays away and at no other time,
  and one case in which it was missing has it now.
  It took more code out than it put in.
- **Report against diff:**
  it judged three other notices by reading and said that it had not shown them.
  It left one build unchecked and named it;
  the session ran it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Levels are written while the measuring runs, 2026-12-24

- **Asked:**
  one rule for both apps,
  and a second way to write where a file takes no additions.
- **Time:**
  about 70 minutes,
  with a stop by the usage limit between.
- **Done:**
  both faults were shown by a test before the mend.
  It tried the second one with the real rclone and found that the obvious mend would have failed there too.
- **Report against diff:**
  it named a write of its own that broke five other tests on a slow disk,
  and took it out.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The trash of a Flatpak on Fedora, 2026-12-24

- **Asked:**
  mend a finding of its own on the two systems it had tried.
- **Time:**
  about an hour,
  with a stop by the usage limit between.
- **Done:**
  the trash works on Fedora,
  also when the Music folder is a mount or a link.
  Each of five guards was seen to matter.
- **Report against diff:**
  it reports a refusal on Ubuntu that its first run had not tried,
  and says that the player cannot mend it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### What a song costs on Android's own runtime, 2026-12-24

- **Asked:**
  count with heap dumps who holds how much,
  and change nothing.
- **Time:**
  about an hour,
  with a stop by the usage limit between.
- **Done:**
  it showed that two steps which looked like a gain of four fifths on a computer had gained nothing on Android,
  and named the holders the tests could not see.
- **Report against diff:**
  one dump for each state,
  so the spread is unknown,
  and it says so.
- **Found by the session:**
  nothing to send back.
  Its findings went to three runs.
- **Rounds:**
  one.

### Signatures and scan facts are read from the packed list, 2026-12-24

- **Asked:**
  two steps of a plan in one run,
  since both change the same lines.
- **Time:**
  62 minutes,
  ended by itself.
- **Done:**
  516 bytes a song became 100.
  It found four ways in which its own change would have lost facts,
  and each has a test.
- **Report against diff:**
  it told of a mistake with the index of its worktree and how it put it right,
  and which tests it had taken out and why.
- **Found by the session:**
  nothing to send back.
  Reading showed the next step:
  copies of all addresses that live only for a moment.
- **Rounds:**
  one.

### Today's main built as a Flatpak and tried, 2026-12-24

- **Asked:**
  a trial on two systems without touching the code.
- **Time:**
  76 minutes,
  ended by itself.
- **Done:**
  one fault found and followed into the source of the system's own portal,
  with the release that mends it.
  The native program ran beside it on both guests,
  so that a fault of the sandbox and one of the player are told apart.
- **Report against diff:**
  it lists what differed from its instructions,
  a second guest on this computer among them.
- **Found by the session:**
  the fault went back to it as its next task.
- **Rounds:**
  one.

### A song deleted during a rescan stays deleted, 2026-12-24

- **Asked:**
  a third fault of a kind it had met itself in the round before.
- **Time:**
  21 minutes,
  ended by itself.
- **Done:**
  it looked for every way into the same state and found four more than it was given:
  the walk before the build,
  the folder read again,
  each batch of a load and its end.
- **Report against diff:**
  it says that the service itself is not driven by a test,
  only read.
- **Found by the session:**
  nothing to send back.
  The session told two runs beside it where they meet it.
- **Rounds:**
  one.

### What a cloud drive uploads of the levels file, 2026-12-24

- **Asked:**
  count first,
  then a plan with ranked ways and no change of the player.
- **Time:**
  54 minutes,
  ended by itself.
- **Done:**
  49 runs of the real library code against a counted link.
  It corrected two claims of its brief,
  and it found by reading that a killed desktop player loses a whole measuring.
- **Report against diff:**
  it says which totals are computed and not measured,
  and that its upload logs were lost with the rented machine.
- **Found by the session:**
  nothing to send back.
  The session added a simpler way to the plan and chose it.
- **Rounds:**
  one.

### The packed list tried on an emulator, 2026-12-24

- **Asked:**
  a trial of a finished change on the system it was made for,
  without touching the code.
- **Time:**
  74 minutes,
  ended by itself.
- **Done:**
  no crash and the right songs,
  and four numbers that no test on a computer had shown:
  a list made anew at each start,
  twice the memory a song,
  slower frames at a page change,
  and a folder walked twice.
- **Report against diff:**
  its first word is "no":
  it lists what it did not try,
  the library of 100,000 songs before all.
- **Found by the session:**
  the numbers went to two fresh runs.
- **Rounds:**
  one.

### The rescan's heap count is steady, 2026-12-24

- **Asked:**
  four tests of its own that failed only in a whole run.
- **Time:**
  28 minutes,
  ended by itself.
- **Done:**
  it looked for the bytes before it changed the test,
  and found that nobody held them.
  Two faults of the player are mended beside it.
- **Report against diff:**
  it named a third of the same kind that it had not mended.
- **Found by the session:**
  the third went back to it as its next task.
- **Rounds:**
  two,
  with the rescan itself.

### Known levels live in the packed list, 2026-12-24

- **Asked:**
  one step of a plan,
  with two more faults added while it ran.
- **Time:**
  62 minutes,
  ended by itself.
- **Done:**
  71 bytes a song less.
  It mended a fault that its own step would have brought:
  levels forgotten because of times in seconds and in milliseconds.
- **Report against diff:**
  it corrected the brief where the brief assumed that one thread writes,
  and it told which of its own control runs were spoiled.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The media library on Android writes into the packed list, 2026-12-24

- **Asked:**
  two more sources put what they find into the one list.
- **Time:**
  63 minutes,
  ended by itself.
- **Done:**
  512 bytes a song became 372 to 407,
  614 became 483 to 499.
  It ran the whole suite,
  found four tests of another change failing in it,
  and proved with main's sources that they were not its own.
- **Report against diff:**
  it names a fault that waits for the next step and that nobody had seen:
  times in whole seconds against times in milliseconds.
- **Found by the session:**
  the failing tests went back to who wrote them.
- **Rounds:**
  one.

### A new folder is walked before its cache is made, 2026-12-24

- **Asked:**
  the first songs of a new folder on a distant share in about two seconds.
- **Time:**
  89 minutes,
  ended by itself.
- **Done:**
  the walk no longer waits for the player's own files,
  and seven odd cases have a test each.
  It dropped a guard of its own when eight tests showed that it was wrong.
- **Report against diff:**
  it said in its second sentence that the goal is not met every time,
  and that it has no explanation for one slow run.
- **Found by the session:**
  the slow run went to the job that reads the tree.
- **Rounds:**
  one.

### A folder walked again on Android needs no second list, 2026-12-24

- **Asked:**
  one part of a plan's step:
  keep only what differs.
- **Time:**
  37 minutes,
  ended by itself.
- **Done:**
  no extra memory while nothing has changed,
  83 bytes a song before.
  A fault older than its change came to light and is mended:
  some songs were not found by their address after others had gone.
- **Report against diff:**
  it gave the case that got slower,
  and the copies that are still made when a walk ends,
  not counted.
- **Found by the session:**
  one overlap with a run beside it was passed on by the session.
- **Rounds:**
  one.

### The open page on Android is made row by row, 2026-12-24

- **Asked:**
  opening a page costs the same with 100 and with a million songs in it,
  and nobody sees a difference.
- **Time:**
  133 minutes,
  ended by itself.
- **Done:**
  2.1 seconds became 1 millisecond at a million songs in one folder.
  It met another step that landed while it ran and measured again on top of it.
  Two faults beside the task:
  another folder with the same titles was not seen as another page,
  and a half letter in a folder's name ended a build.
- **Report against diff:**
  it lists six places that still grow with the page and are not part of opening it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Scan batches join one packed list, 2026-12-24

- **Asked:**
  one step of a plan that touches how the whole app holds its library.
- **Time:**
  79 minutes,
  ended by itself.
- **Done:**
  the app holds one list,
  and what it hands out is made when asked.
  The count of a heap test is the same in ten runs on one machine.
- **Report against diff:**
  it said in its first sentence which point it did not meet:
  a rescan still builds a second list.
- **Found by the session:**
  that point went to a fresh run.
- **Rounds:**
  one.

### The new packages on the Windows laptop, 2026-12-24

- **Asked:**
  Clippy and the suites of eleven packages,
  with a look at how Windows spells paths.
- **Time:**
  33 minutes,
  ended by itself.
- **Done:**
  one fault in the code,
  shown by a test first:
  a song kept under one case of the drive letter was not found under the other.
  The change that brought it had passed on Linux and on the Mac.
- **Report against diff:**
  it read in the source which tests can reach the real Recycle Bin instead of looking into it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The open folder picker builds only the names in view, 2026-12-24

- **Asked:**
  the open picker costs the same at any number of folders,
  and nobody sees a difference.
- **Time:**
  87 minutes,
  ended by itself.
- **Done:**
  818 milliseconds became 4 at 10,000 folders,
  with 96 pairs of pictures compared pixel by pixel.
- **Report against diff:**
  it named two times it had not measured and one point it met otherwise than asked,
  with the line of the toolkit that decides it.
- **Found by the session:**
  the two times were sent back.
- **Rounds:**
  two.

### The first songs of a distant folder, 2026-12-24

- **Asked:**
  the first songs within about two seconds instead of 38,
  after finding what fills the time.
- **Time:**
  79 minutes,
  ended by itself.
- **Done:**
  38 seconds became 5.
  The guess in its brief was wrong and it said so:
  the walk had the songs all along and the window ignored them.
  Seven guards,
  each removed once and seen missing.
- **Report against diff:**
  it gave the goal it missed in its first sentence,
  and two times on an ordinary drive that got worse in a single run,
  as not shown to be noise.
- **Found by the session:**
  those two times are compared in turns before it is merged;
  what is left went to two fresh runs.
- **Rounds:**
  one so far.

### The packed list is built fast, 2026-12-24

- **Asked:**
  no slower than today at 10,000 songs,
  clearly faster at a million.
- **Time:**
  61 minutes,
  ended by itself.
- **Done:**
  four times faster than before at 10,000 and in path order at a million,
  after splitting the time first.
  It found why the heap counts of the suite swing:
  the collector leaves dead space that the count takes for songs.
- **Report against diff:**
  it said in its first sentence which half of the goal is met only within noise.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The new packages on the Mac, 2026-12-24

- **Asked:**
  Clippy and the suites of ten packages on a machine that belongs to somebody,
  inside own folders only.
- **Time:**
  10 minutes,
  ended by itself.
- **Done:**
  everything green after one mend in a test.
- **Report against diff:**
  it reported a breach of its limits by itself:
  it had listed the person's trash folder to look for what a test left.
  The transcript bears it out:
  one listing,
  nothing changed.
- **Found by the session:**
  the brief had said "only your own folders" and not named the trash,
  which its own tests led it to;
  briefs for such machines name it now.
- **Rounds:**
  one.

### A broad search word in a million songs, 2026-12-24

- **Asked:**
  any query within a tenth of a second,
  the answers unchanged.
- **Time:**
  47 minutes,
  ended by itself.
- **Done:**
  the cause was the ordering of equal titles and not the search;
  about 1.3 seconds became 0.03 to 0.1,
  held by a count of memory requests and a comparison with the old matcher.
- **Report against diff:**
  it named the runs above the goal,
  an idea it dropped because it could not tell its effect from noise,
  and a test of the app that swings without its change.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The folder walk on Android writes into the packed list, 2026-12-24

- **Asked:**
  one step of a plan,
  the app unchanged for a person.
- **Time:**
  31 minutes,
  ended by itself.
- **Done:**
  the walk's answer takes 87 to 91 bytes a song instead of 157.
- **Report against diff:**
  it said in its first lines that the ceiling the plan wanted lowered counts nothing of this step,
  and that a scan holds more until a later step.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The search on Android takes its tracks in batches, 2026-12-24

- **Asked:**
  one step of a plan,
  and no hit may open another song.
- **Time:**
  29 minutes and a second round,
  ended by itself.
- **Done:**
  no list of all paths or addresses any more,
  and six planted faults that its tests find.
- **Report against diff:**
  it said that the time of the new way was not measured.
- **Found by the session:**
  that time and a test for songs with one path were sent back.
- **Rounds:**
  two.

### Pages of a million tracks as arrays of positions, 2026-12-24

- **Asked:**
  one step of a plan,
  the same pages in the same order.
- **Time:**
  33 minutes,
  ended by itself.
- **Done:**
  4 bytes a row instead of an object,
  with pages compared to a second grouping written apart.
  It measured the class of an earlier step for the first time and found it ten times slower than the plan's prototype.
- **Report against diff:**
  it said where it left its brief and why.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### One store for what is known of each track on the desktop, 2026-12-24

- **Asked:**
  two maps with whole paths as keys,
  a fraction of their bytes,
  and no look-up slower.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  75 bytes a track instead of about 200 in each map,
  over one shared part that the older store uses too.
- **Report against diff:**
  it said in its first sentence which point it did not meet:
  a look-up takes 0.15 microseconds longer.
- **Found by the session:**
  nothing to send back;
  the price is accepted.
- **Rounds:**
  one.

### The distant SMB share in the bench on imitated storage, 2026-12-24

- **Asked:**
  one storage that had failed twice without a reason:
  first make it say why,
  then mend the cause.
- **Time:**
  26 minutes,
  ended by itself.
- **Done:**
  two faults,
  both in the bench,
  each with a test seen failing;
  the second showed only after the first was mended.
  A document on the outside tool that sends a signal to its own group.
- **Report against diff:**
  it said that the player's numbers are from a build older than main.
- **Found by the session:**
  its numbers held a fault it did not name:
  the first songs came 36 seconds late.
- **Rounds:**
  one.

### Whether a drive answers as a package of its own, 2026-12-24

- **Asked:**
  one step of a plan,
  checked against the code first.
- **Time:**
  19 minutes,
  ended by itself.
- **Done:**
  the package with 10 tests,
  and one more test in the player for an order no test had held.
  It said what the package is not:
  it waits for nothing.
- **Report against diff:**
  it named its own wrong first run,
  261 failures from two missing settings.
- **Found by the session:**
  nothing to send back.
  Four runs in a row said that their brief spoke of findings it did not hold;
  that sentence is gone from the session's pattern.
- **Rounds:**
  one.

### The folder picker that costs nothing while it is closed, 2026-12-24

- **Asked:**
  two halves:
  the closed picker,
  and opening it at once however many folders there are.
- **Time:**
  52 minutes,
  ended by itself.
- **Done:**
  the first half,
  with counted tests seen failing without each mend.
  The second half is not done;
  it said so in the first line and gave the times that show what is left.
- **Report against diff:**
  it said which of its mends no test covers.
- **Found by the session:**
  the second half went to a fresh run;
  the brief had asked for more than the track list does for a screen reader,
  which was the session's wording.
- **Rounds:**
  one.

### The queue of a million tracks in int arrays, 2026-12-24

- **Asked:**
  one step of a plan,
  the queue's behaviour unchanged.
- **Time:**
  45 minutes,
  about 9 of them waiting for a rented machine,
  ended by itself.
- **Done:**
  4 bytes a number instead of 20,
  with a comparison of the old and the new queue over 1.6 million random operations that is not committed.
- **Report against diff:**
  it said which of its guard tests was not seen failing.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A seek into an unreadable part that stood for eight seconds, 2026-12-24

- **Asked:**
  one fault from a trial on an emulator,
  shown in a test first.
- **Time:**
  29 minutes and a second round of 4,
  ended by themselves.
- **Done:**
  the cause was another than the earlier look at the code had said:
  the seek asked for the same piece about eight times.
  Mended in the shared reading ahead,
  so the desktop has it too,
  with six tests that fail without it.
- **Report against diff:**
  it named by itself what its first rule cost:
  a drive slow to refuse was told three times as late.
- **Found by the session:**
  that cost was sent back;
  the second round counts the drive's own time as well.
- **Rounds:**
  two.

### The folder watcher as a package of its own, 2026-12-24

- **Asked:**
  one step of a plan that was older than the code,
  checked against the code first.
- **Time:**
  31 minutes,
  ended by itself.
- **Done:**
  the package with 27 tests,
  the player on it with nothing left behind.
  It said where the plan no longer fitted and which other programs cannot use the package.
- **Report against diff:**
  it reported two failing release tests as older than its change;
  they read a build that was out of date.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A packed list of tracks for Android, 2026-12-24

- **Asked:**
  one step of a plan:
  a list in a few arrays,
  tested,
  not used by the app yet.
- **Time:**
  29 minutes,
  ended by itself.
- **Done:**
  five small classes with 17 tests,
  88 bytes a track.
  It found three faults in the prototype it was given and showed two of them by planting them back;
  no test covers the third.
- **Report against diff:**
  it said by itself where the limit of 100 bytes does not hold.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The suites on the Mac and on Windows a second time, 2026-12-24

- **Asked:**
  both suites once more on the last state before main,
  by the two runs that knew the way.
- **Time:**
  9 and 15 minutes,
  ended by themselves.
- **Done:**
  both green.
  The one on the Mac mended 38 places in test code.
- **Report against diff:**
  the one on the Mac took back a sentence of its first report:
  Clippy had run there without the file of its rules.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one each.

### What it takes to hold a million tracks on Android, 2026-12-24

- **Asked:**
  to write a plan with a number behind each step,
  and to change nothing in the app.
- **Time:**
  15 minutes,
  ended by itself.
- **Done:**
  the plan in 14 steps with a prototype that was measured,
  92 bytes a track instead of 682,
  and a question for the owner in plain words.
  It found that other devices see no queue at all today.
- **Report against diff:**
  its counts stand in its logs;
  it said that nothing was counted on a phone.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android: a million tracks in the app's heap, 2026-12-24

- **Asked:**
  to hold a million tracks within the heap an app gets,
  or to show with numbers why not.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  the second:
  what one measured track takes was halved,
  and the list alone still needs more than a phone gives.
  It worked out where the app ends today.
- **Report against diff:**
  every claim that was checked held;
  it corrected a count of its own that had been wrong.
- **Found by the session:**
  nothing to send back;
  a plan for the rest is a run of its own.
- **Rounds:**
  one.

### A new list costs the window nothing, 2026-12-24

- **Asked:**
  to take the work that grows with the library
  off the window's thread when a new list arrives.
- **Time:**
  86 minutes,
  ended by itself.
  Half an hour of it went into waiting for rented machines.
- **Done:**
  names and page index travel with the list from the thread that prepares it:
  15 milliseconds on the window's thread instead of 382 for a new queue of a million tracks,
  measured with old and new in turns.
- **Report against diff:**
  every claim that was checked held;
  it named the one cost,
  a later start of the sound at very large libraries.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android: a card pulled while it is measured never ends the app, 2026-12-24

- **Asked:**
  to let the app outlive the signal with which Android asks a process to let go of a card,
  and to say of a failed read that it was a read.
- **Time:**
  56 minutes,
  ended by itself.
- **Done:**
  both,
  with old and new builds in turns on an emulator:
  nine of ten apps ended without the mend when the announcement was held back,
  none with it.
  It said of its first twenty pulls that they do not show the mend.
- **Report against diff:**
  every claim that was checked held;
  it linked the lines of Android's source for each version.
- **Found by the session:**
  nothing to send back;
  the session runs Clippy for real phones,
  which had failed there for a toolchain.
- **Rounds:**
  one.

### Android: a folder is called by its name, 2026-12-24

- **Asked:**
  to name a chosen folder as its provider names it,
  in every place that names one,
  and to read a file's stamp by the names of the columns.
- **Time:**
  39 minutes,
  ended by itself.
- **Done:**
  both;
  one place asks and keeps the answer,
  and until there is one nobody sees an id.
- **Report against diff:**
  every claim that was checked held;
  it listed what it had decided by itself.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The facts of a million tracks in little memory, 2026-12-24

- **Asked:**
  to hold the same facts of a music folder in a fraction of the memory,
  with nothing that asks them slower.
- **Time:**
  27 minutes,
  ended by itself.
- **Done:**
  116 counted bytes a track instead of 536 at a million tracks,
  by a store of its own with a table of four bytes a cell;
  a look with nothing changed takes a sixth of the time.
  One lookup alone became slower by a fifth of a microsecond.
- **Report against diff:**
  every claim that was checked held;
  it named the two things that did not get better.
- **Found by the session:**
  nothing to send back;
  the session read the two places where a mistake would have been silent,
  and both were right.
- **Rounds:**
  one.

### Fifth Android emulator round, messages about folders, 2026-12-24

- **Asked:**
  to try the messages about folders on an emulator after the review's mends,
  and to mend nothing.
- **Time:**
  42 minutes,
  ended by itself.
- **Done:**
  every point,
  with a system image that has root,
  so that the open question about a write-protected card is answered:
  the app sees it.
  It found three faults with providers that leave things out or have ids nobody can read.
- **Report against diff:**
  the lines of its log carry each point;
  it corrected two statements of earlier reports.
- **Found by the session:**
  nothing to send back;
  the session checked the faults against Android's contract and took one and a half of them on.
- **Rounds:**
  one.

### A level that did not fit in the gain table, 2026-12-24

- **Asked:**
  to bring back a level that the bounded table had dropped,
  at a press in the desktop player.
- **Time:**
  39 minutes,
  ended by itself.
- **Done:**
  a test showed that the brief's premise was wrong for the desktop;
  the run then found the case in which the level is lost,
  and mended that.
  It also counted what the player holds for every track.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing in the diff;
  the session found from its report that Android had a small gap of the same kind and mended it.
- **Rounds:**
  one.

### The desktop suite on Windows after the review's mends, 2026-12-24

- **Asked:**
  to run Clippy and the whole suite on the real laptop at the merged state,
  and to mend what fails.
- **Time:**
  41 minutes,
  ended by itself.
- **Done:**
  all green after three mends in test code;
  the command behind "Learn more" is now checked on every system without starting it.
- **Report against diff:**
  every claim that was checked held;
  it said which new tests do not run on Windows.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Fifth Android emulator round, calls and cards, 2026-12-24

- **Asked:**
  to try calls,
  headphones and pulled cards on an emulator after the review's mends,
  and to mend nothing.
- **Time:**
  33 minutes,
  ended by itself.
- **Done:**
  all but the headphones,
  which that emulator cannot pull.
  It found the app ended by Android in two of five pulls during measuring.
- **Report against diff:**
  the lines of its log carry each point;
  it lost its last films and said so.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### One update of the session file, 2026-12-24

- **Asked:**
  one finding of the overall review:
  every writer of the settings file read it,
  changed its part and wrote the whole back,
  so that two of them could undo each other.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  one operation under one lock for every writer,
  the window's saves on a thread of their own,
  and beside it a loss nobody had named:
  a file that could not be read was written over with defaults.
- **Report against diff:**
  every claim that was checked held;
  it listed its failed rented runs one by one.
- **Found by the session:**
  nothing to send back;
  the session checked what is waited for while the lock is held.
- **Rounds:**
  one.

### The desktop suite on the Mac after the review's mends, 2026-12-24

- **Asked:**
  to run Clippy and the whole suite on the real Mac at the merged state,
  and to mend what fails.
- **Time:**
  26 minutes,
  ended by itself.
- **Done:**
  all green with no change to the source.
  The failures of its first tries came from files it had not copied over,
  and it said so.
- **Report against diff:**
  there was no diff;
  the numbers stand in its logs.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The window with a million tracks, and without a mouse, 2026-12-24

- **Asked:**
  four findings of the overall review:
  work on the window's thread that grows with the library,
  the keyboard lost when a message goes,
  and a sentence that named two uses of several.
- **Time:**
  65 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  all four,
  with old and new measured in turns.
  Settings opens in 3 milliseconds instead of 575 at a million tracks,
  and the window holds less than half the memory.
- **Report against diff:**
  every claim that was checked held;
  it corrected the review in one point.
- **Found by the session:**
  nothing in the diff;
  the work it had left at a new list is a run of its own.
- **Rounds:**
  one.

### The locks open without a keystore every time, 2026-12-24

- **Asked:**
  one test that failed now and then,
  to be explained and mended where the fault was.
- **Time:**
  30 minutes,
  ended by itself.
- **Done:**
  the order of events shown with planted delays,
  the test mended,
  and a fault of the player found beside it:
  a quit did not wait for the newest levels.
- **Report against diff:**
  every claim that was checked held;
  it said that the guess in the brief was wrong.
- **Found by the session:**
  nothing to send back;
  the session checked that a quit with a sleeping cache does not wait.
- **Rounds:**
  one.

### The shared engine: the memory limit and facts that survive a failed write, 2026-12-24

- **Asked:**
  six findings of the overall review about what the levels take in memory at a million tracks
  and about facts lost by a write that failed.
- **Time:**
  93 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  five,
  each shown by a failing test and mended,
  and the sixth answered with the reason why it stays.
  The table went from 90 MB to 12 MB at a million tracks.
- **Report against diff:**
  every claim that was checked held;
  it told of a mistake of its own that the desktop suite had caught.
- **Found by the session:**
  nothing in the diff;
  what it had named as a trade-off breaks a decision of the project,
  and a run of its own mends that.
- **Rounds:**
  one.

### Links, states and notices in the desktop window, 2026-12-24

- **Asked:**
  six findings of the overall review about links that open nothing,
  states that are not shown and notices that stay,
  each shown by a failing test and mended.
- **Time:**
  75 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  all six,
  and it looked through the rest of the window's thread for the same kind of wait.
- **Report against diff:**
  every claim that was checked held;
  it said that nothing was compiled for macOS or Windows.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android: a folder gives back its levels and its place, 2026-12-24

- **Asked:**
  four findings of the overall review and one fault of the fourth emulator round,
  each shown by a failing test and mended.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  all five;
  it read the source of Android and showed that one finding's premise was wrong and what the real fault was.
- **Report against diff:**
  every claim that was checked held;
  it said that no emulator run confirms the cause of the last fault.
- **Found by the session:**
  a time limit around another one with the same key,
  after a parallel run had put the inner one there,
  so that a hanging provider would have been asked again and again;
  and a line squeezed together in a merge.
- **Rounds:**
  one;
  the session mended both.

### Android: notices about folders are true and never wait, 2026-12-24

- **Asked:**
  four findings of the overall review and three faults of the fourth emulator round,
  shown by failing tests and mended with the words the app already had.
- **Time:**
  52 minutes,
  ended by itself.
- **Done:**
  all of it;
  one finding it answered with a changed README,
  with the reason.
- **Report against diff:**
  every claim that was checked held;
  it named the one thing only a device can show.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Places, levels and warnings of the right folder, 2026-12-24

- **Asked:**
  ten findings of the overall review about what is saved,
  shown and said when folders change,
  each shown by a failing test and mended.
- **Time:**
  63 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  nine and a part of the tenth;
  the rest needs a store for many folders,
  which the brief had ruled out.
- **Report against diff:**
  every claim that was checked held;
  it named what its own mends cost,
  and a whole suite it had run here by mistake.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The chosen track while the list changes, 2026-12-24

- **Asked:**
  three findings of the overall review:
  a press during a first walk of a million rows,
  a replaced file,
  a row whose file does not open.
- **Time:**
  59 minutes,
  ended by itself.
- **Done:**
  the first two and the third for a pressed row;
  the press went from two seconds to two milliseconds on the same computer.
- **Report against diff:**
  every claim that was checked held;
  it left what a decision of the owner forbids,
  quoted it and changed nothing there.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Measuring and sound when a drive or a device hangs, 2026-12-24

- **Asked:**
  five findings of the overall review,
  each shown by a failing test and mended.
- **Time:**
  55 minutes,
  ended by itself.
- **Done:**
  all five;
  it found that the test's own stand-in had hidden one of them.
- **Report against diff:**
  every claim that was checked held;
  it wrote down what each mend costs.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android: an opening track under calls and pulled cards, 2026-12-24

- **Asked:**
  five findings of the overall review about a track that is still opening,
  each shown by a failing test and mended.
- **Time:**
  53 minutes,
  ended by itself.
- **Done:**
  all five,
  and two more faults of the same kind it met on the way.
- **Report against diff:**
  every claim that was checked held;
  it named which changes no test on the host can reach.
- **Found by the session:**
  music that stops without a word when a read fails for another reason,
  and seven Clippy errors of an earlier run.
- **Rounds:**
  two;
  the second took 21 minutes,
  mended all three points sent back,
  and said that the wait of one and a half seconds is its own choice and no measurement.

### The record of the drive, and a track on a drive that returns, 2026-12-24

- **Asked:**
  four findings of the overall review,
  each shown by a failing test and mended.
- **Time:**
  34 minutes,
  ended by itself.
- **Done:**
  all four;
  it found by itself what one mend would have broken elsewhere.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Fourth Android emulator round, 2026-12-24

- **Asked:**
  five mended faults tried again,
  and three cases the round before could not produce.
- **Time:**
  48 minutes,
  ended by itself.
- **Done:**
  the read-only card and what TalkBack reads out,
  and a mode of the test provider for a full drive;
  not the message for a full drive itself,
  for a reason in the app that it found.
- **Report against diff:**
  the claims that were checked held.
- **Found by the session:**
  nothing to send back;
  it found four new faults,
  one of them foretold by a review.
- **Rounds:**
  one.

### Android: measuring tells the truth and never stands still, 2026-12-24

- **Asked:**
  only a file that was read whole counts as undecodable,
  a file that never opens is passed after a time,
  nothing is measured twice after a card comes back.
- **Time:**
  48 minutes,
  ended by itself.
- **Done:**
  all of it in the code,
  with the steps for an emulator.
- **Report against diff:**
  every claim that was checked held;
  it named what stays open,
  a decoder held by a file that stops in the middle among it.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Android: what plays is always shown and can be stopped, 2026-12-24

- **Asked:**
  another folder opened stops the old track,
  a hanging track shows its sign,
  one way back for button,
  key and notification.
- **Time:**
  43 minutes,
  ended by itself.
- **Done:**
  all five points in the code,
  with the steps for an emulator.
- **Report against diff:**
  every claim that was checked held;
  it listed what no test covers.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The window never waits for the trash, 2026-12-24

- **Asked:**
  moves to the trash and Undo on a thread of their own,
  in their order,
  with the message when it is done.
- **Time:**
  78 minutes.
  It ran past the hour.
- **Done:**
  all of it,
  with twelve tests that play a late trash and one that never answers.
- **Report against diff:**
  every claim that was checked held;
  it named a similar wait in the row's menu and a rented disk it had left behind.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Why the saved track sometimes shows only when the walk ends, 2026-12-24

- **Asked:**
  the order of events behind a rare failure of one test,
  shown by planted delays,
  and mended.
- **Time:**
  31 minutes,
  ended by itself.
- **Done:**
  about twenty delays planted one at a time,
  two rare failures of other tests explained and mended.
- **Report against diff:**
  every claim that was checked held;
  it said plainly that the cause was not found.
- **Found by the session:**
  nothing to send back;
  slower writes,
  tried afterwards by the session,
  did not lead there either.
- **Rounds:**
  one,
  without the cause.

### The desktop suite on Windows after the merges, 2026-12-24

- **Asked:**
  the whole suite and Clippy green on the real laptop,
  each failure explained as the player's or the test's,
  then the Mac run's changes merged in and checked on three systems.
- **Time:**
  58 minutes,
  then 15 for the merge.
- **Done:**
  all of it.
- **Report against diff:**
  every claim that was checked held;
  it named two rare failures it had not looked into.
- **Found by the session:**
  eight conflicts with the Mac run,
  which had worked on the same places at the same time.
- **Rounds:**
  two.

### The desktop suite on the Mac after the merges, 2026-12-24

- **Asked:**
  the whole suite and Clippy green on the real Mac,
  each failure explained as the player's or the test's.
- **Time:**
  53 minutes,
  ended by itself.
- **Done:**
  all of it;
  the changing failures were tests run in one process that need one each,
  and one test ended the whole run with success.
- **Report against diff:**
  every claim that was checked held;
  it left one rare failure open and said so.
- **Found by the session:**
  nothing to send back;
  the rare failure went to another run.
- **Rounds:**
  one.

### In the Flatpak a track goes to the person's own trash, 2026-12-24

- **Asked:**
  through the desktop's portal,
  and by the player itself where the portal refuses,
  with Undo;
  tried in rented Ubuntu 26.04 guests.
- **Time:**
  82 minutes,
  then 40 for the folders the portal refuses.
  The first ran past the hour.
- **Done:**
  all of it,
  a full trash and the way back through the file manager included.
- **Report against diff:**
  every claim that was checked held;
  it named the one guard no test can see.
- **Found by the session:**
  chosen folders,
  which the first round only described.
- **Rounds:**
  two.

### Third Android emulator round, 2026-12-24

- **Asked:**
  three mended faults tried as a person would,
  with pictures,
  films and log lines.
- **Time:**
  48 minutes,
  ended by itself.
- **Done:**
  all but two cases the emulator would not produce,
  which it named with the reason.
- **Report against diff:**
  the claims that were checked in the code held:
  the worst fault it found has its cause exactly where the log pointed.
- **Found by the session:**
  nothing to send back;
  it found five new faults,
  one of them serious.
- **Rounds:**
  one.

### The desktop player as a Flatpak, second round, 2026-12-24

- **Asked:**
  six points from the first round,
  tried in a rented Ubuntu 24.04 with AppArmor from both kinds of install.
- **Time:**
  115 minutes over two rounds.
  It ran past the hour.
- **Done:**
  five of six points seen working,
  the taskbar only on the bus;
  it found that no bus connection worked there at all and why.
- **Report against diff:**
  one did not:
  its first report said a chosen folder is not reopened after a restart,
  and it corrected that itself.
- **Found by the session:**
  nothing by reading;
  while merging,
  a place of the earlier folder that would have been taken for one of the new folder.
- **Rounds:**
  two.

### The run-throughs in a real window pass on the merged state, 2026-12-24

- **Asked:**
  every failing check explained as the check's or the player's fault and mended,
  and new checks for what was merged.
- **Time:**
  30 minutes,
  ended by itself.
- **Done:**
  all of it,
  with the whole run green twice.
- **Report against diff:**
  every claim that was checked held;
  it said which new check it had never seen fail.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### The desktop Permissions page shows notifications, 2026-12-24

- **Asked:**
  one row on macOS and Windows,
  empty on Linux,
  and a click on a notification brings the window to the front.
- **Time:**
  35 minutes,
  ended by itself.
- **Done:**
  all but a real Mac or Windows screen,
  for which it wrote the steps.
- **Report against diff:**
  every claim that was checked held;
  it named ten tests that fail on the Mac without its change too.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A click in a folder that cannot be written sounds at once, 2026-12-24

- **Asked:**
  a pressed row loads its own file while the folder is still walked,
  whatever the private cache and the keyring do.
- **Time:**
  two rounds,
  106 minutes together.
  It ran past the hour.
- **Done:**
  all of it,
  with nine tests seen failing first.
- **Report against diff:**
  every claim that was checked held;
  it said itself that the bench cannot tell the two builds apart.
- **Found by the session:**
  the wait it had only suspected in its first round.
- **Rounds:**
  two.

### Android: a card that is pulled never closes the app, 2026-12-24

- **Asked:**
  the app closes its files when Android announces that a card leaves,
  and all is as it was when the card is back.
- **Time:**
  64 minutes,
  then 18 for five loose ends.
  The first ran past the hour.
- **Done:**
  all of it,
  tried on the emulator before and after.
- **Report against diff:**
  one did not:
  a clash of two adb versions that it had named as the cause of an unguarded server was none,
  and it corrected that itself with a trial.
- **Found by the session:**
  the place that could be lost when the card came back too early,
  and a message nobody had asked for.
- **Rounds:**
  two.

### Android: a track that never opens does not stop the music, 2026-12-24

- **Asked:**
  what plays goes on,
  heard and shown,
  until the new track can really start.
- **Time:**
  65 minutes,
  then 6 for two points.
  The first ran past the hour.
- **Done:**
  all of it,
  with one place that decides which track is shown,
  heard and saved.
- **Report against diff:**
  every claim that was checked held;
  it named a commit of its own that did not compile and why.
- **Found by the session:**
  a circle that would have flashed at every tap,
  and a question to the engine every five milliseconds without an end.
- **Rounds:**
  two.

### Windows notifications in the shared package, 2026-12-24

- **Asked:**
  toasts with buttons and a real progress bar,
  tried in a disposable guest with pictures and silently on Windows 11.
- **Time:**
  61 minutes,
  then 78 for four points and the merge.
  Both ran past the hour.
- **Done:**
  all of it;
  it found that one registry key is enough where the documentation asks for a Start menu entry,
  which took a question off the owner's page.
- **Report against diff:**
  one did not:
  it had said that an .exe shows no picture as the icon,
  and took it back itself.
- **Found by the session:**
  a failed job that ended without a word.
- **Rounds:**
  two.

### The desktop player lets go of a drive being ejected, 2026-12-24

- **Asked:**
  everything open on the drive is closed when the system announces an eject,
  and all goes on when it is called off or the drive is back.
- **Time:**
  79 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  all but a trial on a real Mac,
  for which it wrote the steps;
  tried in a rented guest with UDisks,
  where it found and mended two messages a person would have seen.
- **Report against diff:**
  every claim that was checked held;
  it named the two tests it had not seen failing.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### Why clicks on a slow share took seconds, 2026-12-24

- **Asked:**
  the cause of clicks that sounded after up to 28 seconds,
  in the bench or in the player.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  the cause and the mend;
  it was an old build that the bench had measured,
  and the bench now refuses one.
- **Report against diff:**
  every claim that was checked held;
  it named what it had only inferred,
  and the slow clicks after a restart that it could not bring back.
- **Found by the session:**
  nothing to send back;
  a second round follows its own open point.
- **Rounds:**
  one,
  and one more running.

### The last place comes back, and folder messages that are true, 2026-12-24

- **Asked:**
  on the desktop the place whose write was still on its way,
  on Android what is said of a folder whose access was taken away.
- **Time:**
  46 minutes for the last round of the first,
  30 for the second,
  both ended by themselves.
- **Done:**
  all of it;
  for the first the session had handed over a reproduction,
  after the run had said plainly that it could not reproduce the fault itself.
- **Report against diff:**
  every claim that was checked held;
  its first mend covered one of two causes and it had called that an inference.
- **Found by the session:**
  one search through the whole library at a start,
  which the session shortened by hand.
- **Rounds:**
  three and one.

### The desktop player as a Flatpak, 2026-12-24

- **Asked:**
  a manifest,
  one command that builds a repository folder and a single file,
  and a trial of both in a clean guest.
- **Time:**
  73 minutes,
  ended by itself.
  It ran past the hour.
- **Done:**
  all but three things it names:
  AppArmor,
  copying a name on Wayland and the build through Pants itself.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing in what it built;
  the mends inside the sandbox went back to it as a second round.
- **Rounds:**
  one,
  and one more running.

### The Android app on the emulator a second time, 2026-12-24

- **Asked:**
  the mended faults tried again,
  and folders that hang,
  refuse or are taken away.
- **Time:**
  11 minutes until the emulator died while it started,
  then 54.
- **Done:**
  all but what it names,
  with a picture and a log line for each finding;
  it found that Android ends the app when a card is pulled while a file is open.
- **Report against diff:**
  every claim that was checked held;
  it corrected a count of the run before it.
- **Found by the session:**
  nothing to send back;
  it stopped at the first crash as the skill asks and was sent on.
- **Rounds:**
  two.

### The desktop player recognizes its drive again, 2026-12-24

- **Asked:**
  the folder,
  the drive's identity and a mark in the hidden folder are remembered,
  and the folder is found under another path.
- **Time:**
  71 minutes,
  then 60 for what came back.
  The first ran past the hour.
- **Done:**
  all of it,
  with real mounts in a guest and one question to the volumes in a hundred looks.
- **Report against diff:**
  one did not:
  it had said that a library that cannot be written is measured again after a move,
  and disproved it itself when asked to show it.
- **Found by the session:**
  one rule that the design had wrong,
  twice:
  what counts against a folder at the saved path.
  The second time the session changed it by hand.
- **Rounds:**
  two.

### macOS notifications, and the imitated storages as a package, 2026-12-24

- **Asked:**
  two runs side by side:
  the shared notification package filled for macOS without one question on the owner's screen,
  and the bench's storages moved into a package of their own.
- **Time:**
  31 minutes with 45 in all,
  and 38 minutes,
  all ended by themselves.
- **Done:**
  all of it;
  for macOS it named what only the owner can try.
- **Report against diff:**
  every claim that was checked held;
  the second said plainly that its timings could not show the usual spread.
- **Found by the session:**
  for macOS that a failed job ended without a word,
  and comments thinner than the skill asks.
- **Rounds:**
  two and one.

### Android: Undo waits for a screen reader, 2026-12-24

- **Asked:**
  the message stays while TalkBack is on it,
  and nothing empty is read at the first start.
- **Time:**
  53 minutes,
  ended by itself.
- **Done:**
  all of it,
  with times from the emulator before and after,
  and a third empty stop that the audit had missed.
- **Report against diff:**
  every claim that was checked held;
  it corrected a count of the audit that the session had carried onto the owner's page.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A million tracks: a rescan never holds up a click, 2026-12-24

- **Asked:**
  the longest wait for a click with a million files,
  measured before and after on a rented machine.
- **Time:**
  104 minutes in the first round,
  15 in the second.
  The first ran past the hour.
- **Done:**
  all of it;
  the longest wait went from 356 to 8 milliseconds.
- **Report against diff:**
  every claim that was checked held;
  it said itself what its measurement leaves out.
- **Found by the session:**
  nothing in the code;
  the second round was the merge,
  and it found two gaps the merge had opened.
- **Rounds:**
  two.

### A lost sound output is opened again on the desktop, 2026-12-24

- **Asked:**
  the music goes on by itself when the sound service restarts,
  recorded with tones on a rented machine.
- **Time:**
  79 minutes,
  then 23.
  The first ran past the hour.
- **Done:**
  all of it,
  and a fault nobody had named:
  a sound service without a device was never told to the person.
- **Report against diff:**
  every claim that was checked held;
  for Windows and macOS it said that it had only read the source.
- **Found by the session:**
  four small points,
  among them a question every five seconds while paused.
- **Rounds:**
  two.

### Android: nothing flickers, and a card that is pulled out is gone, 2026-12-24

- **Asked:**
  five faults that a trial on the emulator had found,
  in two runs side by side,
  each filmed or pictured before and after.
- **Time:**
  29 and 32 minutes,
  both ended by themselves.
- **Done:**
  all of it;
  the layouts are measured before they are drawn,
  and the folder is asked before a message blames it.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one each.

### One package that reads which volumes are mounted, 2026-12-24

- **Asked:**
  a crate for three systems and fs-id's way back from an identity to a place,
  tried on both of the owner's machines in its second round.
- **Time:**
  16 minutes,
  then 22 and 14 for what came back,
  all ended by themselves.
- **Done:**
  all of it;
  it found two faults of its own on the real Windows laptop and mended them.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing in the code;
  the second and third round were the trial on real machines and the neighbor's double.
- **Rounds:**
  three.

### Reading ahead, system notifications and the trash as packages, 2026-12-24

- **Asked:**
  three parts of the desktop player taken out into packages of their own,
  in three runs,
  with nothing changed for a person.
- **Time:**
  37,
  44 and 27 minutes for the first rounds,
  the later ones for merges and one false sentence.
- **Done:**
  all of it;
  the notifications were compared before and after in a nested session's recorder.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  the trash run said that a file could not be moved when macOS had moved it without naming the place;
  mended with a test.
  A commit message named an issue it had nothing to do with.
- **Rounds:**
  one,
  two and two.

### The desktop suite on the Mac and on Windows, 2026-12-24

- **Asked:**
  two runs that make the same suite pass on the owner's real machines for the right reasons.
- **Time:**
  72 and 45 minutes.
  The first ran past the hour.
- **Done:**
  all of it,
  with no test switched off to make it pass,
  and the reasons for the few that Windows cannot play.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  the first found by itself that the suite had written a test's value into the owner's own settings,
  said so first,
  and mended the tests;
  the session repaired the settings.
- **Rounds:**
  one each.

### Old lock folders of the private cache go, 2026-12-24

- **Asked:**
  folders that nobody names are removed,
  and one question about a lost lock.
- **Time:**
  41 minutes,
  then 65 for what came back.
- **Done:**
  all of it,
  and a real fault found:
  a sweep of part of a folder had replaced the whole folder's locks.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  code that took over folders of older versions,
  which the owner does not want;
  taken out in the second round.
- **Rounds:**
  two.

### The open folder goes away while the player runs, 2026-12-24

- **Asked:**
  the list,
  the levels and the music stay,
  and everything is back by itself.
- **Time:**
  56 minutes,
  ended by itself.
- **Done:**
  all of it;
  it named the three seconds in which a wrong sentence was still possible.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  a question to the drive every three seconds for as long as the player is open;
  sent back.
- **Rounds:**
  two.

### Variants for a short window, and the Android app on an emulator, 2026-12-24

- **Asked:**
  seven built variants for the owner to choose from,
  and a trial of everything merged on Android that evening.
- **Time:**
  48 and 42 minutes,
  both ended by themselves.
- **Done:**
  all of it;
  the trial found eight faults that no test had seen,
  with pictures and films.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one each.

### A commit beside a moved reference store, 2026-12-24

- **Asked:**
  the Git wrapper refuses a commit it would write into a reference store kept elsewhere,
  and three findings beside it,
  in two rounds.
- **Time:**
  34 minutes for the second round.
- **Done:**
  all of it,
  with the reproduction in a container that has the Git in question.
- **Report against diff:**
  every claim that was checked held,
  and it named two places where its refusal is wider than needed.
- **Found by the session:**
  nothing.
- **Found by the release review:**
  two sentences that claim more than is true.
- **Rounds:**
  two;
  the first had answered the question and the second built it.

### A merge on a new branch is pushed, 2026-12-24

- **Asked:**
  a merge on a branch without an upstream is pushed,
  as the owner had decided six weeks before.
- **Time:**
  49 minutes,
  then 34 for the second round.
- **Done:**
  all of it,
  with each guard taken out once to see its test fail,
  and the added time measured against a branch that has an upstream.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing;
  both gaps of the second round stood in its own first report,
  one as a suggestion and one as a finding.
- **Found by the release review:**
  a push that is missed,
  or made for the wrong commit,
  where a held index stops a merge that is being finished:
  it asked for the field "the branch moved" and meant "the branch names the merge".
  The session had read that line and missed it.
  Four smaller findings beside it.
- **Rounds:**
  two.
  Its test runs left 28 and 27 service processes behind,
  which it stopped by itself.

### A removal that meets a read-only folder, 2026-12-24

- **Asked:**
  a worktree whose folder holds something Git cannot delete is still removed whole,
  and what truly cannot be deleted is named once.
- **Time:**
  57 minutes for the first round,
  58 for the second.
- **Done:**
  all of it,
  with every guard taken out once to see its test fail.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing that was not in the first report's own list of limits.
  One of them could lose work,
  a late finish that deletes what was written after a kill,
  and became the second round.
- **Found by the release review:**
  a removal whose service dies while Git still deletes is told as done although the worktree is registered,
  which the session had read and missed,
  and four smaller faults worth mending.
- **What to watch:**
  it ran a linter's repair over two shared documents and committed them,
  noticed it and put them back;
  it reported that,
  and an update of the shared toolchain it had set off by accident.
- **Rounds:**
  two.

### The daily update fetches the crates it locks, 2026-12-24

- **Asked:**
  every `Cargo.lock` the daily update commits has its crates on this computer afterwards,
  whatever became of the package checks.
- **Time:**
  15 minutes.
- **Done:**
  all of it,
  smaller than what it replaced where the fetch itself stands.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing.
  It passed on three things it had seen and was not asked about,
  and two of them led to work:
  a red documentation test,
  and crates still missing from that night's update.
- **Rounds:**
  one.

### A branch others are built from keeps its worktree, 2026-12-24

- **Asked:**
  bringing a feature branch up to date from its integration branch no longer removes the integration branch's worktree,
  while a feature branch that lands on it is still tidied up.
- **Time:**
  51 minutes.
- **Done:**
  all of it,
  with a rule in two sentences and every case of the brief answered by a test or a reason.
- **Report against diff:**
  every claim that was checked held,
  and it named two cases its rule still gets wrong.
- **Found by the session:**
  nothing.
  It left one merge conflict to the session,
  because it feared that merging `main` with the installed release would set off the defect it was mending.
- **Rounds:**
  one.

### `doctor` lists copies that are still settling, 2026-12-24

- **Asked:**
  `doctor` names each worktree copy that has not come to its end in time,
  with its reason,
  its room and what a person can do.
- **Time:**
  2 hours and 16 minutes over all its rounds.
- **Done:**
  all of it,
  tried on a real pool in a guest.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  two wordings.
  For the second the session had asked for the wrong command,
  and the run showed in a guest that it could not work and what does.
- **What to watch:**
  it twice wrote a file from shell output that a filter had cut,
  noticed it both times before a commit and restored the file.
- **Rounds:**
  three.

### What the release review found in pushing, 2026-12-24

- **Asked:**
  four of the five findings of a release review on pushing after a merge:
  check each,
  mend what holds.
- **Time:**
  31 minutes.
- **Done:**
  all of it.
  All four findings held.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  the new source file had no row in the placement data,
  so a container test was red once the branches were joined.
- **Rounds:**
  one,
  by the writer of the change under review.

### What the release review found in removals, 2026-12-24

- **Asked:**
  the findings of a release review on removals that were cut short.
- **Time:**
  15 minutes for the last part;
  the earlier parts are in the entry on read-only folders.
- **Done:**
  all of it.
  Five findings mended,
  and two answered in `SPEC.md` without code.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  nothing.
- **Rounds:**
  one,
  by the writer of the change under review.

### A blocked removal tries again, 2026-12-24

- **Asked:**
  a removal that something blocks for a moment tries again for some seconds,
  and a refusal names only what really holds the worktree.
- **Time:**
  82 minutes.
- **Done:**
  all of it,
  tried on a real pool in a guest.
- **Report against diff:**
  every claim that was checked held.
  It said that its scan of other accounts needs the updated root program.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### The push of a killed service is taken up at once, 2026-12-24

- **Asked:**
  find out why a push waits two minutes after its service was killed,
  and mend it.
- **Time:**
  50 minutes.
- **Done:**
  all of it:
  120.1 seconds before,
  1.5 to 5.1 seconds after.
- **Report against diff:**
  every claim that was checked held,
  and it named one choice it had made and its cost.
- **Found by the session:**
  two things.
  That choice let a push that hangs keep the commit from the remote without end;
  the session put the two-minute limit back for that case.
  The new folder was missing from the placement data.
- **Rounds:**
  one.

### The index update under the lock, 2026-12-24

- **Asked:**
  find out why a landing holds the index lock for seconds,
  and shorten it.
- **Time:**
  76 minutes.
- **Done:**
  all of it.
  The cause was in the service's own code and not in a Git command,
  and the lock went from 9.6 to 1.0 seconds with slowed file reads.
- **Report against diff:**
  every claim that was checked held,
  and it said who gains nothing:
  the committer itself waits as long as before.
- **Found by the session:**
  the new source file had no row in the placement data.
- **Rounds:**
  one.

### A build folder goes with its worktree, 2026-12-24

- **Asked:**
  `cargo-shadow` removes the build folders of a worktree that is gone at its next pass,
  also the folders Cargo names by itself.
- **Time:**
  94 minutes over both rounds.
- **Done:**
  all of it,
  for folders whose owner was learned while the worktree stood.
- **Report against diff:**
  every claim that was checked held,
  and the limit stood in its first sentences.
- **Found by the session:**
  one rule was too wide:
  a package missing from a standing checkout,
  as after a branch switch,
  lost its folder.
  The second round ties the folder to the checkout.
- **Rounds:**
  two.

### What the release review found in the advice of `doctor`, 2026-12-24

- **Asked:**
  the findings of a release review on the advice about copies that are still settling:
  it must never lead a person to destroy another copy.
- **Time:**
  35 minutes.
- **Done:**
  all of it.
  Four findings mended,
  one stated in `SPEC.md`.
- **Report against diff:**
  every claim that was checked held.
  The guest it could not start had been refused by a real defect of `mvm`,
  and it said plainly that the command was not tried on a pool.
  The session tried the reading half on the real pool.
- **Found by the session:**
  nothing in the change.
  The run named two tests that had failed once,
  and each went to a writer of its own.
- **Rounds:**
  one.

### `mvm` starts its libvirt daemon again when it leaves, 2026-12-24

- **Asked:**
  a create at the moment in which the idle libvirt daemon ends works like any other.
- **Time:**
  25 minutes.
- **Done:**
  all of it,
  on stand-ins as asked.
- **Report against diff:**
  every claim that was checked held.
  It listed five moments in which the daemon can go,
  and showed with tests that three other commands never had the gap.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### What the second review found in removals, 2026-12-24

- **Asked:**
  two findings on a pointer file that a removal writes again,
  a sentence of the README,
  and a control that failed in the gate.
- **Time:**
  44 minutes.
- **Done:**
  all of it.
- **Report against diff:**
  every claim that was checked held.
  It named the one state its mend does not cover:
  a disk that stays full through all tries.
- **Found by the session:**
  nothing.
- **Rounds:**
  one,
  by the writer of the change under review.

### What the review found in the index update, 2026-12-24

- **Asked:**
  three findings on what a landing does under the lock and tells a waiting client,
  and one true sentence for `SPEC.md`.
- **Time:**
  40 minutes.
- **Done:**
  all of it.
- **Report against diff:**
  every claim that was checked held.
  It named two of its own earlier tests that were wrong on a busy computer,
  one of them already on `main`,
  and mended both.
- **Found by the session:**
  nothing in the change.
  It had to end 18 commit services that tests had left running,
  and said so without naming the tests;
  the session found one of them from its own list of processes.
- **Rounds:**
  one,
  by the writer of the change under review.

### A worktree add that copied files without a word, 2026-12-24

- **Asked:**
  one test had failed once,
  because a line about copied files was missing:
  find the cause,
  make it happen on purpose,
  and mend it where it lies.
- **Time:**
  37 minutes.
- **Done:**
  all of it.
  The files had arrived with a snapshot,
  and only the line was missing.
  It forces the case by the time of one file.
- **Report against diff:**
  every claim that was checked held.
  It said that the failure of that day took this way is an inference.
- **Found by the session:**
  nothing.
  It left open what the ZFS route says;
  the session looked,
  and that route has its own line.
- **Rounds:**
  one.

### What the second review found in the named holders, 2026-12-24

- **Asked:**
  one finding:
  a process that root saw using a worktree was counted as nobody,
  and the report said that nobody held it.
- **Time:**
  63 minutes.
- **Done:**
  all of it,
  with seven scenes on a real pool in a guest.
- **Report against diff:**
  every claim that was checked held.
  It corrected one step of the review from the code,
  and said which of its checks was never seen red.
- **Found by the session:**
  nothing.
- **Rounds:**
  one,
  by the writer of the change under review.

### What the second review found in pushing, 2026-12-24

- **Asked:**
  a merge that a later command finishes is pushed also when that command is killed,
  two messages say what is true,
  and one sentence of the README.
- **Time:**
  66 minutes.
- **Done:**
  all of it,
  with a table of every place where a merge record goes and why each holds.
- **Report against diff:**
  every claim that was checked held.
- **Found by the session:**
  one thing about the session itself:
  it joined the branch before the report was in,
  and the last commit,
  one line of a test,
  came after that.
  The run also stopped 19 services that its tests had left.
- **Rounds:**
  one,
  by the writer of the change under review.

### No commit service outlives its test, 2026-12-24

- **Asked:**
  find which tests leave a commit service running,
  mend the cause,
  and add a control that notices it.
- **Time:**
  49 minutes.
- **Done:**
  all of it.
  Thirteen services stayed after a run before,
  and none after.
- **Report against diff:**
  every claim that was checked held.
  It said which of the thirteen it had not traced to a step,
  and what a killed test still leaves.
- **Found by the session:**
  nothing.
  Two failures it named and left alone were known or are mended on `main` already.
- **Rounds:**
  one.

### Container images without a name go after a day, 2026-12-24

- **Asked:**
  `cargo-shadow lean run` removes unnamed images and working containers of ended builds after the day of the build folders,
  and says why it keeps the rest.
- **Time:**
  75 minutes.
- **Done:**
  all of it.
  A dry run on the real listing would remove 536 images and 51 working containers.
- **Report against diff:**
  every claim that was checked held.
  It asked for one decision by name:
  no image goes while a build runs,
  named ones included.
- **Found by the session:**
  nothing.
  Its first dry run had found a defect of its own,
  a process that ended while it was read,
  and it mended that before the report.
- **Rounds:**
  one.

### The Git of a fixture starts no maintenance, 2026-12-24

- **Asked:**
  no fixture command fails because a descendant of it still holds its output:
  confirm the guessed cause,
  and mend it in one shared place.
- **Time:**
  103 minutes.
- **Done:**
  all of it,
  in three packages,
  with more lines removed than added.
  A trace shows the parent ending before the child closes its output.
- **Report against diff:**
  every claim that was checked held.
  It listed the fixtures it does not cover,
  and undid a part that broke comparisons with captured runs.
- **Found by the session:**
  why four tests over ssh cannot run on this computer:
  the run suspected AppArmor and found no line of it,
  because it looked in the journal and not in the audit log.
- **Rounds:**
  one.

### The planted controls test that failed once, 2026-12-24

- **Asked:**
  find why `planted_controls_command_binary_matches_offline_cases` failed once on a rented machine,
  and mend it.
- **Time:**
  20 minutes.
- **Done:**
  a way that gives the same failure line for line is mended,
  and a failed case now shows what the command said.
  What happened on the rented machine was not proven by it.
  The session then found it in the logs of four gates:
  the test is green where it ran before the base image was built and red where it ran after,
  because the program that builds the image runs as root and makes the shared folder first.
- **Report against diff:**
  the code does what the report says,
  and the report opens with what is not proven.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### The checks of the rented gate run beside its containers, 2026-12-24

- **Asked:**
  run the package checks of the rented gate beside its containers,
  and explain the quiet minutes at its start and its end.
- **Time:**
  73 minutes.
- **Done:**
  the checks run on a second machine,
  with one verdict for both and an end for both,
  shown on stand-ins only.
  The quiet minutes are explained from the code and not measured.
- **Report against diff:**
  the code does what the report says.
  It named one red test it could not explain,
  and a line that a release script may now misread because it prints twice.
- **Found by the session:**
  nothing yet;
  the first real run is still to come.
- **Rounds:**
  one.

### The settling command ends a worktree that is gone, 2026-12-24

- **Asked:**
  `settle-worktree-clone-record` finishes when the worktree and its clone are both gone,
  and no sentence sends a person to it where it cannot work.
- **Time:**
  153 minutes.
- **Done:**
  all of it,
  with a run on a real pool in a guest.
  The command as a person types it was not run from end to end,
  and the report says so.
- **Report against diff:**
  the code does what the report says.
  It listed every sentence that names the command and what it did with each.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### A landed worktree is compared with the checkout it landed in, 2026-12-24

- **Asked:**
  the answer whether a landed worktree may go no longer depends on where a command runs (issue 7273).
- **Time:**
  42 minutes for the first round.
- **Done:**
  all of it,
  and a second cause the issue did not name:
  a later merge replaced the recorded landing place with its own branch.
- **Report against diff:**
  every claim that was checked held.
  It named the one place where it followed a requirement that was too strict.
- **Found by the session:**
  the requirement was the fault and not the change:
  a worktree with no ignored files stayed too where no checkout has the branch.
  It went back for that.
- **Rounds:**
  two.

### A refused destroy names who holds the dataset, 2026-12-24

- **Asked:**
  when ZFS refuses to destroy the dataset of a worktree as busy,
  the person reads who holds it and how to end that (issue 7256).
- **Time:**
  54 minutes.
- **Done:**
  all of it,
  with the refusal made on a real pool in a guest and ended by the command the message prints.
  A whole removal was not run in that guest,
  and the report says so.
- **Report against diff:**
  every claim that was checked held.
  It said of its own first red run which failures were wrong expectations and not the defect.
- **Found by the session:**
  nothing that has to change.
  A later try that meets the same refusal still names nobody,
  which the report states.
- **Rounds:**
  one.

### Dead Podman pause processes are ended, 2026-12-24

- **Asked:**
  `cargo-shadow lean run` ends the Podman pause processes shown to be dead and keeps every other one with a reason.
- **Time:**
  86 minutes.
- **Done:**
  all of it,
  with real signals sent only in a container of its own.
  A dry run on this computer would end 95 and keep 24.
- **Report against diff:**
  every claim that was checked held.
  It reported a first measurement that showed nothing and repeated it with other data.
- **Found by the session:**
  nothing.
  The guard on an unread age was added last and not tried without its check,
  which the report says.
- **Rounds:**
  one.

### A typed push that the commit service made first, 2026-12-24

- **Asked:**
  a typed `git push` whose commits the commit service pushed meanwhile ends well and says so (issue 7274).
- **Time:**
  63 minutes.
- **Done:**
  all of it.
  A plain push already ended well before,
  and the forms that did not (setting an upstream,
  forcing,
  tags) each have a test that makes the race on purpose.
- **Report against diff:**
  every claim that was checked held.
  It said that it could not confirm which command had been typed when the fault was seen.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### The stages of the rented gate run beside each other, 2026-12-24

- **Asked:**
  the container stages of the rented gate that do not need each other no longer wait for each other.
- **Time:**
  52 minutes.
- **Done:**
  the process controls run while the images are built and Clippy beside the suite,
  with one verdict and each stage printed in one piece.
  Shown on stand-ins only.
- **Report against diff:**
  the code does what the report says.
  It named its own arithmetic as arithmetic and what the first real run has to be compared with.
- **Found by the session:**
  nothing;
  the first real run is under way.
- **Rounds:**
  one.

### One merge behind a held index.lock keeps one record, 2026-12-24

- **Asked:**
  a merge that is saved because another process holds `index.lock` leaves one record,
  and the command that finishes it later says only what is true.
- **Time:**
  63 minutes.
- **Done:**
  all of it,
  and a defect nobody had seen:
  two commands that finished the same saved merge at the same moment could both report it,
  or one could call it unfinished.
- **Report against diff:**
  every claim that was checked held.
  It passed on six remarks of the advisor about the session's own work,
  and two of them were right.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### The wrapper sources stay formatted, 2026-12-24

- **Asked:**
  three files over the length limit are split,
  and a check that runs by itself keeps the layout of all sources.
- **Time:**
  21 minutes,
  and two for the second round.
- **Done:**
  all of it.
  It found that the check there was ran with whatever toolchain `PATH` gave,
  and took the locked one instead.
- **Report against diff:**
  every claim about the diff held.
  One claim about CI was wrong,
  and it said so itself in the second round:
  it had read one list of files and not the shared one beside it.
- **Found by the session:**
  nothing in the code.
  The session passed the wrong claim about CI back as work,
  and the writer proved with the catalogue's own function that there was nothing to do.
- **Rounds:**
  two.

### Git's dry run that ends without a word, 2026-12-24

- **Asked:**
  the troubleshooting page on a defect of Git,
  with a recreation,
  the place in the source,
  a tested patch and the decision on filing.
- **Time:**
  35 minutes.
- **Done:**
  all of it,
  and more than was known:
  real pushes with nothing to send end the same way,
  and which of Git's two writes meets the closed pipe.
  It found two ways that fail in 100 of 100 tries.
- **Report against diff:**
  every claim that was checked held.
  It marked what it inferred,
  what it had not measured,
  and that the comment in the wrapper named the wrong write.
- **Found by the session:**
  nothing wrong in the page.
  It had no way to read the log of AppArmor,
  so the session looked there,
  confirmed its guess and widened the rules.
- **What to watch:**
  it passed a path with the shortened home on to a command,
  which made a folder named `~` in the main checkout.
  It said so itself and left the removal to the session.
- **Rounds:**
  one.

### A large ordinary file starts no git-lfs, 2026-12-24

- **Asked:**
  a push that changes a large file which is no pointer finds that out by itself,
  with no pointer ever missed.
- **Time:**
  70 minutes.
- **Done:**
  all of it.
  The four pushes measured with it took 4.6 to 5.6 seconds,
  and 15.6 to 32.3 without it.
  It compared the answer with the real `git-lfs` over every length a pointer can have and every form Git keeps a file in.
- **Report against diff:**
  every claim that was checked held.
  It named what the repair would not have helped in this clone,
  two gaps it had only read about,
  and which guard it had never seen fail.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### The gate machine gets its program ready built, 2026-12-24

- **Asked:**
  the rented gate builds the program that runs its stages here,
  while the machine is made,
  and copies it over.
- **Time:**
  53 minutes.
- **Done:**
  all of it,
  on stand-ins and in containers.
  It found that a plain build here would have carried the paths of this computer into the program,
  which the check it was asked for would not have shown.
- **Report against diff:**
  every claim that was checked held.
  It said that its tests came after the code,
  and listed what only a real gate can show.
- **Found by the session:**
  nothing in the code.
  The next gate shows the times.
- **Rounds:**
  one.

### The journal names the steps of a push, 2026-12-24

- **Asked:**
  the service's line about a push says how long each step took and why `git-lfs` ran,
  for every way a push can go.
- **Time:**
  60 minutes,
  and 23 for the second round.
- **Done:**
  all of it after the second round.
  One clock follows a push through the code without a parameter,
  starts nothing and opens nothing.
  It also gave a push whose handler had stopped its real time,
  where the line had said zero.
- **Report against diff:**
  every claim that was checked held.
  It named the case it had left out (a retry that fails again),
  the docs it was not allowed to touch,
  and the words that have no test.
- **Found by the session:**
  nothing wrong in the code.
  The case left out was in the brief's list and came in the second round.
- **Rounds:**
  two.

### The dev tools image and what the gate installs, 2026-12-24

- **Asked:**
  a machine made from the dev tools image needs no install and no download of a tool the image could bring,
  when the rented gate prepares it.
- **Time:**
  31 minutes.
- **Done:**
  it showed that this was true already but for Rust,
  which was one day behind the lock,
  and said so instead of finding work.
  A bake now reads the versions `main` names.
- **Report against diff:**
  every claim that was checked held.
  It said that its change will not end the lag that was seen,
  and that the log it was given cannot be split into steps,
  because its lines arrive in batches.
- **Found by the session:**
  the premise of the brief was wrong,
  and it was the session that had read the log so.
- **Rounds:**
  one.

### A landed worktree compared where its work went on to, 2026-12-24

- **Asked:**
  a landed worktree finds the checkout its work is in now,
  also when the branch it landed on has gone on into another one.
- **Time:**
  34 minutes.
- **Done:**
  all of it,
  as a rule with one answer that asks Git only where the first place has no checkout.
  It saw by itself that two worktrees landed at one commit could each be compared with the other and both be removed,
  and closed that with a test.
- **Report against diff:**
  every claim that was checked held.
  It named eight red tests that need a ZFS guest,
  and a case it left alone (the branch landed on is deleted).
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### Listing machines at Google, 2026-12-24

- **Asked:**
  `mvm --backend gcloud list`,
  and the same question inside a create,
  take as long as Google's answer and no longer.
- **Time:**
  66 minutes,
  and 20 for the second round.
- **Done:**
  a listing went from 26 to 36 seconds to 3 to 5.
  The second round keeps the machine types for a day,
  which takes 24 to 32 seconds from a create.
  It found that a zone that did not answer had looked like an empty list,
  and put that right.
- **Report against diff:**
  every claim that was checked held.
  It said first of all which half of the goal it had not met,
  and weighed the ways to meet it with measured times.
  It also corrected a premise of the second brief:
  a refused unknown type ended the create.
- **Found by the session:**
  nothing wrong in the code.
  The first round let one silent zone stop creates everywhere;
  it had named that itself as something to weigh.
- **Rounds:**
  two.

### A push that waits for a running one, 2026-12-24

- **Asked:**
  what a command says about a queued push is true while the commit service is at work on another one.
- **Time:**
  92 minutes,
  more than the hour a task may take.
- **Done:**
  all of it,
  from records that were there already.
  It found and mended a fault of its own on the way:
  the line had said that a commit was not made when only no service could start.
- **Report against diff:**
  every claim that was checked held.
  It said of one of its own proofs that the first try had proved nothing,
  and tightened it.
  It gave the cost in opens and stats for each state.
- **Found by the session:**
  nothing in the code.
  The brief asked for five things at once,
  which is why it took so long.
- **Rounds:**
  one.

### The other Rust packages stay formatted, 2026-12-24

- **Asked:**
  five Rust packages beside the wrapper are laid out by the locked toolchain,
  and a check that runs by itself keeps them so.
- **Time:**
  49 minutes,
and 27 for the second round,
which did the same for the container tests.
- **Done:**
  all but one copy of a script,
  which stood in a file it was not allowed to edit;
  it named the three lines to change there.
  It showed for each file that the commit holds exactly what the formatter writes,
  and it mended the fuzz package,
  which had not compiled on `main`.
- **Report against diff:**
  every claim that was checked held.
  It named a hole in the check it had just built:
  the formatter leaves a whole block of imports alone when one path in it is too long.
- **Found by the session:**
  nothing in the code.
  The session had landed the change that broke the fuzz package,
  because its own check before a landing did not build it.
- **Rounds:**
  two.
  In the second one a test failed before any change of its own.
  It said so,
  and called its explanation a guess;
  the session measured it,
  and the guess was right.

### The gate machine prepares while it fetches, 2026-12-24

- **Asked:**
  the rented gate machine fetches its commit while its tools are set up,
  and every step says how long it took.
- **Time:**
  136 minutes,
  more than twice the hour a task may take.
- **Done:**
  all that can be done without a rented machine.
  The scripts ran for real in a container up to the build of the gate program;
  the gate itself and the checks script did not run there.
- **Report against diff:**
  every claim that was checked held.
  It said that nothing is measured on a real gate yet,
  and which guards it had not tried again after it made their tests stricter.
  It left Clippy warnings open without knowing whether they were old;
  they were,
  and `main` had them mended already.
- **Found by the session:**
  nothing in the code.
  The brief joined two deliverables,
  the order of the steps and the report of their times,
  which is why it took so long.
- **Rounds:**
  one.

### The state of gone worktrees, 2026-12-24

- **Asked:**
  the commit service removes the state folders of worktrees that are gone,
  and nothing that is still owed.
- **Time:**
  91 minutes,
  and 49 for the second round.
- **Done:**
  the first round let 14,276 of 19,311 folders go on a copy and kept about 3,800 for good,
  with a log line for each.
  The second one lets 18,056 of 19,323 go and writes one line.
- **Report against diff:**
  every claim that was checked held.
  It named the 3,800 folders itself,
  as something to decide before the merge.
  It said of one test that its first version passed without the guard,
  and mended it.
  In the second round it tried all 23 guards again on the code as it stands.
- **Found by the session:**
  the first round asked one question too many:
  whether a repository is proven gone,
  of folders that owe nothing.
- **Rounds:**
  two.

### Sizes from the kept machine types, 2026-12-24

- **Asked:**
  every question about the machine types of Google is answered from the answer kept for a day.
- **Time:**
  43 minutes.
- **Done:**
  all of it.
  `mvm sizes` went from 27 to 31 seconds to 3 to 4.
  It also gave `run-commit` the handling of an unknown type that a create has.
- **Report against diff:**
  every claim that was checked held.
  It said that its first round of removed guards was spoiled and which ones it repeated,
  and that nobody has seen what Google prints for an unknown type.
- **Found by the session:**
  nothing.
- **Rounds:**
  one.

### What a failed image build of the gate printed, 2026-12-24

- **Asked:**
  when an image build of a gate fails,
  its log says why.
- **Time:**
  49 minutes.
- **Done:**
  the two paths on a rented machine that lost the output,
  after it had shown for five paths what is lost.
  It left the three local ones alone,
  where nothing is.
- **Report against diff:**
  every claim that was checked held.
  It named a commit it had made by mistake on the branch of the session,
  which the session had not seen.
- **Found by the session:**
  it had worked in the worktree of the session,
  where the harness had started it,
  and not in the one its brief named.
  Briefs open with the folder since.
- **Rounds:**
  one.

### A restarted worktree add that compares nothing it need not, 2026-12-24

- **Asked:**
  an add that starts again throws its first clone away in seconds,
  and never one somebody wrote into.
- **Time:**
  197 minutes,
  more than three times the hour a task may take.
  A second subject came to it on the way:
  the hourly snapshot that had ended an add.
- **Done:**
  the cause is shown on the real pool and in a guest:
  ZFS frees files that were removed while open when it mounts the clone,
  and counts that as written.
  The change times of all entries answer the question in 13 to 60 seconds,
  where the comparison and its watch took 350.
  A snapshot of a throwaway clone goes with it.
- **Report against diff:**
  every claim that was checked held.
  It said that this is tens of seconds and not seconds,
  that the whole is an estimate,
  and that it could not force a restart on the real pool.
  It named the file it was not allowed to edit and the eleven lines that belonged there.
- **Found by the session:**
  nothing in the code.
  It reported a guest test as red on the base as well and left it;
  the test looked for words `doctor` no longer says.
- **Rounds:**
  one.

### An empty scratch folder is said as that (issue 7247), 2026-12-24

- **Asked:**
  One sentence that contradicts itself,
  read whole wherever its words are used,
  with a test for none,
  one and several entries.
- **Time:**
  10 minutes,
  116 tool calls.
- **Done:**
  Three commits:
  the red tests,
  the wording with README and recording scenario,
  and one more sentence.
- **Report against diff:**
  They agree.
  It named the two sentences it changed beyond the issue and why,
  and that the whole suite ran once,
  before its last commit,
  and was red in a test it had not touched.
- **Found by the session:**
  Nothing to change.
  The third sentence is a find of its own:
  a probe had shown that "nothing was removed" can be false when an entry stays.
- **What to watch:**
  It left the red test alone and named its cause,
  a stand-in that sleeps a fixed 400 ms.
  The brief had not said what to do with a red test of another part.
- **Rounds:**
  None.

### A first Pi run without a runs folder (issue 7243), 2026-12-24

- **Asked:**
  One crash in a launcher,
  and every other command of the package that reads the same folder.
- **Time:**
  21 minutes,
  364 tool calls.
- **Done:**
  Two commits:
  the red tests,
  then the fix in eighteen files through two small helpers.
- **Report against diff:**
  They agree.
  It lists for every reader what a missing folder means there,
  also the one it left alone with the reason its test gives.
- **Found by the session:**
  Nothing to change.
  One reader that waits for rounds now waits on a mistyped folder where it crashed before;
  that follows from the request.
- **What to watch:**
  The real command was run as far as it goes without a model call,
  and the report says where it stopped.
  Two commands that write into the folder were named as untried and not looked at.
- **Rounds:**
  None.

### Stopped containers go after seven days, stopped before its end, 2026-12-24

- **Asked:**
  A rule for `cargo-shadow` that the owner moved to another tool while it was written.
- **Time:**
  32 minutes,
  396 tool calls.
- **Done:**
  Five commits with the rule,
  its tests and its text,
  1,838 tests green.
- **Report against diff:**
  They agree.
  It says which part stands by itself and what it needs of the program around it.
- **Found by the session:**
  Not read line by line,
  because the code moves into the new package and is read there.
- **What to watch:**
  It ended within a minute of the message,
  with a clean tree,
  and gave four facts the next writer needs.
- **Rounds:**
  None.

### The fetch that cargo-shadow advises works (issue 7213), 2026-12-24

- **Asked:**
  A command that is refused by the tool that advises it,
  without opening a way around the dependency policy.
- **Time:**
  40 minutes,
  321 tool calls.
- **Done:**
  Four commits,
  with nine cases against the real Cargo and a registry on the loopback address.
- **Report against diff:**
  They agree.
  It says that the whole suite ran before the last commits,
  and which shell could not run four of the later tests.
- **Found by the session:**
  Nothing to change.
  One question of the session,
  whether a skipped step drops the note about an unchecked lockfile,
  was answered by the source:
  the one skip that gets there has no lockfile.
- **What to watch:**
  It saw that the plain fix would have let a build take an unchecked release,
  and built the guard for it unasked,
  naming it as that.
  Its page is a hundred lines shorter than before.
- **Rounds:**
  None.

### Everything for the report to Git except its text, 2026-12-24

- **Asked:**
  Facts,
  a recreation,
  the patch tried on three versions and a guide for sending,
  with no sentence that could be taken for the report.
- **Time:**
  52 minutes,
  374 tool calls.
- **Done:**
  Four commits,
  three pages and a script that runs as written.
- **Report against diff:**
  They agree.
  It says which suite did not end clean and which of its reds stood before,
  and that the commit service had pushed the branch although the brief said "nothing on a host".
- **Found by the session:**
  The guide stood in the wrong folder,
  because the brief had named one scope;
  it was moved.
  The AppArmor denial was a guess from the message and was confirmed,
  mended and tried to the end by the session.
- **What to watch:**
  It found rules in an unmerged branch of Git that change the advice:
  the report goes alone first.
  It did not say so itself and left it as a note to tell the owner.
- **Rounds:**
  None.

### No debug information of used packages in two test packages, 2026-12-24

- **Asked:**
  Two lines in two manifests,
  with sizes and times before and after in turns.
- **Time:**
  52 minutes,
  204 tool calls.
- **Done:**
  Two commits,
  both suites green.
- **Report against diff:**
  They agree.
  The first line of the report says that the promised faster build did not show.
- **Found by the session:**
  Nothing to change.
  The builds of all tests are several times larger than the build the owner had been told about.
- **What to watch:**
  It wrote the page around what holds now and put the older measurements under one heading.
- **Rounds:**
  None.

### A run ended early leaves no disk at Google (issue 7275), 2026-12-24

- **Asked:**
  Show with a stand-in what each signal leaves at each step,
  then leave nothing,
  and never delete what is not the run's own.
- **Time:**
  74 minutes,
  592 tool calls.
- **Done:**
  Six commits,
  836 lines of tests,
  a table of each guard and the test that fails without it.
- **Report against diff:**
  They agree.
  The report begins with what was not tried,
  and names the one thing only Google can answer.
- **Found by the session:**
  Nothing to change.
  The session interrupted two real runs,
  one of them twice,
  and nothing was left.
- **What to watch:**
  It found more than the issue:
  a saved template was deleted by an interrupt at the wrong moment,
  and a `tee` that ended first stopped the removal.
  It also took a guard out again that made no difference.
  It went on past the hour without a word.
- **Rounds:**
  None.

### The cleaning of Podman leftovers becomes a program of its own (issue 7277), 2026-12-24

- **Asked:**
  Move the Podman part out of `cargo-shadow` into a new program `podman-lean`,
  never copy it,
  and leave `cargo-shadow` without any of it.
- **Time:**
  58 minutes for the last part,
  879 tool calls in all.
- **Done:**
  Ten commits,
  97 files,
  two new packages,
  all 87 tests moved with the code and the guards each named with the test that fails without them.
- **Report against diff:**
  They agree.
  The report lists where the new program behaves differently from the old one,
  which nobody had asked for and which was the most useful part.
- **Found by the session:**
  Nothing to change in the code.
  Its merge made one test of another package red on `main`:
  the new file `bounded_calls.rs` was missing in the list of files that start containers.
  The report had said that this test failed already,
  for seven other files,
  and not that an eighth was its own.
- **What to watch:**
  A test that is red before the work hides what the work adds.
  The writer compared "still fails" and not the list of names.
  A brief for such a case asks for the difference between the two failures.
- **Rounds:**
  None.

### A call to a machine at Google takes as long as its command, 2026-12-24

- **Asked:**
  Find out what a call that does nothing spends 12 to 16 s on,
  and take away what is ours.
- **Time:**
  Two parts,
  68 minutes for the second,
  about 700,000 tokens read by its last answers.
- **Done:**
  Kept SSH connections with tests against a stand-in guest,
  and checks on real machines.
- **Report against diff:**
  They agree.
  It names two earlier full runs that failed and says what it changed for them.
- **Found by the session:**
  One point after the first report:
  the kept connection stood in the control group of the call that opened it,
  so a service that ended would have cut the commands of others.
  The second part put it into a scope of its own,
  with a control that is red without it.
  The session landed it after running one test file alone that had passed its 30 s limit in the full run.
- **What to watch:**
  Its transcript had grown to three times the mark at which a fresh agent is cheaper.
  It raised waits in its own tests for a busy computer,
  which hides nothing here because they wait for an event;
  the tests beside them with a fixed limit stayed as they were and failed in the landing.
- **Rounds:**
  One.

### A test fails when what it needs is absent (two packages), 2026-12-24

- **Asked:**
  Tests that returned early without a manager,
  Podman or a key counted as passed.
  Make them fail,
  and let a run say that it knows of the absence.
- **Time:**
  25 minutes,
  378 tool calls.
- **Done:**
  Four commits,
  a small helper with its own test in each of two packages,
  every case shown in three states:
  missing,
  missing and said,
  present.
- **Report against diff:**
  They agree,
  down to the table of what was seen.
- **Found by the session:**
  Two things beside the task that it had named and rightly left alone:
  the live Hetzner test ended by deleting every server of the account,
  and three tasks could not start,
  because Pants asked `scp` for a version it cannot tell.
  The session repaired both on the same branch.
  The helper stands twice,
  which the rules forbid;
  the brief had not said where it belongs.
- **What to watch:**
  Its list "found and not done" was worth as much as the change.
  Without a place named for shared code it writes it twice.
- **Rounds:**
  None.

### One helper for a test without what it needs, and a skipped test is not a passed one, 2026-12-24

- **Asked:**
  Move a helper that stood twice into the test harness,
  and take skipped tests off the `[PASS]` line,
  after finding out who reads that line.
- **Time:**
  24 minutes,
  301 tool calls.
- **Done:**
  Two commits,
  the red test of the second part shown first,
  seven guards each with the test that fails without it.
- **Report against diff:**
  They agree.
  It names the readers of the line in another package,
  what each will do with the new form,
  and the one sentence there that is no longer true.
- **Found by the session:**
  Nothing to change.
- **What to watch:**
  The question who reads a line,
  asked in the brief,
  gave the most useful paragraph of the report:
  the wrapper's gate counts these lines.
- **Rounds:**
  None.

### podman-lean installs its own hourly timer, 2026-12-24

- **Asked:**
  A command that writes and enables a service and an hourly timer without ever reloading the user manager,
  with the steps `cargo-shadow` already had taken into a package both use,
  and an answer from a real guest on whether a pass ends Podman's pause process.
- **Time:**
  80 minutes,
  516 tool calls:
  over the hour one task is meant to take.
- **Done:**
  Nine commits,
  a new package,
  17 guards each with the test that fails without it,
  the units tried in a rented guest with real Podman.
- **Report against diff:**
  They agree.
  It names what a second install cannot do,
  what was not tried and one existing fault it did not touch.
- **Found by the session:**
  One entry of the container list stood twice,
  because another writer had added the same file on `main` meanwhile;
  the test for it stopped the landing.
- **What to watch:**
  Its first unit file doubled a `$` as the manual says,
  and the run in the guest showed that this breaks the program's path.
  Reading alone would have shipped it.
- **Rounds:**
  None.

### Two cargo-shadow tests hold on a busy computer, 2026-12-24

- **Asked:**
  Repair two tests that failed when the drive was slow,
  without load made for it and without losing what they guard.
- **Time:**
  80 minutes,
  303 tool calls.
- **Done:**
  Three commits in one file;
  two more tests of the same file repaired,
  because the delayed syncs showed that they fail too.
- **Report against diff:**
  They agree.
  It says that none of the four repaired tests ran at Google and why,
  and names one pair of runs it could not explain.
- **Found by the session:**
  Nothing to change.
- **What to watch:**
  It delayed each sync with `strace` in place of making load,
  and broke the program on purpose for every guard.
  On the way it met a fault of `mvm`
  (a folder nobody makes on a fresh machine),
  went round it and reported it.
- **Rounds:**
  None.

### Lock-holder records of a boot that is over go, 2026-12-24

- **Asked:**
  Let 564,000 records of an earlier machine ID go
  without ever removing one that could still explain a lock,
  and find out whether the rule the issue proposed is sound.
- **Time:**
  168 minutes,
  538 tool calls:
  far over the hour one task is meant to take.
- **Done:**
  Twelve commits:
  a sweep by the commit service in slices,
  a file in which a person states that a boot is over,
  the guards each with the test that fails without it.
- **Report against diff:**
  They agree.
  It says first what is not met:
  the old records stay until a person writes one line.
- **Found by the session:**
  Nothing to change.
  The linter script the session kept in its scratch folder had been cleaned away after a day,
  which stopped the landing once.
- **What to watch:**
  It refused the rule of the issue
  ("written before this boot began means ended")
  with three cases in which it is wrong,
  instead of building it.
  The task was too large for one agent:
  the finding and the sweep would have been two.
- **Rounds:**
  None.

### The containers of the early program build get limits, 2026-12-24

- **Asked:**
  First give two containers limits,
  which a check on `main` was red for,
  then test a build ended for memory and compare the time with and without limits.
- **Time:**
  68 and 57 minutes,
  378 tool calls,
  as two tasks one after the other in one agent.
- **Done:**
  Nine commits;
  a third container without limits found and bounded.
- **Report against diff:**
  They agree.
  It says that no build was compared often enough to promise a time.
- **Found by the session:**
  The message for a build that was killed named the memory bound as the only cause.
  A computer short of memory kills in the same way,
  so the session made it name both.
- **What to watch:**
  The brief asked for status 137.
  It made a real build run out of memory and found that the usual status is 101,
  because the kernel kills the compiler and cargo lives on:
  a test of 137 alone would have been green and useless.
  It also raised the processors from 8 to 16 where the brief asked for a report,
  and said so in its first sentence.
- **Rounds:**
  None.

### The texts of 33 issues brought up to date, and three new ones, 2026-12-24

- **Asked:**
  one subagent for one issue of the October duplicate-code review:
  write its text again so that every statement is true of the checkout today,
  and change nothing else.
  Then the text of a new issue for each group of copies no issue covered.
- **Time:**
  8 to 28 minutes for the 26 runs whose time was still at hand,
  all ended by themselves,
  16 at once.
- **Done:**
  every text arrived and named what was met,
  what was open and what it could not settle.
- **Report against result:**
  for every text the session ran the counts again,
  looked up the commits and paths,
  and read the code behind the claims that decide something.
  It did not repeat every sentence.
  Two texts held a false claim:
  one took a private function for the shared one of the same name,
  and one said no copy of a helper was left where three stood.
- **Found by the session:**
  one new text said a lock could be taken over while it is held,
  read from the code;
  the session ran it and it was so.
- **What to watch:**
  some runs counted thousands of tool calls
  (10043 for #618 and 13964 for #667),
  though the brief said never to repeat a command only to wait.
  A text is not finished when its file appears:
  one was still edited after the session had filed it.
- **Rounds:**
  none went back;
  the session made the corrections.

### `tomlSet` reaches an array of tables inside one element, 2026-12-24

- **Asked:**
  repair one defect of `package/toml-edit/core`,
  with a test that fails before it.
- **Time:**
  10 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  tests first and committed red.
  It found that reading was broken in the same way and repaired that too.
- **Report against diff:**
  every claim that was checked held.
  It named six other path shapes that are wrong and left them alone,
  which became issue #7286.
- **Found by the session:**
  nothing to send back.
- **What to watch:**
  its report does not say that the tests read the built package,
  so they fail on `main` until it is built there.
- **Rounds:**
  one.

### An ordinary worktree add sets folders aside in less time, 2026-12-24

- **Asked:**
  Find what the 15 seconds are that an add spends setting folders aside,
  and shorten them,
  on a rented guest and not by a time measured on the owner's computer.
- **Time:**
  219 minutes,
  558 tool calls:
  more than three times the hour one task is meant to take.
- **Done:**
  Six commits:
  the snapshot's folders are listed side by side,
  one depth at a time,
  and what was found is moved afterwards.
  Half the time in the guest,
  cold and warm;
  new values in the timing record split the walk from the moves.
- **Report against diff:**
  They agree.
  Its second sentence says that the 15 seconds here are not explained:
  the old code took 2.2 on the same shape of tree in the guest.
- **Found by the session:**
  Nothing to change.
  Left for later:
  a lookup for each folder that only a Btrfs checkout needs.
- **What to watch:**
  It did not turn a halved time in a guest into a promise for the owner's computer,
  and built the measurement that will show it there.
  The task was too large:
  finding the cause,
  the change and the comparison of the whole suite would have been three.
  On the way it met a fault of `mvm`
  (a kept disk offered to a machine that cannot use it) and reported it.
- **Rounds:**
  None.

### The comma of a tuple type goes outside its parentheses, 2026-12-24

- **Asked:**
  repair the autofix of `stylistic/comma-dangle` in `package/oxlint-plugin/stylistic`,
  and find out which other lists have the same trouble.
- **Time:**
  12 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  tests first and committed red.
  Only tuple types had the defect,
  and it said why each other list cannot have it.
- **Report against diff:**
  the diff and a run of the case that started it bore it out.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A page about `gh` searches under a former owner, 2026-12-24

- **Asked:**
  one troubleshooting page after its skill,
  and a line in `doc/agent/issue-tracker.md`.
- **Time:**
  32 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the cause followed in the source of `gh` and a prototype of a fix.
  It found that the brief's reading of the cause was incomplete and said so on the page.
- **Report against result:**
  the session ran two of its further cases and looked up the three upstream reports;
  they held.
- **What to watch:**
  it named what its skill asks for and it had not done,
  a reproduction on a clean runner,
  and so recommended posting nothing.
- **Rounds:**
  one.

### A new worktree gets only the libraries it can use, 2026-12-24

- **Asked:**
  Filter the pre-copied build folder of a new worktree to what it can use:
  no incremental data and nothing of this repository's own packages.
  The filling itself stays,
  as the owner wants it.
- **Time:**
  157 minutes,
  464 tool calls:
  more than twice the hour,
  the last of them spent waiting for a comparison of the whole suite.
- **Done:**
  Three commits:
  the filter,
  its step back when cargo does not answer,
  the decision's amendment and the page.
  Five guards,
  each with the test that fails without it.
- **Report against diff:**
  They agree.
  It says that no build from a full folder was made,
  so there is no time to compare with,
  and that a stale source folder carries little of use,
  filtered or not.
- **Found by the session:**
  Nothing to change.
  The session read the change while the writer waited,
  and ended the wait:
  the release's gate runs the same comparison.
- **What to watch:**
  Tell a writer in the brief which check belongs to the gate.
  Three writers of this day each spent an hour or more on a whole suite as root on a rented machine,
  where about 260 tests fail that have nothing to do with the change.
- **Rounds:**
  None.

### A landed worktree with an untouched copied file goes, 2026-12-24

- **Asked:**
  Let a landed worktree go when the only ignored file that differs from the main checkout was not changed since the add copied it.
- **Time:**
  85 minutes,
  488 tool calls.
- **Done:**
  Five commits:
  the proof from the pool's snapshot,
  guest controls,
  the documents,
  one check taken out again because no test held it,
  the lint findings.
  Eleven guards,
  each with the tests that fail without it.
  Before writing the proof it measured on real ZFS which changes move which change time,
  and so found that a renamed folder moves only its own.
- **Report against diff:**
  They agree.
  It names two states the proof does not see,
  and says that the ten worktrees kept on this computer were not looked at.
- **Found by the session:**
  Nothing to change.
  The session read the change line by line,
  because it decides what is deleted.
- **Rounds:**
  Its rented machine had no C compiler,
  because the preparing step installs no packages when the image already has kernel headers.
  It installed them by hand and reported it.

### A missing Git object is looked for a second time, 2026-12-24

- **Asked:**
  Find out why a worktree add beside a landing commit calls the tree of HEAD unreadable,
  and repair the cause.
- **Time:**
  148 minutes,
  450 tool calls,
  the last part on a comparison of the whole suite that the session then ended.
- **Done:**
  Three commits.
  It showed first that the commit service writes in the right order,
  with a landing held between its objects and the move of the branch,
  and only then changed the reader.
  Twelve guards,
  each with the tests that fail without it.
- **Report against diff:**
  They agree.
  It says which part of the original event it cannot prove.
- **Found by the session:**
  Nothing to change.
  The session followed each borrow of the shared list through the nested reads and found none held across a second look.
- **Rounds:**
  None.

### A restarted worktree add asks the pool what was written, 2026-12-24

- **Asked:**
  Make the reading of change times quick when a worktree add starts again,
  which took 45 to 48 seconds in the two real cases.
- **Time:**
  260 minutes,
  616 tool calls:
  more than four times the hour.
- **Done:**
  Ten commits.
  It found that the walk already ran on eight threads,
  left it alone,
  and has the pool name the objects written since the snapshot:
  165 to 379 ms against 880 ms for the walk of 100,000 files in a quiet guest.
  The walk stays as the way back when the pool refuses.
  Its six guards each have the tests that fail without them.
- **Report against diff:**
  They agree.
  The report begins with what the change does not do:
  without a ZFS permission that only the owner can give,
  nothing gets faster here.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  Its one call of the `advisor` tool reviewed the coordinating session and not its own work.
  It said so,
  and passed on the one point that needed a look.

### The Pi driver tests pass on a GitHub machine, 2026-12-24

- **Asked:**
  Make the nine test files of the Pi driver that were red on GitHub pass there,
  without loosening what they show on this computer.
- **Time:**
  104 minutes,
  471 tool calls.
- **Done:**
  Seven commits.
  Tests that read this computer's own checkout,
  zone and commit service make their own now,
  or name what they need.
  It ran them on GitHub and in a container of an older system,
  and so found a fourth cause behind the first:
  a test expected this computer's release of systemd by number.
  Ten guards broken on purpose,
  each with the case that fails.
- **Report against diff:**
  They agree.
  It lists what it could not see in the container,
  and one older test that does not show what its name says.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  Its one call of the `advisor` tool was shown the coordinating session's conversation,
  like two other writers' of this evening:
  a writer gets no second opinion on its own work that way.

### Channels and a critical urgency in the notification crate, 2026-12-24

- **Asked:**
  `package/desktop-notification/core-rust` can name a channel and send the critical urgency on Linux,
  tests first.
- **Time:**
  25 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  with the failing tests committed first.
  It put the channel on the notice and not on the app,
  and gave the reason.
- **Report against diff:**
  the diff bore it out.
  It said which systems were only type-checked and which not even compiled.
- **Found by the session:**
  nothing to send back.
- **Rounds:**
  one.

### A limit for `notify-send` in the hardware watcher, 2026-12-24

- **Asked:**
  end a `notify-send` that never answers,
  tests first.
- **Time:**
  14 minutes,
  ended by itself.
- **Done:**
  the limit and its tests,
  not merged,
  because the owner deprecated `notify-send` meanwhile.
- **Found by the writer:**
  the brief's premise was wrong.
  Nothing calls the sending code,
  so the watcher could not hang there and has never shown a finding.
  It proved that with a run instead of only building what was asked.
- **Rounds:**
  one.

### The mvm tests hold on a busy computer, 2026-12-24

- **Asked:**
  Find every test of mvm whose outcome the speed of the computer can decide,
  and make it wait for its event instead.
- **Time:**
  Four hours and three minutes,
  2,137 tool calls:
  four times the hour a task should take.
- **Done:**
  Four commits over 111 files.
  One switch slows every stand-in program,
  and a run of all 164 test files with it found the cases that time decides.
  Limits stand in one file,
  answers wait to be released by the case,
  and a deadline that has to run out is tried again with twice the time.
  On the way it found two tests that had started a real background job on this computer in every run,
  and a program limit of five seconds that ignored its own setting.
  Fourteen breaks on purpose,
  each with the test that fails.
- **Report against diff:**
  They agree.
  It names a first full run that ended red and whose output it had cut off,
  so nobody knows which test that was.
- **Found by the session:**
  Read by the session,
  the shared parts and the largest test files.
  One line mended after the merge:
  a test written on `main` meanwhile used a constant this change removes,
  and the type check named it.
- **Rounds:**
  "Every test of the package" was too large a task for one agent;
  the slow run that finds them and the mending of each file would have been two.

### A command removes a dead index lock as a commit does, 2026-12-24

- **Asked:**
  Let a merge,
  an add and a pull remove a dead empty `index.lock` at once,
  by the proof a commit already uses.
- **Time:**
  Three rounds,
  the last of 47 minutes.
- **Done:**
  Four commits.
  The proof is moved to where both the service and the commands may use it,
  not copied.
  Asked for a condition on the process namespace,
  it built it and named what that condition still leaves open:
  a command in a user namespace of its own cannot read the open files of a Git outside.
  The second condition was added for that.
  Each condition is shown red without it.
- **Report against diff:**
  They agree.
  It says which wider set of tests it did not run again after the last round.
- **Found by the session:**
  Two conditions were added by the session,
  the second one from the writer's own remark.
- **Rounds:**
  It found a test that waits three seconds by the clock and fails under load,
  and showed the cause by setting the wait to nothing.

### The sweep of lock records looks at every worktree, 2026-12-24

- **Asked:**
  Before a record of a lock's holder is removed,
  look for a standing lock in the common Git directory and in each linked worktree,
  however full the common one is.
- **Time:**
  37 minutes,
  152 tool calls.
- **Done:**
  Two commits.
  Each Git directory counts for itself,
  and a directory that cannot be seen whole keeps every record.
  The number of folders read for a hundred worktrees is counted in a test:
  204.
  The limit has its measured reason beside it.
- **Report against diff:**
  They agree.
  It names one skipped folder as its own choice,
  and one guard it did not break on purpose.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  It found the same weakness in the pass a command makes itself,
  in a file it was not to touch,
  and said so instead of reaching for it.

### A pack that arrives within one clock tick is seen, 2026-12-24

- **Asked:**
  Find an object whose pack arrived in the same clock tick as the last recorded change,
  and do not let one unreadable pack index end the whole listing.
- **Time:**
  38 minutes,
  110 tool calls.
- **Done:**
  One commit.
  A folder time younger than a tenth of a second is not trusted,
  as Git treats its own index.
  An index is passed over exactly where Git refuses it,
  read from Git's source and quoted;
  one that only Git can read still hands the store to Git.
  An older test expected the opposite for a junk index,
  and it says so.
- **Report against diff:**
  They agree,
  with a table of each guard,
  the tests that fail without it and the log.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  Small tasks with one result took half an hour each and needed no second round.

### The TypeScript package for notifications, 2026-12-24

- **Asked:**
  TypeScript programs post through the Rust notification crate,
  shown by a test on a private bus.
- **Time:**
  61 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  in two packages after the shape of `package/fs-id`,
  with each difference explained in the README.
  It also fixed the crate,
  which called a missing bus an unknown failure.
- **Report against diff:**
  the diff bore it out,
  and the package built and passed its tests from `main`.
- **What to watch:**
  it read 585,000 tokens,
  far past the mark at which a fresh agent is cheaper.
  The library and the package could have been two tasks.
- **Rounds:**
  one.

### Notification channels tried on a real Plasma, 2026-12-24

- **Asked:**
  run five statements that had only been read in Plasma's source,
  in a container,
  and change nothing in the repository.
- **Time:**
  93 minutes,
  ended after the session said the report was enough.
- **Done:**
  all five,
  each with a control that popped up.
  It found what the source reading had missed:
  only a channel file with an `Event` group keeps a notification in the history,
  and `kwriteconfig6 --notify` loses its signal at times.
- **What to watch:**
  its first interim answer said `--notify` works,
  after one run.
  Counting 120 tries corrected it.
  The session had used the command on the owner's machine by then.
  It also went on repeating runs after the report answered the question.
- **Rounds:**
  one.

### A server's start moved out of the Git wrapper into a library, 2026-12-24

- **Asked:**
  move the detached start and the start through the service manager into `starting-and-watching-programs`,
  with unchanged behavior.
- **Time:**
  52 minutes,
  ended by itself.
- **Done:**
  the move,
  the wrapper's callers and its source rules,
  and a timing fault it met in two library tests.
- **Report against diff:**
  the diff bore it out,
  and it named what it could not compile.
- **What to watch:**
  it read 719,000 tokens.
  The brief left a part of the start in the wrapper that the second user needs too,
  which it said plainly.
- **Rounds:**
  one.

### A record of KService's repeated rebuilds, 2026-12-24

- **Asked:**
  a troubleshooting page with a reproduction that needs no window.
- **Time:**
  68 minutes,
  ended by itself.
- **Done:**
  the page,
  with three reproductions and a control for each.
- **Report against diff:**
  the session ran the main reproduction from the page and got the same output line for line.
- **What to watch:**
  nothing in the page.
  It corrected the brief twice:
  the cause was narrower,
  and two figures came from two runs.
- **Rounds:**
  one.

### Every option of a worktree add is read, 2026-12-24

- **Asked:**
  Let no spelling of an option send a new worktree to the slow way that copies every build folder.
- **Time:**
  112 minutes,
  554 tool calls.
- **Done:**
  Six commits.
  One reader made from Git's own table of options replaces two lists kept by hand,
  and a test fails when Git's table gains an option nobody placed.
  It found two faults of the same kind on the way:
  a typed `--checkout` undid the wrapper's own `--no-checkout`,
  and `--no-lock` would have undone the lock a ZFS clone needs.
  What still goes the slow way says first how much it copies.
- **Report against diff:**
  They agree.
  It did not leave build folders out of the slow way,
  as asked,
  because a decision of the owner from 2026-11-02 forbids it,
  quoted it,
  and finished the rest.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  A brief that contradicts a recorded decision was met as it should be:
  the part stopped,
  the decision quoted,
  the rest done.

### The bench package passes on GitHub, 2026-12-24

- **Asked:**
  Let the tests of `package/git-policy/cli.bench` pass on a machine whose file system has no reflinks,
  without letting a real measurement copy byte by byte.
- **Time:**
  40 minutes,
  132 tool calls.
- **Done:**
  One commit.
  The way of copying is a value its caller hands in;
  a measurement hands in the reflink and is refused with a sentence where none can be made.
  Shown by a run on GitHub,
  78 of 78,
  and on this computer with the test folder in memory.
  Four breaks on purpose.
- **Report against diff:**
  They agree.
  It names what is no longer shown:
  no test sees a reflink copy succeed.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  It started one run on GitHub,
  when everything passed here,
  as asked.

### One leftover record of a worktree blocks nothing else, 2026-12-24

- **Asked:**
  Let a registration that names no folder keep no other worktree from being removed
  (the owner,
  2026-12-24:
  "even if there is a leftoverrrrrrrrrrr worktree record,
  it should still not block everything").
- **Time:**
  97 minutes,
  573 tool calls.
- **Done:**
  Seven commits.
  A worktree is kept only when a `.git` file below it names the leftover registration,
  read off a walk the removal makes anyway.
  The leftover is named once,
  with the commands that settle it.
  Six tests of the built program.
- **Report against diff:**
  They agree.
  It says that eight tests failed in its last whole run and passed alone,
  that it does not know why,
  and which guards no test shows.
  One of its commits carried a fault it had planted for a control;
  the next commit took it out,
  and it says so.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  A control planted in the working tree was committed with the rest:
  a commit names its paths,
  and the file with the fault was one of them.

### Doctor says first what needs a person, 2026-12-24

- **Asked:**
  Let `doctor` print what needs a person first and count the rest.
- **Time:**
  177 minutes,
  797 tool calls,
  nearly three times the hour a task may take.
- **Done:**
  Eight commits.
  57 lines in place of 884 on the owner's computer,
  and `--every-line` for the rest.
- **Report against diff:**
  They agree.
  It named two drivers of the guest tests that read lines the short report leaves out,
  and did not touch them because they stood outside its files.
- **Found by the session:**
  The session changed both drivers,
  and the recorded cases of both,
  which the report had not named.
- **Rounds:**
  The size of the task was misjudged in the brief:
  sorting some nine hundred lines into two kinds,
  with a reason for each,
  was more than one hour's work.
  Plain `cargo` called outside the repository's environment started an update of the shared toolchain,
  which broke two builds of other sessions;
  every brief forbids it since.

### A saved merge whose target moved is made again, 2026-12-24

- **Asked:**
  Let a merge that was saved behind a held index lock land after its target branch moved.
- **Time:**
  173 minutes,
  705 tool calls.
- **Done:**
  Nine commits.
  The typed branch is recorded with the saved merge,
  the next command makes the merge again on what the target holds,
  and where it cannot,
  both worktrees are told why.
  Twelve tests of the built program,
  ten guards switched off one after another.
- **Report against diff:**
  They agree.
  It names what is never made again,
  what it did not test,
  and that it split the files after the switch-off runs without repeating them.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  Nearly three times the hour.
  The change itself stood after the second commit;
  the rest went into the package's rules for its sources and the guards.

### The gate reads its crates from the manifests, 2026-12-24

- **Asked:**
  Let the release gate copy the crates the wrapper depends on without a list kept by hand.
- **Time:**
  144 minutes,
  455 tool calls.
- **Done:**
  Five commits.
  The crates are read from the manifests,
  starting at the wrapper's;
  one old table stays for recorded cases that name it.
- **Report against diff:**
  They agree.
  It showed that the test the brief asked for would have passed on the broken state,
  and wrote the one that does not.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  It ran the whole package several times on this computer though the brief asked for rented machines,
  and says so.

### One red check of the gate stops no other, 2026-12-24

- **Asked:**
  Let each check of the release gate end by itself and say its result.
- **Time:**
  63 minutes,
  317 tool calls.
- **Done:**
  Four commits.
  Each check is its own command,
  because Pants cancels what still runs at the first failure;
  it read that in the source of Pants.
- **Report against diff:**
  They agree.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  The task was one hour's work and took one hour.

### A machine made for one command has an end, 2026-12-24

- **Asked:**
  Let no machine run on when the program that rented it is killed.
- **Time:**
  79 minutes,
  467 tool calls.
- **Done:**
  Five commits.
  Google Cloud ends every such machine after a day by itself,
  and the next run of the same worktree removes what a killed one left.
  Shown on a real machine:
  the program killed,
  the machine deleted by Google at the second it had named.
- **Report against diff:**
  They agree.
  The brief asked for one real machine in one place and for none in another;
  it followed the first and named the contradiction.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  A brief that contradicts itself costs the writer a decision:
  the common rules said "rent nothing" and the task did not lift it.

### A full provider sends the run to the next, 2026-12-24

- **Asked:**
  Let `run-commit` go on to Beam when Google Cloud is full,
  and name every provider in a refusal.
- **Time:**
  67 minutes,
  238 tool calls.
- **Done:**
  Three commits.
  A provider whose quota refuses gives way to the others,
  and once all are full the run waits for whichever has room first and tells the owner once.
  Eight tests,
  all red with the old order.
- **Report against diff:**
  They agree.
  It had left a removed guard in the build when it ran the whole suite,
  found it,
  and says which runs count.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  It found the cause in the code before it wrote anything,
  with the lines,
  as asked.

### A fetch that would make the shared repository shallow is refused, 2026-12-24

- **Asked:**
  Refuse `git fetch --depth` and its kin in a repository whose history worktrees share,
  and name `.git/shallow` where the wrapper stands down because of it.
- **Time:**
  79 minutes,
  463 tool calls.
- **Done:**
  Seven commits.
  A check that reads the options with Git's own table,
  with its own override,
  and a sentence that names the cause in place of "a layout the reader does not know".
  Shown with the built program in the main checkout and a linked worktree.
- **Report against diff:**
  They agree.
  It names what is not covered:
  `git fetch-pack`,
  a push into such a repository,
  submodules.
- **Found by the session:**
  Nothing to change.
  The session read it whole.
- **Rounds:**
  It added three options Git hides from its help,
  because an unknown one before `--depth` would have hidden that too.

### One library call that starts a server and waits until it answers, 2026-12-25

- **Asked:**
  move the order of the Git wrapper's two starts into `starting-and-watching-programs`,
  so that the browser picker's client needs one call.
- **Time:**
  41 minutes,
  ended by itself.
- **Done:**
  the call,
  the wrapper on it,
  and a source rule that finds such a call on the wrapper's runtime.
- **Report against diff:**
  the call bore it out,
  and the wrapper's checks passed on a rented machine at the first try,
  though the writer could not compile it.
- **What to watch:**
  it read 709,000 tokens.
  An earlier start of the same agent met a half-made worktree,
  because its brief named the wrong sign of a finished one.
- **Rounds:**
  one.

### A picker server that opens a window for each request, 2026-12-25

- **Asked:**
  a server program for the browser picker,
  with tests in the nested session.
- **Time:**
  159 minutes,
  ended after the session closed its scope.
- **Done:**
  all of it,
  a record of a GLib fault it met,
  and a mend of an older test that read the owner's browser profiles.
- **Report against diff:**
  the parts the session read bore it out;
  the review of the whole is still to come.
- **What to watch:**
  it ran far past an hour and read 785,000 tokens.
  Program,
  tests and record could have been three tasks.
- **Rounds:**
  one.

### Markup characters in a notification, 2026-12-25

- **Asked:**
  a notification's text arrives as the caller wrote it,
  also with `<`,
  `>` and `&`,
  tests first.
- **Time:**
  31 minutes,
  ended by itself.
- **Done:**
  everything that was asked.
  It ran Plasma's own function to see what is lost,
  and asks the server once for each connection.
- **Report against diff:**
  the diff bore it out.
  It named the one place it left,
  Plasma's job view,
  because the brief had limited it to notifications.
- **Rounds:**
  one.

### A program creates its notification channel, 2026-12-25

- **Asked:**
  the crate creates the channel a program posts on,
  and never overwrites the person's choice.
- **Time:**
  80 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  tried on a real Plasma at the end.
  It rejected the brief's suggestion to start `kwriteconfig6`,
  after measuring writes of 3 to 91 seconds here,
  and took KConfig's own lock instead.
- **Report against diff:**
  the diff bore it out.
- **What to watch:**
  it read 740,000 tokens and ran past the hour.
  Writing the file and switching the pop-up off could have been two tasks.
- **Rounds:**
  one.

### The page on `kwriteconfig6 --notify`, 2026-12-25

- **Asked:**
  one troubleshooting page after its skill,
  with the cause shown by a run and not only read.
- **Time:**
  two and a half hours,
  ended after the session told it to start nothing more on the overloaded computer.
- **Done:**
  the page and a patch.
  It showed the cause three ways and that a patched QtDBus loses nothing.
- **What to watch:**
  the page was committed only at the end,
  so for two and a half hours two documents linked to nothing.
  The brief should have asked for the workaround first and the cause after it.
- **Rounds:**
  one.

### Three troubleshooting records on KDE System Monitor, 2026-12-25

- **Asked:**
  one record each on the page the program saves by itself,
  on saved widget presets and on a crash,
  each from the session's findings "to check,
  not to copy".
  Two fresh writers then closed the open checks of the first two records.
- **Time:**
  65,
  67 and 65 minutes,
  then 35 and 90,
  the last one mostly waiting for its harness.
  The first two ended when the session asked them to commit and report,
  because nothing was committed at the hour.
- **Done:**
  all three records,
  with harnesses that run when copied out of the page,
  and one patch that removes both faults its harness shows.
- **Report against diff:**
  they agree.
  Each report listed what had not run,
  which is what the second round then closed.
- **Found by the writers:**
  four of the session's findings on the crash were wrong,
  and so were four void steps of its page test.
  One writer found that its own harness caused the delay it had recorded as unexplained.
- **Found by a review:**
  a filing recommendation without its evidence,
  a patch whose hunk header did not apply,
  and a harness result the text did not explain.
  Behind that last one lay the worst defect of the three,
  a page saved without its charts.
- **Rounds:**
  two for two of the records,
  one for the third,
  with small corrections by the session.

### The texts of a Plasma job view, 2026-12-25

- **Asked:**
  a job's count and why it failed arrive as written,
  also with `<` and `&`,
  with nothing built or tested on the owner's computer.
- **Time:**
  32 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  tested on a rented machine with and without the change.
  It found that only Plasma's own job server may be sent entities,
  and asks that server who it is.
- **Report against diff:**
  the diff bore it out.
- **What to watch:**
  it worked on `main`,
  so the first commit stood there with a Clippy error until its run had ended.
  The brief had allowed that and asked for the commit message to say so.
- **Rounds:**
  one.

### The CPU watcher off `notify-send`, 2026-12-25

- **Asked:**
  `package/claude-cpu-cap/daemon` posts through the notification package on two channels,
  and its installer brings the library along.
- **Time:**
  38 minutes of work,
  with a stop of two minutes at a usage limit,
  after which it went on from its transcript.
- **Done:**
  everything that was asked,
  on rented machines only.
  It ran the installed copy on a private bus with the owner's old channel file in place,
  and took three guards away to see their tests fail.
- **Report against diff:**
  the diff bore it out,
  and the watcher installed and alerted on the owner's machine as the report said.
- **What to watch:**
  the notification package has no call that only opens the library,
  so the watcher sends it a request it cannot read.
  If another program needs the same,
  the package should offer that call.
- **Rounds:**
  one.

### The file sync off `notify-send`, 2026-12-25

- **Asked:**
  `package/garage-file-sync/linux-client` posts its failure and its recovery through the notification package,
  each on a channel of its own.
- **Time:**
  59 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
  It saw that the units run from the main checkout,
  so that a library built before the change would refuse every notice,
  and said so at the top of its report.
- **Report against diff:**
  the diff bore it out.
- **What the session did after it:**
  `main` had got a new layout of the `BUILD` files meanwhile,
  so the session merged `main` and put the seven list edits into the new layout with a script
  that compares every target.
- **Rounds:**
  one.

### `file-enforcer` off `notify-send`, 2026-12-25

- **Asked:**
  the notice that a hand edit was put back goes through the notification crate,
  in the engine and in its command.
- **Time:**
  57 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
  A notification that was not shown is now a warning with the file and the reason.
- **Report against diff:**
  the diff bore it out.
- **Found by the writer:**
  the brief said that the program logs a failed `notify-send`,
  and it had logged nothing.
- **Rounds:**
  one.

### `before-enter` off `notify-send`, 2026-12-25

- **Asked:**
  a rule's warning goes through the notification crate,
  and the shell does not wait for the desktop.
- **Time:**
  62 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
  It timed the shell's wait on the old and the new program in turns,
  with a desktop that answers,
  one that is silent and none.
- **Report against diff:**
  the diff bore it out.
- **Found by the writer:**
  a check now takes about 0.08 ms more processor time,
  and the speed test's bound was passed in some readings.
  It said so and left the bound alone.
- **What the session did after it:**
  the bound had been measured on the workstation only,
  and the old program stood just under it on the rented machine,
  so the session set it again by the test's own rule.
  It also named `dbus` among what CI installs for these tests.
- **Rounds:**
  one.

### A small client that hands each link to the picker server, 2026-12-25

- **Asked:**
  turn the program the desktop starts into a client of the picker server,
  with tests that run both programs.
- **Time:**
  142 minutes,
  ended by itself.
- **Done:**
  the client,
  a crate for what both programs share,
  window tests that pass on a rented machine,
  and the install task.
- **Report against diff:**
  the client's program files bore it out;
  the session did not read the window tests.
- **What to watch:**
  it read 686,000 tokens and ran far past an hour.
  Two of its commits do not compile,
  which it said itself.
  It made a folder in the main checkout by mistake,
  because the output filter had written the home folder as `~`,
  and removed it.
  The brief had left out that the client's file must stay in memory.
- **Rounds:**
  one.

### The subagent driver off `notify-send`, 2026-12-25

- **Asked:**
  the notice of a Pi agent that holds one tool call too long goes through the notification package.
- **Time:**
  83 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
- **Report against diff:**
  the diff bore it out.
- **What the session changed after it:**
  the writer had made the library's Rust build a step of the driver's own build,
  and a start of a batch stops when a step fails or takes over two minutes.
  It named that itself as something to know.
  The session took the step out of the build and the start,
  because a notification is no reason to stop a batch.
- **Rounds:**
  one.

### The stop hook off `notify-send`, 2026-12-25

- **Asked:**
  the notice of a missing key goes through the notification package,
  in the committed bundle too.
- **Time:**
  83 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
  It looked up in the documentation of Claude Code and the source of Codex
  that a warning on standard error does not count as a failure of the hook.
- **Report against diff:**
  the diff bore it out.
- **Rounds:**
  one.

### The daily update off `notify-send`, 2026-12-25

- **Asked:**
  the notice of the daily update goes through the notification package.
- **Time:**
  87 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
  It left the library's build out of the update's own steps against its brief,
  because a broken Rust build would stop the update,
  and the session agrees.
- **Report against diff:**
  the diff bore it out.
  One sentence was out of date by the time it was read:
  the library in the main checkout had been built again at 03:17 and takes a channel.
- **Rounds:**
  one.

### A cut-off worktree add costs other commands nothing, 2026-12-25

- **Asked:**
  only the commit service tries to settle an unfinished ZFS add,
  once,
  and a typed removal wins;
  then,
  in a second round,
  a short notice for `git worktree` commands alone and the reason in `doctor`.
- **Time:**
  80 minutes for the second round,
  a restart of the harness included;
  322,854 tokens.
- **Done:**
  everything that was asked,
  with every guard shown red once on a rented machine.
- **Report against diff:**
  the session read the second round's source and it bore the report out.
- **What to watch:**
  the tests that need a ZFS guest were changed and not run,
  which it said itself.
  A wider run had failures it did not explain,
  and it named them instead of leaving them out.
- **Rounds:**
  two;
  the second because the first one's notice was long and stood beside every command.

### The hardware watcher's findings on the desktop, 2026-12-25

- **Asked:**
  what the watcher finds reaches the desktop,
  hard evidence and symptoms each on a channel of its own.
- **Time:**
  89 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
- **Report against diff:**
  the diff bore it out.
  On the owner's machine the watcher restarted at 03:55 with 5,787 findings in its log,
  sent none of them again and reported no failed notice.
- **Found by the writer:**
  a start remembered only the last 1000 lines of the log,
  so with notices switched on it would have shown old findings again.
  It fixed that too.
- **Rounds:**
  one.

### Git in a worktree that is still being made is refused, 2026-12-25

- **Asked:**
  a Git command typed in the folder of a ZFS add still at work,
  or left half made by a failed one,
  is refused with one line that says what to do.
- **Time:**
  92 minutes,
  a restart of the harness included;
  549,347 tokens.
- **Done:**
  everything that was asked,
  each guard shown red once.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  before word of the overload reached it,
  it had built and tested for over half an hour on this computer,
  which it listed itself.
  Nothing ran on a real ZFS add,
  which it said as well.
- **Rounds:**
  one.

### A machine list that arrives cut off is asked for again, 2026-12-25

- **Asked:**
  find why a long answer from Google arrived cut off,
  ask for it once more,
  and name it in a short message.
- **Time:**
  93 minutes,
  a restart of the harness included;
  535,137 tokens.
- **Done:**
  everything that was asked.
  The cause was in the shared runner:
  a command ended at its time limit read as one nothing had ended.
- **Report against diff:**
  the session read the whole source and it bore the report out.
- **What to watch:**
  its change reaches every command to Google,
  and it listed each place where behavior changes.
  It found the same defect in two other providers and left it,
  as the brief had bounded it.
- **Rounds:**
  one.

### `chromapm` starts no compiler unless told, 2026-12-25

- **Asked:**
  no install or update compiles on this computer without an option,
  and a tool that would need it stays at its installed version.
- **Time:**
  95 minutes,
  a restart of the harness included;
  560,938 tokens.
- **Done:**
  everything that was asked,
  each guard shown red once.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it named a workflow step that a release of this will break,
  and a Python tool that would stay behind for ever.
  Its three ways out left out a fourth,
  building plain Python packages with every compiler refused,
  which went to a run of its own.
- **Rounds:**
  one.

### The notification crate in the release pipeline, 2026-12-25

- **Asked:**
  the crate can have alphas on GitHub,
  and nothing is published while setting that up.
- **Time:**
  94 minutes,
  ended by itself.
- **Done:**
  the crate is in the release registry,
  with the pins and lock files of every crate that names it.
- **Found by the writer:**
  the pipeline makes no GitHub release for a crate that ships no program,
  so an alpha of this one is its version on `main` and nothing else.
  It said that first in its report and did not build a new kind of release for it.
- **Report against diff:**
  the diff bore it out,
  and no library crate of the repository has a tag at GitHub.
- **Rounds:**
  one.

### A note before heavy work on a loaded computer, 2026-12-25

- **Asked:**
  a shell call that starts heavy work while the computer is loaded runs as asked,
  and gets a note that says what is loaded and gives the command for a rented machine;
  for Claude Code and for Pi.
- **Time:**
  104 minutes,
  a restart of the harness included;
  692,528 tokens.
- **Done:**
  everything that was asked,
  each guard shown red once.
- **Report against diff:**
  the session read the core of it,
  not each list of heavy commands,
  and what it read bore the report out.
- **What to watch:**
  it raised a speed bound of the extension from 10 to 18,
  with its measurements and as the first thing in its report.
  It built on another branch that had not landed,
  and said so.
  It did not see the note inside Claude Code itself.
- **Rounds:**
  one.

### What Amazon rents and at what price, 2026-12-25

- **Asked:**
  `mvm --backend aws sizes` lists what the account may rent in every region,
  cheapest first;
  in a second round,
  in a fraction of the first one's eight minutes and with no region left out.
- **Time:**
  104 minutes for both rounds,
  a restart of the harness included;
  766,157 tokens.
- **Done:**
  everything that was asked:
  46 seconds for all 17 regions on the real account.
- **Report against diff:**
  the session had run the first round itself on the real account;
  of the second it read the report and has yet to read the source.
- **What to watch:**
  its own speed-up made Amazon refuse most calls,
  which it found in a real run and repaired.
  It had removed 20 guards one after another on this computer before word of the overload came,
  and listed that itself.
- **Rounds:**
  two;
  the second because the first run on the real account was slow and lost two regions.

### Pi's settled-agent notice off `notify-send`, 2026-12-25

- **Asked:**
  the notice that a Pi agent is idle goes through the notification package.
- **Time:**
  108 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
- **Disagreement with the brief:**
  "a slow desktop never reaches Pi" cannot hold whole,
  because the notice is posted from inside Pi:
  a quit waits up to four seconds for one that is under way,
  else it is lost.
  The session agrees.
- **Report against diff:**
  the diff bore it out.
- **Rounds:**
  one.

### `mvm` off `notify-send`, 2026-12-25

- **Asked:**
  the notice that local,
  Beam and Google Cloud are all full goes through the notification package.
- **Time:**
  109 minutes,
  ended by itself.
- **Done:**
  everything that was asked,
  on rented machines only.
- **Found by the writer:**
  the brief said that the record of a refused machine still says whether the owner was told,
  and it had never said so;
  now it does.
- **What the session changed after it:**
  the writer had made the library's build a step of the task that starts `mvm`,
  and the session took that step out,
  as with the subagent driver.
  Three of the eight writers in TypeScript wired the build that way,
  so the next brief of this kind should say where the library may not be built.
- **Report against diff:**
  the diff bore it out.
- **Rounds:**
  one.

### One sweep of the lock records at a time, 2026-12-25

- **Asked:**
  show whether several services sweep the lock records at once,
  and let one do it.
- **Time:**
  109 minutes,
  a restart of the harness and a long wait for its worktree included;
  473,576 tokens.
- **Done:**
  the repair,
  with the two controls committed red first.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  its first sentence says what it did not show:
  that the sweep made the reads the issue names.
  It then named the threads that did read,
  which is now looked into on its own.
- **Rounds:**
  one.

### A late helper keeps a worktree add on the quick way, 2026-12-25

- **Asked:**
  a helper process that answers late is waited for,
  instead of the add going over to Git's own slow checkout.
- **Time:**
  117 minutes,
  a restart of the harness included;
  695,658 tokens.
- **Done:**
  the deadline of 100 milliseconds is gone,
  a line says every 15 seconds what is waited for,
  and a second place that left the quick way was found and closed.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it listed every other deadline between the add and its helpers and what each does today,
  which nobody had asked for and which is useful.
  Nothing ran on a real ZFS add,
  which it says twice.
- **Rounds:**
  one.

### A file only root may read comes back from Google, 2026-12-25

- **Asked:**
  find why `run-commit --pull` said that a file which was there is not,
  and bring it back.
- **Time:**
  120 minutes,
  a restart of the harness included;
  471,431 tokens.
- **Done:**
  everything that was asked,
  shown on real machines with equal hashes for small and large files.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it corrected two statements of the issue it was given,
  with what it had looked at.
  Two of its attempts on a kept template ended at a disk limit,
  and it says that this case is not shown.
- **Rounds:**
  one.

### A worktree add goes on when a tracked link is missing, 2026-12-25

- **Asked:**
  let `git worktree add` finish when a link that Git tracks is missing in the main checkout.
- **Time:**
  132 minutes,
  a restart of the harness included;
  578,481 tokens.
- **Done:**
  that,
  a link that became a file and the other way round,
  and a tracked folder that is gone,
  which nobody had asked for and which refused every add as well.
  Shown with real ZFS clones,
  88 of 88 tests.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it named six files without a row in the layout list;
  its base was older,
  and the release has all six rows.
  It says of one guard that it did not take it out to see its tests fail.
- **Rounds:**
  one.

### An add asks Git once for the untracked files, 2026-12-25

- **Asked:**
  answer several questions of a worktree add from one listing of Git instead of a listing for each.
- **Time:**
  79 minutes;
  696,046 tokens.
- **Done:**
  three questions start no Git any more,
  shown with counts;
  the count for a real ZFS add is expected from the code and not measured,
  which it says.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it built what the brief said although its own measurement showed that this saves only half,
  and put that first in its report with the other way beside it.
  It worked on another writer's rented machine by mistake for a while,
  replaced the source there,
  and then counted none of those runs.
- **Rounds:**
  one,
  and a second by a Pi writer for the other way.

### A checksum of every library Gradle loads, 2026-12-25

- **Asked:**
  record a SHA-256 of every library the two Gradle builds load and check it
  (`package/gradle/write-library-checksums`),
  the owner's answer.
- **Time:**
  203 minutes as the harness counts,
  with the test of the library site switch before it;
  471,628 tokens.
- **Done:**
  everything that was asked,
  and a comparison of what both library sites serve,
  file by file.
- **Report against diff:**
  every claim that was checked held.
  The Android and linter checks passed on the merged state.
- **What to watch:**
  it advised against the cache it had been asked to weigh,
  because it saves 27 seconds of a run of about 20 minutes.
- **Rounds:**
  one.

### The programs in front of every command have their disk work counted, 2026-12-25

- **Asked:**
  tests that count what the search,
  `cargo` and `pants` guards read and start.
- **Time:**
  139 minutes as the harness counts;
  771,752 tokens.
- **Done:**
  everything that was asked;
  it also ended a double look-up in three programs.
- **Report against diff:**
  every claim that was checked held.
- **What to watch:**
  it changed how `cargo-shadow` opens its own file,
  an existing test failed,
  and it put the old code back and said so.
  Three tests of its round before imported built output,
  which turned `main` red;
  the session had read that diff and missed it.
- **Rounds:**
  one.

### Changes of the root `BUILD` file and of the check programs select only what they reach, 2026-12-25

- **Asked:**
  read the content of such a change instead of testing every package for it.
- **Time:**
  418 minutes as the harness counts,
  several resumed pieces in one agent;
  783,850 tokens.
- **Done:**
  everything that was asked,
  with a replay of 14 days of merges that puts the saving at a fifth of the runner minutes.
- **Report against diff:**
  one claim did not hold:
  filter text it saw in a README is not on `main`.
- **What to watch:**
  it departed from the rule it was given where a wrong "nobody" would leave a change untested,
  named each place,
  and was right.
  It said of the last piece that it is worth little.
- **Rounds:**
  two.

### Clippy reads the code for Windows and macOS, 2026-12-25

- **Asked:**
  lint Rust code that only another system compiles,
  and record a checksum of Node for Windows.
- **Time:**
  177 minutes as the harness counts;
  689,706 tokens.
- **Done:**
  the first,
  shown red with a planted finding.
  The second it stopped,
  because `chromapm` cannot record a Windows archive,
  and it named the lines that decide that.
- **Report against diff:**
  every claim that was checked held.
- **What to watch:**
  it corrected the brief:
  the crates the brief called unlinted had been linted all along.
- **Rounds:**
  one.

### A push that changes a lint rule lints every file, 2026-12-25

- **Asked:**
  find what a changed lint rule reports on unchanged files in the push that changes it.
- **Time:**
  79 minutes;
  832,804 tokens.
- **Done:**
  everything that was asked,
  after it had measured that the whole repository takes about 20 seconds
  and how many commits of the last 30 days would start it.
- **Report against diff:**
  every claim that was checked held.
- **What to watch:**
  it says that the new path has not run on GitHub yet and why a manual run cannot show it.
- **Rounds:**
  one.

### The container tests run every night, 2026-12-25

- **Asked:**
  run the container tests that no workflow ran.
- **Time:**
  341 minutes as the harness counts;
  458,180 tokens.
- **Done:**
  a nightly job that finds the tasks itself;
  40 of 45 pass and the other five are named with their cause.
- **Report against diff:**
  it named one failing test of the music player under Wine;
  its own log has five,
  as the session of the player found.
- **What to watch:**
  two of its ten runs on GitHub were wasted on a wrong separator.
- **Rounds:**
  one.

### A crate release publishes the commit it names, 2026-12-25

- **Asked:**
  end the hold on `main` during a release:
  publish the named commit whatever `main` does
  (`package/crate-release/cli`).
- **Time:**
  91 minutes for the last of several resumed pieces;
  696,019 tokens.
- **Done:**
  the design holds.
- **Report against diff:**
  its list of what is not proven missed the case that was broken:
  an alpha of a library has no publish job,
  and the merge step took that for a failure.
- **Found by a review:**
  a second pass by Sonnet found that case by running the plan on a real crate,
  a rerun that could put two sources under one version,
  and three smaller things.
- **What to watch:**
  its README said that such a release passes;
  no test asked.
- **After the review:**
  105 minutes more and 452,086 tokens.
  All five findings are mended,
  each with a test,
  and an alpha of a library went through a rehearsal on GitHub.
  The session read the upload guard and the new way of asking GitHub before it landed,
  and they bore the report out.
  The report names what no rehearsal can show:
  the upload itself.
- **Rounds:**
  sent back once.

### The picker's first window without a wait for the system fonts, 2026-12-25

- **Asked:**
  show the first window of a picker program that just started without loading every font,
  or leave the code alone and record the measurements if that is not clearly faster.
- **Time:**
  207 minutes,
  ended by itself.
- **Done:**
  the change,
  its tests and timings,
  then the change taken out again,
  because the server's first window was not faster.
- **Report against diff:**
  the branch differs from its base by one page,
  as the report says;
  the page holds the numbers of the report.
- **What to watch:**
  it kept to the brief's rule against forcing a change,
  and said which result rests on a single session.
  It ran for more than three hours and read 822,000 tokens.
  The subject of its commit 3b02136f475 claims more than the timings showed,
  which it said itself.
- **Rounds:**
  one.

### A commit waits for a service that is only slow, 2026-12-25

- **Asked:**
  let a commit wait for the commit service as long as that one is alive,
  and say so,
  instead of giving up after five seconds of silence.
- **Time:**
  149 minutes,
  a restart of the harness included;
  803,895 tokens.
- **Done:**
  that,
  with the service's answers on a thread of their own,
  so that a busy disk no longer silences them.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it says that the cause on the day itself is inferred from the code and was not reproduced.
  It ran every failing test on the base too,
  before calling it an old failure.
  Three limits that still end a command without a look at the process are named and left.
- **Rounds:**
  one.

### mvm counts a busy disk as a resource in use, 2026-12-25

- **Asked:**
  send work away when the disk is busy half of the time,
  or when a job would push processors or memory over three quarters,
  and never let work wait.
- **Time:**
  162 minutes,
  a restart of the harness included;
  667,656 tokens.
- **Done:**
  that,
  for containers and for machines,
  and this computer takes a job after all when no other place does.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it names each guard it removed with the test that failed,
  and one that no test had caught at first.
  It measured the probe's own cost against the old one,
  and says that the drive's 96% may not be its limit.
  It left a wrong default it found alone,
  because changing it changes what jobs get,
  and said so.
- **Rounds:**
  one.

### A machine at Amazon is made, reached and ended, 2026-12-25

- **Asked:**
  let `mvm` make a machine at Amazon,
  run commands on it,
  move files,
  list and destroy it,
  with no port open to the network.
- **Time:**
  120 minutes;
  808,531 tokens.
- **Done:**
  that,
  on the real account.
  It is not ready to land:
  three files are too long for the linter.
- **Report against diff:**
  the session read the report and the printed lines of the real run;
  the source is read when it lands.
- **What to watch:**
  a guard it removed last did not turn its test red,
  so it repaired the test and found the same gap for a second thing.
  It asked for the two permissions it needed on this computer (AppArmor,
  the firewall) with the exact log lines instead of going around them.
  It says which ends of a machine nobody has seen fire.
- **Rounds:**
  one,
  and one more for the linter.

### The daily update builds and tests elsewhere, 2026-12-25

- **Asked:**
  the daily update never compiles on this computer;
  GitHub's checks or a rented machine do it.
- **Time:**
  175 minutes;
  585,932 tokens.
- **Done:**
  the builds and tests of our own packages,
  and the checksums of the Gradle libraries.
  It said itself what still compiles here:
  the images of `mvm`,
  a new version of `node-pty`,
  and tools without a finished download.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  one of its speed tests was red on a faster machine,
  because the measured work ended under a millisecond.
  The fault lay in the shared measuring tool,
  which now raises such a size by itself.
- **Rounds:**
  one;
  the landing took two tries,
  because the session's own check left out a build step.

### A restarted worktree add waits for a busy copy, 2026-12-25

- **Asked:**
  a worktree add that starts again waits for a program that still sits in its first copy,
  and gets a finished worktree also when that program stays.
- **Time:**
  232 minutes,
  a restart of the harness and a local machine of its own included;
  829,360 tokens.
- **Done:**
  that,
  for each way a copy can be held,
  shown in a guest with ZFS:
  93 of 93 tests of the add,
  11 of them new.
- **Report against diff:**
  the session read the source and it bore the report out.
- **What to watch:**
  it took each guard out and named the test that failed,
  and it names the one guard that has no test.
  It found an error of its own first version that way.
  It did not run its four red unit tests on the base and says so.
  It listed what it had run on the owner's computer for over a minute.
- **Rounds:**
  one.

### The sandbox setup reads the checkout's own install and not the whole package store, 2026-12-25

- **Asked:**
  a sandboxed build step finds its packages without reading the whole store of the computer
  (`package/monorepo-task/pants-build`).
- **Time:**
  99 minutes and 698,523 tokens,
  then 34 minutes and 906,104 tokens for the correction.
- **Done:**
  that,
  with a program that counts which entries of the store belong to no checkout any more.
- **Report against diff:**
  the session read the diff before it went into a bundle.
- **Rounds:**
  sent back once.

### Which tests are red now and then on GitHub, 2026-12-25

- **Asked:**
  read the finished runs and write down which tests were red without a cause in the change.
- **Time:**
  134 minutes;
  912,351 tokens.
- **Done:**
  the record,
  `doc/audit/tests-red-now-and-then-on-github-2026-12-25.md`.
- **What to watch:**
  it fetched about 3,300 logs,
  which with two watched runs used up the account's calls of GitHub for that hour,
  and every session stood still.
  The brief had named no limit;
  a brief that has run history read must name one.
- **Rounds:**
  one.

### No build empties its folder before it writes, 2026-12-25

- **Asked:**
  a build replaces its output in one step,
  so that a program reading the folder never finds it empty.
- **Time:**
  145 minutes;
  907,390 tokens.
- **Done:**
  that,
  with a test that reads every `BUILD` file for a step that deletes first.
- **What to watch:**
  that test and the change "Programs ask Git for the files of the repository" were each green alone and red together:
  its fixture was a plain folder,
  and the shared reader had begun to ask Git.
  Nobody had run the two merged,
  the session included,
  so `main` was red there for half an hour.
- **Rounds:**
  one.

### Programs ask Git for the files of the repository, 2026-12-25

- **Asked:**
  the programs that walked every folder of the checkout ask Git for its files.
- **Time:**
  177 minutes;
  453,251 tokens.
- **Done:**
  ten programs,
  through one shared function in `package/test-harness/core`.
  One test still walks the folders
  (`release-workflow.unit.test.ts`).
- **Report against diff:**
  the session read the diff before it landed.
- **Rounds:**
  one.

### Every test task is run or says why not, 2026-12-25

- **Asked:**
  a check that is red when a package has a test task no job runs and no entry gives the reason.
- **Time:**
  388 minutes,
  far past the hour one task may take;
  566,358 tokens.
- **Done:**
  that,
  for all 664 test tasks.
- **What to watch:**
  while it worked,
  another branch made the container tests run every night,
  so the two had to be fitted to each other afterwards by a run of its own.
  Two tasks that decide the same list belong one after the other.
- **Rounds:**
  one.

### Comparing two programs in turns is a crate of its own, 2026-12-25

- **Asked:**
  take the code that times two programs alternately out of `package/async-prompt/cli`.
- **Time:**
  151 minutes;
  420,260 tokens.
- **Done:**
  `package/speed-comparison-in-turns/core-rust`,
  with the prompt's test as its first user.
- **Report against diff:**
  the session read the diff before it landed,
  and two runs on GitHub were green.
- **Rounds:**
  one.

### The longest job of the push checks is three, 2026-12-25

- **Asked:**
  one job ran for 61 minutes while the others had ended;
  let it end with them.
- **Time:**
  132 minutes;
  735,565 tokens.
- **Done:**
  three jobs of about 13,
  19 and 14 minutes,
  and a test that keeps each within the longest leg a check aims for.
- **What to watch:**
  ten lines of its tests were not indented as Oxlint asks.
  They reached `main`,
  because the session's landing check does not run Oxlint on packages.
- **Rounds:**
  one.

### A hanging mvm test file is named, 2026-12-25

- **Asked:**
  a test file of `package/mvm/cli` that hangs is ended and named instead of taking the whole task with it,
  and the waits in those tests get an end.
- **Time:**
  188 minutes;
  624,235 tokens.
- **Done:**
  that,
  in the runner every package shares,
  and beyond it the cause of the red check on `main`:
  one case waited 300 s for a stand-in that waited for it.
- **Report against diff:**
  the session read the runner's source and it bore the report out.
- **What to watch:**
  it opened with what mattered most and was not asked for:
  `main` was red and passed with five seconds to spare.
  It called the 300 s case "very likely" the hang asked about and said that the log could not prove it.
  It took each guard out and named the test that failed.
  It started a run on GitHub without being asked and said so.
  It listed about 12,700 log folders on the owner's computer for two minutes before it stopped that itself.
- **Rounds:**
  one.

### An add keeps the large files its copy already holds, 2026-12-25

- **Asked:**
  a new worktree no longer writes the large files again that its copy of the main checkout already holds right.
- **Time:**
  222 minutes;
  787,116 tokens.
- **Done:**
  that for the ZFS route,
  measured in a guest by turns of old and new:
  3,030 files written against none,
  397 MB against 1.8 MB,
  about 2.4 s against 0.6 s.
- **Report against diff:**
  the session read both new files and they bore the report out.
- **What to watch:**
  its first version left nothing in folders,
  because it looked only at names at the top,
  and its unit tests kept their files there too.
  The run in a real guest caught that,
  and it added the test that fails without the mend.
  It says which failures of the placement test come from the base,
  and names what it only expects and has not measured.
- **Rounds:**
  one.

### A test times a link from its call to its shown window, 2026-12-25

- **Asked:**
  a test in a hidden KWin session that times a link from its call to its shown window,
  splits that time,
  and fails when the picker takes longer than its budget.
- **Time:**
  232 minutes,
  a stop by the usage limit among them;
  209,000 tokens.
- **Done:**
  that,
  with one target that judges and one that only prints,
  and the start of programs in a hidden KWin session as a crate of its own.
- **Report against diff:**
  the session read the diff and ran the test on the owner's computer.
  It gave whole times there,
  and named the part of a link that was over the budget.
- **What to watch:**
  it showed the test red for a slower server,
  an additional file,
  a missing focus token,
  a helper program and a missing title bar,
  and wrote down how a slower program could still get past the judged figure.
  One test of the package's Wayland target was red on its branch after it had ended:
  it ran a helper that only another test calls.
- **Rounds:**
  one.

### A refused copy of a worktree is set aside, not waited for, 2026-12-25

- **Asked:**
  a worktree add whose copy was refused goes on at once,
  and what somebody wrote into the refused copy is never lost.
- **Time:**
  416 minutes;
  724,707 tokens.
- **Done:**
  that,
  measured in a guest with real ZFS:
  the add ended 2.4 s after the refusal,
  and 107 s after it with the old reading put back and each look slowed.
  The commit service looks through the copy later,
  removes it when nobody wrote into it,
  and names it otherwise.
- **Report against diff:**
  the session read the files that decide about a deletion,
  and they bore the report out.
- **What to watch:**
  each guard has a named test that fails without it,
  and it lists the guards it did not take out.
  It says which of its guest tests is unreliable,
  how often a removal cancels with its change and without,
  and names a defect of another tool it met and did not write up.
  It passed over a record that cannot be read without a word,
  and its branch met nine conflicts with the release it was written for,
  because it ran for seven hours.
- **Rounds:**
  one.

### The speed tests of the first windows, 2026-12-25

- **Asked:**
  a test for each of the window programs that fails when its first picture takes longer than a small multiple
  of the smallest window beside it.
- **Time:**
  343 minutes for the last of three pieces;
  407,275 tokens.
- **Done:**
  that,
  for four Rust and two Electron windows.
- **Report against diff:**
  the session read the diff and it bore the report out.
- **What to watch:**
  one hosted process could outlive its compositor;
  the session found it and it was mended before the landing.
  It wrote its own taking of turns beside the crate that already does it,
  which another writer then took out.
- **Rounds:**
  two.

### The last two commands a test starts, and the npm publish list, 2026-12-25

- **Asked:**
  start the last two commands that no test started,
  and let the npm publish workflow offer every public package.
- **Time:**
  228 minutes;
  220,940 tokens.
- **Done:**
  that,
  with a test that keeps the list complete.
- **Report against diff:**
  the session read the diff and it bore the report out.
- **What to watch:**
  Oxlint on GitHub was red for a file over the length limit and an array used as a set,
  which the session mended.
  Its new tests found two commands of another package that answer bad input badly;
  it named them and left them.
- **Rounds:**
  one.

### The closure check costs half, 2026-12-25

- **Asked:**
  find why the closure rule takes a quarter of the machine time of a push run,
  and end what is wasted.
- **Time:**
  383 minutes;
  691,396 tokens.
- **Done:**
  54 job minutes where the last two runs of `main` took 104 and 113,
  on three machines instead of six.
- **Report against diff:**
  the session read the diff and it bore the report out.
- **What to watch:**
  it measured before it changed anything,
  and the cause was not the one the brief named:
  the rule's own library was compiled again for every crate.
  It compared every finding of both ways,
  with a violation planted where a shared folder could have hidden one.
  It says what it weighed and left,
  and which numbers it did not measure.
- **Rounds:**
  one.
