# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.36, read on 2026-12-06

Unapproved and non-final.
One Claude Sonnet reader wrote this for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the code's writers,
so this is a second pass and never an independent review,
and the owner declares completion.
Every finding says whether I read it,
ran it,
or reasoned it (a consequence I drew and did not see happen).
Nothing was built,
no test suite was run,
and nothing was committed,
published,
filed or pushed.

## How I read

- **Tags.**
  - alpha.35 is commit `7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635`.
  - alpha.36 is commit `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f`,
    the release bot's commit.
  - Its parent is the merge `ed5e05834eb9e8b0f598e5376c914bb40c7c5d12`.
  - The release commit changes only the `version =` line of `Cargo.toml` and of `Cargo.lock` (`git diff ed5e05834e a9243d65c9`).
- **Diff size.**
  - `git diff <alpha.35> <alpha.36> -- package/mpm-shadow` is 16 files,
    2,790 insertions and 55 deletions.
  - Without `package/mpm-shadow/cli/doc` (the alpha.35 read,
    1,370 lines) and the two version lines it is 13 files,
    +1,418 -53 (`git diff --shortstat 7a7acfc32d ed5e05834e`).
    That is the merge message's count.
  - `git diff --stat <alpha.36 tag> -- package/mpm-shadow` against the working tree was empty at the start and at the end,
    so every path and line below is the alpha.36 text.
    The diff is kept as `keep/diff-alpha35-to-alpha36-without-the-doc-folder.diff`.
- **The brief.**
  - Found at `~/temp/agent/pi-runs/git-policy-cli-mpm-shadow-the-pass-orders-build-numbers-by-their-number-and-keeps-a-version-it-cannot-order-prompt.md`,
    read whole.
  - The bar I used for check 2 is its title ("so it never deletes a newer build for an older one") and its step 3:
    mend in the keep rule and not in `compare_versions`;
    order a prefix plus whole number by that number;
    "a name the keep rule still cannot order against a name it would keep is kept,
    with the one line".
  - The brief's step 3 is where the "keep what it cannot order" exception comes from.
    It is an agent's brief,
    not an owner answer.
- **Source read whole.**
  - `prune_cargo/the_versions_the_pass_keeps.rs` (412 lines).
  - `prune_cargo/the_names_kept_for_want_of_an_order.rs` (105 lines).
  - `prune_cargo/the_prune_itself/the_versions_no_order_places_it_says.rs` (88 lines).
  - The diffs of `prune_cargo.rs`,
    `the_prune_itself.rs`,
    `the_rule_that_decides_what_goes.rs`,
    `the_version_directories_under_the_toolchain_root.rs` and `README.md`.
- **Source read in part.**
  - `src/version.rs`:
    `numeric_core`,
    `pre_release`,
    `compare_identifiers`,
    `compare_pre_releases` and `compare_versions`.
  - `the_versions_on_disk.rs`,
    lines 40 to 140.
  - `cargo_installs.rs`:
    `recorded_version` and `version_names`.
  - `update_github/tag_names.rs`,
    lines 135 to 160.
- **Call sites.**
  `git grep` at the tag finds `the_names_that_stay` called from `the_rule_that_decides_what_goes.rs:154` (`plan_prune`),
  `:206` (the line's planner) and `the_version_directories_under_the_toolchain_root.rs:579` (the walk).
- **Tests.**
  - Read,
    not run:
    `prune_cargo_tests/the_order_the_cleanup_uses_for_version_names_tests.rs` lines 55 to 268;
    the non-comment lines of `tests/the_cleanup_keeps_the_names_it_cannot_order.rs`;
    and all of `prune_cargo/the_names_kept_for_want_of_an_order_tests.rs`.
  - Lines 1 to 54 of the first file (imports and helpers) I did not read.
- **README.**
  - Cleanup section,
    lines 3046 to 3112.
  - The new paragraph,
    lines 3114 to 3139.
  - "What a release note must hold",
    line 5214 onward.
  - `package/crate-release/cli/README.md` line 505.
- **Records.**
  - `doc/handover/questions-for-the-owner.md`,
    lines 210 to 245:
    the open question whether `service-install` runs here.
    It waits for "one more dry listing" after this fix.
  - `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
    lines 25 to 29.
  - The alpha.35 read,
    `package/mpm-shadow/cli/doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md`:
    M2,
    M3,
    L6,
    L7 and checks 3 and 5.
    This report follows its shape and repeats its fixtures.

What I ran:

- **Fixtures.**
  - All under `env -i` with `PATH=/usr/bin`,
    a disposable `HOME` and `XDG_*` folders under `cases/` in the scratch folder.
  - The alpha.36 binary's `--version` and `prune --help`,
    and `prune --global --toolchain` on 17 disposable stores.
    Each store got a dry run of the alpha.35 control,
    a dry run of alpha.36,
    and a real pass of alpha.36 on that store only.
  - The control is the alpha.35 release's binary,
    downloaded again by me and checked with `sha256sum --check` (`keep/control-alpha35-sha256sum-check.txt`).
    Its hash is `a0c51ab041a83e80b462b0696196857ca93daaf8c9c28f8489bcf1b24fabace4`.
  - A real pass ran only after a script checked that every line of the preceding dry run named a path inside that store.
  - Stdout,
    stderr and exit status are kept apart per run in `keep/cases/<case>/`;
    `keep/cases-index.txt` has one block per case.
- **Real account,
  read-only.**
  - Four `prune ... --dry-run` runs:
    the installed `.cache/toolchain-bin/mpm-shadow` and the alpha.35 control,
    each in both scopes.
  - Three listings of both stores to depth three,
    with modification times and the units:
    `keep/real-state-before-the-real-dry-runs.txt` (2026-12-06T07:41:35-05:00),
    `...-after-the-real-dry-runs.txt`,
    and `real-state-final-after-all-runs.txt` (2026-12-06T07:51:20-05:00).
  - `systemctl --user --no-ask-password list-unit-files 'mpm-shadow*'` and `list-units --all 'mpm-shadow*'`,
    listing only.
    They list none each time.
- **GitHub.**
  `gh release view`,
  `gh release download` and `gh attestation verify` (both archives).

Two incidental notices:

- One `git show` and one `ps` command printed a notice that the repository's commit service made a backup push of `main` for commits `6a41ee895d` and `9f77d8035e`.
  Those are other sessions' commits;
  I made none.
- The `ps` listing also printed other sessions' long `systemd-run` command lines,
  with paths and a `PATH` value but no credential.
  I used none of it.

## Summary

High 0,
medium 0,
low 5.

Verdict on M2 of the alpha.35 read:

- **Closed for the state M2 met (ran).**
  - `b1391 b1392 b1398 b1399` gives the same answer in three listing orders the file system gave me,
    and it is the version order's:
    the two highest numbers stay.
  - The alpha.35 control on the same stores was wrong in the alpha.35 read's first order (it kept `b1391` and deleted `b1392`) and in a third order (it deleted `b1398`).
- **Closed on the real listing (ran).**
  - The installed binary has the same bytes as the downloaded one.
    It no longer names `b1398` of `github-lemonade-sdk-llamacpp-rocm`;
    it names `b1392`.
  - The alpha.35 control,
    run in the same minute,
    still names `b1398`.
- **Not closed for names the version order places wrongly without answering Equal (ran on fixtures,
  never met on this account).**
  `v2.0.0` and `r-b1001` still go while an older name stays,
  in both releases (L1).

What held:

- The archive is what `main` built (check 1).
- `compare_versions` is unchanged:
  the diff of `src/version.rs` between the tags is empty (check 2).
- The pass keeps what its code says in 17 fixtures.
  It prints the one line to stderr for names kept for want of an order.
  The dotted control gives the same answer as alpha.35 (check 3).
- The real listing changed in exactly one entry (check 4).

The five lows:

- **L1:**
  the new order covers only names `compare_versions` calls Equal.
  The release note and one README sentence say more.
- **L2:**
  the one line says "them" and "instead of the two newest" where one name or two names are kept,
  names no store or path,
  and repeats on every pass.
- **L3:**
  the owner's "newest 2 of any tool" now has an exception for names that cannot be placed.
  The README bullet still says "at most",
  and no owner record carries the exception.
- **L4:**
  one README sentence,
  copied from the brief,
  is wider than the code.
- **L5:**
  no named control reaches five branches of the new order.
  I ran each one.

## Check 1: the published archive is what `main` built

All of this I ran,
from files downloaded into `downloaded-release-assets-untrusted/` and extracted into `extracted-x86_64-untrusted/`.
The binary was started by absolute path with another folder as its working directory.

- **Release.**
  `mpm-shadow v0.2.7-alpha.36`,
  published 2026-12-06T12:30:08Z,
  not a draft,
  `targetCommitish` `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f`,
  three assets:
  the two archives and the sums file (`keep/release-view.json`).
- **Sums.**
  - `sha256sum --check --ignore-missing` says `OK` for both archives,
    exit 0.
  - The x86_64 hash is `365c70b589c0a961f2a61c74b4b954cfce8caefa7ad3872ba67c6d89d5261af5`.
    It equals `.tools["mpm-shadow"].artifacts["linux-x64"].sha256` in `toolchain.lock.json` at `e0f8fd0244`.
    The `linux-x64-musl` row holds the same.
  - The two arm64 rows hold `db257518d35be2767ca23ee9ffa0015ed2ddb0e38108a528a484810f7aed590a`,
    the aarch64 archive's.
  - The lock row was written from the release,
    so it is the same source as the sums file and no second witness.
- **Attestation.**
  - `gh attestation verify <archive> --repo Aquaticats/Monochromatic` exits 0 and prints nothing without `--format json`.
  - Read as JSON (`keep/check1-attestation-verify-json-summary.txt`):
    subject sha256 `365c70b5...`,
    builder `.github/workflows/cargo-publish.yml@refs/heads/main`,
    source digest `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f`,
    trigger `workflow_dispatch`,
    run `https://github.com/Aquaticats/Monochromatic/actions/runs/47649347212/attempts/1`.
  - `git merge-base --is-ancestor a9243d65c9 main` says yes.
    The aarch64 archive verifies the same way (exit 0,
    subject `db257518...`,
    same source digest).
  - So the archive is what the repository's publish workflow built from the tagged commit on `main`.
    I did not rebuild the crate,
    so "byte for byte what a local build gives" is not checked.
- **README.**
  The archive's `README.md` is byte-identical to `git show <tag>:package/mpm-shadow/cli/README.md` (`cmp` exit 0,
  sha256 `35ce82c8c0216db76679000a1745f102b34603f13a5c7ac8613b55780ff54dde`,
  5,281 lines).
- **Binary.**
  - `mpm-shadow --version` prints `mpm-shadow 0.2.7-alpha.36`.
  - The installed `.cache/toolchain-bin/mpm-shadow` prints the same and has the same sha256 as the extracted binary,
    `a67c9eac008564fe36a14f4e0fe8875b315b49999b0f9351e66e4aa3da5e6a16`.
- **Help.**
  `prune --help` is byte-identical between alpha.35 and alpha.36 (`keep/run-prune-help-a35.txt`,
  `keep/run-prune-help-a36.txt`).
  So L6 of the alpha.35 read still holds:
  the `--toolchain` help still says it deletes versions "no known lock names" and does not mention the new line.

## Check 2: the round's change against its brief's bar

### What the change is (read)

The rule is `the_names_that_stay` in `the_versions_the_pass_keeps.rs`.

- **Finished names only.**
  It counts only finished names (`:353` to `:359`).
- **"Older than" (`the_rule_tells_left_is_older`,
  `:201` to `:230`).**
  - It uses `compare_versions` first.
  - Only when that answers Equal does it look at a build number.
  - Both names must end in digits with something before them (`the_prefix_and_the_number`,
    `:131` to `:146`;
    an all-digit name has none).
  - The two prefixes must be the same text.
  - The digit runs are compared as whole numbers without parsing (`a_whole_number_is_below`,
    `:165` to `:177`):
    leading zeros dropped,
    fewer digits is smaller,
    else text order.
  - Any other pair is "cannot tell".
- **The count (`the_names_the_rule_keeps`,
  `:285` to `:316`).**
  - It removes every name that has at least two names newer in the set,
    repeated until none qualifies.
  - A name therefore goes only when two names that stay are provably newer.
  - The answer is a function of the set of names (a `BTreeSet`),
    not of the listing.
  - I reasoned that the repetition does one productive round and one idle round:
    "older" is transitive (a total preorder from `compare_versions`,
    refined only inside one Equal class and one prefix),
    so a survivor never has a doomed name among its newer names.
    The loop is harmless.
- **Pins.**
  - Pinned names are added after the count (`:402` to `:407`) and left out of the set the line names.
  - A pinned name still takes one of the two places,
    as in alpha.35.
- **Line input.**
  `cannot_order` is every kept name that cannot be told apart from another kept name (`:384` to `:391`).
  That is what the line names.

`compare_versions` is unchanged:
`git diff <alpha.35> <alpha.36> -- package/mpm-shadow/cli/src/version.rs` is empty (ran;
the file is 507 lines at the tag).
That meets the brief's "NOT in `compare_versions`".

The other deleting sites are not touched:

- The own-crate arm of `plan_prune` and `newest_finished` still use `compare_versions` alone (`the_rule_that_decides_what_goes.rs:125`,
  `:134`,
  `:247`).
- The read of the locks taken again before each deletion is the same code.
- The only change in `the_prune_itself.rs` is the one call that says the lines before the first deletion,
  and the type the walk now returns.

### The README paragraph against the code (lines 3114 to 3139)

Four of its clauses match what I ran:

- `b1399` is newer than `b1398`,
  and `b1398` newer than `b1392` (check 3).
- A name still unplaced is kept,
  and the pass says one line naming the tool and the names,
  on stderr (check 3).
- Three revisions are all kept,
  and a store of revisions keeps every revision,
  with the line said by a dry run and by a real pass.
- The order is the keep rule's own and not `compare_versions`' (the empty diff).
  The pointer to the alpha.35 read's M2 resolves to an existing file.

Two are wider than the code (L1,
L4).

## Check 3: what the pass keeps and removes on disposable stores

Every run is the released alpha.36 binary unless it says "control",
which is the alpha.35 release's binary on the same store.

A fixture is a tool folder `github-example-tool` of the `archive` route (or `cargo/fixturecrate` of the `cargo` route) under the fixture's machine-wide store.
Each name is finished,
and a machine-wide lock names the pinned version.

Listing order on this ZFS file system is a per-folder hash order.
To get a wanted order I made folders anew until one listed the names that way,
then moved it into the store whole (`scripts/make-the-case.sh`).

The three revision names are the real `slint` revision `85e3eb76...` (REV1) and two made-up 40-digit hexadecimal names,
`0a1b2c3d...` (REV2) and `fedcba98...` (REV3).

### The four build names in three listing orders

- **Listed `b1391 b1398 b1392 b1399`,
  `b1399` pinned (the alpha.35 read's first order).**
  - Control would delete `b1392` and keep `b1391` and `b1398`.
  - Alpha.36 would delete `b1391` and `b1392`,
    and the real pass deleted those two and left `b1398 b1399`.
- **Listed `b1399 b1398 b1392 b1391`,
  `b1391` pinned (the alpha.35 read's second order).**
  - Control and alpha.36 both would delete `b1392`;
    the real pass left `b1399 b1398 b1391`.
  - The control is right here by the listing's luck,
    so this fixture alone shows nothing about the fix.
    That is why I made the other two.
- **Listed `b1399 b1392 b1398 b1391`,
  `b1399` pinned (a third order).**
  - Control would delete `b1398` and `b1391`.
  - Alpha.36 would delete `b1392` and `b1391`,
    and the real pass left `b1399 b1398`.

In all three,
alpha.36 keeps the two highest numbers and the pinned name,
and prints nothing to stderr.

### The dotted control

- Names `1.0.1 1.0.2 1.0.8 1.0.9`,
  `1.0.9` pinned,
  listed `1.0.9 1.0.1 1.0.8 1.0.2`.
- Control and alpha.36 both would delete `1.0.2` and `1.0.1`.
  The real pass deleted them and left `1.0.9 1.0.8`.
  Unchanged.

### Names the order cannot sort, and the line

- **Two revisions (REV1,
  REV2),
  no pin.**
  - Control and alpha.36 both would delete nothing,
    and the real pass deleted nothing.
  - Alpha.36 prints one line to stderr,
    in the dry run and in the real pass.
    REV1 and REV2 stand for the 40-digit names:

    ```text
    mpm-shadow: kept REV2, REV1 of github-example-tool: this cleanup cannot tell which of them is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours wants it
    ```

  - The names are in byte order,
    so `0a1b...` comes before `85e3...`.
- **Two revisions,
  REV1 pinned.**
  Nothing is deleted by either release.
  Alpha.36 prints the same line with one name:
  `kept REV2 of github-example-tool: this cleanup cannot tell which of them is the newer, so it kept them instead ...` (L2).
- **Three revisions,
  no pin,
  listed `REV1 REV3 REV2`.**
  The control would delete `REV2`.
  Alpha.36 deletes nothing and prints the line naming all three.
  This is the fixture that tells the releases apart.
- **Three revisions,
  REV1 pinned,
  listed `REV2 REV3 REV1`.**
  Neither deletes anything;
  alpha.36 names `REV2` and `REV3`.
- **Cargo route,
  three names the version order calls Equal.**
  - Names `1.0.0+aaa 1.0.0+bbb 1.0.0+ccc`,
    no pin,
    listed `1.0.0+ccc 1.0.0+aaa 1.0.0+bbb`.
  - The control would delete `1.0.0+bbb`.
    Alpha.36 deletes nothing and prints one line,
    once:
    `kept 1.0.0+aaa, 1.0.0+bbb, 1.0.0+ccc of fixturecrate: ...`.
  - The merge message names this as having no store control.
    I ran it,
    and the line prints once.
- **Names with a space,
  a newline and an escape character (`alpha`,
  `be ta`,
  `ga<newline>mma`,
  `de<escape>lta`).**
  - Alpha.36 prints `kept alpha, be ta, de\u{1b}lta, ga\nmma of github-example-tool: ...`,
    so unseen characters are written out.
  - The list is joined with `, `,
    so a name holding that text itself would read as two names.
    I did not try one.

### Mixed and edge names

- **Four build names and REV1,
  `b1399` pinned,
  listed `b1399 REV1 b1392 b1398 b1391`.**
  - The control would delete `b1392`,
    `b1398` and `b1391`.
    It keeps REV1 and the pin,
    so the newest unpinned build is deleted.
  - Alpha.36 would delete `b1392` and `b1391` and keep `b1398`.
    Its line names `REV1` and `b1398` and leaves out the pinned `b1399`.
  - `b1391` and `b1392` cannot be placed against REV1 and go because two kept build names are provably newer (L4).
- **`a1 a2 b5 b6` (two prefixes,
  each with numbers).**
  - The control would delete `a2` and `a1`.
  - Alpha.36 deletes nothing and names all four:
    `a1 < a2` and `b5 < b6` are known,
    and no name has two known-newer names.
- **Leading zeros and equal numbers `b09 b9 b10 b11`.**
  Alpha.36 deletes `b9` and `b09` and keeps `b10 b11`.
  The control deletes `b09` and `b10`.
- **A number wider than 64 bits beside a one-digit one `b9 b99999999999999999999 b100000000000000000000 b100000000000000000001`.**
  - Alpha.36 deletes `b9` and `b99999999999999999999` and keeps the two 21-digit names.
  - The control deletes the two 20- and 21-digit names it listed last.
    "Without parsing" holds.
- **The tool with no lock row at all (`b1391 b1392 b1398 b1399`).**
  Both releases print the existing "no lock this run reads names the tool folder" sentence and delete `b1392` and `b1391`.
  The listing happened to agree.
- **Two shapes the order does not reach (L1).**
  `v0.9.0 v1.0.0 v1.9.0 v2.0.0` and `r-b999 r-b1000 r-b1001 r-b1002`.
  Both releases answer the same,
  and wrongly.

No pass on these stores reached outside its fixture folder.

## Check 4: the real stores

I ran four dry runs from the repository root.

- The installed `.cache/toolchain-bin/mpm-shadow` (alpha.36,
  sha256 `a67c9eac...`) and the alpha.35 control ran in the same minute.
- The machine-wide scope ran at 2026-12-06T07:41:44-05:00 and the repository scope at 07:41:48 (alpha.36) and 07:41:49 (control).
- Exit was 0 each time,
  with no stderr line (`keep/real-dry-runs/`).

Alpha.36,
repository scope (`prune --toolchain --dry-run`):

```text
would delete ~/.local/share/monochromatic-dev/toolchain/an-install-finished
would delete ~/.local/share/monochromatic-dev/toolchain/downloads/android-sdk-24.0-commandlinetools-linux-17093898_latest.zip
```

Alpha.36,
machine-wide scope (`prune --global --toolchain --dry-run`):

```text
would delete ~/.local/share/monochromatic-dev/toolchain-global/cargo/md-viewer/0.3.19
would delete ~/.local/share/monochromatic-dev/toolchain-global/github-lemonade-sdk-llamacpp-rocm/b1392
```

The control lists the same four entries,
with `b1398` in the place of `b1392`.
So the installed alpha.36 no longer names `b1398`;
it names `b1392`.

Every entry,
with its birth and size (`stat`,
`du`;
`keep/real-entries-births-and-sizes.txt`):

- **`toolchain/an-install-finished`.**
  - This is the marker an install leaves,
    and a pass removes it first.
  - Its modification time moved 07:37:19,
    07:38:39,
    07:45:54 while I read.
    Another session's installs wrote it,
    which I reasoned and did not trace.
    My runs used fixture folders only.
- **`toolchain/downloads/android-sdk-24.0-commandlinetools-linux-17093898_latest.zip`:**
  172,115,615 bytes,
  born 2026-12-03T02:14:29.
- **`toolchain-global/cargo/md-viewer/0.3.19`:**
  28 MiB,
  born 2026-11-30T01:48:44.
  `0.3.21` and `0.3.22` are newer and `0.3.22` is pinned.
- **`toolchain-global/github-lemonade-sdk-llamacpp-rocm/b1392`:**
  1,428 MiB,
  born 2026-11-30T01:48:21,
  finished.
  It is older than `b1398` (1,452 MiB) and `b1399` (1,459 MiB,
  pinned).

Why `b1391` (1,429 MiB,
born 2026-11-28T18:24:51) still stays is inferred,
as in the alpha.35 read's M3.
I did not trace the real pass,
and I did not re-check which processes hide their record.

- `ps` printed UTC,
  so I subtracted five hours.
- The session processes (`systemd`,
  `kwin_wayland`,
  `polkit-kde-auth`,
  `kwalletd6`) started 2026-11-29T05:19:17 to 05:19:28-05:00 (`keep/real-hidden-process-candidates-start-times.txt`).
  Those names and times match the alpha.35 read's list.
- `b1391` was born before them,
  so the age rule of M3 keeps it.
  It keeps the same way `md-viewer/0.3.15`,
  `aws/2.42.5` and the Android 23.0 archive,
  which this listing does not name.
- `b1392` was born after them,
  so that rule no longer keeps it,
  and the count no longer does either.

Other non-dotted names in the real stores (`keep/real-stores-version-names-listing-read-only.txt`):

- `llama.cpp` and `llama.cpp-cpu` hold `b9829` alone.
- The `slint` store holds one revision (`85e3eb76...`,
  31 MiB).
- `java` holds two `temurin-...` names and printed no line.
  I reasoned that the order places them and did not test it.
- No store on this account holds two names that need the new line.

Bracket:

- The listings at 07:41:35 and 07:51:20,
  to depth three with times,
  differ only in the marker's modification time (`keep/real-state-before-vs-final-diff.txt`).
- A names-only listing taken at 07:37:48 and a final one are identical.
- No unit file naming `mpm-shadow` exists,
  and `list-units --all` lists none.
- I ran no prune that was not a dry run against the real stores.
  The 17 real passes ran only on fixtures under `cases/`.

## Check 5: the release note

The note,
from the release commit's subject:
"The cleanup pass orders build numbers such as b1398 by their number and keeps a version it cannot order,
so it no longer deletes a newer build and keeps an older one (round ed5e05834e)."

- It is 185 characters after the `release 0.2.7-alpha.36: ` prefix;
  the whole subject is 232.
  That is inside the limit of 200 ("Notes are one line ... at most 200 characters",
  `package/crate-release/cli/README.md:505`).
- It names one round,
  and the release carries one round (`git log 7a7acfc32d..ed5e05834e -- package/mpm-shadow` shows the three round commits and the alpha.35 read).
  The README's rule for releases that carry several does not bind it.
- The release page body holds none of the change:
  "monochromatic-mpm-shadow v0.2.7-alpha.36.
  Not published to crates.io:
  a version labelled alpha or beta goes to GitHub releases only.. Linux only ..." (a doubled period after "only").
- `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` still has no mention of alpha.33 to alpha.36 and ends at the alpha.29 read.
  That is alpha.35's L7,
  carried over.

Against the code:

- "Orders build numbers such as b1398 by their number":
  true for a prefix plus a whole number when `compare_versions` calls the pair Equal (ran).
- "Keeps a version it cannot order":
  true (ran).
- "So it no longer deletes a newer build and keeps an older one":
  true for the names M2 met and for revisions.
  Not true for names `compare_versions` places wrongly without answering Equal (L1).

What it leaves out that a person installing needs:

- The first pass on this account now deletes `b1392` (1,428 MiB),
  the marker,
  the Android 24.0 download (172 MB) and `md-viewer/0.3.19`,
  and no longer `b1398`.
  The open owner question waits for exactly this listing.
- Nothing runs until `mpm-shadow service-install` is run,
  and this account has no unit (unchanged from alpha.35).
- A store whose names cannot be placed (revisions of `cargo-git` tools,
  names of no number) is no longer trimmed.
  Every pass,
  dry runs included,
  says the line on stderr,
  which is the journal for a unit (L2,
  L3).
  The README says so;
  the note does not.
- `compare_versions` is unchanged,
  so `update`,
  the resolver and the lock check still call `b1398` and `b1399` Equal.
  The note says "the cleanup pass",
  which is exact.
  I did not measure what `update` does with such names.

## Low

### L1: the new order covers only names `compare_versions` calls Equal, and the note and one README sentence say more

Ran,
alpha.36 and the control on the same stores,
both answering the same:

- **`v0.9.0 v1.0.0 v1.9.0 v2.0.0`.**
  - Both would delete `v2.0.0` and `v1.0.0` and keep `v1.9.0` and `v0.9.0`.
  - Read:
    `numeric_core` turns a piece that is not a number into 0 (`piece.parse::<u64>().unwrap_or(0)`),
    so `v1.9.0` is `[0, 9, 0]` and `v2.0.0` is `[0, 0, 0]`.
    They are not Equal,
    and the wrong way round.
  - Alpha.36's line even says "cannot tell which of them is the newer" about `v0.9.0` and `v1.9.0` while the newest name is deleted.
- **`r-b999 r-b1000 r-b1001 r-b1002`.**
  - Both would delete `r-b1001` and `r-b1000` and keep `r-b1002` and `r-b999`.
  - Read:
    `pre_release` takes the text after the first hyphen (`b999`,
    `b1002`),
    and `compare_identifiers` compares two non-numeric identifiers as text.
    So `b999` is above `b1002`.

Both are the M2 symptom.
The fallback by number runs only when the version order answers Equal (`the_versions_the_pass_keeps.rs:207` to `:210`).
The README says "that order answers Equal for a name that is not a dotted number",
which is not so for these two.

Not met here:

- No lock or store of this account holds a name of either shape (read in the two locks and the stores:
  `b1399`,
  `b9829`,
  one revision,
  `nightly-2026-12-06`,
  `2026-02-08`,
  `temurin-...`).
- Where a GitHub tag is a whole version,
  the update path strips a leading `v` (`update_github/tag_names.rs:152`).

What is lost if met:
disk and a download,
no work.

Cheapest change:
one README sentence saying the number order reaches only the Equal case.
Widening it is a design choice the owner may not want.

### L2: the line's words and reach

The line is `mpm-shadow: kept <names> of <tool>: this cleanup cannot tell which of them is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours wants it`.

Ran:

- With one unpinned name beside a pinned one (REV1 pinned,
  REV2 not),
  it reads "kept REV2 ... which of them ... kept them".
- With exactly two names that cannot be placed,
  the control also keeps both,
  so nothing is kept "instead of the two newest",
  yet the line is said on every pass.
  It informs from the third name on.
- It names the tool or crate and not the store or a path.
  A line from a repository pass and one from a machine-wide pass read alike,
  and "delete a directory by hand" does not say where.
  The sibling line about a copy kept for want of a marker names the path.
- It is said by a dry run as well.
  It comes from `the_kept_name_line` (`the_names_kept_for_want_of_an_order.rs:86` to `:105`).

Not met on this account.
What is lost is attention,
not work.

Cheapest change:
build the line from the tool folder's path and word the one-name case apart.

### L3: the owner's limit has an exception no owner record holds

The owner's answer is "Only keep the newest 2 of any tool."
and "Newest two plus pinned (Recommended)" (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:27` and `:29`).
The README bullet at line 3056 still says any tool "keeps at most its two newest finished versions and every version a known lock pins".

The new paragraph,
58 lines later at 3114,
says a name that cannot be placed is never deleted for being outside the two.
Ran:
three revisions all stay,
and a store of revisions keeps every revision.

I found no owner answer or planning record for the exception:

- I searched `doc/decision`,
  `doc/planning` and `doc/handover` uncapped,
  with `llamacpp`,
  `b1398`,
  `b1392`,
  `unorderable`,
  `cannot order`,
  `cannot be ordered`,
  `kept for want of an order` and `build-numbered`.
- The only mpm-shadow hit is `doc/handover/questions-for-the-owner.md:225`,
  which is the defect statement,
  not an answer.
- The exception comes from the brief's step 3.
  The alpha.35 read named "keep both and say so" as its cheapest change,
  and the round took it.
  Both are agents' choices,
  and the round is marked unapproved.

Not met here:
the one real revision store has one revision.

What is lost if met:
about 31 MiB (`du` of the `slint` revision) per superseded revision,
until a person removes it by hand.

Cheapest change:
one question to the owner (may an unplaceable name stay for ever?),
and correct the README bullet's "at most" meanwhile.

### L4: one README sentence is wider than the code

The README,
copying the brief's step 3,
says:
"A name this still cannot place against a name the tool keeps is kept rather than deleted".

Ran:
with `b1391 b1392 b1398 b1399` and REV1,
`b1391` and `b1392` cannot be placed against the kept REV1 and are deleted,
because two kept build names are provably newer.

The code's condition is "at least two kept names provably newer".
That is safe,
since deleting them cannot delete the newer of two builds.
By the brief's own wording `b1391` would be kept,
so the code is narrower than the brief and the README.

The same paragraph's "and so are `b1398` and a pair of 40-digit Git revisions" reads as pairing `b1398` with the revisions in one comparison.
It is true only as "all of them are Equal".
The merge message already named this sentence.

Cheapest change:
two edits of words.

### L5: five branches have no control, and one test's example contradicts the rule

I read all three new test files and ran none.

- The unit controls call `plan_prune`,
  which is the cargo route.
  The store control is the only one that reaches the walk,
  and it only does a dry run,
  in one creation order.
  "Both listing orders" is held at the unit level only.
- An `rg` over the three files for `leading zero`,
  `00000`,
  `18446744073709551615`,
  `different prefix`,
  `prefixes differ`,
  `fixed point` and `b09` found nothing.
  The three helper functions are named only in `the_versions_the_pass_keeps.rs`.
- So no control reaches these five:
  - the leading-zero branch of `a_whole_number_is_below`;
  - its digit-count branch;
  - the pair of two prefixes;
  - a mixed build-and-revision set;
  - the cargo route's line in a store run.
- I ran each on the released binary and it matched the rule (check 3).
- The line's unit test `the_line_names_the_tool_the_names_the_reason_and_the_remedy` uses `b1398, b1399` as its example names.
  That is a pair the rule places,
  so as documentation it shows a line the pass would never print.
  No control has exactly one name or exactly two names for the line (L2).
- The loop's second round can have no name to remove,
  so no control for it can exist (reasoned).

This is a gap in what is held,
not a defect found.
Which controls pass in the release build is not known to me.

## What this release left as it was

Reasoned from the diff and the help's bytes,
none of it a finding of this release:

- the `prune --toolchain` help sentence of alpha.35's L6;
- the records file that stops at alpha.29 (L7);
- a release page that names no change;
- the rule of M3 (four entries stay by it on this account);
- `compare_versions` calling `b1398` and `b1399` Equal.

## Not verified

- Nothing was built and no test suite was run.
  The merge message's "1,497 tests passed" is not mine.
- The pass on the real stores was read by its dry listing and the births,
  not traced.
  Why `b1391` stays is inferred,
  as in the alpha.35 read.
- `update`,
  the resolver and the lock check with names such as `b1398` were not run.
- The process-hold rule,
  an unreadable lock,
  and the read taken again before each deletion are unchanged code and I did not exercise them.
- Names whose bytes are not text,
  a name holding `, `,
  and a store of many hundred revisions were not tried.
  The pass's time on a large set is not measured.
- The aarch64 binary was verified for hash and attestation only,
  not run.
- I ran no `service-install`,
  no `systemctl` but the three listings,
  and nothing against the real stores but four dry runs.
- The other three crates' tags were not compared.

Finished after 2026-12-06T07:51:20-05:00 (the last listing before this write-up) by one same-vendor reader;
second pass of `7a7acfc32d85e21a0bc5f796560dc2dfb6c3a635` through `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f`,
unapproved and non-final.

## Summary by severity

- **High:** 0.
- **Medium:** 0.
- **Low:**
  - **L1:**
    the number order covers only Equal answers.
    `v2.0.0` and `r-b1001` still go while an older name stays,
    in both releases.
    None met on this account.
  - **L2:**
    the one line reads wrongly for one or two names,
    names no store or path,
    and repeats every pass.
  - **L3:**
    the owner's "newest 2 of any tool" now has an exception that only the brief carries.
    The README bullet still says "at most",
    and revision stores are never trimmed.
  - **L4:**
    one README sentence,
    copied from the brief,
    is wider than the code.
  - **L5:**
    five branches have no control;
    I ran each and each matched the rule.
- **M2 verdict:**
  closed on fixtures and on the real listing.
  The installed binary names `b1392` and no longer `b1398`.
- **Real stores:**
  unchanged except the marker another session wrote.
  The first pass would delete four entries:
  the marker,
  the Android 24.0 download,
  `md-viewer/0.3.19` and `b1392`.
