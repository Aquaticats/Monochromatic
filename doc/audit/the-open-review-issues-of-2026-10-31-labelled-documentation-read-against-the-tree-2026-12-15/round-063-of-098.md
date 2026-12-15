This file records the documentation review of round 063 of 098,
twenty open issues of the 2026-10-31 repository review read against today's `origin/main` tree.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4439

Verdict:
`holds`.
Evidence:
`doc/audit/tech-fearless-simd-adoption-vet-2026-09-22.md:28-31` still wraps the fingerprint JSON as list items whose continuation lines start with `- `,
cutting `null` into `"incumbent":n` and `ull`;
line 61 reads `- runtime-gated AVX-512VBMI kernel on x86 and NEON on arm64,`,
and lines 151-152 split the local regex as `simdeez|si` and `- md|vectoriz`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The broken inline code spans and list markers corrupt the fingerprint literal and search regex,
so a reader copying them reconstructs a false value and cannot recover the JSON the fingerprint hashes.

### Issue 4440

Verdict:
`holds`.
Evidence:
`doc/audit/tech-changesets-release-tooling-vet-2026-09-06.md:25` still reads `` `393eb68e2c7b5b16c8f7f90c100fb8be43eefa4501511360cd0572e4ae8087` ``,
which has 62 hexadecimal characters,
while the sibling `doc/audit/tech-clack-versus-inquirer-for-a-standalone-type-vet-2026-08-16.md:18` carries the 64-character value ending in `0cd0572e4ae8087`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The governing-skill digest is wrong and no truncation of the verified value explains it,
so a reader who checks the hash against the named commit gets a mismatch.

### Issue 4441

Verdict:
`holds`.
Evidence:
`doc/audit/tech-prefer-readonly-native-effect-analysis-vet-2026-07-22.md:25` still reads `` `25d237fe220d813f5d10367ad3d487707d48bb42`. `` in the governing-skill commit field,
and `git cat-file -t 25d237fe220d813f5d10367ad3d487707d48bb42` reports `blob` while `a05818ad70a40e5769a36de669697ba109891b31` reports `commit`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who resolves the recorded revision as a commit gets a blob or a failure,
not the intended skill revision.

### Issue 4442

Verdict:
`holds`.
Evidence:
`doc/audit/tech-invocation-time-parameter-effect-inference-vet-2026-07-13.md:23` still reads `2026-07-13.` for last updated,
while lines 57-59 state that `typescript/unstable/sync` was renamed `typescript/sync` in 7.1.0-beta,
and end at `2026-10-20).`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header states a last-updated date three months before a dated fact in its own body,
so a reader trusting it gets a false currency claim and may treat the rename note as impossible.

### Issue 4443

Verdict:
`holds`.
Evidence:
`doc/audit/tech-pi-auto-mode-axiom-migration-vet-2026-09-28-ef5701a1.md:17` still reads `2026-09-28.` for last updated,
while the section at line 2126,
`## Completed fresh Jev qualification result`,
records completed validation at line 2129 in `~/temp/agent/jev-native-qualification-2026-09-29/instrumented`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header dates the report one day before work its own body records as completed,
so a reader gets a false currency claim and mis-dates the qualification result.

### Issue 4444

Verdict:
`holds`.
Evidence:
`doc/audit/tech-rolling-linux-desktop-with-encrypted-boot-m-911c4730-vet-2026-08-29.md:1418-1420` still wraps a bold span across three lines,
reading `adopt **openSUSE Tumbleweed with encrypted Btrfs,` then `Snapper,` then `and the current BLS boot stack**.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Only a hard wrap splits the bold span;
the recommendation renders the same and nobody is misled.

### Issue 4445

Verdict:
`holds`.
Evidence:
`doc/audit/tech-wg-allowedips-cidr-library-vet-2026-07-28.md:65-66` still ends the line with `and Windows under Node.`,
and starts the next with `js 22 or newer;`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrap splits the product name across two lines,
a layout defect that misleads nobody because the constraint still reads as Node.js 22 or newer.

### Issue 4446

Verdict:
`holds`.
Evidence:
`doc/audit/turso-cargo-toml-0.6.1.md:126-127` still reads `required for crates.` then `io publishing:`,
and lines 132-133 still read `rendered by crates.` then `io:`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Two sentences split the domain `crates.io` across lines,
a wrap accident that misleads nobody.

### Issue 4447

Verdict:
`holds`.
Evidence:
`doc/audit/tech-prefer-readonly-native-effect-analysis-vet-2026-07-22.md:493` still reads `Consumer-boundary execution has not yet validated the required matrix.`,
while lines 598-601 record that workflow run `29982799056` passed the built bridge and external consumer on Linux,
macOS 15 arm64,
and Windows x64 at commit `50240278b`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stale summary contradicts the passing three-host evidence in the same document,
so a reader gets a false gate status.

### Issue 4448

Verdict:
`holds`.
Evidence:
`doc/audit/tech-readonly-parameter-semantic-bridge-vet-2026-07-12.md:631` still reads `The selected candidate scores 31 out of 40 under the frozen equal weights:`,
lines 634-655 rate criteria out of five with `5 out of 5`,
while `.agents/skills/choosing-technology/SKILL.md:1030` reads `Rate each finalist from 0 through 4:`
and line 1062 reads `maximum = sum(weight * 4)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The score exceeds the governing skill's ceiling,
and its percentage cannot be compared with sibling audits scored on the required scale.

### Issue 4449

Verdict:
`holds`.
Evidence:
`doc/audit/tech-readonly-parameter-semantic-bridge-vet-2026-07-12.md:331` still reads `` `ReadonlyDeep` does not establish effect soundy. `` where soundness is meant.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A misspelling of soundness breaks a naming expectation,
while readers still understand the boundary and no one is misled.

### Issue 4451

Verdict:
`holds`.
Evidence:
`package/file-enforcer/cli/src/commands.rs:214-219` still maps every `connect(&options)` failure to `sink.emit(error.to_event("error"))` and `return EXIT_DRIFT`,
while `package/file-enforcer/cli/README.md:178` still lists exit 1 as "1 drift (within the selected `--outputs` side) or rule failure",
and lines 210-212 send `client_options` failures to `usage_failure`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A connect failure exits with the drift code,
so a consumer or drift gate misclassifies infrastructure failure as drift and can report false drift.

### Issue 4455

Verdict:
`holds`.
Evidence:
After the decoder split,
`package/file-enforcer/core-rust/src/config_decode_rules_built_in_kinds.rs:60-61` still has only `` /// Decodes the fields of a `concat` rule into a `RuleConfig`, ``;
the thin form repeats at `package/file-enforcer/core-rust/src/config_decode_rules_kinds_from_other_crates.rs:34-35`,
and `package/file-enforcer/core-rust/src/rpc_protocol.rs:18-20` still documents `fn v` with the thin line:
`` /// A JSON string value from text, ``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The decoder and helper declarations still lack the crate's What,
Why,
and TS pseudocode blocks;
this documentation convention gap misleads nobody.

### Issue 4458

Verdict:
`holds`.
Evidence:
`package/file-enforcer/core-rust/src/server_connection.rs:31` still reads `` /// Imports  from `crate::rpc_protocol`. `` with a double space and no item names,
followed by the multiline import of `ERROR_FAILED`,
`ERROR_METHOD`,
`ERROR_MISMATCH`,
`ERROR_PARSE`,
`PROTOCOL_VERSION`,
`error_line`,
`notification_line`,
and `result_line`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The import comment omits the imported item names,
a documentation defect that misleads nobody.

### Issue 4462

Verdict:
`no longer holds`.
Evidence:
Commit `159a7e058fe9545cbbc725076731150cacf0c397` rewrote the block,
with subject `docs(forbidden-strings-cli): the fused scan comment names read_with_binary_check, not mmap`.
The comment at `package/forbidden-strings/cli/src/lib.rs:943-964` now starts:
`Fused read+scan: each rayon worker reads one file's bytes with`,
then names `` `read_with_binary_check` ``,
and records that `the mmap variant that once replaced it measured slower`;
no `mmap` pseudocode or `unwrap_or_default` claim is left.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment now matches the `read_with_binary_check` scan beneath it,
so the stale description and its misleading load-path claim no longer stand.

### Issue 4463

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/tests/integration/help_and_version_tests.rs:66` still reads:
`Argv parsing in main.rs is a manual while-loop.`
`package/forbidden-strings/cli/tests/integration/file_selection_tests.rs:211` still reads:
`set in main.rs canonicalizes the resolved rules path;`
Meanwhile `package/forbidden-strings/cli/src/main.rs:10-11` says `The lib owns argv parsing`,
and `package/forbidden-strings/cli/src/cli.rs:28` declares clap parsing.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both test comments send a maintainer to `main.rs` for logic that lives in `cli.rs` and `lib.rs`,
so following them yields a wrong edit location.

### Issue 4465

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:232-236` still attributes the rationale to a resharp-panic safety wrapper,
located in `src/rule/engine.rs`,
and points to `Cargo.toml:49-97`.
Lines 1273-1283 call the hybrid engine live in `src/rule/engine.rs`,
lines 1324-1326 say `scan.rs` builds the line-start index,
and line 1468 says the scanner uses resharp.
Today `src/rule/` has only `frx.rs` and `frx/`,
`Cargo.toml:111` names `src/frx_scan.rs`,
and `src/frx_scan.rs:45` holds `line_starts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Undated current-state sections name deleted files and describe the replaced engine,
so a reader consulting the package's canonical engine reference for decisions gets a wrong picture.

### Issue 4466

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/src/ast/node.rs:48` and line 59 still read:
`The surrounding function uses this step to keep the matcher behavior correct at this point.`;
`package/forbidden-strings/core/src/counting.rs:135` repeats that sentence in a Why block,
and `package/forbidden-strings/core/src/charset_tests.rs:82-83` still reads:
`The test uses this setup or assertion to pin the behavior named by the test function.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The Why lines are filler that breaks the skill's real-explanation requirement,
a documentation quality defect that misleads nobody.

### Issue 4468

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/.cargo/mutants.toml:55-60` still cites `parse_concat_units (grammar.rs:110)`,
`parse_set_algebra, grammar.rs:66`,
and line 63 still cites `parse.rs:48` for `Cursor::eof`;
today the only `eof()` call is `package/forbidden-strings/core/src/parse.rs:169`,
`parse_concat_units` is `package/forbidden-strings/core/src/parse/grammar.rs:276`,
and `parse_set_algebra` is at line 188.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The exclusion regexes still match by name and the structural proofs still hold,
so the only cost is a reader searching for the moved call sites.

### Issue 4469

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/counting-automaton.md:149` still reads `` bench sweep in `forbidden-regex.bench/src/kernels.rs`. ``,
while the tracked sidecar is `package/forbidden-strings/core.bench`,
and its kernels live at `package/forbidden-strings/core.bench/src/kernels.rs`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a path that does not exist,
so a reader or agent resolving it literally finds nothing.
