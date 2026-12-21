# Watching the OdyTTY erase-in-line report and pull request

Open work only:
OdyTTY issue [ghreprimand/odytty#11][issue] and pull request [ghreprimand/odytty#12][pr] are filed,
and two watches wake the coordinating session when a maintainer acts on either.
The report,
its evidence and the posted text are in
[the troubleshooting doc](../troubleshooting/odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md),
section `Filed`.

## What the owner authorized

Asked whether to file under the owner's account,
the owner chose "File issue and PR (Recommended)" on 2026-12-21,
an option whose text said the session "watches both for maintainer replies"
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `The OdyTTY erase-in-line report is filed with its fix`).
That covers filing and watching.
It authorizes no reply:
anything to post on a wake is asked of the owner first.

## The watches

- Units `odytty-11-poller.service` and `odytty-12-poller.service`,
  started 2026-12-21T16:57:19-05:00,
  each ending by 2026-12-22T16:57:19-05:00
  (`POLL_DEADLINE_SECONDS=86400`,
  polling every 300 seconds).
- Each runs `/home/user/temp/agent/poll-issue.ts`,
  the script in the `troubleshooting-doc` skill's section `Watching a filing for a follow-up request`,
  and writes its JSON line to `odytty-<number>-result.json`
  and its log to `odytty-<number>-poller.log`
  in `/home/user/temp/agent/odytty-11-and-12-watch-2026-12-21/keep/`.
- Exit codes:
  10 when a maintainer (owner,
  member or collaborator,
  not a bot or the poster) comments,
  when the issue or pull request stops being open,
  or when its assignees change;
  0 at the deadline;
  2 after 20 failed polls in a row.
- Both paths were tested on 2026-12-21:
  issue #7 with `POLL_BASELINE=none` exited 10 on the owner's comment,
  and issue #11 with a 15-second deadline exited 0 with `{"trigger":"deadline"}`.
- What it does not see:
  review comments on lines of the pull request's diff and review verdicts,
  which are not issue comments;
  a closed or merged pull request still wakes it.

## On a wake

1.  Read the result file and the comment or change it names,
    then the whole thread.
2.  Report what the maintainer said to the owner.
    Ask the owner before posting anything:
    a reply,
    a change to the pull request,
    or a new commit.
3.  When the work is done,
    or the owner cancels it,
    stop what is still running:
    `systemctl --user stop odytty-11-poller.service odytty-12-poller.service`.
4.  At the deadline with no wake,
    ask the owner whether to watch longer.

[issue]: https://github.com/ghreprimand/odytty/issues/11
[pr]: https://github.com/ghreprimand/odytty/pull/12
