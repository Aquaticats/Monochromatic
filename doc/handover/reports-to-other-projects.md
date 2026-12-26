# Reports to other projects

**Written by Claude**,
session for the reports to other projects,
begun on 2026-12-25.
What the owner decided about each:
[the answers](../decision/owner-answers-of-2026-12-25-on-each-report-to-another-project.md).
Nothing is posted before the owner has seen the whole text in the question tool and said yes.

## How each report is made

1. Run the fault on the newest release and on the default branch,
   in a clean container.
2. Read the project's rules and forms as they are that day,
   and search its tracker again.
3. Write the text in the project's own form,
   with only what a run or the source showed.
4. Put the text's own code into a small repository of the owner's account,
   private until the owner says yes,
   whose workflow fails only at the step named "Expected".
5. Let a model of another vendor look for a rule the text breaks,
   through `package/pi-shared/subagent-driver`.
6. Ask the owner,
   one question per report.

A program that was just downloaded or built must not open connections on this computer itself:
the firewall puts a window in front of the owner.
Run it in a container.

## The watch until 2026-12-27T08:00:00-05:00

The owner's words on 2026-12-26 about 06:24 -05:00:
"How are our issues and PRs doing?
Watch them,
act on them for at least the next 24h."

- The user unit `watch-our-filings-in-other-projects` looks every five minutes
  at each open issue and pull request of the owner's account in other projects,
  at the pull requests others opened for them,
  and at releases of `jsonc-parser`,
  `hcl-edit` and `hcl-rs`.
- Its scripts are in `~/temp/agent/watch-our-issues-and-pull-requests-in-other-projects-2026-12-26`,
  and `bash start-watch.sh > keep/last-watch-result.txt` there starts it again;
  when it still runs,
  use `>>`,
  and the script waits for its end.
  `keep/state.json` holds what it has seen,
  so a new start reports what happened in between;
  `keep/events.jsonl` holds every event.
- It ends with 10 when something needs a hand,
  0 at the deadline,
  and 2 when GitHub could not be read for an hour.
- After it ends with 10:
  start it again first,
  then read the event and act.
- How far to act without showing the owner the text first was asked at 06:26 -05:00,
  and the question closed after two hours without an answer,
  which decides nothing.
  Until the owner says,
  checking,
  testing and preparing go on,
  and so do fixes a reviewer asks for on our own pull requests;
  a reply in words waits for the owner.
  Nobody but the owner writes on Open Code Review,
  which wants the poster's own words.
- An open question in the question tool holds back the notice of the watch until it closes:
  ask only when an answer is needed,
  and look at the watch right after.

## Still open

- pnpm ([the report](https://github.com/pnpm/pnpm/issues/19361) and [the fix](https://github.com/pnpm/pnpm/pull/19362)):
  on 2026-12-26 the maintainer rebased the branch,
  added a test of their own and [rejected the one finding of a bot](https://github.com/pnpm/pnpm/pull/19362#issuecomment-8092927784),
  because it came from the made-up reason in a unit test.
  All checks pass;
  the maintainer's approval is what is missing.
  They also say that `release/11` keeps the old message.
  Leave the branch `fix/no-save-refusal-names-young-packages` in `Aquaticat/pnpm` alone:
  the maintainer has pushed to it.
- Fixed by others,
  not merged yet:
  - [Open Code Review](https://github.com/alibaba/open-code-review/issues/2487) by [2488](https://github.com/alibaba/open-code-review/pull/2488),
    which refuses values from 9223372007 on;
    run on 2026-12-26 with our reproduction:
    9223372006 gets the 401,
    larger values are refused with the highest allowed one named,
    and so is one an older version had saved;
  - [the closed server of Helix](https://github.com/helix-editor/helix/issues/16591) by [16592](https://github.com/helix-editor/helix/pull/16592),
    with the guard our page proposes,
    read and not run;
  - [the order of the keys in hcl-rs](https://github.com/martinohmann/hcl-rs/issues/603) by [604](https://github.com/martinohmann/hcl-rs/pull/604),
    run on 2026-12-26 with our reproduction,
    which then prints `a` before `b`.
- Reported,
  no answer yet:
  [numbers in hcl-rs](https://github.com/martinohmann/hcl-rs/issues/602),
  [Slint](https://github.com/slint-ui/slint/issues/15766),
  [json-five](https://github.com/spyoungtech/json-five-rs/issues/28),
  [xot](https://github.com/faassen/xot/issues/47),
  [toml-eslint-parser](https://github.com/ota-meshi/toml-eslint-parser/issues/306) and
  [the declaration plugin of Rolldown](https://github.com/sxzz/rolldown-plugin-dts/issues/428).
- [jsonc-parser](https://github.com/dprint/jsonc-parser/issues/95):
  fixed on its main branch,
  not in a release yet.
- `hcl-edit` 0.10.2,
  not released yet,
  makes [the heredoc patch](../troubleshooting/hcl-edit-heredoc-dedent.md) needless.
- Pull requests of other sessions,
  watched as well,
  none of them answered yet:
  [contour](https://github.com/contour-terminal/contour/pull/2447),
  OpenSnitch ([1728](https://github.com/evilsocket/opensnitch/pull/1728) and [1730](https://github.com/evilsocket/opensnitch/pull/1730)),
  [IVPN](https://github.com/ivpn/desktop-app/pull/720),
  [qBittorrent](https://github.com/qbittorrent/qBittorrent/pull/25497) and
  [apparmor.d](https://github.com/roddhjav/apparmor.d/pull/1329).
  Their checks wait until each project's maintainer lets them run.

A question in the question tool holds at most 2,000 characters,
the text of the report included;
a longer one is not shown at all.
