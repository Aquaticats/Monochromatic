# The evidence of the page beside it

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final;
the owner declares completion.
Written 2026-11-30 by the round that measured it,
and every file here was produced by a command in that round.

Everything here was measured in a disposable home under `~/temp/agent/`,
never in the account's `~/.pi`,
with `@earendil-works/pi-coding-agent` 1.7.0
(`package/agent-harness-shared/advisor/node_modules/.bin/pi`) and no request to any real model:
the driven runs answered from `the-stand-in-model-endpoint-that-answered-the-driven-runs.ts`,
a stand-in that speaks the OpenAI chat-completions protocol over server-sent events.
That endpoint is a stand-in,
and no claim about a real model rests on it.

The fixture the controls ran in was made by `the-script-that-made-the-fixture.ts`:
a throwaway Git checkout holding one stand-in plugin,
a copy of `package/pi-plugin/refresh-before-load`,
and a copy of the driver whose refresh program the plugin runs,
with a home whose `settings.json` has the account's shape
(the stand-in plugin under `packages`,
this plugin under `extensions`).

## The controls

- `control-red-no-extensions-key-help.stdout` and `.stderr`:
  `pi --help --offline --no-session` with the account's shape and no `extensions` key.
  The built file said `OLDER`,
  the committed source said `FIFTH`,
  and the only word is the built file's.
- `the-fixture-state-before-the-green-arm.txt`:
  the checkout's commit,
  the refresh's record,
  and the word each of the source and the built file held,
  read straight after that red run.
- `control-refusal-a-dirty-working-tree-rpc.stdout` and `.stderr`:
  the same settings with the checkout's working tree holding two changed paths under `package/`.
  The refresh refused,
  and its line is the session's one warning.
- `control-green-rebuild-and-reload-rpc.stdout` and `.stderr`:
  the working tree clean again,
  so the refresh rebuilt the stand-in's built file to `FIFTH`,
  showed its line and the plugin's sentence,
  and the reload ran (the stand-in's `session_start` fired again with reason `reload`,
  and its module was not evaluated again).
- `control-green-pi-started-outside-any-repository-rpc.stdout` and `.stderr`:
  the same settings,
  started in a folder this round made with no repository anywhere above it.
  The refresh rebuilt the fixture checkout's built file anyway,
  and the line names that checkout,
  which is the reach the plugin is meant to have.
- `control-green-the-next-start-nothing-to-rebuild.stdout` and `.stderr`:
  the next `pi` start in the same checkout:
  the built file's word,
  and no line about a refresh.

The `.stdout` files are JSONL records of Pi's RPC mode,
one per line,
and the `method: notify` records are the session's lines.
The `.stderr` files hold what the stand-in plugin wrote on its own standard output.

## The reload question

- `reload-probe-the-script-that-measured-it.ts`:
  starts Pi over RPC with a probe extension that only registers a command calling `ctx.reload()`,
  rewrites the stand-in plugin's built `.mjs` behind the running session,
  sends the probe's command,
  and prints every record Pi answered.
- `reload-probe-a-type-extension-is-reevaluated-and-a-built-mjs-is-not.log`:
  what the two modules recorded.
  The TypeScript probe was evaluated again at the reload;
  the built `.mjs` was not,
  and its factory ran again from the module Pi had already imported.

## What a start pays

- `start-cost-interleaved-arms.txt`:
  four rounds of three arms interleaved,
  timed from the spawn of Pi to the answer of its first RPC command,
  with the moment the refresh's own line arrived in the arm that rebuilt a file.

## The driven runs

Each was made with `package/pi-shared/subagent-driver` itself
(`node …/src/drive-pi-subagent.ts`),
against the stand-in model endpoint,
in the fixture checkout:

- `driven-run-nothing-to-rebuild-*`:
  the launcher's own refresh had already run,
  so the plugin's refresh found every file current.
- `driven-run-rebuild-mid-turn-*`:
  one built file older than the checkout,
  and the rebuild landed inside the first turn.
- `driven-run-rebuild-and-reload-inside-the-run-*`:
  the same,
  with the run left up ten seconds after it settled,
  so the reload ran inside the driven session.
  The stand-in plugin's own log is beside the run's `feed.jsonl` and `summary.json`,
  and the Pi standard error the driver kept is there too.

The runs were made with the driver's recursion guard unset in its environment
(`MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`),
because the round that made them runs inside a Pi a driver started,
and the guard is there to stop an agent starting agents without end.

Nothing here lists the home folder or any place outside the fixture and this round's scratch folder.
