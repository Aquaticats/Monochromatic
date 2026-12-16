# A Rust layout check for the git wrapper, and the seventeen files that drifted without one

Unapproved and non-final.
This round formatted the seventeen files and wrote this record,
and the owner decides whether the check proposed at the end is built.
No issue is closed,
and no commit holds a closing keyword.

## What was measured

The check is `mise run //package/git-policy/cli:format:rust -- --check`,
a task this branch adds in `c1394a0378`.
On 2026-11-30,
on a branch cut from `main` at `f30b3af7f2`,
the check printed a diff for seventeen files of the crate,
and for no other file of it,
in forty-eight hunks.
`cargo fmt` through the same task rewrote exactly those seventeen files and nothing else,
125 lines added and 99 removed (`6c3d3c6560`),
and the check prints nothing after that commit.
The layout is the root `rustfmt.toml`:
struct literals one field per line,
`use` lists and function signatures one item per line,
and imports and modules sorted.
The sorting is `rustfmt`'s own default,
which the file turns neither off:
`reorder_imports` and `reorder_modules` are both true in `rustfmt --print-config default`.
Two of the file's options are unstable,
so the layout takes the nightly `rustfmt` the lock pins,
which is `RUSTUP_TOOLCHAIN=nightly-2026-11-30` and the build `1.12.0-nightly (2be539647f 2026-11-29)`.

Nothing but layout moved in the diff,
and that was checked two ways.

The multiset of the tokens of each file,
comments included,
is the same before and after,
seventeen of seventeen.
The only token a file gained or lost is the comma,
nine added and two dropped across five files,
each the trailing separator of a call or array list.
That separator is `rustfmt`'s `trailing_comma = "Vertical"` at its default.
The file does not change it.

Run `rustfmt` over the bytes the branch held before the formatting,
for each of the files,
and compare the output byte for byte with the file `6c3d3c6560` writes.
They are the same for all seventeen,
so no hand of an agent is in those bytes.
That comparison is what notices a reordered token,
which a multiset cannot,
because swapping two arguments of a call keeps the multiset equal.
The commands are these,
over the seventeen paths the check named:

```sh
# run in the crate, with the toolchain toolchain.lock.json pins
git show <commit-before-the-formatting>:package/git-policy/cli/<path> \
  | rustfmt --edition 2024 --config-path <checkout>/rustfmt.toml --emit stdout \
  | cmp --silent - package/git-policy/cli/<path>
```

A file whose two token multisets are compared needs a lexer.
So the round's check was a script of its own,
and not a tool of the repository.
It reported a planted rename and a planted word inside a comment,
and it passed a swapped `use` block,
which is what `rustfmt` does to imports.

## The merge that let each file drift

The method runs `rustfmt` over each file's version at every main-line commit that touched it,
with the root configuration,
since the format merge `00b6a940b4` (2026-11-26T01:51:40-05:00).
The last transition from formatted to unformatted is the merge that let the file drift.
Every one of the three merges below is the point after which the file fails the check,
and every main-line version of it since does too.

`77e670f15c`,
2026-11-30T13:51:48-05:00,
the merge of "fix/git-policy-cli-a-zfs-add-the-route-declines-says-which-check-declined-it-and-why-in-one-line":

- `src/native/account_companion/companion_lines.rs`
- `src/native/worktree_clone_add_route/add_preflight.rs`
- `src/native/worktree_clone_add_route/add_preflight_tests.rs`
- `src/native/worktree_clone_add_route/add_route_decline_tests.rs`
- `src/native/worktree_clone_add_route/add_route_run_tests.rs`
- `src/native/worktree_clone_add_route/mod.rs`

`8175ce7ee1`,
2026-11-30T14:06:36-05:00,
the merge of "fix/git-policy-cli-a-merges-push-record-is-not-claimed-before-its-programs-arrive":

- `src/native/landing/work_item.rs`
- `src/native/landing/work_item_claim_taking.rs`
- `src/native/landing/push_record_waiting_for_its_programs.rs`
- `src/native/landing/push_record_waiting_for_its_programs_tests.rs`
- `src/native/landing/service_handoff_push_notices.rs`
- `src/native/landing/service_handoff_tests.rs`
- `src/native/binary/binary_push_programs_end_to_end_tests.rs`

`91401a386e`,
2026-11-30T15:22:31-05:00,
the merge of "fix/git-policy-cli-a-service-that-cannot-load-under-a-low-descriptor-limit-is-not-called-a-missing-manager":

- `src/native/binary/binary_fault_limits_tests.rs`
- `src/native/landing/service_commit_input_notes_and_embedded_commit.rs`
- `src/native/landing/service_messages_of_no_service_and_no_manager.rs`
- `src/native/landing/service_messages_what_a_failure_gives_a_person.rs`

Three shapes of drift appear,
and each is a line a round wrote against the layout.
A call the layout keeps on one line was broken by hand,
as `work_item.rs`'s `fields.insert(...)` was.
A call the layout breaks across lines was written on one,
as `binary_push_programs_end_to_end_tests.rs`'s `git(...)` call was.
An argument list went both ways in `push_record_waiting_for_its_programs_tests.rs`,
where some `item(...)` calls were written on one line,
and some assertions were broken by hand.
An import or module declaration stands out of the alphabetical order the layout gives,
which is `add_preflight.rs` and `mod.rs`.
A round inserted `add_route_decline` beside `add_route_gate`,
and `rustfmt` sorts `add_route_decline` before it.

A blame of the moved lines points elsewhere for three files,
and the measurement above says why.
`mod.rs` and `work_item.rs` hold lines the older format merge and a doc-break merge wrote,
and what made the order wrong is the module or `use` block the drifting merge put beside them.
`add_preflight.rs` was left unformatted by a 2026-11-26 refactor,
and the style commit `a715581524` repaired it the same morning.
So its current drift is the 2026-11-30 merge,
and not the older one.

## What those merges' checks ran, and why none of them noticed

A round's own checks are the modules it touched,
run threaded on the host.
Its `native:check` and `native:clippy` tasks run `cargo check` and `cargo clippy`.
Each Clippy task denies warnings,
and the repository linter runs over the tree.
One whole gate runs on `main` for each batch of merges and not for a branch,
as `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md` decides.
The gate is `mise run //package/git-policy/cli:native:test:container`,
whose steps are the image build,
the compile,
the suite and Clippy,
and it records the last two as `suite` and `clippy` (`bin/test-native-container.ts`).

None of those reads layout.

- `cargo check` and `cargo clippy` accept any wrapping,
  any indentation and any import order.
- No `cargo fmt` step exists in the gate's script,
  its image or any workflow:
  `rg "cargo fmt|rustfmt"` is quiet.
- The repository linter's Rust rules are `rust/max-lines`,
  `rust/require-rustdoc`,
  `rust/tests-in-sidecars`,
  `rust/avoidable-closure`,
  `rust/folder-uses-links`,
  `rust/file-order-in-folder` and `rust/require-explicit-types`,
  in `monochromatic-lint.config.jsonc`,
  and none of them is about where a line breaks or how a list is laid out.
- No task of this package or of the root ran `cargo fmt` before this branch.
  The package held `format:oxlint` and the Clippy tasks only.

The guide already asked for the check,
with nothing behind it but a round's own discipline.
Its words are these,
in `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
"Run `cargo fmt` in the crate before each commit,
and end with `cargo fmt --check` printing nothing"

## The check proposed, and where it belongs

Not built by this round.
Each arm runs one command over the whole crate,
which is the guide's own check:

```sh
RUSTUP_TOOLCHAIN=nightly-2026-11-30 cargo fmt --check
```

`cargo fmt --check` prints a diff for each file it would rewrite,
and exits nonzero.
The toolchain matters.
Only nightly `rustfmt` reads the layout's `unstable_features` and `imports_layout`,
and a stable one ignores both with a warning.
Today the floating `nightly` channel is the same build as the pinned date,
both `1.12.0-nightly (2be539647f 2026-11-29)`,
so both answer the same today,
and they need not answer the same tomorrow.

### Arm one, a lane in the package's `lint` fanout

`package/git-policy/cli/mise.toml` gains a `lint:rustfmt` task.
Its run is `cargo fmt --check`.
The name and the shape are the sibling packages' (`package/ide/app:lint:rustfmt`).
That is all the wiring it needs.
The root `lint` template fans out over every direct `lint:*` child of the package,
so `mise run //package/git-policy/cli:lint` and the root `mise run lint` report it,
and a round reaches it with `mise run //package/git-policy/cli:lint:rustfmt`.

What it buys.
A round sees the drift before it commits,
in the lint it already runs,
and a file an older merge left unformatted is reported along with the round's own.

What it costs.
One task and nothing else,
and it reports only where a round runs the package lint,
which is a habit no document states today.
The package guide asks for the modules,
`native:check`,
`native:clippy` and the linter,
and a brief asks for `monochromatic-lint` over the changed paths.

### Arm two, a formatting step in the batch gate

`bin/test-native-container.ts` gains a third container step beside `suite` and `clippy`,
built the way the Clippy one is:
the locked sysroot mounted at `/toolchain:ro`,
`PATH=/toolchain/bin:...`,
the command `/toolchain/bin/cargo fmt --check` over the same checkout the Clippy step reads,
and `cargo-shadow` and the image as they are.

What it buys.
The one check every batch of merges passes.
Drift cannot sit on `main` unnoticed past the next batch,
and no round has to remember anything.

What it costs.
A step in a gate that already runs four,
the gate script's own change and review,
and a report that comes after the branch has merged:
the repair is a formatting commit like this one.

### Arm three, the advisory workflow's changed paths step

The workflow `.github/workflows/advisory-core.yml` lints the changed Markdown and Rust files,
in its step `Static changed paths`.
A formatting step there would report the drift of a push to `main` in minutes,
without a container.

What it buys.
The cheapest run,
on the machine GitHub gives,
for every push and pull request.

What it costs.
The workflow's admission gate may skip a push to `main` altogether (issue 6588),
so a merge can land with the step never running,
and the step reads only the changed files,
so a file an older merge left unformatted stays that way.

### Ranking

Arm two over arm one:
the gate is the check every merge passes.
Arm one reports only where a round runs the package lint,
which is the discipline the three rounds did not keep,
and the cost arm two pays,
a gate step and a repair after the merge,
is smaller than drift that outlives a batch.

Arm one over arm three:
arm three can be skipped by the workflow's admission gate,
and it reads only the changed files,
while arm one costs one task and no CI change at all.

Arms one and two together would close both ends.
A round that runs the package lint sees the drift before its commit,
and the batch gate sees anything a round's own checks did not.
The owner may take either,
both,
or neither.

## What this record rests on

- The list of seventeen files and the forty-eight hunks:
  the check run on the branch as it was cut.
- The two proofs that only layout moved:
  the token multiset of each file,
  and the byte comparison.
- The merge of each file:
  `rustfmt` over the file at every main-line commit that touched it.
- The checks that exist:
  the package's `mise.toml`,
  the root `mise.toml`,
  `bin/test-native-container.ts`,
  `monochromatic-lint.config.jsonc`,
  and `rg` over the gate script,
  the gate image and the workflows.
- Not measured:
  whether a round ran the guide's `cargo fmt` by hand before its last edit.

The three merge messages name the controls their rounds ran,
and no formatting check,
and nothing in the repository records a `cargo fmt` run of theirs.
