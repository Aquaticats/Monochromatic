# @monochromatic-dev/pi-shared-model-pool

The one record of which provider and model each Pi pool runs,
and of the order Pi's virtual writer and reviewer ask them in.

The last members are Ember,
through Vercel AI Gateway (`vercel-ai-gateway/meta/muse-ember-1.1`)
and then through OpenRouter (`openrouter/meta/muse-ember-1.1`).
The router asks them after every other member refuses,
whatever the refusal was,
and keeps them last under every allowance-expiry order
([the owner's correction of 2026-12-19](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#ember-takes-the-overflow-and-the-starter-keeps-no-agent-count)).
Vercel is asked first because two trial runs met no rate limit there
where the same model through Vertex met 72;
[OpenRouter takes what Vercel refuses](../../../doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md#openrouters-ember-is-the-last-member-owner-2026-12-31).
Ember's window and prices are read from Pi's catalog at run time,
never typed in this package.

To move a pool to another checkpoint or tier,
or to change the order,
edit `src/models-the-pi-pools-run.ts` and nothing else:
the packages in "Who reads it" follow at their next build,
and no page repeats the ids.

The owner asked on 2026-12-15 that this list is recorded in one place only
([the owner's words](../../../doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md#the-pool-list-is-written-in-one-place)).
The decisions behind the entries are in
[`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`][record].

## Who reads it

- `package/pi-plugin/rate-limit-fallback`,
  the router:
  the members both virtual selections ask,
  and the names of those selections.
- `package/pi-shared/subagent-driver`:
  the model each of its pools runs,
  the order a run naming no model takes them in,
  and the members a virtual selection's router may reach.
  How many runs a pool takes,
  and why one is closed,
  stay in its own `src/pool-limits.ts`.
- `package/pi-plugin/neuralwatt`:
  the flex tier a pool runs,
  which that plugin adds to Pi's catalog
  ([why no Neuralwatt listing names it](../../../package/pi-plugin/rate-limit-fallback/README.md#order-and-refusal-policy)).

## What it does not reach

- `enabledModels` in `~/.pi/agent/settings.json`,
  which is the owner's own choice of what Pi's model picker shows.
  A pool's model need not be there for a run to use it.
- The checked-in listing snapshot of `package/agent-harness-shared/qwen-token-plan-individual-listing`,
  which records what the Qwen plan serves and not what a pool runs.
  A checkpoint newer than that snapshot needs an entry there,
  because Pi resolves a command line's model before the live listing is read.

## Flex tiers of a Neuralwatt model id

`plainFlexIdOf` and `runsOnAFlexLane` read what a Neuralwatt id says about its flex lane.
Neuralwatt's rate-limit endpoint refuses a tiered id such as one ending in `-flex-10`,
so the router and the driver ask about the lane under its plain id.

## Pi dependency trust

PMQ:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

This package has no dependency at all.

[record]: ../../../doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md
