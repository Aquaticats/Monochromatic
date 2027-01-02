# Jobs on the Mac run as a macOS user of their own

**Written by Claude**,
from the owner's messages and answers in the question tool on 2027-01-01.
The quoted words are the owner's.

## The question

How should GitHub jobs that need macOS run on the owner's Mac?
The owner asked for every way to be tried for real before choosing,
and the four trials are:
[GitHub's runner on the Mac itself](../planning/github-jobs-on-the-mac-trial-githubs-runner-on-the-mac-itself.md),
[a fresh virtual Mac for each job](../planning/github-jobs-on-the-mac-trial-a-fresh-virtual-mac-for-each-job.md),
[a program of our own that does the job without GitHub's runner](../planning/github-jobs-on-the-mac-trial-a-program-that-does-the-job-without-githubs-runner.md),
and [locked-in jobs on the Mac itself](../planning/github-jobs-on-the-mac-trial-locked-in-jobs-on-the-mac-itself.md).
The trials answered what each way can do and how long it takes.
A later question was whether the Mac's jobs run as a macOS user of its own,
or on the Mac together with GitHub's own Macs for what does not fit.

## The options and what they measured

- GitHub's runner on the Mac itself,
  as the owner's login user:
  download 2 s,
  unpack 1 s,
  registration 3 s;
  dispatch to job start 4 to 5 s and job 16 s;
  SIGTERM cancelled the job in about 3 s,
  while SIGKILL left it `in progress` for 9 minutes 41 seconds and GitHub made it `failure` 10 minutes after its start.
  The job ran as the login user,
  found something in the home folder and the SSH folder,
  read the seed file beside them and wrote outside the runner folder.
  Starting it over SSH needed no launch agent or login item,
  and it kept its credential in the runner folder.
  A signed-in console was present throughout;
  a login window was not tried.
- A fresh virtual Mac for each job,
  as a one-job runner:
  by hand the chain took 7 minutes 3 seconds from dispatch to job start,
  including a refused 4 GiB create,
  and the job took 42 s.
  By the prototype script,
  dispatch to job start was 71 s and 83 s,
  create 18.370 and 22.598 s,
  runner fetch 18.486 and 22.687 s,
  configuration push 5.809 and 7.474 s,
  runner start 2.857 and 3.999 s,
  the jobs 42 and 43 s,
  and destroy 15.659 and 18.558 s.
  A 4 GiB create was refused in 4.991 s with 7.2 GiB programs could have;
  3 GiB was made in 22.957 s.
  The guest saw nothing of the Mac's files or external drive,
  had no Xcode or Command Line Tools,
  and `hdiutil` worked.
  Two queued jobs with the same label were given to the wrong run in the script's first attempt.
  Later tries on 2027-01-01 showed that an unknown label stays queued,
  a job whose machine is gone stays `in progress` for more than two and a half minutes,
  and a runner registration that is offline stays.
  Minting the configuration needs a GitHub sign-in with administration on the repository,
  kept on this computer and never sent to the Mac or the guest.
- A program of our own that does the job without GitHub's runner:
  a watcher polled every 5 s and saw a new commit about 7 s after it was pushed;
  from detection to result took about 90 s;
  a waiting GitHub job took 45 s,
  and a full waiting run took 6 minutes 52 seconds.
  Guest create took 20.363 s,
  destroy 12.722 s,
  the disk image 18.49 s,
  draft release create 0.573 s,
  upload 1.742 s,
  view 0.755 s,
  and delete 1.195 s.
  A check run was refused with the `gh` sign-in (403);
  it needs a GitHub App with Checks write.
  The REST API cannot upload a workflow artifact,
  so steps,
  caches and artifacts must be rewritten,
  and a person sees a status and a commit comment rather than a job log.
  The guest saw nothing of the Mac's files and had no developer tools.
- Locked-in jobs on the Mac itself:
  under `sandbox-exec`,
  the job could read nothing of the owner's home folder,
  SSH folder,
  keychain or other processes,
  and could not read the seed file or write outside its folder.
  The compiler worked and `hdiutil` failed in the sandbox.
  A 2-second Swift build ran 1 at a time at 1,800 jobs an hour,
  2 at a time at 2,400 to 3,600,
  3 at a time at 5,400,
  and 4 at a time at 4,800 to 7,200,
  with memory 84% free,
  no swap,
  and the processors 74.5% to 87.4% idle.
  A standard user of its own was not tried,
  because creating one needs an administrator.
  Measured permissions:
  the owner's home folder is `drwxr-x---` with the group `staff`,
  so a user outside that group cannot read or traverse it,
  but macOS puts every normal user into `staff`,
  while `/Volumes/MacData` is `drwxrwxr-x`,
  so another user can traverse and list it.
  This way gives the most jobs at once on the Mac.
- GitHub's own Macs:
  at most 5 concurrent macOS jobs on Free,
  Pro and Team,
  and 50 on Enterprise;
  an arm64 runner has 3 M1 cores,
  7 GB memory and 14 GB SSD,
  and is free on a public repository.
  The four jobs waited up to 16 and 55 minutes.
  On 2026-12-26 four tries of 15 minutes gave no arm64 Mac,
  and the release job's longest of six runs took 18.3 minutes.
- Namespace's Macs:
  measured on 2027-01-01 since 2026-12-26:
  29 Mac jobs,
  at most 2 at once;
  on Namespace's Macs they waited at most 28 s,
  on GitHub's own Macs the four jobs waited up to 16 and 55 minutes.
  A Mac minute counts 10 units,
  and the release's 6.43 minutes used 386 units,
  about $0.58 beyond the plan.
  The plan ends on 2027-01-26.
- The other ways from the first list,
  a GitHub runner on this computer calling `mvm`,
  an existing autoscaler,
  and a tunnel into this computer's `mvm`,
  were not tried and have no measurements.
- Both together,
  the recommendation:
  the Mac first and GitHub's own Macs for what does not fit,
  with the numbers of both above.

## The owner's words

On the prototypes:

> I suggest to prototype each option.
> Even when a vendor says something works,
> we can't just take them at their word.

On the first list of ways:

> What would give us the most amount of parallelism?
> Also,
> "a job could read your home dir" - not necessarily true.
> Also I suspect you're not giving all the options.

At 17:30 the owner chose `Own user on my Mac.` against the recommendation `Both together`,
which was the Mac first and GitHub's own Macs for what does not fit.
Then:

> And with my password?
> Do I need to remember yet another password?

Asked whether `mvm`'s side may create that user with administrator rights for this one script after a try in a virtual Mac,
the owner answered:

> Yes,
> you create it (Recommended)

Earlier answers that stand:

- Sign-in of the runner:
  `An app of its own (Recommended)`.
- When jobs run:
  `Whenever memory is free (Recommended)`.

## What follows

- Jobs on the Mac run as a hidden user in a group of its own.
  A normal user shares the group `staff` with everybody and can read parts of their homes.
- The user has a password nobody keeps.
- Sign-in is by key.
- No other folder of the big disk is readable by that user.
- A script creates the user.
  It is tried in a virtual Mac first.
