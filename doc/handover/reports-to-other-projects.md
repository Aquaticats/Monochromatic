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

- In front of the owner:
  jsonc-parser ([549](https://github.com/Aquaticats/Monochromatic/issues/549)) and
  hcl-rs,
  numbers ([552](https://github.com/Aquaticats/Monochromatic/issues/552)).
- Ready to be asked next:
  hcl-rs,
  order of the keys (552),
  pnpm with its pull request ([557](https://github.com/Aquaticats/Monochromatic/issues/557)),
  Slint ([606](https://github.com/Aquaticats/Monochromatic/issues/606)),
  json-five ([548](https://github.com/Aquaticats/Monochromatic/issues/548)),
  xot ([546](https://github.com/Aquaticats/Monochromatic/issues/546)) and
  [the declaration plugin of Rolldown](../troubleshooting/rolldown-with-rolldown-plugin-dts-builds-different-javascript-from-the-same-sources.md).
- Open Code Review ([1132](https://github.com/Aquaticats/Monochromatic/issues/1132)):
  ready;
  the owner posts it.
- Helix ([608](https://github.com/Aquaticats/Monochromatic/issues/608)) and
  [toml-eslint-parser](../troubleshooting/toml-eslint-parser-long-strings-overflow-the-call-stack.md):
  texts and reproductions made,
  the last check runs.
- A question in the question tool holds at most about 2,000 characters,
  the text of the report included;
  a longer one is not shown at all.

The texts and the outputs of the runs are in `~/temp/agent/upstream-reports-brought-up-to-date-2026-12-25/keep`,
which expires a day after its last change;
each text moves into its page when it is ready.
