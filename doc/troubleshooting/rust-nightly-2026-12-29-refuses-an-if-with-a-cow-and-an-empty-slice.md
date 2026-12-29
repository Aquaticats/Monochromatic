# Rust nightly 2026-12-29 refuses an `if` whose branches are a borrowed `Cow` and an empty slice, so `asn1-rs` 0.7.2 does not compile

**Written by Claude**,
2026-12-29.
No owner statement on this page.

## Symptom

The daily update moved the repository from `nightly-2026-12-28` to `nightly-2026-12-29` (`28c35fad64a`).
The next run of `main` was red in "Rust Clippy and rustfmt" and "closure rule check" (GitHub run `52466309506`),
both for `package/secret-store/cli`,
which takes `asn1-rs` 0.7.2 through `rcgen` and `x509-parser`:

```text
# asn1-rs-0.7.2/src/asn1_types/oid.rs:255 to 261
error[E0308]: `if` and `else` have incompatible types
258 |             &[]
    |             ^^^ expected `&Cow<'_, [u8]>`, found `&[_; 0]`
```

Neither the crate nor our lock of it had changed:
0.7.2 is of 2026-05-18.

## What was measured

The same lines without the crate,
compiled by each compiler:

```rust
// probe.rs
use std::borrow::Cow;
pub struct Oid<'a> { pub asn1: Cow<'a, [u8]>, pub relative: bool }
impl<'a> Oid<'a> {
    pub fn count(&self) -> usize {
        let bytes = if self.relative { &self.asn1 } else if self.asn1.is_empty() { &[] } else { &self.asn1[1..] };
        return bytes.len();
    }
}
```

```sh
# in the folder of probe.rs; <date> is the nightly to ask
"$HOME/.rustup/toolchains/nightly-<date>-x86_64-unknown-linux-gnu/bin/rustc" --edition 2021 --crate-type lib --emit metadata probe.rs
```

- `nightly-2026-12-28` (`69d1f356e`):
  exit 0.
- `nightly-2026-12-29` (`543beefeb`):
  exit 1 with the error of the crate.

On 2026-12-29 the same probe ran on a rented Beam machine (round prefix `rz`),
using the `rustc` and `rust-std` components that `rust-lang/rust` keeps for each first-parent merge
between those commits at `https://ci-artifacts.rust-lang.org/rustc-builds/<full-sha>/`.
The guest ran `rustc --edition 2021 --crate-type lib --emit metadata probe.rs`,
and each build's `rustc --version --verbose` named its expected `commit-hash`:

- `f89776b33d5e2e865da4b2719ed1f31cea686c17` (merge #168203,
  "Add regression test for wrong type passed to TransmuteFrom ICE"):
  exit 0.
- `8ef94ed76b11b93ad5dd7fd369b63cd6cd24ac17` (merge #166975,
  codegen support for indirect zero sized returns):
  exit 0.
- `78d83d0e10c4c51ac7ece97f9594c9570d2f5113` (merge #147484,
  "Fix check_expr_if to point to a more accurate location of the compilation error in some cases";
  change commit `82877ceeb5541f01b6d974bcb2b8dd33de4664e3`):
  exit 1 with the error of the crate.
- `80657933166edced1ec1cd5c24cb2a2cf63f595a` (merge #168297,
  rollup of #166891,
  #168183,
  #167535,
  #167970 and #168253):
  exit 1.
- `be2bf37fd7d30be0efcd64030c09e842b78e198b` (merge #168110,
  "Add explicit old solver revisions"):
  exit 1.
- `543beefebe9b92570125380e9bdbdd8b0cf55ad1` (merge #168305,
  rollup of #168247,
  #160739 and #167897,
  the `nightly-2026-12-29` commit):
  exit 1.

The first bad merge is `78d83d0e10c4c51ac7ece97f9594c9570d2f5113`,
the merge of #147484;
the merge before it,
`8ef94ed76b11b93ad5dd7fd369b63cd6cd24ac17`,
compiles.

## Root cause

The change is the merge of [rust-lang/rust#147484][pr-147484].
Its title and body describe correcting where the mismatch error points
(closes #146190,
"The compilation error prompt points to the wrong location"),
and no test or note in it announces a new rejection.
The merged code (`78d83d0e10c4c51ac7ece97f9594c9570d2f5113`) creates one
`CoerceMany` for the whole `if` chain ([`_if.rs:34-35`][rust-if-coerce])
and coerces each later branch against the preceding one ([`_if.rs:55-92`][rust-if-branch]);
before the merge,
each nested `if` had its own `CoerceMany`,
and the outer `if` checked the inner `if` as one expression ([`expr.rs:1372-1386`][rust-expr-old]).
In the probe's unannotated chain the first branch has type `&Cow<'_, [u8]>`,
the second `&[_; 0]` and the third `&[u8]`.
`try_find_coercion_lub` tries only the new type to the previous type
and the previous type to the new type ([`coercion.rs:1499-1521`][rust-lub]);
neither direction converts `&Cow<'_, [u8]>` and `&[_; 0]`,
so it reports the mismatch before the third branch is seen.

The reference says every `if` expression has the same type in all situations
([`if-expr.md:51-52`][reference-if-type]).
For a series of `if` branches it uses least upper bound coercion
([`type-coercions.md:212-218`][reference-lub-uses]),
with the target beginning at the first branch type
and a mutual supertype computed when neither branch coerces to the other
([`type-coercions.md:226-239`][reference-lub-algorithm]).
The branches here have common type `&[u8]`:
`&Cow<[u8]>` deref-coerces to `&[u8]`
([`type-coercions.md:126-127`][reference-deref]),
and `&[u8; 0]` unsize-coerces to `&[u8]`
([`type-coercions.md:155-163`][reference-unsize-pointer],
[`type-coercions.md:187-188`][reference-unsize-slice]).
Accepting the probe is therefore what the reference's `if` branch LUB rule describes;
the refusal is a regression from #147484,
not an intended incompatibility.

No announcement accompanies it:
`gh pr view 147484 --repo rust-lang/rust --json labels,body` on 2026-12-29 returned the labels `T-compiler`,
`T-types`,
`T-clippy` and `merged-by-bors`
and no crater or future-incompatibility note,
and `gh api --paginate repos/rust-lang/rust/issues/147484/comments` held no
crater run or future-incompatibility comment.

## Workaround

No workaround remains.
`chromapm.plan.jsonc` asks for `rust@nightly` again,
and `pants --no-pantsd run //:chromapm.update -- rust` wrote `chromapm.lock.json` with `nightly-2026-12-29`.
`package/linter/monochromatic-lint-closure/rust-toolchain.toml` already named that nightly,
so the closure rule check reads the same compiler.

`package/secret-store/cli` no longer asks `rcgen` for the feature `x509-parser`.
`src/certificates_for_sites/the_authority.rs` builds the authority from its name,
key usages and key,
where it used to read its certificate back with `Issuer::from_ca_cert_pem`.
`cargo tree --edges normal` for that package no longer lists `x509-parser` or `asn1-rs`.
`Cargo.lock` keeps both entries because `rcgen` 0.14.12 declares `x509-parser` as an optional dependency,
and Cargo lists optional dependencies in its lock even when the feature is off;
a fresh `cargo generate-lockfile --offline` for a package that asks only for `aws_lc_rs`,
`crypto` and `pem` writes the same entries.
The build selects neither package.

An authority file written before the change keeps working:
`SiteCertificates::from_text` parses the certificate and checks its public key against the key beside it,
then signs with the same authority name and key identifier the certificate carries.
A damaged or foreign certificate file is refused with `CertificateProblem::Making(CouldNotParseCertificate)`
or `CertificateProblem::Foreign`.

## What does not help

- A newer crate:
  0.7.2 is the newest stable release of `asn1-rs` (crates.io,
  2026-12-29).
- Leaving the crate out:
  `the_authority.rs` of the secret store reads its own certificate with `Issuer::from_ca_cert_pem`,
  which `rcgen` offers only with its feature `x509-parser`.

## Upstream filing decision

The decision is do not file.
The draft is in section `Draft: a regression report, do not file as-is`
and is marked do not file as-is.

### Out-of-scope check

`.out-of-scope/` was listed on 2026-12-29,
and `rg -n -i 'rust-lang/rust|rustc|compiler' .out-of-scope` returned no entry.
No exemption applies.

### Duplicate search

Run on 2026-12-29 against `rust-lang/rust`:

- `gh search issues --repo rust-lang/rust 'asn1-rs' --limit 100`:
  hits include closed #151951 ("Latest rust cannot build ans1-rs",
  2026-02-01,
  a privacy-invariant ICE),
  not this `E0308`;
  no hit reports this error.
- `gh search issues --repo rust-lang/rust '"if" "else" "incompatible types" "Cow"' --limit 100`:
  no results.
- `gh search issues --repo rust-lang/rust 'if-else-type-mismatch-chain' --limit 100`:
  unrelated issues,
  none about this error.
- `gh search issues --repo rust-lang/rust 'check_expr_if' --limit 30`:
  nine unrelated hits,
  none about this error.
- `gh search issues --repo rust-lang/rust '147484' --limit 20`:
  no results.
- `gh search issues --repo rust-lang/rust 'if chain LUB regression' --limit 50`:
  no results.
- `gh search issues --repo rust-lang/rust 'if branches common type deref coercion' --limit 50`:
  no results.
- `gh search issues --repo rust-lang/rust '147484 OR 146190' --limit 50`:
  only closed #146190,
  the issue #147484 closes.
- `gh search prs --repo rust-lang/rust '147484' --limit 20`:
  #147484 and unrelated performance pull requests, none a fix.
- `gh search prs --repo rust-lang/rust 'check_expr_if' --limit 100`:
  #147484, #140283, #139594 and #143213, none a follow-up fix.
- `gh search prs --repo rust-lang/rust 'if chain regression' --limit 50`:
  no results.
- `gh search prs --repo rust-lang/rust 'if branches common type' --limit 50`:
  no results.

No matching issue exists,
so there is no duplicate to link and no thread to comment on.

### Work in progress

- `gh pr list --repo rust-lang/rust --state all --search 'compiler/rustc_hir_typeck/src/_if.rs' --limit 50`:
  only #147484 on 2026-12-28.
- `gh pr list --repo rust-lang/rust --state all --search 'check_expr_if' --limit 50`:
  #147484, #140283 (merged 2026-01-30), #139594 (merged 2025-06-27) and #143213 (merged 2025-07-13);
  none is open or fixes this rejection.
- `gh api repos/rust-lang/rust/commits?path=compiler/rustc_hir_typeck/src/_if.rs&per_page=10`:
  only `82877ceeb5` and `78d83d0e10` on 2026-12-28,
  both #147484.
- `gh api repos/rust-lang/rust/commits?path=compiler/rustc_hir_typeck/src/expr.rs&per_page=10`:
  the same two commits are newest;
  the older commits are unrelated.
- Comments on #147484 and #146190 make no claim to fix this rejection.
- Fork branches were not searched.

No open work or claimed fix was found.

### The 6-constraint check

1.  Is it really upstream's fault?
    Yes.
    This is type-checking behavior, not wording or an architectural restriction:
    #147484 makes acceptance of a valid `if` chain depend on branch order,
    against the reference's LUB rule in section `Root cause`.
2.  Can upstream fix it?
    Yes.
    The fix belongs in `compiler/rustc_hir_typeck/src/_if.rs` and its coercion handling;
    nothing architectural prevents restoring the accepted branch set
    while keeping the improved diagnostic spans.
3.  Are they supporting this use case?
    Yes.
    The reference documents LUB coercion for a series of `if` branches
    ([`type-coercions.md:212-218`][reference-lub-uses]),
    and `asn1-rs` 0.7.2 is an ordinary public crate.
4.  Would the repo welcome our contribution?
    No.
    On 2026-12-29 at `main` commit `52425e399f63c24507127cb1b36ad4564c2708ef`,
    the [regression template][issue-regression] line 11 and the [bug report template][issue-bug-report] line 10 say:
    "Please do not post LLM generated text in issues.
    LLM text must be clearly quoted,
    and the issue must stand on its own even if the quote is removed."
    [CONTRIBUTING.md:32-38][upstream-contributing] points to the LLM usage policy at [llm-usage-policy][],
    which bans LLM-created comments,
    with the words "Comments that are originally created by an LLM",
    and applies them to issue bodies and PR descriptions;
    it defines "originally created by an LLM" to include text later edited by a human.
    [writing.md:45-48][upstream-llm-writing] says "LLM-created GitHub comments are banned."
    [AGENTS.md:5-6][upstream-agents-policy] says the policy applies to all
    LLM-generated text even if a human later edits it,
    and [AGENTS.md:164-189][upstream-agents-soundness] bans LLM-generated edits
    to soundness-sensitive code including type checking.
    This agent cannot truthfully author an issue that satisfies that policy;
    a human would need to verify the bug and write their own report.
    Constraint 4 fails.
5.  Will they likely fix it?
    Plausibly yes.
    The regression is fresh and unintended,
    no documented won't-fix was found,
    and no maintainer declined a comparable request;
    absence of signal is not a fail.
6.  Have we prototyped a minimal fix compatible with their architecture?
    No.
    No prototype was built;
    the auto-prototype rule does not trigger because constraint 4 fails.
    The draft's suggested fix names locations but is not a tested patch,
    so constraint 6 is unmet.

### Risk to the poster and readiness check

Filing would put a real account in front of Rust's compiler maintainers.
On 2026-12-29 at `main` commit `52425e399f63c24507127cb1b36ad4564c2708ef`,
`gh search code --repo rust-lang/rust 'VOUCHED'`,
`'vouch'`,
`'blocklist'`
and `'AI-assisted'` returned no results,
and `.github/workflows` holds only `ci.yml`,
`ghcr.yml` and `post-merge.yml`,
none of which closes or filters issues from a trust list.
`triagebot.toml` auto-labels issues and pull requests and allows the label `llm-assisted`;
no trust or blocklist system was found.
Absence from this checkout does not prove absence from a live service,
so the filer should check the live repository on the day of posting.
The direct risk here is the LLM policy in section `The 6-constraint check`:
a maintainer can judge an agent-written report a violation,
and moderation or a denouncement can follow the poster's account to other projects.
The poster's account carries that risk,
and trust or denouncement effects may not stay private or be undoable.
The reproduction and source trace lower the ordinary low-effort risk;
this record has no prototype,
and the policy bans its issue text regardless.
This page makes no recommendation to file:
constraint 4 fails and constraint 6 is unmet.
Filing is the poster's decision.

Readiness items on 2026-12-29:

1.  Reproduce on latest release and other maintained lines:
    partially run.
    The probe ran on `nightly-2026-12-28`,
    `nightly-2026-12-29` and all six first-parent merge builds between them (section `What was measured`).
    The release list was not read,
    and stable and beta were not tested.
2.  Read prior art in the touched code:
    read #147484 (body, comments, files and merge) and #146190 in full;
    checked #139594 and #140283 by title and description;
    #151951 is a different privacy-invariant ICE.
3.  Fit the target's intake:
    read `.github/ISSUE_TEMPLATE/regression.md`,
    `bug_report.md`,
    `config.yml`,
    `.github/pull_request_template.md`,
    `CONTRIBUTING.md`,
    `AGENTS.md` and the LLM usage policy.
    The draft follows the regression template's section order;
    it is in section `Draft: a regression report, do not file as-is`.
    No template field needs a value only the poster can answer.
    The LLM policy bans an LLM-created issue body,
    and the repository's agent rules ban LLM edits to type checking;
    that blocker cannot be cleared by this run.
4.  Read what automation does to a new filing:
    `.github/workflows` holds only `ci.yml`,
    `ghcr.yml` and `post-merge.yml`;
    `triagebot.toml` auto-labels issues and pull requests and allows the `llm-assisted` label.
    No auto-close or trust-list workflow was found.
5.  Re-run duplicate,
    work-in-progress and trust searches on the day:
    done in sections `Duplicate search`,
    `Work in progress` and `Risk to the poster and readiness check` on 2026-12-29.
    The cited code exists on `rust-lang/rust` at `52425e399f63c24507127cb1b36ad4564c2708ef`
    (`_if.rs` lines 58 and 92 are unchanged),
    and on `rust-lang/reference` at `master` commit `e88e83147c199adbf35ebf3619278fb20d310037`
    (`if-expr.md` line 52,
    `type-coercions.md` lines 127,
    218 and 239).
6.  Run the draft's reproduction exactly as written:
    run on the rented machine on 2026-12-29 with the same probe and rustc command as section `What was measured`;
    exit 0 on `8ef94ed76b11b93ad5dd7fd369b63cd6cd24ac17` and exit 1 on
    `78d83d0e10c4c51ac7ece97f9594c9570d2f5113` and `543beefebe9b92570125380e9bdbdd8b0cf55ad1`.
    No separate reproduction repository was run.
7.  Make the reproduction runnable by others:
    not run.
    No reproduction repository was created,
    private or public,
    because this round posts nothing on GitHub and has no permission to create one;
    this is a blocker that keeps the draft marked do not file as-is.
8.  Verdict:
    constraint 4 fails and constraint 6 is unmet,
    readiness item 7 is blocked by this round's no-posting rule,
    and the draft is kept as an audit record with no recommendation to file.
    The blocker is upstream's ban on LLM-created issue text;
    it would clear only by a human who verifies the bug and authors their own
    issue without using this draft as its body.

### Draft: a regression report, do not file as-is

The draft is marked do not file as-is because constraint 4 fails and no prototype exists.
The labels line is outside the body.

Title:
`nightly-2026-12-29 rejects an if-else chain whose branches share slice type &[u8]`

Labels:
`C-bug`,
`regression-untriaged`

~~~md
### Code

```rust
use std::borrow::Cow;
pub struct Oid<'a> { pub asn1: Cow<'a, [u8]>, pub relative: bool }
impl<'a> Oid<'a> {
    pub fn count(&self) -> usize {
        let bytes = if self.relative { &self.asn1 } else if self.asn1.is_empty() { &[] } else { &self.asn1[1..] };
        return bytes.len();
    }
}
```

I expected this `if` chain to compile as on `nightly-2026-12-28`.
Instead `nightly-2026-12-29` reports error `E0308` on that chain.

### Version it worked on

`nightly-2026-12-28`:

```text
rustc 1.103.0-nightly (69d1f356e 2026-12-27)
commit-hash: 69d1f356ef897d81becf3a29c0cfa47f9e467a63
```

The first bad merge is `78d83d0e10c4c51ac7ece97f9594c9570d2f5113` (#147484);
its parent merge `8ef94ed76b11b93ad5dd7fd369b63cd6cd24ac17` compiles.

### Version with regression

`nightly-2026-12-29`:

```text
rustc 1.103.0-nightly (543beefeb 2026-12-28)
binary: rustc
commit-hash: 543beefebe9b92570125380e9bdbdd8b0cf55ad1
commit-date: 2026-12-28
host: x86_64-unknown-linux-gnu
release: 1.103.0-nightly
LLVM version: 23.1.8
```

```text
error[E0308]: `if` and `else` have incompatible types
  |                                        ---------- expected because of this         ^^^ expected `&Cow<'_, [u8]>`, found `&[_; 0]`
  |
  = note: expected reference `&Cow<'_, [u8]>`
             found reference `&[_; 0]`
```

### Backtrace

Not a crash; no backtrace.

### Root cause

`if` branches use least upper bound coercion
([`type-coercions.md:212-218`][reference-lub-uses]);
`&Cow<[u8]>` deref-coerces to `&[u8]`
([`type-coercions.md:126-127`][reference-deref]),
and `&[u8; 0]` unsize-coerces to `&[u8]`
([`type-coercions.md:155-163`][reference-unsize-pointer],
[`type-coercions.md:187-188`][reference-unsize-slice]),
so the branches have common type `&[u8]`.
The reference says an `if` expression uses LUB with a mutual supertype
([`type-coercions.md:226-239`][reference-lub-algorithm]),
and the type must be the same in all situations
([`if-expr.md:51-52`][reference-if-type]).

PR #147484 changed `check_expr_if` to flatten else-if branches into one
`CoerceMany` ([`_if.rs:34-35`][rust-if-coerce]) and coerced each later branch
against the preceding one ([`_if.rs:55-92`][rust-if-branch]);
before it, each nested `if` had its own `CoerceMany` and the outer `if` checked
the inner `if` as one expression ([`expr.rs:1372-1386`][rust-expr-old]).
In source order `&Cow`, `&[_; 0]`, `&[u8]`, `try_find_coercion_lub` tries only
new to previous and previous to new ([`coercion.rs:1499-1521`][rust-lub]);
neither holds for `&Cow` and `&[_; 0]`, so the mismatch is reported before the
third branch is seen.

### Suggested fix

Keep the improved diagnostic spans without making branch acceptance depend on
the order `try_find_coercion_lub` sees the branches.
The pre-#147484 code at [`expr.rs:1372-1386`][rust-expr-old] gave each nested
`if` its own `CoerceMany`;
restoring that, or deferring the LUB in [`_if.rs:55-92`][rust-if-branch] until
all branch types are known, are concrete candidate locations.
This is not prototyped.
~~~

[issue-regression]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/.github/ISSUE_TEMPLATE/regression.md?plain=1#L11
[issue-bug-report]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/.github/ISSUE_TEMPLATE/bug_report.md?plain=1#L10
[upstream-contributing]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/CONTRIBUTING.md#L32-L38
[llm-usage-policy]: https://forge.rust-lang.org/policies/llm-usage.html#:~:text=Comments%20that%20are%20originally%20created%20by%20an%20LLM
[upstream-llm-writing]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/src/doc/rustc-dev-guide/src/llm-guidance/writing.md#L45-L48
[upstream-agents-policy]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/AGENTS.md#L5-L6
[upstream-agents-soundness]: https://github.com/rust-lang/rust/blob/52425e399f63c24507127cb1b36ad4564c2708ef/AGENTS.md#L164-L189
[pr-147484]: https://github.com/rust-lang/rust/pull/147484
[rust-if-coerce]: https://github.com/rust-lang/rust/blob/78d83d0e10c4c51ac7ece97f9594c9570d2f5113/compiler/rustc_hir_typeck/src/_if.rs#L34-L35
[rust-if-branch]: https://github.com/rust-lang/rust/blob/78d83d0e10c4c51ac7ece97f9594c9570d2f5113/compiler/rustc_hir_typeck/src/_if.rs#L55-L92
[rust-expr-old]: https://github.com/rust-lang/rust/blob/8ef94ed76b11b93ad5dd7fd369b63cd6cd24ac17/compiler/rustc_hir_typeck/src/expr.rs#L1372-L1386
[rust-lub]: https://github.com/rust-lang/rust/blob/78d83d0e10c4c51ac7ece97f9594c9570d2f5113/compiler/rustc_hir_typeck/src/coercion.rs#L1499-L1521
[reference-if-type]: https://github.com/rust-lang/reference/blob/eac7589a8f42067ee9a9f1b2e4f2691577503e85/src/expressions/if-expr.md#L51-L52
[reference-deref]: https://github.com/rust-lang/reference/blob/70c99cb152e25d6d134d952be868a8c53c4c894f/src/type-coercions.md#L126-L127
[reference-unsize-pointer]: https://github.com/rust-lang/reference/blob/70c99cb152e25d6d134d952be868a8c53c4c894f/src/type-coercions.md#L155-L163
[reference-unsize-slice]: https://github.com/rust-lang/reference/blob/70c99cb152e25d6d134d952be868a8c53c4c894f/src/type-coercions.md#L187-L188
[reference-lub-uses]: https://github.com/rust-lang/reference/blob/70c99cb152e25d6d134d952be868a8c53c4c894f/src/type-coercions.md#L212-L218
[reference-lub-algorithm]: https://github.com/rust-lang/reference/blob/70c99cb152e25d6d134d952be868a8c53c4c894f/src/type-coercions.md#L226-L239
