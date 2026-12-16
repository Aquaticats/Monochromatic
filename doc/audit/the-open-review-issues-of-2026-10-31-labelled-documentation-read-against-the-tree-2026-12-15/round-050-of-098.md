# Round 050 of 098 documentation issues, verdicts and loss classes

This file reads the twenty open `documentation` issues of round 050 of 098
against `origin/main` at commit `6c9b1fce7c076dc3242448570fa7c99562275f92`
(fetched 2026-12-15) and gives,
for each issue,
the verdict,
the evidence,
whether a real run met the state,
and what is lost while it stays.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
No issue body carried comments,
so no GitHub request was made.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4058

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-build-dir-workspace-path-hash-unbounded.md:9` still reads
`# du -x -h -d2 ~/.cargo | sort -h | tail` above the six depth-1 lines at lines 10 to 14,
while line 23 records "171 two-hex-character prefix directories holding 284 workspace trees" beneath `build`;
line 149 repeats `du -x -h -d2 "${CARGO_HOME:-$HOME/.cargo}" | sort -h | tail -6`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who runs the recorded command gets a tail of shard directories rather than the recorded
lines and can wrongly conclude that their system differs.

### Issue 4059

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-build-dir-workspace-path-hash-unbounded.md:159` reads
`cargo new --vcs none --name probe /tmp/probe`,
line 160 `cargo build --manifest-path /tmp/probe/Cargo.toml`,
and line 161 `find <configured-build-dir> -maxdepth 3`;
the configured base first appears after the block,
at line 164.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A shell reads `<configured-build-dir>` as an input redirection so the step fails before `find` starts,
and `/tmp/probe` fails on a second run.

### Issue 4060

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-build-dir-workspace-path-hash-unbounded.md:367` reads
`[cargo-config]: https://doc.rust-lang.org/cargo/reference/config.html` and line 368
`[cargo-13136]: https://github.com/rust-lang/cargo/issues/13136`,
both bare page URLs with no fragment or comment permalink,
while the quoted passages stand at lines 68,
142 and 283.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search two long pages for the quoted text,
since neither link lands on it.

### Issue 4061

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-build-dir-workspace-path-hash-unbounded.md:164-167` still reads
"With `build-dir = \"/var/mnt/encrypted/cargo-build/{workspace-path-hash}\"` this produced
`/var/mnt/encrypted/cargo-build/6a/06592ec01d7168/debug`,
confirming that Cargo inserts its own two-character shard level beneath the configured base",
with no Cargo source path,
line or excerpt anywhere in the section.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The single-tree observation and the layout claim are right and no command or path is wrong;
the section breaks the source-citation rule for findings about a tool's internals.

### Issue 4062

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-buildkit-source-timestamps.md:65` reads "The executable output was:"
above the block at lines 67 to 72;
the fixture `cache-repro/mise.toml` at trial revision
`67f7340dd5` prints `JSON.stringify({ phase: 'first change', output: firstChange })` and the
other phases as JSON objects,
plus a `cargo --version --verbose` line and a `stat -c '%n %Y'` line the recorded block has not.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who reruns the task and compares its output against the recorded block sees a mismatch on every line.

### Issue 4064

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-future-incompat-cfg-aliases.md:68` cites
`package/music-player/desktop-app/Cargo.lock:1023-1026`,
which at `origin/main` is the tail of `clap_builder`'s dependency list,
while the live `cfg_aliases` 0.2.2 entry sits at lines 949 to 951;
lines 305-306 cite `package/terminal/app/Cargo.lock:753-756`,
the `clap_builder` dependency list,
and `:2939-2947`,
the `objc2-core-foundation` entry,
while `cfg_aliases` 0.2.2 sits at lines 678 to 680 and `nix` 0.29.0 at 2764 to 2766.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The quoted 0.2.1 entry is pre-fix history and a reader checking it must search both lockfiles
for the live entry.

### Issue 4066

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-fuzz-nightly-rust.md:97` labels the block
`// rust-fuzz/cargo-fuzz src/rustc_version.rs:87-102`,
a 16-line span,
above 17 source lines at 98 to 114 that end on the `impl` closing brace at line 114.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The excerpt is exact and the label's range misses only its final brace,
so nobody is sent to wrong code or a wrong instruction.

### Issue 4067

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-fuzz-nightly-rust.md:132` says "whose rustc book page says its goal is"
without naming or linking a page,
and line 136 says "The 2026 Rust Project Goal for sanitizer support is accepted."
with no identifier;
the only URLs remain inside fenced quotes at line 86
and line 102.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader confirming the two attributed claims must search for the page and the project goal themselves.

### Issue 4068

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-nightly-1-101-cannot-reach-crates-io.md:81` cites
`net/ipv4/tcp_diag.c:653` in `torvalds/linux` master,
line 93 cites `daemon/main.go:549-550` at tag `v1.8.0` of `evilsocket/opensnitch`,
line 103 cites `daemon/netlink/socket_linux.go:18` and `:189`,
and lines 432 to 437 repeat the names with no link;
the file holds no URL at all.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must locate and open each external source before checking a quoted excerpt against its cited lines.

### Issue 4069

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-publish-shallow-before-sha.md:116` still reads
`after git show <old commit>:.github/workflows/cargo-publish.yml > cargo-publish.old.yml` from the repository root,
and line 118 passes `cargo-publish.old.yml` to `node detect-sim.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The command runs and only leaves an untracked file at the tree root,
breaking rule `ATH` without a wrong result or a repeated step.

### Issue 4070

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-publish-shallow-before-sha.md:348-350` quotes "The preparation record
at `2026-10-16T02:26:38.274Z`" with `elapsedMs: 22986` and `checksExecuted: false` and names no path or id;
`checksExecuted` appears nowhere else on `origin/main` except the review record
`doc/handover/repo-review-2026-10-31.md:3605`,
which states it appears only in the doc.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Confirming the three quoted figures means repeating the Depot trial,
since the record is not tracked anywhere in the tree.

### Issue 4071

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/catalog-tighten-matrix-flake.md:147-148` reads "The monorepo pins
`pnpm = \"latest\"` via mise (`mise.toml:36`)";
`mise.toml:36` is blank and the file holds no pnpm assignment,
while the floating channel is `chromapm.lock.json:63`
`"request": "github:pnpm/pnpm@latest"` (version 12.29.0 at line 82).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the citation must search the repository for the file that carries the floating pnpm channel.

### Issue 4072

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/catalog-tighten-matrix-flake.md:171` says "Add `retries: 2` to the matrix
`it`" and line 173 says "The harness supports it (`@monochromatic-dev/test-harness-core`,
`it({ retries })`)";
`package/test-harness/core/src/it.ts:42-72` declares `ItOptions` with `fails`,
`fn`,
`l`,
`name`,
`repeats`,
`skip` and `timeout` and no `retries` field.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Applying the only proposed mitigation as written fails to typecheck because the option does not exist.

### Issue 4073

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/catalog-tighten-matrix-flake.md:56` cites `index.ts:297`,
which at `origin/main` is `/**` while `catalogEntries.map` is at line 269;
line 60 cites `version-resolve.ts:242`,
a TSDoc line,
while `const candidateDirs = [` is at line 280;
line 91 cites `index.ts:347`,
inside the `UNDCL` template string,
while the miss branch opens at line 320.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Each citation lands on prose or another branch,
so a reader must search for the code the sentence names.

### Issue 4074

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/chai-failure-value-truncation.md:165` says the harness was "saved during the
investigation as `${HOME}/temp/agent/chai-truncate-probe.mjs`" and line 170 gives
`node "${HOME}/temp/agent/chai-truncate-probe.mjs"`;
no such file exists under the home temp tree,
and line 170's `cd -- <checkout>` names no path on this host.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The one documented reproduction command fails with module-not-found,
so none of the measurements can be rerun as written.

### Issue 4075

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/chai-failure-value-truncation.md:147` cites
`package/test-harness/core-diagnostic/src/format-error.ts:149`,
which is `readMessage({ message: 42 })   // '<unknown message>'` inside the TSDoc example;
`readMessage` is declared at line 152 and the first `readProperty` key `key: 'message',` is at line 158.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader landing on the example line must search nine lines down for the property list.

### Issue 4076

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-credit-price-snapshots.md:64` says "The current table records 34
listed models at `HYPER_PRICE_READ_ON = '2026-09-11'`",
while `package/translation-repair/run/src/corpus-run/hyper-price.ts:35` reads
`export const HYPER_PRICE_READ_ON = '2026-10-11';` and `HYPER_CREDIT_RATES` at line 81 holds 35 model keys,
including `deepseek-v4.1-flash-1017` at line 86.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record states a constant value and a table count that both contradict the code a reader checks them against.

### Issue 4077

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-credit-price-snapshots.md:45` cites `hyper-price.ts:322`,
a TSDoc line,
while `return 'unpriced';` is at line 344;
line 57 says "at line 371",
the parameter object of `creditsFor`,
while `inputCredits` and `outputCredits` are at lines 393-394;
line 138 cites `openrouter-client.ts:448`,
a TSDoc line,
while the `openRouterCostOf` call is at line 505;
line 139 says "lines 475 to 477",
the `requestBodyBytes` and `maxTokens` arguments,
while the `costUsd` spread is at line 257.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader landing on any of the four citations sees prose or unrelated arguments and must search
for the code the sentence names.

### Issue 4078

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-glm53-candidate-ballot-deadline.md:102` cites `stream-drain.ts:321-358`,
where `origin/main` has the incremental decoder note at line 321 and none of the quoted block;
the live block starts at line 447,
calls `reportMaskedProgress` at 454,
and its `StreamCutShortError` carries `generatedChars` at 480,
which the excerpt omits;
line 67 cites `call-deadline.ts:112-130`,
while the timer block runs from line 120 to line 131.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the citation lands on the decoder setup and must search for the settlement path and the timer.

### Issue 4079

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-max-tokens-tool-json.md:10` says in the present tense that
`readJsonOutcome()` returns `kind: "ok"` whenever the accumulated tool JSON parses and passes the caller guard,
and line 124 says the successful parse path "returns `ok` without examining `finishReason`",
while `package/translation-repair/provider/src/chat-json-outcome.ts:282` gates
the reader with `if (isTruncatingFinishReason({ reply, },)) {`,
a helper matching `max_tokens` and `length` at lines 215-216,
before any parse.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-tense account tells a reader that an admission bypass HEAD refuses is live,
so the record's claim about current code is wrong.
