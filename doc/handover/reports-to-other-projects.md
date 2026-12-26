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

## Still open

Each text stands in its page under "Text to post" or "Texts to post",
with what was checked.
Each reproduction repository is private until the owner says yes to its report,
and is deleted when the owner says no.

- Posted,
  waiting for the projects:
  [jsonc-parser](https://github.com/dprint/jsonc-parser/issues/95) (fixed on its main branch,
  not released yet),
  hcl-rs ([numbers](https://github.com/martinohmann/hcl-rs/issues/602) and [order of the keys](https://github.com/martinohmann/hcl-rs/issues/603)) and
  [Helix](https://github.com/helix-editor/helix/issues/16591).
  A question from a maintainer goes to the owner before anything is answered.
  Also posted:
  pnpm ([the report](https://github.com/pnpm/pnpm/issues/19361) and [the fix](https://github.com/pnpm/pnpm/pull/19362)),
  [Slint](https://github.com/slint-ui/slint/issues/15766) and
  [json-five](https://github.com/spyoungtech/json-five-rs/issues/28).
  pnpm's automatic reviewers read the fix first,
  and a maintainer only after they approve and its checks are green.
  The branch of the fix is `fix/no-save-refusal-names-young-packages` in `Aquaticat/pnpm`.
- To ask the owner,
  the text of each is final:
  xot ([546](https://github.com/Aquaticats/Monochromatic/issues/546)),
  [toml-eslint-parser](../troubleshooting/toml-eslint-parser-long-strings-overflow-the-call-stack.md) and
  [the declaration plugin of Rolldown](../troubleshooting/rolldown-with-rolldown-plugin-dts-builds-different-javascript-from-the-same-sources.md).
- Open Code Review ([1132](https://github.com/Aquaticats/Monochromatic/issues/1132)):
  ready;
  the owner posts it.
- A question in the question tool holds at most about 2,000 characters,
  the text of the report included;
  a longer one is not shown at all.

The texts and the outputs of the runs are in `~/temp/agent/upstream-reports-brought-up-to-date-2026-12-25/keep`,
which expires a day after its last change;
each text moves into its page when it is ready.
