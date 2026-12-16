# Round 023 of 098 documentation issues read against the tree of 2026-12-15

This file is the reading of the twenty open issues of round 023 of 098 labelled `documentation`
against `origin/main` at commit `ab3492243a`,
one entry per issue with its verdict,
its evidence,
whether a real run met the state,
and what is lost while the issue stays.
This file is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Every issue here rests on a reader's observation from the 2026-10-31 repository review sweep;
none of them reports a run meeting the state it describes.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 2818

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/src/edit_comment.rs:21` still reads
"`/// import { replaceAt, setKeyComment } from './editSpine';`",
while the import at lines 23 to 26 is `use crate::edit_spine::{ set_comment_at, set_key_comment }`.
`replaceAt` occurs nowhere else under `package/jsonc-edit`,
and `package/jsonc-edit/core-ts/src` holds no `editSpine` module,
so the named symbol is fabricated.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The reader must look past the fabricated name to the real symbol names,
because `replaceAt` exists nowhere in the crate or in the TypeScript package.

### Issue 2819

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/src/number.rs:96` still reads
"Passing one record instead of nine positional arguments keeps the normalization call",
and `struct NumberParts` at lines 103 to 122 has five fields:
`negative`,
`integer`,
`fraction`,
`exponent_negative` and `exponent`.
No reading yields nine arguments.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The count stands only in a rationale sentence beside the struct that shows its fields,
and no instruction or path depends on the number.

### Issue 2820

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/src/edit_apply.rs:77` to `:79` is the `# Errors` section,
reading "Returns the missing address when an intermediate step does not exist,
or a shape failure when a step does not fit its target.",
while `jsonc_set` itself returns `JsoncEditError::Type` at lines 95 to 99
for an empty-path scalar root,
with the message "jsonc set:
the document root must stay an object or array".
The section omits that third failure.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller relying on the `# Errors` contract does not expect the `Type` variant that the function itself returns.

### Issue 2821

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust/src/edit_apply.rs:117` to `:119` still reads
"Returns a shape failure for an empty address or a mismatched step,
and the missing address when a step names nothing.",
while `delete_value` in `package/jsonc-edit/core-rust/src/edit_spine.rs:183` returns `Ok` with the record unchanged
for an absent final key,
and `package/jsonc-edit/core-rust/src/edit_tests.rs:281` asserts it:
`let unchanged = jsonc_delete(&state.root, &jsonc_key_path(["nope"])).expect("absent final key");`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller who handles `PathNotFound` for an absent final key never sees it,
and reads a silent no-op as a deletion.

### Issue 2823

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust.fuzz/src/generators.rs:45` still reads
"while still covering non-ASCII and digit-leading names.",
and `const KEYS: [&str; 5]` at line 46 is `["a", "b", "key", "long-key-name", "ünïcøde"]`,
none of which starts with a digit.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The claim is a coverage statement in a doc comment beside the constant that shows its keys,
and no user-facing output or step follows from it.

### Issue 2827

Verdict:
`holds`.
Evidence:
`package/jsonc-edit/core-rust.fuzz/src/invariants_tests.rs:5` to `:9` still says
"Each check here is proven in both directions:
a positive control where it must hold,
and a deliberately broken input where it must panic",
while the tests at lines 93 and 100
(`canonical_emission_is_a_fixed_point` and `comments_are_collected_from_every_owner`)
call no `panics` helper and hold only positive cases.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The overclaim sits beside the two tests that show their actual cases,
and no user-facing path or command depends on it.

### Issue 2829

Verdict:
`holds`.
Evidence:
`package/mcp/stdio/src/protocol-tool.ts:173` still reads "Carries exactly one of `text` or base64 `blob`,
matching the two resource-contents shapes.",
while `export type ResourceContents` at lines 180 to 185 declares
`readonly text?: string;` and `readonly blob?: string;` with nothing tying them together.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A handler that trusts the documented invariant can pass a value carrying both or neither,
which the type accepts and the protocol's consumer does not expect.

### Issue 2850

Verdict:
`no longer holds`.
Evidence:
commit `5f66664239` added the `from` paragraph for `create_vm` on 2026-11-28,
and commit `503dcdd410` added "`from` and `network` arguments as `create_vm`" for `run_in_vm` on 2026-11-30;
`package/mcp/mvm/README.md:20` now reads "`from` clones an existing VM and keeps its size,",
and line 79 reads "`from` and `network` arguments as `create_vm`,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The README now names the clone argument for both tools,
so a reader of the README is no longer left without it.

### Issue 2852

Verdict:
`holds`.
Evidence:
`package/mcp/mvm/src/tools-transfer.ts:63` still returns
"`Pushed ${hostPath} -> ${guestPath} in VM ${name}`" with no trailing period,
and lines 124 to 128 return the pulled message ending "`bytes)`",
while `package/mcp/mvm/src/tools-lifecycle-mutate.ts:282` returns "`VM ${name} destroyed.`".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The difference is one trailing period in client-facing text,
and no reader is misled or blocked by it.

### Issue 2864

Verdict:
`holds`.
Evidence:
`package/git-clone-size/cli/src/host-api.ts:162` still reads "Returns undefined for unsupported hosts or any failure",
and line 299 reads "GitHub only;
other hosts return undefined.",
while the same file returns the unique symbols `NO_STORAGE` (line 18) and `NO_HOST_COMMITS` (line 23);
`package/git-clone-size/cli/src/probe-partial.ts:40` and line 170 still read
"Returns undefined when the server lacks partial-clone support" and "Returns undefined when blobless cloning is unsupported.",
while the file returns `NO_TREE0` (line 13) and `NO_CHURN` (line 18).
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer that tests for `undefined` as the document instructs never matches the symbol sentinel,
so the unavailable case flows on as data.

### Issue 2865

Verdict:
`holds`.
Evidence:
`package/git-clone-size/cli/src/temp-dir.ts:64` still reads
"Creates a uniquely-named temporary directory under the OS temp root",
while line 25 documents the scratch parent as "Never the system temporary directory",
and `makeTempDir` at lines 82 to 85 calls `mkdtemp(join(await scratchParent(), prefix))`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a location that is not where the directory is created,
so a reader looking under the OS temp root or relying on its properties is wrong about the path.

### Issue 2868

Verdict:
`holds`.
Evidence:
`package/git-clone-size/cli/src/index.ts:111` still reads "Output is JSONL (one EstimateSnapshot per line).
Examples:
git-clone-size . | git-clone-size <https://github.com/owner/repo.git> | git-clone-size --default-branch-only --color=never <url>",
with `|` between the three alternative invocations.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Taking the footer line as written chains the three commands in a shell pipeline,
so only the last command's output reaches the terminal.

### Issue 2869

Verdict:
`holds`.
Evidence:
the status sentences still stand:
`doc/planning/monorepo-manager-from-scratch-design.md:38` reads "No code exists and none is authorized yet.",
line 51 reads "but implementation has not been requested.",
and line 3514 reads "No implementation is authorized.";
`doc/planning/monorepo-manager-implementation-plan.md:7` reads "no code exists and none is authorized yet (rule `VRB`).";
`doc/planning/monorepo-manager-software-model.md:6` reads "No implementation is authorized.";
meanwhile `package/file-enforcer/core-rust/Cargo.toml` names `monochromatic-file-enforcer` at version `0.1.3-alpha.3`,
released in commit `010a8915ea`,
and the Rust rewrite of file-enforcer is part of the accepted route at `doc/planning/monorepo-manager-from-scratch-design.md:8` to `:11`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants the current implementation state must inspect the tracked tree,
because the status sections say no code exists.

### Issue 2873

Verdict:
`holds`.
Evidence:
`doc/planning/monorepo-manager-implementation-plan.md:302` still reads "The 27 logic units re-expressed and executed,"
under "### M6:
file enforcement parity",
while line 271 of the same plan reads
"every logic unit in the inventory (LI01 to LI22) expressed in HCL and evaluated,",
and `doc/planning/monorepo-manager-route-research/stack-declarative-config.md` holds 22 `### LI` sections.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The M6 requirement names 27 units when the inventory it cites holds 22,
so a reader scoping that milestone works against a requirement that cannot be met.

### Issue 2874

Verdict:
`holds`.
Evidence:
`doc/planning/monorepo-manager-software-model.md:94` still cites
"`mise.toml:590-612` separately defines `lint:oxlint`,",
while `mise.toml` now holds `[task_templates."lint:oxlint"]` at line 604,
`[task_templates."format:oxlint"]` at line 612,
and `[task_templates."lint:types"]` at line 620,
so the cited range misses `lint:types`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the citation finds two of the three templates and must search the file for the third.

### Issue 2875

Verdict:
`holds`.
Evidence:
the labels still collide:
`doc/planning/monorepo-manager-bazel-route-design.md:113`,
`:122` and `:126` read "- WR1:",
"- WR2:"
and "- WR3:",
and `doc/planning/monorepo-manager-build-routes.md:52` and `:54` read "- WR1:"
and "- WR2 and WR3:",
while `AGENTS.md:1810` and `:1821` hold the prose-style rules `WR2` and `WR3`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Grepping a prose rule code returns these watch-daemon bullets too,
and a reader must tell the two apart.

### Issue 2876

Verdict:
`no longer holds`.
Evidence:
commit `696045848b` added a dated note to every `RDC` citation,
so `doc/planning/monorepo-manager-implementation-plan.md:193` now reads
"Rules `MXR` and `RDC` apply to every `.rs` file (MXR and RDC:
retired from `AGENTS.md` 2026-09-29;
`rust/max-lines`,
`rust/require-rustdoc` and `MXL` now):",
and `RCO` is a live rule at `.agents/skills/choosing-technology/SKILL.md:831` since commit `37117e3639`,
so `doc/planning/monorepo-manager-software-model.md:335` resolves to it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A reader resolving either code now finds the retired note with its replacements or the rule itself.

### Issue 2877

Verdict:
`holds`.
Evidence:
`doc/planning/monorepo-manager-build-routes.md:359` still ends the Next action section with
"No code is written before a route is chosen.",
while the Status and scope section at lines 5 to 8 says "decided.
Route B was taken:
the user accepted an all-Rust from-scratch tool on 2026-09-16".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the Next action section must check the Status and scope section to learn that the route is already decided.

### Issue 2889

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-keyboard-map.md:63` still says the desktop
`package/music-player/desktop-app/ui/app.slint` contains local `key-pressed` handlers,
with line 65 reading "At lines 1099,",
and `doc/planning/music-player-light-context-menu.md:39` still cites
`package/music-player/desktop-app/ui/app.slint:1961`,
while `app.slint` is a 20-line re-export shell
and the handlers sit at `focus.slint:74`,
`menu.slint:78` and `app_window.slint:368`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following either citation must search the split UI files for the handlers.

### Issue 2890

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-light-settings.md:455` still reads "One follow-up is recorded and not done:"
and line 461 reads "The rebuild is tracked in `package/music-player/design/HANDOFF.md`.",
and `package/music-player/design/HANDOFF.md:426` still says
"The published first-run study still says `After opening a library, choose whether to analyse it.`,
which D84 contradicts."
with line 433 reading "Correcting that study needs fresh captures and a rebuild.",
while `doc/planning/music-player-first-run-access.md:220` records "## Rebuild after D84 (2026-10-05)",
its line 226 names prototype `61e2cf7764f627d40a77bdf6039143e229ad36ea` that changed the contradicted paragraph,
and line 232 records "The rebuilt cohort has 32 first views and no second views:".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the recorded follow-up repeats a rebuild that another record says landed,
and must check the records against each other to learn the true state.
