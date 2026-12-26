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

- Watching for answers.
  Every report the owner said yes to is posted;
  a question from a maintainer goes to the owner before anything is answered:
  hcl-rs ([numbers](https://github.com/martinohmann/hcl-rs/issues/602) and [order of the keys](https://github.com/martinohmann/hcl-rs/issues/603)),
  [Helix](https://github.com/helix-editor/helix/issues/16591),
  [Slint](https://github.com/slint-ui/slint/issues/15766),
  [json-five](https://github.com/spyoungtech/json-five-rs/issues/28),
  [xot](https://github.com/faassen/xot/issues/47),
  [toml-eslint-parser](https://github.com/ota-meshi/toml-eslint-parser/issues/306) and
  [the declaration plugin of Rolldown](https://github.com/sxzz/rolldown-plugin-dts/issues/428).
- pnpm ([the report](https://github.com/pnpm/pnpm/issues/19361) and [the fix](https://github.com/pnpm/pnpm/pull/19362)):
  all checks of the fix pass and both automatic reviewers approved it on 2026-12-26;
  a maintainer has to look at it now.
  The branch is `fix/no-save-refusal-names-young-packages` in `Aquaticat/pnpm`.
- [jsonc-parser](https://github.com/dprint/jsonc-parser/issues/95):
  fixed on its main branch,
  not in a release yet.
- [Open Code Review](https://github.com/alibaba/open-code-review/issues/2487):
  posted by the owner on 2026-12-26.
  The project expects the owner's own understanding in every answer there,
  so no agent answers.
- `hcl-edit` 0.10.2,
  not released yet,
  makes [the heredoc patch](../troubleshooting/hcl-edit-heredoc-dedent.md) needless.

A question in the question tool holds at most 2,000 characters,
the text of the report included;
a longer one is not shown at all.
