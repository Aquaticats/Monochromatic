# The owner's answers of 2026-12-25 on the questions backlog

**Written by Claude**,
session "Questions backlog across sessions",
from the question tool on 2026-12-25 between about 19:36 and 19:48 -05:00.
The owner's words are quoted;
an answer that ends in "(Recommended)" is the option the owner picked as it was worded in the question.
Nobody but the owner decided anything here,
and nobody has reviewed this page.

The owner had asked for the backlog to be cleared "a bit",
and for sessions that no longer ran to count as ended.

## The Git wrapper

### The account may ask ZFS what was written to a new worktree

"Give it (Recommended)".
An add that starts over because `main` moved has to prove that nobody changed its first copy.
With `zfs diff` permitted on the dataset that holds the worktree clones,
ZFS names the changed files,
where the wrapper read the change time of every entry before.

What the question said it costs:
any program that runs as the account can make short-lived snapshots of the worktree copies,
and list the paths that changed in them.
It gives nothing on the main checkout's dataset,
and `zfs unallow` takes it back.
It needs one command with `sudo`,
which the session of the wrapper prepares.

Not chosen:
leaving it.

### The same permission for the main checkout

Asked again for this dataset alone and answered on 2026-12-26 at 17:57 -05:00:
"Yes,
main folder too (Recommended)".
From version 0.6.1-alpha.148 on,
a new worktree finds the files it leaves out by asking ZFS what changed since the last list,
where it searches the whole folder today.
It is given as `zfs allow -d`,
because ZFS counts a snapshot as below its dataset;
a dataset made below the main checkout later would be covered too.
The wrapper asks the kernel module directly.
The command `zfs diff` itself still refuses there,
because it needs the hidden `.zfs` folder,
which is switched off for this dataset (`snapdir=disabled`).
Not chosen:
leaving it.

### A new worktree is checked against the frozen copy

"From the frozen copy (Recommended)".
The snapshot comes first and the notes are read from it,
so a commit in the live checkout cannot make the two differ.
A write into the new copy itself is still refused.

What the question said it costs:
the helper that runs as root mounts the snapshot read-only at a private place for that moment.
An edit that was half made at the moment of the snapshot is in the copy,
and tracked files are then set back to the commit,
both as before.

This changes the choice of 2026-11-22,
["from just before snapshot"](cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md#which-writes-the-frozen-proof-refuses).
Not chosen:
trying three or four times,
and leaving it.

## `s3.amazonaws.com` leaves the VPN tunnel

"Leave the tunnel",
against the recommendation.
`chromapm` fetches the AWS session manager plugin from there,
and the rule that update hosts stay outside the tunnel now has no exception.
What the question said it costs:
everything else that is loaded from that name goes out with the owner's own address,
because the name is Amazon's shared storage and the tunnel cannot exempt one file.
Built the same day in `package/wg/cli-quicker/src/update-hosts.data.ts`.

## `mvm` on the Windows computer and the Mac

These three stand with the earlier answers in
[the page on the two computers](owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md#when-auto-may-pick-them-the-firewall-and-what-makes-the-machines-on-the-mac).

## Releases

### Older crates are yanked after each release

"And 1",
the first option:
"Automatic for all (Recommended)".
After a successful publish to crates.io the release tool yanks every older version of that crate,
for every crate except `forbidden-strings` and `forbidden-regex`,
as the owner asked on 2026-11-04.
What the question said it costs:
once a crate is stable,
a new project cannot pick its previous stable version either.
Not chosen:
yanking only old `-rc` versions,
and no automatic step.
The work is [issue 6361](https://github.com/Aquaticats/Monochromatic/issues/6361).

### What a yank does to our other crates and to candidates

Asked by the session "Crate release yank and library GitHub alphas" and answered between about 20:45 and 21:34 -05:00
on the same day.

- **A version that another crate of ours pins:**
  "Yank all,
  as built.
  Us asking for exact version is fine too - what we should do is to update both sides."
  So nothing is kept back for a pin.
  The wait command names each crate that still asks for a yanked version,
  and that crate is released next.
  Not chosen:
  keeping a version while the newest release of another crate asks for it.
- **A release candidate:**
  "Leave the newest stable (Recommended)".
  A candidate yanks older candidates and older stable versions,
  but not the newest stable one;
  the next stable release yanks that.
  Not chosen:
  yanking it too.
- **The cargo login a yank needs:**
  "When a release needs it (Recommended)".
  This computer has none,
  so the first release that goes to crates.io asks for `cargo login` with a token of the yank scope.

### Libraries get GitHub releases too

"Teach the pipeline",
against the recommendation to wait until somebody outside uses the notification library.
A library's alpha gets a tag and a release page with its source package,
so that a project outside this repository can name a version.
The notification library is the first,
and every library here can use the same way.

## The music player

The session of the music player records these in `package/music-player/design/decisions.md`.

- **The next release:**
  "After those pieces (Recommended)".
  It goes out once the four pieces named in the question are on `main` and tested together.
  The question gave one wrong reason:
  it said that trials on the owner's Mac need that release,
  while the release does not sign the Mac app at all.
  The owner was told so in a later question the same evening.
- **The place in a song after the phone itself restarts:**
  "Skip it,
  say this is something we won't bother to make right or wrong."
- **Trials with real hardware:**
  "I don't exactly have wired headphones...but you already did the scenarios in vms,
  right?
  If so,
  good enough,
  if not,
  do it."

## The 860 drive

"Failures only (Recommended)".
`mount-860.service` tells about a failed unlock and a failed mount through this repository's notification package,
on a channel named "860 drive",
and says nothing when the mount worked.
What the question said it costs:
the unit then needs Node and this repository's checkout,
and without either a failure stands only in the journal.
Not chosen:
all four messages,
none,
and leaving `notify-send` in the unit.

"Install it,
show a sample (Recommended)",
the same evening:
the changed unit was installed at 21:35 with the owner's key,
and one sample notice was posted on the channel.

## Reports to other projects

The question was whether a session may post the finished drafts under the owner's account.
The owner typed:
"I believe ALL of them need some form of editing and updates first?
Agents rarely get drafts compliant to all the rules,
from us and from the projects."

So no draft counts as finished.
Each is brought up to date first,
against the project's newest version,
the project's rules and this repository's rules,
and the owner sees its text before anything is posted.
Nothing was allowed to be posted by this answer.
It is about the issues
[546](https://github.com/Aquaticats/Monochromatic/issues/546),
[547](https://github.com/Aquaticats/Monochromatic/issues/547),
[548](https://github.com/Aquaticats/Monochromatic/issues/548),
[549](https://github.com/Aquaticats/Monochromatic/issues/549),
[550](https://github.com/Aquaticats/Monochromatic/issues/550),
[551](https://github.com/Aquaticats/Monochromatic/issues/551),
[552](https://github.com/Aquaticats/Monochromatic/issues/552),
[557](https://github.com/Aquaticats/Monochromatic/issues/557),
[605](https://github.com/Aquaticats/Monochromatic/issues/605),
[606](https://github.com/Aquaticats/Monochromatic/issues/606),
[608](https://github.com/Aquaticats/Monochromatic/issues/608) and
[609](https://github.com/Aquaticats/Monochromatic/issues/609).
The draft for Open Code Review
([1132](https://github.com/Aquaticats/Monochromatic/issues/1132)) stays with the owner to post,
because that project wants the person who files to state the help of an AI.

## The Apple developer account

"Ask me again on Jan 31st."
The question waits in [the questions](../handover/questions-for-the-owner.md) until 2027-01-31.

## New sessions

"Resume it (Recommended)":
the session "CI setup coverage and rule enforcement" went on in a terminal of its own.
With it the owner said:
"spawn-claude makes the new claude session your child of some sorts,
so don't use that this time."
So the sessions started that evening were started as plain terminals,
in user units of their own.
