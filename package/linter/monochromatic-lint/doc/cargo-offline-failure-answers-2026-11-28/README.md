# What cargo says when an offline resolution fails

Status:
unapproved and non-final.
Only the owner declares work complete.

What this folder holds:
the answers a `cargo metadata --offline --locked` gave in throwaway cargo homes on 2026-11-28,
the line of cargo's own source that builds each,
which of them the linter treats as a gap a fetch fills,
which are a check that could not be made,
and what in the answers tells a cold cache from a lockfile a raise left behind.
Every capture here but one was made by the round that wrote this folder,
between 2026-11-28T21:41:38-05:00 and 2026-11-28T21:42:04-05:00 as each file's own modification time reads,
and `commands.txt` gives the command behind each.
The exception is `failed-to-select-a-version.stderr`,
the earlier round's capture of the same phrase from its other arm,
kept beside the new one because the two are what this folder is about.
The read of 2026-11-28 then found four git shapes whose answer is a skip a fetch could not end,
and the round of 2026-11-29 added their captures,
the refusal `cargo fetch --locked` gives on them,
and the answers of two further states:
what a lockfile that pins a missing version prints,
and what a mistyped crate name prints.
Those were made by the commit that added them,
whose own time is 2026-11-29T06:04:10-05:00
(`git log --format=%cI`),
with cargo 1.102.0-nightly
(`39eba940b 2026-11-27`),
in the same scopes and the same offline posture,
and `commands.txt` gives each command.

## How each answer was produced

The clock read `2026-11-28T21:59:12-05:00` when this account was written (`date --iso-8601=seconds`).
The cargo was 1.102.0-nightly (`ae8f06eb4 2026-11-21`),
the program of the nightly toolchain this machine runs,
and each run was a `systemd-run --user --scope --slice=agent-work.slice` scope,
with `MemoryMax=4G`,
`CPUQuota=200%`,
`TasksMax=512`,
`IOWeight=1`,
and `RuntimeMaxSec=900`.

Each run had its own `CARGO_HOME` in the round's scratch folder,
`env --ignore-environment` gave it the whole of its environment,
and the network was unreachable:
every `cargo` ran inside `unshare --user --net`.
The command of every capture is

```sh
cargo metadata --offline --locked --format-version 1 --manifest-path Cargo.toml
```

except the three whose lockfile had to exist first,
which ran `cargo generate-lockfile --offline` before it.

The paths inside the answers and in `commands.txt` are the round's scratch folder.
They are part of the capture,
and no other record cites them.

## The states, and what each is

- `no-matching-package.stderr`:
  a package depending on `libc = "0.2"` with an empty `CARGO_HOME`,
  so the offline index holds no entry for the crate.
  A gap a fetch fills.
- `failed-to-download.stderr`:
  the crates.io index entry copied from this machine's cache with no archive in the cache,
  and a lockfile that pins `libc v0.2.191`.
  The resolution succeeds from the lock and the download fails,
  so this is the third phrase the classifier reads,
  and the one this machine prints from its own cold Dylint driver cache.
  A gap a fetch fills.
- `git-checkout-offline.stderr`:
  a git dependency whose database the cargo home does not hold.
  Its first line names the dependency and its last says
  `can't checkout from '...': you are in the offline mode (--offline)`.
  A gap a fetch fills,
  which the same folder's warm arm proves:
  `cargo fetch` with the offline flag off copied the `file://` database in,
  and the same `cargo metadata --offline --locked` then exited `0` with nothing on standard error.
- `raised-requirement.stderr`:
  a directory source replacing crates.io with `foo 1.0.0` vendored,
  a lockfile generated for `foo = "1"`,
  and a requirement raised to `foo = ">=1.5"`.
  `failed to select a version for the requirement`.
- `failed-to-select-a-version.stderr`:
  the phrase above from the earlier round's capture,
  for a requirement no published version matches at all (`=0.0.0`).
  Both files are kept because the phrase has two arms.
- `no-lockfile.stderr`:
  a package with no `Cargo.lock` under `--locked`.
  `cannot create the lock file ... because --locked was passed to prevent this`,
  and a `help:` line that says how to write it without the network.
- `stale-lock-file.stderr`:
  a lockfile generated before a path dependency was added to the manifest.
  `cannot update the lock file ... because --locked was passed to prevent this`,
  and the same `help:` line.
- `lock-would-change.stderr`:
  the requirement raised past the locked version where the offline index does hold a version that
  satisfies it (`libc = "=0.2.0"`,
  the index entry from this machine's cache).
  Cargo resolves and refuses the lockfile,
  which is the state this file exists to tell apart from `raised-requirement.stderr`.
- `coloured-cold-registry.stderr`:
  the cold registry answer with `CARGO_TERM_COLOR=always`,
  whose `error` label stands behind `ESC[1m` and `ESC[91m`,
  so the line does not start with `error`.
- `git-rev-bumped-cold.stderr`:
  this repository's own shape.
  A git dependency pinned by `rev`,
  a tracked lockfile that pins another revision,
  and a cargo home that holds no database for the source.
  `can't checkout from '...': you are in the offline mode (--offline)` on its last line,
  and nothing about the lockfile.
  This is the answer whose skip alpha.31 named `cargo fetch --locked` for,
  and `git-rev-bumped-cold-fetch-locked.stderr` is that command's own answer:
  it fetches the database and then refuses the lockfile,
  `cannot update the lock file ... because --locked was passed to prevent this`,
  status 101.
- `git-lock-before-dep-cold.stderr`:
  the same,
  with a lockfile written before the git dependency was added,
  whose refusal `cargo fetch --locked` gives is `git-lock-before-dep-cold-fetch-locked.stderr`.
- `git-no-lockfile-cold.stderr`:
  the same with no `Cargo.lock` at all.
- `git-lookup-offline.stderr`:
  a branch dependency whose warm database holds no such branch,
  so cargo prints `failed to lookup reference in preexisting repository, and can't check for updates in
  offline mode (--offline)`.
  Its lockfile pins no reference,
  and `cargo fetch --locked` answers with the same lockfile refusal.
- `git-after-fetch-without-locked.stderr`:
  what the probe printed after `cargo fetch` without `--locked` on the first shape,
  which is nothing,
  with status `0`.
  The other three shapes ended the same way.
- `locked-to-a-missing-version.stderr`:
  a lockfile that pins `libc 0.2.191` against a cached index that stops below it,
  whose first line carries `(locked to 0.2.191)`.
- `a-name-no-index-holds.stderr`:
  a home whose index holds `libc` and a manifest that asks for `libcc`,
  which prints the same `no matching package named` line a cold index does.
- `workspace-outsider.stderr`:
  a package below a workspace that does not list it.
  Cargo's remedy stands two lines below its error,
  with no `help:` label.
- `manifest-parse-error.stderr`:
  a manifest whose `version` is `not-a-version`,
  with the position cargo prints below the error.

Four files show what the commands the messages name do:

- `raised-requirement-fetch-cannot-help.stderr`:
  `cargo fetch --locked` on the raised requirement,
  which fails with the same line the probe read.
  The fetch fills a cache arm and cannot fill a requirement arm.
- `no-lockfile-generated.Cargo.lock`:
  what `cargo generate-lockfile --offline` wrote for the package with no lockfile.
- `no-lockfile-metadata-after-generate.stderr`:
  the same package after that,
  whose `cargo metadata --offline --locked` exits `0` with nothing on standard error.
- `stale-lock-metadata-after-update.stderr`:
  the stale-lock package after `cargo update --offline`,
  which exits `0` with a warning about the fixture's own missing library target,
  so the command that message names writes a lock the probe accepts.

## Which of them a fetch fills

Cargo builds each line in its own source,
at the commit the installed version names,
downloaded as the source archive of `ae8f06eb4`:

- `no matching package named`,
  then the crate's name:
  `src/resolver/errors.rs:384`,
  `:432` and `:460`.
- `failed to download`,
  then the package id:
  `src/workspace/package.rs:420` and `:493`,
  whose cause is `attempting to make an HTTP request` followed by the offline flag that was specified
  (`src/util/network/http.rs:70` to `:74`).
- `can't checkout from '...': you are in the offline mode (--offline)`:
  `src/sources/git/source.rs:220`,
  built in the arm that runs when the cached database does not hold the revision,
  and reached only when the network is not allowed.
  `can't check for updates in offline mode (...)` is its sibling at `:211`.
  The answer's first line,
  `failed to get `x` as a dependency of package ...`,
  is built at `src/resolver/dep_cache.rs:328`,
  and `failed to load source for dependency` at `src/workspace/registry.rs:720`.
- `failed to select a version for the requirement`,
  then the name and the requirement:
  `src/resolver/errors.rs:256` and `:340`.
- the word `cannot`,
  then `update the lock file` or `create the lock file`,
  the path,
  and `because` the locked flag `was passed to prevent this`:
  `src/ops/lockfile.rs:58` to `:68`.
- the manifest error with its own parse report:
  the TOML parser's message,
  which cargo prints after none of the phrases above.

The first three name something the offline copy lacks,
which is what `cargo fetch --locked` fills,
and so does the git checkout whose lockfile pins the revision it names.
The git checkout whose lockfile pins none of it is not among them:
cargo resolves before it fetches,
so the fetch fills the database and then refuses the lockfile it had to write,
and only `cargo fetch` without `--locked` ends that state (measured 2026-11-29:
status 0,
and the probe then exited 0 on all four git shapes).
The last two name something a fetch changes nothing about:
a lockfile the command was told not to write,
and a manifest cargo cannot read.

## What in the answer tells a cold cache from a lockfile a raise left behind

Nothing in the resolution failure does,
and the captures say why,
with one exception this folder's 2026-11-29 captures hold:
an answer whose line carries `(locked to <version>)`
(`locked-to-a-missing-version.stderr`)
says the cache lacks the version the lockfile pins,
which is the cache arm alone.
A raised requirement that no offline version satisfies prints
`failed to select a version for the requirement` (`raised-requirement.stderr`),
and a cache that lacks the version a lockfile pins prints
``failed to download `libc v0.2.191` `` (`failed-to-download.stderr`):
the second is the cache gap,
and it is a different phrase,
because a lockfile that satisfies the manifest lets the resolution finish.
The one state that prints `failed to select a version` with a lockfile present has no version the offline copy can see,
so a fetch and a new lock are both candidates and the answer prefers neither.
That is why the message names both causes and both commands.

The state the README calls "a lockfile cargo refuses to update" is a third answer,
`cannot update the lock file ... because --locked was passed to prevent this`,
and it is the one cargo prints when the version the manifest needs **is** available offline
(`lock-would-change.stderr`,
where the index holds `0.2.0` and the lock pins `0.2.191`).
So the raise reaches a skip only when the offline copy cannot satisfy it,
and reaches status `2` when it can:
`0.5.2-alpha.29`'s pass,
and the read of it,
both took the first for a cold cache and the second for a state the README already covered.

## What the linter does with each

`closure_offline_answer::offline_stop` reads the whole answer,
without colour escapes,
and names one of five causes.
`closure_offline_answer::cold_message` and `unreadable_message` build the two messages from them.

- `no-matching-package`,
  `failed-to-download` and `git-checkout-offline` are `Dependencies::Cold`:
  the package is skipped with `cargo fetch --locked` in its own directory.
- `raised-requirement` is `Dependencies::Cold` too,
  and its message names both causes and both commands.
- `no-lockfile`,
  `stale-lock-file`,
  `lock-would-change`,
  `workspace-outsider`,
  `manifest-parse-error`,
  and a git checkout whose lockfile pins no revision of the source it names
  are `Dependencies::Unreadable`:
  the package fails at its `Cargo.toml` with status `2`,
  the message names the state where cargo's own line is not enough,
  and it quotes the whole of cargo's message.
- the Dylint driver's resolve probe reads the same causes,
  and treats a requirement no cached version matches as cold,
  because its throwaway crate pins `dylint_driver` at exactly one version and has no lockfile.

The constants the controls hold are the first lines of these captures,
each cited beside the control that holds it,
and every control was shown to fail with its phrase or its message taken out.
The 2026-11-29 round showed that guard by removing each line and running its control
(`line-filter`,
`lock-before-git`,
`cold-phrase-backtick`,
`locked-to-marker`,
`lookup-phrase`,
`lockfile-measurement`,
`incompleteness-sentence` and `stale-message-command`),
one removal at a time on a clean tree,
and restoring the line after each.

## The commands the two lockfile messages name

The message that says the lockfile no longer matches the manifest names
`cargo metadata --offline`,
this check's own command without `--locked`.
Measured 2026-11-29 in a throwaway home whose cached index and archives hold `libc` 0.2.189 and 0.2.191,
with a lockfile that pins `0.2.189` and a manifest that gained a path dependency:
`cargo update --offline` moved the pin to `0.2.191`,
`cargo generate-lockfile --offline` moved it to `0.2.191`,
and `cargo metadata --offline` wrote the lock and left the pin `0.2.189`.
All three left a lockfile the probe accepted,
so each is a working remedy;
the first two also change a version the manifest did not ask to change,
which is why the message names only the third.
The message for a package with no lockfile names `cargo generate-lockfile --offline`,
which writes one and downloads nothing (`no-lockfile-generated.Cargo.lock`,
`no-lockfile-metadata-after-generate.stderr`).

## What this folder does not hold

- A run with the network:
  every command was offline,
  and two copied one index entry from this machine's cache rather than fetching one.
- A registry flavour of the raised requirement.
  The directory source was used because it can be built offline without a second index,
  and the registry path reaches the same resolver error
  (`src/resolver/errors.rs:256`,
  and the offline note at `:503`).
- A real `cargo dylint` and a real rustup:
  the rules of the round forbid both,
  and every statement about them here is from their source or from the record beside this package.
