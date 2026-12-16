# Optique removal handover

> References below this note that no longer resolve in the tree.
> Each entry gives the value that identifier has now:
> `package/cli/mutation-test/package.json` is now `package/mutation-test/cli/package.json`
> (2026-10-29 `113633b259`).

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/dev-script/watch-restart` is now `package/watch-restart/cli`;
> `package/dev-script/backup-path` is now `package/backup-path/cli`;
> `package/dev-script/task-util` is now `package/monorepo-task/core-exec`;
> `package/build-tool/css` is now `package/css/cli`.

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/module/token-count` is now `package/llm/token-count`;
> `package/module/image-diff` is now `package/llm/image-diff`.

> Moved 2026-10-29 by the generic package category elimination
> (`doc/planning/generic-category-elimination.md`);
> paths and names below this note are historical:
> `package/cli/fy` is now `package/fy/cli`;
> `package/cli/git-clone-size` is now `package/git-clone-size/cli`;
> `package/cli/mutation-test` is now `package/mutation-test/cli`;
> `package/cli/mvm` is now `package/mvm/cli`;
> `package/cli/vmsync` is now `package/vmsync/cli`.

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json` (renamed 2026-12-14 in `f6f0e0ef8b`).
This page keeps the name of its time.

## Status

Planning and user grilling are in progress.
No parser implementation or consumer migration is authorized until the user confirms shared understanding.

Keep this handover current when requirements,
decisions,
evidence,
rejected designs,
or the next action change.

## User intent

- Replace Optique with a repository-owned parser based on Valibot.
- Migrate existing Optique consumers,
  except `package/git-policy/cli/`.
- Include the paused consumer under `package-paused/dev-script/inference-canary/`.
- Do not expand this migration to handwritten parsers that do not use Optique.
- Preserve historical troubleshooting records,
  marking superseded recommendations where appropriate rather than deleting durable evidence.
- Settle observable parser results and grammar before choosing implementation architecture.
- Ask one decision question at a time.
- Demonstrate every concept in an option comparison with a concrete sketch.

## Settled scope

The active workspace has thirteen non-cli-git manifests declaring an Optique dependency.
`package/cli/mutation-test/package.json` has no matching source import and appears to contain stale dependencies.

Current non-cli-git source imports occur in twenty-one TypeScript files across these consumers:

- `package/build-tool/css/`
- `package/claude-code-plugin/source/`
- `package/cli/fy/`
- `package/cli/git-clone-size/`
- `package/cli/mvm/`
- `package/cli/vmsync/`
- `package/dev-script/backup-path/`
- `package/dev-script/task-util/`
- `package/dev-script/watch-restart/`
- `package/module/image-diff/`
- `package/module/token-count/`
- `package/pi-plugin/spawn/`

`package/test-fixture/oxlint-no-restricted-syntax/` also imports Optique as a lint fixture.
The migration must replace that fixture without changing the rule it tests.

`package/git-policy/cli/` is explicitly out of scope,
including concurrent work replacing its parser.
Do not edit,
move,
or absorb that work into this migration.
Optique catalog and lockfile entries may therefore remain while cli-git still needs them.
Since cli-git dropped Optique (2026-07-15 `be3c522375` dropped it from the management facade),
the entries remain only for the thirteen manifests listed here and the paused consumer,
so no outside dependency holds them open.
Success is no Optique dependency or import outside cli-git,
not zero repository-wide string matches.

Re-measured 2026-11-10 at `ac6f5822b1`:
same thirteen manifests,
same twenty-one consumer files,
and `package/git-policy/cli/` holds no Optique reference in its manifest or source.
`package/mutation-test/cli/` still declares both packages with zero imports,
so it is removable without waiting on the parser design.

## Current result-shape proposal

The user prefers a command grammar whose structured options precede a required `--` separator.
Every token after the separator is captured without option interpretation:

```text
image-tool compare
  [-p, --provider voyage|gemini]
  [-t, --tag <TAG> [<TAG> ...]]
  [--json]
  -- <1> <2> [<3> ...]

image-tool cmp ...    hidden alias for compare
```

The proposed successful result is:

```ts
{
  commandPath: ['compare'],
  trailingArguments: ['a.png', 'b.png'],
  provider: 'voyage',
  tags: ['release', 'nightly'],
  json: true,
}
```

The proposed static shape is:

```ts
type CompareArgs = Readonly<{
  commandPath: readonly ['compare'];
  trailingArguments: readonly [string, string, ...string[]];
  provider?: 'voyage' | 'gemini';
  json?: true;
  tags?: readonly [string, ...string[]];
}>;
```

Valibot `1.4.2` can represent the non-empty tuple tail directly:

```ts
const trailingArgumentsSchema = v.tupleWithRest(
  [
    v.string(),
    v.string(),
  ],
  v.string(),
);
```

This proposal deliberately avoids assigning semantic field names to tail positions.
The parser should preserve tail order and accept dash-led values after `--` verbatim.
The command alias `cmp` should canonicalize to `commandPath: ['compare']` and remain absent from generated help.

## Settled result-shape decisions

- `provider` is omitted when `--provider` is absent.
  The parser does not choose a provider or implement the command's business policy.
- `trailingArguments` preserves a schema-constrained tail after `--`.
- Commands accept arguments only through a required `--` separator.
  Options occur before it;
  every later token is preserved as tail data without option interpretation.
- The shared parser has no named-positional feature.
  Commands without arguments require no separator.
- Each command's syntax-level Valibot schema defines its tail cardinality.
- Presence flags use absent-or-`true` rather than always-present booleans.
- Collection-valued option output uses an optional non-empty tuple.
  For example,
  absent `--tag` omits `tags`,
  while one valid occurrence can produce `tags?: readonly [string, ...string[]]`.
- Repeating `--tag` is invalid.
  Output cardinality does not imply repeated option occurrences.
- One `--tag` occurrence consumes one or more plain argv tokens until the next option or final `--`.
  A dash-led token ends the collection and is interpreted as an option.
  Dash-led tag values are not supported by this syntax.
- Every declared option may occur at most once,
  regardless of whether repeated occurrences use the same spelling or different aliases.
  Duplicate scalar,
  presence,
  and collection-valued options are usage errors;
  no occurrence silently overrides or merges another.
- Valued options accept only separate value tokens.
  Joined long values such as `--provider=voyage` and attached short values such as `-pvoyage` are unknown options.
  Scalar and variadic options use the same separation rule.
- Short aliases must occupy exact argv tokens.
  Clusters such as `-jq` and `-jqp` are unknown options even when each character names a declared alias.
- Long options match exact declared aliases only.
  Unambiguous prefixes and fuzzy corrections are not accepted syntax;
  they may appear only as non-executing diagnostic suggestions.
- Result cardinality preserves syntax:
  zero-or-one uses `value?: T`,
  zero-or-many uses `values?: readonly [T, ...T[]]`,
  and one-or-many uses `values: readonly [T, ...T[]]`.
- Generated help uses display-only metavars for tail positions and rest values.
  Metavars improve usage and missing-value diagnostics but never become result keys.
- A commandless CLI is a root leaf and has no `commandPath` property.
  The parser never invents a program-name path absent from argv.
- Subcommands may nest to arbitrary declared depth,
  as in `cat calico meow --loud`.
- Intermediate command nodes are routing-only.
  Only the innermost leaf command may declare options or a trailing-argument tail.
- Command-bearing results flatten canonical command tokens into a readonly non-empty `commandPath` tuple.
  Leaf options and `trailingArguments` remain top-level properties.
  A single-level command uses `commandPath: readonly ['compare']`;
  nested syntax can use `commandPath: readonly ['calico', 'meow']`.
- Hidden aliases canonicalize their own path segment before output.
- Each leaf may apply a whole-result Valibot schema after field parsing
  to validate relationships across supplied options and trailing arguments.
  This schema may transform values while preserving declared field layout,
  but may not rename,
  nest,
  remove,
  merge,
  add,
  or default result fields.
  It may not consult external state.
  Failed relationship checks are parser failures with status 2.
- Syntax schemas are synchronous only.
  Async Valibot schemas are rejected during definition validation;
  async work begins after successful parsing.
- `--help` and `-h` produce contextual help at the root,
  every intermediate route,
  and every leaf.
  They are exact reserved parser controls and never appear
  in an application success value or reach the application handler.
- A control-position help spelling is exclusive:
  combining it with an option,
  another command token after it,
  or a trailing-argument separator is a usage error.
  Command tokens before it select the help context and do not count as a combination.
- Literal `--help` and `-h` tokens after the trailing-argument separator remain data under the settled separator rule.
- Contextual help writes to stdout and settles with status 0.
  Parser usage and validation failures write every independently recoverable diagnostic
  followed by full contextual help to stderr and settle with status 2.
  Grammar issues are ordered by argv token index,
  tail issues follow option-region issues,
  and independent Valibot issues preserve schema order.
  Recovery proceeds only from known token boundaries and never reinterprets input to manufacture cascades.
  Failure help uses the deepest canonically resolved command route,
  even when argv used aliases.
  Neither path invokes the application handler.
  Application failures retain their own status and output policy.

## Unresolved result-shape decisions

No known result-shape decision remains open.
Other grammar and diagnostic decisions remain open.

## Architecture discussion

Three implementation models were demonstrated but not selected:

- CLI descriptors containing Valibot schemas.
- A Valibot result schema plus separate token bindings.
- CLI metadata attached to Valibot schemas.

The grammar and successful result interface are now sufficiently settled to revisit the module seam.
A thin wrapper that merely calls `v.parse` has no reason to exist.
The owned module must earn its keep by compiling and enforcing argv grammar around Valibot validation.

Candidate owned responsibilities are:

- validate and compile command-tree definitions once;
- route exact canonical commands and aliases into a `commandPath`;
- enforce routing-only intermediate nodes and leaf-only options;
- scan exact option tokens,
  separate values,
  variadic option values,
  duplicate occurrences,
  and the required trailing separator;
- assemble syntax-preserving result cardinality and omission;
- invoke synchronous Valibot schemas at the correct token boundaries;
- map Valibot issues to argv indices,
  spellings,
  metavars,
  and deterministic aggregated diagnostics;
- generate contextual help for every route;
- gate application dispatch and implement stdout/status 0 help plus stderr/status 2 failures.

Valibot remains the value and relationship validation engine behind this grammar seam.
It is not the whole parser.

The user accepted this value proposition and module seam.
`compileCli(definition)` is the deep core:
it validates and compiles grammar,
precomputes routing and help,
and returns pure parsing and rendering behavior.
A process adapter such as `runCli` owns argv and stream integration plus application dispatch gating.
The application callback receives only successful syntax results.

## Speculative representations beyond the first three

The user suspects a materially better definition model than all three demonstrated options.
That suspicion is credible.
The first comparison treated a handwritten whole-result schema as inevitable,
which created duplication that the compiler may be able to eliminate.
No representation below is accepted yet.

### Leading speculation: grammar algebra with derived schema

Make an owned grammar algebra the only source of argv structure.
Each field constructor contributes:

- token grammar;
- help metadata;
- occurrence cardinality;
- a synchronous Valibot value schema;
- its inferred output field type.

`compileCli` derives the leaf result type and synthesizes whole-result Valibot validation.
The user never repeats the assembled object shape.

```ts
const meow = leaf({
  options: {
    volume: valueOption({
      names: ['--volume'],
      metavar: 'LEVEL',
      description: 'Volume from 0 to 10.',
      schema: v.pipe(
        v.string(),
        v.transform(Number,),
        v.number(),
        v.minValue(0,),
        v.maxValue(10,),
      ),
    },),
    tags: variadicOption({
      names: ['--tag'],
      metavar: 'TAG',
      description: 'One or more tags.',
      itemSchema: v.string(),
    },),
    loud: presenceOption({
      names: ['--loud'],
      description: 'Use loud output.',
    },),
  },
  trailingArguments: trailing({
    items: [
      {
        metavar: 'FIRST-SOUND',
        schema: v.string(),
      },
      {
        metavar: 'SECOND-SOUND',
        schema: v.string(),
      },
    ],
    rest: {
      metavar: 'ADDITIONAL-SOUND',
      schema: v.string(),
    },
  },),
},).check(
  v.check(
    function loudHasVolume(result,) {
      return result.loud !== true
        || result.volume !== undefined;
    },
    '--loud requires --volume.',
  ),
);

const catGrammar = program({
  name: 'cat',
  commands: {
    calico: route({
      aliases: [
        {
          name: 'c',
          hidden: true,
        },
      ],
      commands: {
        meow,
      },
    },),
  },
},);

export type CatCliResult = CliOutput<typeof catGrammar>;

export const catCli: CompiledCli<CatCliResult> = compileCli(catGrammar,);
```

The intended derived leaf member is:

```ts
type MeowCliResult = Readonly<{
  commandPath: readonly ['calico', 'meow'];
  volume?: number;
  tags?: readonly [string, ...string[]];
  loud?: true;
  trailingArguments: readonly [string, string, ...string[]];
}>;
```

The compiler can synthesize a Valibot object schema internally from public constructors:

- scalar value option becomes an optional entry whose output is `v.InferOutput` of its value schema;
- presence option becomes an optional literal-`true` entry;
- variadic option maps its item schema over a grammar-enforced non-empty tuple;
- trailing items and rest schemas derive the exact output tuple;
- canonical route nodes derive the literal `commandPath` tuple;
- `.check(...)` contributes shape-preserving whole-result validation without a duplicate object schema.

This is not arbitrary parser-combinator composition.
It is a closed owned algebra that compiles into one immutable grammar AST.
The internal AST may resemble descriptor-first design,
but callers no longer maintain a parallel whole-result schema.

Why it may beat the first three designs:

- unlike descriptor plus `resultSchema`,
  it does not repeat field layout;
- unlike schema plus bindings,
  grammar cardinality and output cardinality come from one field node;
- unlike Valibot metadata,
  it does not inspect arbitrary schema wrappers or depend on beta metadata;
- unlike an Optique-compatible algebra,
  it exposes only repository-approved grammar forms.

### Variant: result-first grammar field wrappers

Another possibility is to make owned field wrappers feel schema-first without attaching metadata to arbitrary schemas:

```ts
const meow = cliLeaf({
  volume: cliValue({
    names: ['--volume'],
    schema: volumeSchema,
    metavar: 'LEVEL',
  },),
  tags: cliVariadic({
    names: ['--tag'],
    itemSchema: v.string(),
    metavar: 'TAG',
  },),
  loud: cliPresence({
    names: ['--loud'],
  },),
  trailingArguments: cliTrailing({
    items: [firstSound, secondSound],
    rest: additionalSound,
  },),
},);
```

Each wrapper is an owned grammar node containing a Valibot schema,
not itself a Valibot `BaseSchema`.
`compileCli` recognizes only these owned nodes.

Do not implement grammar nodes as custom Valibot schemas without a source prototype.
The installed Valibot `1.4.2` `BaseSchema` protocol exposes `~run` and `~standard` as internal members.
Depending on that protocol would recreate the coupling rejected in the metadata design.

This variant may simply be a naming and layout form of the leading grammar algebra.
Its value is worth testing through real declarations before treating it as a separate architecture.

### Variant: compiled argv codec

The compiled result could expose a schema-like codec from argv to syntax output:

```ts
const catCli = compileCli(catGrammar,);

const parsed = catCli.parse(argv,);

// Speculative only:
const argvSchema: StandardSchemaV1<readonly string[], CatCliResult> = catCli.schema;
```

This would make the entire grammar composable as a schema from `readonly string[]` to the inferred result.
It could support consumer pipelines after syntax parsing.

Risks:

- help requests and aggregated provenance diagnostics are not ordinary value-validation failures;
- a Valibot-compatible implementation may require internal schema protocol members;
- schema composition could bypass the process adapter's help and status contracts;
- exposing both `.parse` and `.schema` may create two public seams.

Treat the codec as an optional adapter only if a prototype can use
public Standard Schema contracts without weakening parser controls.
It is not the leading core representation.

### Variant: event grammar as an internal implementation

The scanner could emit a provenance-preserving event stream before result assembly:

```ts
type CliEvent =
  | Readonly<{ kind: 'command'; tokenIndex: number; canonical: string; }>
  | Readonly<{ kind: 'option'; tokenIndex: number; key: string; spelling: string; }>
  | Readonly<{ kind: 'value'; tokenIndex: number; optionKey: string; value: string; }>
  | Readonly<{ kind: 'separator'; tokenIndex: number; }>
  | Readonly<{ kind: 'trailing'; tokenIndex: number; value: string; }>;
```

A reducer would apply field schemas,
assemble the syntax result,
and aggregate diagnostics using original token provenance.
This may simplify deterministic recovery and error ordering.

It is probably an internal representation,
not a user-facing definition model.
Users should declare grammar roles,
not construct parser events.

### Variant: handler-first leaf modules

A leaf could optionally bundle its application handler:

```ts
const meowModule = leafModule({
  grammar: meow,
  run: async function runMeow(value,) {
    // Application work.
  },
},);
```

This can remove external dispatch boilerplate,
but it must remain a layer above independently parseable grammar.
Making handlers the grammar source would couple application work to parser tests and weaken the accepted seam.
Do not use this as the core representation.

### Prototype gates before selecting a representation

The leading grammar-algebra idea needs evidence before becoming the public interface.
A future prototype should prove:

- nested canonical paths infer literal readonly tuples;
- scalar transforms infer transformed optional values;
- presence options infer absent-or-`true`;
- variadic options infer optional non-empty readonly tuples;
- trailing item and rest schemas infer required readonly tuples;
- hidden aliases do not widen canonical path literals;
- cross-field checks receive the synthesized leaf type without annotations;
- shape-changing checks or defaults cannot enter syntax declarations;
- async schemas fail definition validation;
- exported grammars compile under `--isolatedDeclarations` with explicit `CompiledCli<Result>` annotations;
- implementation uses public Valibot constructors and parsing methods only;
- no user-written whole-result object schema is required;
- scanner events retain token provenance for aggregated diagnostics;
- root leaf,
  nested command,
  variadic option,
  and required-tail fixtures all exercise the same interface.

Representative prototype consumers should include:

- a root leaf such as `package/module/token-count/`;
- a subcommand CLI such as `package/cli/mvm/` or `package/cli/vmsync/`;
- a variadic forwarding CLI such as `package/dev-script/watch-restart/` or `package/cli/fy/`.

The prototype is a design probe,
not authorization to implement or migrate packages.
Do not finalize package names or exported interfaces before these gates pass.

## Existing consumer constraints

Current consumers exercise:

- named and repeated options;
- presence flags and defaulted options;
- required,
  optional,
  and repeated positional arguments;
- subcommands and hidden aliases;
- generated help;
- integer conversion and picklists;
- command-tail forwarding through `--`;
- mapping parser output into discriminated command-path unions.

Current unseparated positional syntax will not survive unchanged.
The repository controls these contracts and rejects named positionals as a parser design.
Do not add compatibility shims for existing positional forms.
The plan must distinguish this intentional interface change from accidental parser regressions.
Before migration,
each in-scope CLI needs executable grammar fixtures for accepted input,
rejected input,
help,
`--`,
repetition,
defaults,
and output shape.

## Durable design principles

- Parsing is pure and does not read or mutate `process`.
- Help and failures are structured parse outcomes before rendering.
- Process argv access,
  stream writes,
  and exit-code policy sit at an entrypoint adapter.
- Valibot owns runtime value and relationship validation plus output typing.
- The module owns command-tree compilation,
  argv token grammar,
  syntax-result assembly,
  contextual help,
  diagnostic projection,
  and application dispatch gating.
  Merely forwarding a value to `v.parse` is explicitly insufficient.
- `compileCli` is the core seam.
  It compiles definitions once and returns pure grammar behavior.
  `runCli` is a process adapter,
  not the parser core.
- Syntax-level Valibot schemas may transform values and change their runtime representation.
  For example,
  `cpus: '4'` may become `cpus: 4` while retaining the same field in the syntax result.
  Invalid transformed values remain parser failures with status 2.
- The parser reports schema outputs and structural absence.
  Every absent option is omitted from the syntax result.
  CLI-layer schemas may not supply defaults,
  and the parser may not add `undefined`,
  empty collections,
  or false sentinels for absence.
  Effective defaults belong to consumer-owned shape conversion or application logic.
  The parser does not choose domain defaults or perform business logic.
- Canonical business-shape conversion uses a consumer-owned Valibot schema to parse the syntax result again:

  ```ts
  const options = v.parse(commandOptionsSchema, parsed.value,);
  ```

  The second parse is for invasive shape changes such as semantic renaming,
  rearranging tuple elements into named fields,
  changing nesting,
  or otherwise reorganizing the parser result.
  Routine value conversion does not require a second parse.
- Leaf-level whole-result validation may enforce CLI-contract relationships before application dispatch.
  It preserves syntax-derived shape and cannot perform external-state or business-policy checks.
- The owned parser exposes no Optique-compatible parser-state generic surface.
- Consumer and parser tests cross the same public interface.
- Unknown options are rejected before `--` and preserved after `--`.
- Plain tokens before `--` are valid only while a declared variadic option is consuming values.
- Option occurrence identity is canonical across aliases,
  so `-p` followed by `--provider` is a duplicate.
- Option tokens contain one exact declared spelling only;
  values always occupy following argv tokens,
  short aliases never cluster,
  and long aliases never abbreviate or autocorrect.
- Every argument-bearing command uses a required separated tail;
  named positionals and optional-separator compatibility paths are forbidden.
- Tail metavars are presentation-only metadata.
  Parser output remains `trailingArguments` regardless of displayed role names.
- Hidden aliases parse to canonical command-path segments and do not render in help.
- Intermediate subcommands own no options or arguments;
  only the innermost command is a leaf parser.
- Root leaves omit `commandPath`;
  command paths exist only for command tokens supplied in argv.
- Nested subcommand grammar is required and cannot have a fixed depth limit.
- Command results are flat:
  `commandPath` preserves routing syntax while leaf options and trailing arguments stay at the result root.
- Help and parser failures are handled before application dispatch.
  The application receives neither controls nor parser-failure outcomes as business input.
- Parser controls use stdout and status 0;
  parser failures use stderr and status 2.
  Every parser failure appends full contextual help after the diagnostic
  rather than printing a separate help-command hint.
  Application status 1 remains distinguishable from invalid invocation.
- Syntax parsing accepts synchronous Valibot schemas only.
  Async schemas fail definition validation.
- Parser failures aggregate all independently provable issues.
  Diagnostics have deterministic argv order,
  full help renders once,
  and recovery-safe scanning must not create secondary interpretations.
- `--help` and `-h` are valid at every route only when no other control-position syntax accompanies them.
  After `--`,
  the same tokens are ordinary trailing data.

## Communication-rule commits

- `82d90270c` added `ODM` so option examples must demonstrate every compared concept.
- `ad0153c2a` removed wording that could excuse an omitted sketch.
- `53903e603` added `OCG` so result cardinality cannot silently determine option occurrence grammar.

## Concurrent worktree state

Independent cli-git work is modifying `package/git-policy/cli/` and `pnpm-lock.yaml`.
Treat these as concurrent user-controlled changes under rule `EC1`.
Do not restore,
stash,
revert,
or include them in this migration's commits.

## Upstream asked for a reassessment

Optique's maintainer commented on commit `4879a44e6a2460ab3c2531744e24a1f2aef27aeb` on 2026-11-12T03:14:38Z,
asking whether this project would reassess Optique on 1.3.6 or on upstream `main`,
"If performance is still a reason for moving away".

What was established that day:

- `doc/research/optique-typo-suggestion-overhead-upstream-record.md` holds the upstream history,
  the release state,
  and a measurement of the old commit parser on each version:
  a thousand-path parse took 2,696 ms on 1.1.1,
  184 ms on 1.3.6
  and 95 ms on the pre-release `1.4.0-dev.2971`.
- `doc/troubleshooting/optique-eager-typo-suggestions-on-positional-arguments.md` holds the cause,
  a standalone script,
  and the workarounds.
- Performance was the recorded reason for one consumer only,
  `package/git-policy/cli/`,
  whose TypeScript wrapper was deleted on 2026-10-13 (`642b6d72cb`).
- The workspace-wide deprecation rests on `doc/decision/cli-arg-validation.md`,
  amended 2026-10-31,
  whose context names `node:util` `parseArgs` adoption and Valibot,
  and no performance reason.
  The measurement therefore bears on none of the reasons that decision records.
- An Optique parse of two tokens cost 0.39 to 0.97 ms across the versions measured,
  and each positional token before a `--` adds about 0.18 ms on 1.3.6.
  Which of the consumers this handover lists pass many such tokens was not checked;
  the section "Existing consumer constraints" names forwarding ones.

Decided by the owner on 2026-11-12:

- The removal plan stays as it is ("Keep the removal plan").
  No reassessment of Optique is scheduled.
- The data reply to the maintainer goes out only after the owner has edited it
  (the option chosen reads "I edit,
  then post").
  The draft is in the troubleshooting doc;
  no agent posts it.
- Nobody for this project reported the cost upstream before 2026-09-28
  (the option chosen reads "No,
  nobody reported it").

Further instructions from the owner on 2026-11-12,
in order:

- "dahlia could be someone useful.
  Be maximally coorperative and do everything dahlia asked and might ask."
- "Still do everything we need to do to ask dahlia questions correctly on top of that.
  This is an addition,
  not a change of course."
- "Feel free to make new gh repos in my `Aquaticat` gh account for minimal reproductions."

What those add:

- Reproducers the maintainer can run as they are,
  on Node,
  Deno and Bun,
  against an npm version or a source checkout.
- Each new upstream finding written up as its own report under `doc/troubleshooting/`,
  with a draft in the form upstream's tracker uses.
  Two were found on 2026-11-12:
  every option probe on the unreleased 1.4 line pays for short-option scoping,
  and the input trace copies its whole map for each recorded token on every version.
- A fix prototyped locally for the input trace only.
  Upstream accepts AI-assisted pull requests only for accepted issues,
  so no patch is sent before an issue is accepted.
- Reproduction repositories under the owner's account,
  created private,
  made public only when the owner says.

Open:

- Which further questions go to the maintainer.
  The owner's instruction on 2026-11-12:
  "You're supposed to put on your statistician and mathmatician and software engineer's hats
  to resolve questions we can resolve first."
  So each drafted question is first answered here by analysis,
  measurement or source reading where that is possible,
  and only what is left is offered for sending.
  The drafted questions are in
  `/var/mnt/encrypted/temp/agent/optique-session-2026-11-12/optique-questions-for-maintainer-2026-11-12.md`,
  which is scratch and not committed
  (its first copy under `${HOME}/temp/agent` was gone after the reboot of 2026-11-13).

### State on 2026-11-13T09:45:00-05:00

Nothing has been sent upstream by this project beyond the owner's own two short comments.
Upstream moved on its own from this repository's public documents:

- The owner answered the maintainer on the commit at 2026-11-12T13:52:56Z:
  "Looking.
  ETA:
  In 24h with 90% certainty."
  and again at 2026-11-13T14:27:49Z:
  "Sorry,
  I had some issues with my machine.
  New ETA:
  in 72h with 80% certainty."
  That runs to 2026-11-16T14:27:49Z.
- The maintainer opened upstream issue 1120 at 2026-11-13T08:16:37Z,
  citing the research record and the short-option document at commit `249bbf19ea`,
  and pull request 1121 for it at 2026-11-13T10:10:30Z.
  Issue 1120 names the input-trace copy and puts it outside its own scope.
- The maintainer merged pull request 1121 at 2026-11-13T15:37:30Z as commit `d26f1a24`,
  which closed issue 1120.
  The merge commit's tree is that of the branch head `a175cdb7` this project measured,
  so those figures are figures for `main` as of the merge.
  Checked afterwards the same day:
  upstream has no open pull request,
  no issue newer than 1120,
  and no commit on `input-trace.ts` since 2026-05-14.
  The documents and the reply draft now say the pull request is merged.

Decided by the owner on 2026-11-13,
each in answer to a question that gave the options:

- When to answer the maintainer:
  "Wait for the review".
- The input-trace patch,
  asked whether to raise it in the reply,
  open an issue,
  open a discussion or keep it here:
  "Keep it local for now.
  I want to have everything figured out ourselves before giving replies.
  And I've already said my ETA had changed to 72h from now."
  An agent then took the patch paragraph out of the reply draft,
  and the owner corrected that:
  "I only said to "keep it **local** for **now**",
  which means it can be in the draft."
  So the draft carries it,
  and nothing about the patch is filed or posted before the owner posts the reply.
- The reproduction repository,
  told that its first commit carries the account's own address:
  "Make public as it is".
  Done at 2026-11-13T14:41:43Z.
- One further item,
  held back from this repository:
  the owner's decision on it is recorded in a local file,
  `${HOME}/temp/agent/optique-2026-11-13/held-back-item-notes.md`,
  which is not committed.
- The research record's status line,
  which read "complete" on the word of the session that wrote it:
  "No.
  It was not complete.
  At the very least it should have said I haven't approved it as complete."
  and "You marking it Status:
  complete probably caused dahlia to pre-emptively work more than what the information at that time called for.
  And it might have also created extra work for dahlia."
  The line now says the owner has not approved it,
  and the reply draft holds a placeholder for whether to tell the maintainer.
- Two rule changes that came of this session's missteps,
  both chosen by the owner from proposals:
  rule `VR2` in `AGENTS.md` now covers answers as well as requests,
  and a new rule,
  `SGO`,
  reserves "complete",
  "final" and "approved" for the owner and has agents mark their documents and reports otherwise,
  saying what was done and checked,
  by whom,
  and what is open.
  The Optique and Deno documents of this work carry that mark.
  The other documents under `doc/` whose status reads "complete" are listed in #6292,
  filed on the owner's answer "Open one issue (Recommended)";
  none of them was changed.

- Upstream issue 1118,
  about PowerShell completion tests exceeding Bun's five-second timeout,
  which the owner took for something this work set off:
  "I believe we're the only ones using Bun 1.3.14,
  so this one has to have been triggered by us.
  And we don't care about support for older versions,
  just like Bun itself doesn't care."
  and "I suspect you tested Bun 1.3.14 anyway,
  which we shouldn't have.
  Even if we did,
  it shouldn't have been counted or marked as a defect."
  What the records show,
  checked on 2026-11-13 by the session that did the work:
  - The issue was opened by upstream's maintainer at 2026-11-12T18:11:19Z.
    It,
    and the two beside it (1116 and 1117),
    name neither this repository nor its owner.
    It reports `mise test` on the maintainer's own branch `bugfiix/docs-build-oom`,
    on Fedora Linux 44.
  - Upstream's `mise.toml` pins `bun = "1.3"`,
    and `mise ls-remote bun` lists 1.3.14 as the newest 1.3 release,
    so `mise test` in upstream's checkout runs Bun 1.3.14 for whoever runs it.
  - This repository's `toolchain.lock.json` held Bun 1.4.4 at the commit before the issue (`07597bdd20`) and holds it now.
  - No measurement or run record of this work names 1.3.14;
    the scratch files that do are copies of upstream's issues 1116 and 1118
    and the review reports that quote them.
    The records show Bun 1.3.0,
    in the prototype's work image,
    whose first Bun log is dated 2026-11-12T15:02:28-05:00,
    about two hours after the issue;
    and Bun 1.4.4 on 2026-11-13.
  - This repository's public Optique documents,
    as of the commit before the issue,
    say nothing about Bun tests or PowerShell.
  So nothing found ties the issue to this work.
  Not established:
  what the session did before its context was summarised,
  beyond what those records hold;
  and why the maintainer ran the suite that day.
  What was wrong on this side is the Bun 1.3.0:
  the prototype's image pinned it with no reason given,
  the session ran upstream's suite on it on 2026-11-13,
  and wrote the failing-test counts into a public document.
  That is an old version,
  the failures are no finding about upstream,
  and nothing about them is to be reported.
  The comparison was run again on Bun 1.4.4 the same day,
  where the patched tree passes the core suite,
  and the document now reports that.
  Rule `PIN` in `AGENTS.md` was amended on the owner's choice:
  test on current releases only,
  and an older one's failures are no defect.
- The two per-token copies the input-trace patch leaves,
  in `multiple()` and `argument()`,
  asked whether to prototype fixes for them before the reply,
  describe them in the reply as profiled and not fixed,
  or leave them out:
  "Prototype now (Recommended)".
  A Pi run did it on 2026-11-13,
  named `optique-two-remaining-copies-prototype`,
  on DeepSeek through Neuralwatt,
  with the brief `${HOME}/temp/agent/pi-runs/optique-two-remaining-copies-prototype-prompt.md`.
  It ended after 362 turns with its report given;
  its driver then recorded `driver-failed` on a parse error of its own,
  which another session filed as issue 6295.
  Its feed holds seven commands that reach a network,
  all of them reads,
  and it left no process or container.
  The coordinating session rechecked the two diffs the same day and wrote the result into
  `doc/troubleshooting/optique-input-trace-copies-its-map-for-each-recorded-token.md`,
  section "Prototypes for the two further copies":
  the diff for `multiple()`'s state holds up and is kept as a second patch beside that document,
  with a test and a fix added in the recheck;
  the diff for the token buffer makes alternating option-and-argument input about ten times slower and is not kept.
  The run's clone is deleted;
  its `keep/` folder remains at `${HOME}/temp/agent/upstream-prototype.3lsGY9v7/keep`.
  The agent said this machine's Git wrapper emptied `node_modules` in its throwaway worktrees;
  its feed shows the failed imports and no cause,
  and that was not looked into further.
- Agents at once:
  rule `MXA` in `AGENTS.md` and `doc/handover/agents-at-once-on-this-machine.md` set a cap for the whole machine.
  Count before starting any further Pi run for this work,
  the next review pass included.

Nothing in this section has been approved by the owner as complete or final;
it is one AI session's record of what it did,
checked and left open.

Where each piece stands:

- The reply draft,
  in `doc/troubleshooting/optique-eager-typo-suggestions-on-positional-arguments.md`,
  was rewritten on 2026-11-13.
  It is not to be posted until the independent review is folded in and the open points are settled,
  and then only by the owner after editing it.
- The short-option finding needs no report;
  its document records upstream's issue and this project's measurement of pull request 1121.
- The input-trace finding has its document,
  `doc/troubleshooting/optique-input-trace-copies-its-map-for-each-recorded-token.md`,
  a patch beside it,
  and a draft issue that is not to be filed for now.
  Settled on 2026-11-13 and recorded there:
  the patch removes the largest of three per-token copies and leaves two,
  the state array of `multiple()` and the buffer slice every primitive makes;
  a second patch beside the document removes the first of those,
  rechecked by the coordinating session and reviewed by nobody else,
  and nothing that works was found for the second;
  whether the second patch is offered to upstream is the owner's choice and is not made;
  the patched tree passes upstream's core suite on Bun 1.4.4,
  the current release,
  with no failure;
  and the 1.0,
  1.1 and 1.2 lines grow as 1.3.6 does.
- The reproduction repository `Aquaticat/optique-parse-cost-reproduction` is public,
  at commit `76b15277df53e5577cdc4e67bfeda3b7302b12c6`.
  Three workflow runs fail on their asserting steps.

Open,
to settle before a reply:

- The independent review of the three documents and the patch:
  qwen4-max-preview through Pi,
  run name `optique-input-trace-and-reply-claim-check`,
  started 2026-11-13.
  Its first pass ended after 71 turns and 35 minutes,
  reading the documents as of commit `5a4e07d2e3`;
  its report is `${HOME}/temp/agent/optique-2026-11-13/review-report.md`.
  It recomputed every figure from the raw records and found them to match,
  found the code excerpts verbatim and no defect in the patch,
  and found errors in the prose,
  which were corrected the same day:
  a sentence quoted from upstream issue 989 that is not in it,
  a claim that the trace copy is what separates pull request 1121 from 1.3.6
  (1.3.6 pays for that copy too,
  so the gap is option-scope work),
  the length check misstated in the reply draft,
  and smaller wording and timestamp matters.
  The documents changed after that commit,
  so a second pass over the changes was run on 2026-11-13 by resuming the same session
  (run folder `optique-input-trace-and-reply-claim-check-2`,
  27 turns and 17 minutes,
  reading `main` at `426d33d638`;
  report `${HOME}/temp/agent/optique-2026-11-13/review-report-2.md`).
  It found every new figure to match its record,
  the new source excerpts verbatim,
  and the first pass's corrections all in place.
  Its own findings were small and were corrected the same day:
  a wrong count and two unrecorded statements in the Deno document
  (the two were then run and recorded),
  a sentence there that dated a Deno run without a record
  (replaced by the recorded one),
  and wording that said slightly more than the records in this handover and in the input-trace document.
  Its prompt is `${HOME}/temp/agent/pi-runs/optique-input-trace-and-reply-claim-check-follow-up-prompt.md`.
  A third pass read those corrections,
  commit `2d06b4ae60`,
  by resuming the same session
  (run folder `optique-input-trace-and-reply-claim-check-3`,
  report `${HOME}/temp/agent/optique-2026-11-13/review-report-3.md`).
  It found each correction supported by its record or source,
  the three checks run after the second pass real and run against the patch as committed,
  and nothing in the status lines claiming more than unapproved.
  It found two wording matters,
  corrected the same day:
  a share of the patched parse at 4,000 to 8,000 tokens that was the share of two files,
  given as the share of the two copies
  (the document now gives both the functions' and the files' figures and says the profile cannot do better);
  and a count of scratch files in this handover.
  A fourth pass read the section "Prototypes for the two further copies",
  the second patch and the revised drafts as of commit `758946f3e1`,
  by resuming the same session once the machine was under its agent cap
  (run folder `optique-input-trace-and-reply-claim-check-4`,
  33 turns;
  prompt `${HOME}/temp/agent/pi-runs/optique-input-trace-and-reply-claim-check-fourth-pass-prompt.md`;
  report `${HOME}/temp/agent/optique-two-remaining-copies-recheck-2026-11-13/keep/review-report-4.md`).
  It recomputed every figure of the section from the raw records and found them to match,
  found the vector and the two view fixes correct,
  and found five things,
  all folded in the same day:
  the view's `length` descriptor reported 0,
  so a copy made from a state's descriptors came back empty
  (latent;
  fixed in the patch,
  with a test);
  a sentence that called the `concat` variant's gain "inside the spread" where the figures show a gain;
  no test guarding that descriptor;
  a count of failing tests that differs by runtime;
  and two omissions in the list of what a caller can notice.
  A fifth pass by the same model read the changes made after that,
  which are that fix,
  the timing on Node and Bun,
  and the timing parts rewritten as ratios,
  as of commit `9fd4f0e93e`
  (run folder `optique-input-trace-and-reply-claim-check-5`,
  19 turns;
  prompt `${HOME}/temp/agent/pi-runs/optique-input-trace-and-reply-claim-check-fifth-pass-prompt.md`;
  report `${HOME}/temp/agent/optique-two-remaining-copies-recheck-2026-11-13/keep/review-report-5.md`).
  It recomputed every ratio,
  range,
  count and exponent from the summary of the records and found them to match,
  found the `length` fix correct and guarded by a test that fails without it,
  and found the five earlier findings resolved.
  It raised three things.
  The drafts and "What does not work" gave the slowdown of both fixes over the base
  as if it were the buffer view's own;
  they now give both fixes over the state fix alone,
  and the timing part lists both comparisons.
  A sentence said same-code pairs had medians "within a tenth of 1" where one was 0.82;
  it now gives the two medians and says no such pair was timed on Node or Bun.
  And the view has no `setPrototypeOf` trap;
  that is dismissed,
  because a plain array lets a caller change its prototype in the same way
  and the change reaches only the view it is called on.
  Both wording changes are in commit `65fddfa874`.
- The owner's two corrections of 2026-11-13 on the timing,
  both acted on the same day:
  "Why did you time a thing only on deno and why did you time a thing on deno (to be discontinued software) at all?",
  and "You should always assume the machine doesn't just have you using it and all timings are unpredictable
  and cannot stand on their own and comparative timing is better."
  The arms were then timed on Node 26.13.1 and Bun 1.4.4 as built packages,
  and the section's timing parts and the two drafts now give ratios between arms run in the same round,
  with no absolute time as a finding.
  Deno's own tracker says it is maintained "until October 2027" with bug fixes only (issue 37030 there).
  Asked on 2026-11-13 how far the rewrite should go,
  the owner chose "Everything (Recommended)":
  the three Optique troubleshooting documents,
  the research record and the README of the public reproduction repository are to be recast to ratios,
  with absolute times only as labelled scale,
  and are to say that Deno is maintained only until October 2027.
  That recast is written:
  the short-option and typo-suggestion documents in commit `4721f3722b`,
  the older parts of the input-trace document in `4b98e390ac`,
  the research record in `65fddfa874`,
  each from records already in the evidence archive and with no new measurement.
  The README held no absolute time;
  it gained a paragraph saying what kind of figure it gives and one on Deno's state,
  published as commit `d99a8aec8c937b71749eac1da3a7d5b479c7d132` of `Aquaticat/optique-parse-cost-reproduction`.
  `doc/troubleshooting/deno-run-with-an-npm-import-map-fails-beside-a-package-json.md` gained the same note on Deno.
  Times that remain in milliseconds are labelled as scale,
  quote upstream or commit `4879a44e6a`,
  or sit beside upstream's own estimate of "less than 1ms".
  A sixth review pass by the same model read the recast as of commit `ce2cc36df5`
  (prompt `${HOME}/temp/agent/pi-runs/optique-input-trace-and-reply-claim-check-sixth-pass-prompt.md`,
  run folder `optique-input-trace-and-reply-claim-check-6`,
  20 turns,
  report `${HOME}/temp/agent/optique-two-remaining-copies-recheck-2026-11-13/keep/review-report-6.md`).
  It reported that every ratio,
  growth factor,
  share and exponent it traced reproduced from the archive,
  found every remaining absolute time labelled,
  and found the fifth pass's two wording findings resolved.
  It raised three things,
  all folded in:
  the typo-suggestion document called a comparison of short paths "one run each" where it was seven rounds;
  the note on Deno's state was missing from the research record and the typo-suggestion document;
  and "about 2,600 times" in the research record divides two separate measurements and carried no scale label.
  It could not confirm that the two sides of the agent's 323 shared a process,
  and the research record now says that its report does not say.
  It did not flag the two times the research record gave for the sweep over token length,
  which at that commit were the lowest of the rounds,
  as that section says of its milliseconds;
  they were restated by round afterwards,
  and the later pass checked the restated ones.
- One timing was still on Deno alone after that:
  upstream's pull request 1121,
  which both drafts report.
  It was repeated on 2026-11-13 on Node 26.13.1 and Bun 1.4.4 with every arm a built package,
  seven rounds,
  with the merge's package linked twice as a same-code control.
  A thousand paths after `--`:
  the pull request over `main` before it was 0.72 on Node and 0.73 on Bun,
  and over 1.3.6 it was 1.37 on Node and 1.95 on Bun.
  The input-trace patch on top brings it level with 1.3.6 on Node (0.92) and changes nothing on Bun at that size (1.92),
  so the drafts no longer say the patch closes that gap without naming the runtime.
  The figures are in the short-option and input-trace documents,
  the records in the evidence archive,
  folder `pull-request-1121-on-node-and-bun-2026-11-13`.
  A fresh session of the same reviewing model,
  in a worktree of its own,
  read that measurement,
  what is written from it,
  and every correction made to the recast after commit `ce2cc36df5`,
  as of commit `2907e3a444`
  (prompt `${HOME}/temp/agent/pi-runs/optique-pull-request-1121-on-node-and-bun-claim-check-prompt.md`,
  run folder `optique-pull-request-1121-on-node-and-bun-claim-check-1`,
  82 turns,
  report `${HOME}/temp/agent/optique-pull-request-1121-timed-on-node-and-bun-2026-11-13/keep/review-report.md`).
  It recomputed every added ratio,
  range and count from the raw rounds with its own code and found them correct,
  confirmed against GitHub that `84f95710` is the merge's first parent,
  and found the three sentences drawn from the measurement supported.
  It raised five things,
  all folded in:
  a status note in the typo-suggestion document said its timings ran on Node where its reply draft carries Bun figures;
  two status accounts said the sixth pass "found them to match" where that pass had not flagged the length-sweep times;
  "no further from 1 than the control" overstated a median that lies inside the control's range;
  the draft issue gave a figure for a thousand paths without saying it was the input with no `--`;
  and a pointer named the wrong section for the patch's ratio by size on Bun.
  It also noticed that the reply draft said the core suite passes with the first patch "on Deno and Node"
  where the draft issue said Bun as well;
  the suite record has all three,
  and the reply draft now says so.
  Not reviewed by anyone:
  those last corrections,
  in commits `f8c6a64194` and `4ee9f13bf1`.
  The four documents were loaded as GitHub renders them after the last of those commits,
  and their new links,
  both draft fences and the changed sentences render as written.
  Upstream was read again at 2026-11-13T22:01:52Z:
  `main` is still the merge `d26f1a24`,
  and the commit thread has no comment after the owner's of 14:27:49Z.
  A read earlier that evening found no open pull request and no issue newer than 1120.
- Asked on 2026-11-13 whether the drafts keep their passage on the input-trace patch closing what pull request 1121 leaves,
  now that the Node and Bun timing shows it does so on Node and not on Bun,
  the owner chose "Reply cut,
  issue keeps":
  the passage is out of the reply draft and stays in the draft issue.
  Asked what to do next with the reply draft,
  which ran to 66 lines,
  the owner chose "Tighten the reply first".
  It was tightened at 2026-11-13T17:04:45-05:00 to 44 lines;
  the note before the draft in the typo-suggestion document lists what left it and where each part lives.
  Every figure in it stood in the longer draft.
  A fresh session of the reviewing model read the tightened form as of commit `629e7b84d7`
  (prompt `${HOME}/temp/agent/pi-runs/optique-tightened-reply-draft-claim-check-prompt.md`,
  run folder `optique-tightened-reply-draft-claim-check-1`,
  39 turns,
  report `${HOME}/temp/agent/optique-reply-draft-tightened-2026-11-13/keep/review-report.md`).
  It found no wrong figure and no new one,
  and the owner's choices reflected as recorded.
  Its findings,
  folded in:
  the second patch's ratio did not name what it is a ratio to,
  and a reader could take it as a ratio to `main`,
  which no round measured at 32,000 arguments;
  both drafts now say it is against the first patch alone.
  The buffer copy had lost "that consumes a token".
  The opening called every number a ratio where the closing paragraph quotes two absolute times.
  And the note's list of where each removed part lives was imprecise.
  Weighed and left:
  the second patch's figures are those of the patch before its last change,
  which the linked write-up says and the reply does not.
  Another fresh session of the reviewing model read those corrections as of commit `7771aa14fc`
  (prompt `${HOME}/temp/agent/pi-runs/optique-reply-draft-corrections-claim-check-prompt.md`,
  run folder `optique-reply-draft-corrections-claim-check-1`,
  19 turns,
  report `${HOME}/temp/agent/optique-reply-draft-corrections-check-2026-11-13/keep/review-report.md`).
  It recomputed the ratios they touch from the raw rounds,
  found each correction faithful to the records,
  and found no figure changed.
  It pointed out that the note before the reply still gave its length as 44 where the draft now has 45 lines,
  and that the draft issue's count of places that slice the buffer could be read as fifteen where the write-up says sixteen.
  Both are corrected,
  the second after counting the places in upstream's source at the merge:
  sixteen,
  two of them in `argument()`.
  Not reviewed by anyone:
  those last two changes,
  which alter no figure.
  Next:
  the draft goes to the owner,
  who edits it,
  writes the lines the draft marks as the owner's,
  and posts it;
  the time the owner gave the maintainer runs to 2026-11-16T14:27:49Z.
  The owner's earlier choice that the reply carry the second patch with its costs and the buffer finding still holds in substance:
  the tightened draft names the second patch,
  its gain and that it makes a large state a `Proxy`,
  says the buffer attempt did not work,
  and leaves the detail of both to the write-up it links.
- Asked the same day which of the recheck's results the reply draft should carry,
  the owner chose the second patch with its costs and the buffer finding,
  and not the note about `concat`.
  The draft carries exactly those.
- Asked whether to add two rules to `AGENTS.md`,
  one on reporting timings as ratios and one on which runtimes to measure on,
  the owner chose "Only TVC".
  Rule `TVC` is added,
  with its reason in `doc/philosophy/agents.md`.
- One further item waits for the owner.
  It is held back from this repository on the owner's decision.
  What it is,
  where its draft is and what was checked are in the local file
  `${HOME}/temp/agent/optique-2026-11-13/held-back-item-notes.md`,
  which is not committed;
  read that file before writing anything about the item anywhere.
  On 2026-11-13 the owner chose to have this handover point to it without saying what it concerns.
- Which of the drafted questions go into the reply.
  The draft asks whether an issue for the first patch is welcome,
  whether a proxy-backed state is wanted at all,
  and whether offering every token to every option parser is the intended end state.
  The one about a guard on how parse work grows is partly answered by pull request 1121,
  which keeps a benchmark for its workload.

Scratch,
all under `${HOME}/temp/agent`,
which since the reboot of 2026-11-13 is on `/var/mnt/encrypted`:

- `optique-session-2026-11-12/`:
  the question list,
  the held-back report,
  the publish and wait scripts for the reproduction repository.
- `optique-parse-cost-reproduction/`:
  the staging copy the publish script reads.
- `optique-2026-11-13/`:
  the container recipes,
  runners and records of the measurements of 2026-11-13.
- `upstream-prototype.O1iPjcqr/`:
  the disposable clone that holds the patch's working tree,
  with its logs.
- `upstream-prototype.3lsGY9v7/keep/`:
  what the prototype agent left for the two further copies:
  its diffs,
  report,
  scripts,
  logs and measurements.
- `optique-two-remaining-copies-recheck-2026-11-13/keep/`:
  the records of the recheck of those diffs,
  and the reports of the fourth,
  fifth and sixth review passes.
- `optique-research-record-recast-to-ratios-2026-11-13/keep/`:
  the checks made while the research record was recast,
  the rendered check of the pushed record,
  the scratch sizes measured that day,
  and the list and the result of the cleanup.
- `optique-pull-request-1121-timed-on-node-and-bun-2026-11-13/keep/`:
  the records of the Node and Bun timing of pull request 1121,
  and the report of its review.

On 2026-11-13,
once the last review was folded in,
everything but `keep/` in those folders was deleted,
with the reviewers' own scratch folders,
their branches,
which held no commit `main` lacks,
and every container image this work had built
(each tagged `localhost/optique-*:2026-11-13`).
The scripts,
recipes and records the documents cite are in the evidence archive beside the research document,
in the folders `two-remaining-copies-recheck-2026-11-13`,
`pull-request-1121-on-node-and-bun-2026-11-13`,
`recast-to-ratios-2026-11-13` and `measurements-2026-11-13`.
That archive is to leave the tree.
At about 17:27 local time on 2026-11-13 the owner ordered that no archive stays tracked,
which `doc/handover/cli-git-rust-implementation.md` records under the heading that starts "The owner:
no archive stays tracked";
the removal is another session's run,
and by the owner's answers there Git history keeps each whole archive
and what a document cites is kept beside it as plain text.
This work adds nothing more to the archive.
The session that runs the removal was told on 2026-11-13 which files of the archive the Optique documents cite,
that the agent's third and fourth diffs exist nowhere else in the tree,
and that the scratch originals were deleted that day on the ground that the archive held them;
commit `a6783a44ae` is the last that changed the archive.
Running a check again means building its image again from the recipe there,
which fetches the current Node,
Deno and Bun and so will not reproduce the versions named in the documents once those move.
What the deletion listed first and what it did are in
`${HOME}/temp/agent/optique-research-record-recast-to-ratios-2026-11-13/keep/`,
files `look-before-cleanup.txt` and `what-the-cleanup-did.txt`.
`${HOME}/temp/agent` measured 269,602 MiB before that deletion,
of which this work's folders held about 3,000 MiB;
the largest folders that had appeared since the measurement earlier that day,
which read 218,124 MiB,
belong to other sessions.

The defects in this repository's own tools that showed during the work are filed,
on the owner's instruction of 2026-11-13 ("open defects as issues in my own repo"):
#6288,
#6289,
#6290,
#6291,
#6293
and #6298.

## Next action

When the user returns,
start from the speculative grammar-algebra section rather than re-presenting the first three designs.
Ask whether grammar-derived schema synthesis is closer to the missing fourth direction.
If the user authorizes a design probe,
build a throwaway compile-only prototype against Valibot `1.4.2`
and the listed type gates before choosing a public interface.
Continue updating this handover as hypotheses are accepted or rejected.
