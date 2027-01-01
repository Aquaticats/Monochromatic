# monochromatic-browserslist

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Resolves this repository's `.browserslistrc` to the same target list npm `browserslist` 4.29.5 produces,
from `caniuse-lite` and `node-releases` data pinned by hash in a committed lock.
It supports only the seven query lines the repository uses.
Every other query form or config feature fails with an error whose message starts with `not implemented`.

## What it does

The recordings resolve a config file to its target browsers.
Each recording starts with a sample lock and cache built from the crate's committed `caniuse-lite` and `node-releases` data files,
and runs offline.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

Resolve a `.browserslistrc` to the target browser list:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/resolve-a-config-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resolve-a-config-in-zsh-still-light.svg">
<img src="asset/readme/resolve-a-config-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: monochromatic-browserslist shows a .browserslistrc and the locked data versions, then resolves the config to its target browser list.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/resolve-a-config-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resolve-a-config-in-bash-still-light.svg">
<img src="asset/readme/resolve-a-config-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: monochromatic-browserslist shows a .browserslistrc and the locked data versions, then resolves the config to its target browser list.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/resolve-a-config-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resolve-a-config-in-fish-still-light.svg">
<img src="asset/readme/resolve-a-config-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: monochromatic-browserslist shows a .browserslistrc and the locked data versions, then resolves the config to its target browser list.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/resolve-a-config-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resolve-a-config-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resolve-a-config-in-pwsh-still-light.svg">
<img src="asset/readme/resolve-a-config-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: monochromatic-browserslist shows a .browserslistrc and the locked data versions, then resolves the config to its target browser list.">
</picture>
</a>

</details>

A query outside the seven supported lines is refused with an error naming the query and its line:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/refuse-an-unsupported-query-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-an-unsupported-query-in-zsh-still-light.svg">
<img src="asset/readme/refuse-an-unsupported-query-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: monochromatic-browserslist shows an unsupported config with last 2 Chrome versions, then refuses it with a not implemented error naming the query and line.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/refuse-an-unsupported-query-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-an-unsupported-query-in-bash-still-light.svg">
<img src="asset/readme/refuse-an-unsupported-query-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: monochromatic-browserslist shows an unsupported config with last 2 Chrome versions, then refuses it with a not implemented error naming the query and line.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/refuse-an-unsupported-query-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-an-unsupported-query-in-fish-still-light.svg">
<img src="asset/readme/refuse-an-unsupported-query-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: monochromatic-browserslist shows an unsupported config with last 2 Chrome versions, then refuses it with a not implemented error naming the query and line.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/browserslist/core-rust/asset/readme/refuse-an-unsupported-query-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-an-unsupported-query-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-an-unsupported-query-in-pwsh-still-light.svg">
<img src="asset/readme/refuse-an-unsupported-query-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: monochromatic-browserslist shows an unsupported config with last 2 Chrome versions, then refuses it with a not implemented error naming the query and line.">
</picture>
</a>

</details>

## Why this crate exists

The user decided on 2026-10-30 that this repository would resolve its browserslist config with an implementation of our own;
[the decision record's Consequences section][decision-consequences] holds the user's words and the reasons,
under the bullet Browserslist.
The semantics being matched are specified,
with source citations,
in `doc/research/browserslist-subset-semantics.md`.

## Supported input

The `.browserslistrc` text is accepted when every line,
after removing `#` comments and trimming spaces and tabs,
is blank or exactly one of these:

- `last 1 Chrome versions`
- `last 1 ChromeAndroid versions`
- `last 1 Android versions`
- `Firefox ESR`
- `last 1 FirefoxAndroid versions`
- `last 1 node major versions`
- `not dead`

Anything else is refused with a `not implemented` error that names the query and the line.
That includes other spellings of the seven lines (case,
spacing,
singular `version`,
leading zeros),
every count other than 1,
`or` and `and`,
commas as separators,
CR line endings,
`[section]` headers,
`extends`,
and every other browserslist query family.
Only the count 1 is supported,
so browserslist's `last 0` and large-count quirks are unreachable.
Node.js pre-releases are not an unsupported form:
they are filtered out of the data (see "Deliberate differences from npm browserslist").

`not dead` evaluates browserslist's own `dead` expansion (`Baidu >= 0`,
`ie <= 11`,
`ie_mob <= 11`,
`bb <= 10`,
`op_mob <= 12.1`,
`samsung 4`) against the locked data and subtracts it from everything selected before it.
As in browserslist,
it is an error as the first query:
`` Write any browsers query (for instance, `defaults`) before `not dead` ``.

The output is sorted and deduplicated exactly as browserslist does it (names ascending,
versions descending).

## Deliberate differences from npm browserslist

Two results differ from npm browserslist 4.29.5 on purpose,
and both are named exceptions in the conformance test.

### Firefox ESR

The ESR entry is `firefox <major>` from the Mozilla product-details value pinned in the lock,
where npm hard-codes a constant.

### Node.js pre-releases

Pre-release Node.js versions (any version with a semver pre-release part,
such as `27.0.0-alpha.0.0.0`) are dropped from the node-releases data before `last 1 node major versions` is evaluated.
npm browserslist with node-releases 2.0.62 resolves that query to only `node 27.0.0-alpha.0.0.0`,
hiding every `26.x` release;
this crate resolves it to the `26.x` list.
The user's decision is in [the decision record's Consequences section][decision-consequences].
The source trace,
the reproduction and the tradeoff are in [the Node.js pre-release note][node-prerelease-note].
A stable release is unaffected:
only a dash in the version (after removing any `+build` suffix) marks a pre-release.

## Library API

The file-enforcer engine calls these (all re-exported at the crate root):

- `resolve_browserslistrc(config_text: &str, lock: &DataLock, source: &DataSource)`
  returns `Result<Vec<String>, BrowserslistError>`.
- `render_browserslistrc(config_text: &str, lock: &DataLock, source: &DataSource)`
  returns `Result<String, BrowserslistError>`.
- `render_resolved_json(targets: &[String])` returns `String`.
- `DataLock::from_json(text: &str)` returns `Result<DataLock, BrowserslistError>`.
- `DataSource::user_default()` returns `Result<DataSource, BrowserslistError>`.

Typical use,
with the lock text read from `browserslist-data.lock.json` at the repository root:

```rust
//! The engine's call,
//! inside a function that returns `Result`.
let lock = monochromatic_browserslist::DataLock::from_json(&lock_text)?;
let source = monochromatic_browserslist::DataSource::user_default()?;
let resolved_json = monochromatic_browserslist::render_browserslistrc(&config_text, &lock, &source)?;
```

`render_browserslistrc` returns the exact content of `.browserslistrc.resolved.local.json`:
`JSON.stringify(targets, null, 2)` plus a newline,
with `[]` for an empty result.
Config and query errors are reported before any cache read or download.
`DataSource::user_default()` uses the platform user cache directory (through the `directories` crate)
and `https://registry.npmjs.org`;
tests and tools build a `DataSource` with other values.

Calls are synchronous.
The async HTTP stack runs on a private thread and runtime,
and only when a pinned tarball is missing from the cache,
so the call works inside or outside an async runtime.

## Data lock and cache

`browserslist-data.lock.json`,
at the repository root so that the file-enforcer `browserslist` rule names it
as its `lock` path,
pins `caniuse-lite` and `node-releases` by version and npm `dist.integrity` (sha-512),
and the Firefox ESR value from Mozilla product-details (for example `153.9.0esr`).
The library only reads the lock;
it never picks versions.

The cache holds the verified tarballs,
named by the hex SHA-512 of the pinned integrity,
under the user cache directory.
Every read re-verifies the bytes.
A cache miss,
or an entry that fails verification,
fetches exactly the pinned tarball from `<registry>/<name>/-/<name>-<version>.tgz`,
verifies it,
and writes it atomically.
Redirects are not followed,
and plain `http` is accepted only for loopback hosts (the tests' fake registry).

## Updating the lock

`pants --no-pantsd export-codegen //package/browserslist/core-rust:update` runs the binary's `update` command.
It asks the registry for the newest published `caniuse-lite` and `node-releases`,
reads `FIREFOX_ESR` from `https://product-details.mozilla.org/1.0/firefox_versions.json`
(a value not shaped `<major>.<minor>.<patch>esr` fails with a diagnostic),
downloads and verifies the tarballs,
proves they decode,
and rewrites the lock.
A registry version whose characters fall outside letters,
digits,
dot,
dash and underscore is refused with the URL named,
the same rule the lock reader enforces,
so an update never writes a lock that `DataLock::from_json` rejects.
The task then runs `conformance:regenerate`,
so review the lock,
fixture and expectation diff afterwards.

The binary `monochromatic-browserslist` has four commands:

- `update` rewrites the lock.
- `export --out DIR` writes the verified pinned tarballs,
  which the conformance harness uses.
- `resolve --config PATH` prints the rendered resolved JSON for a config file.
- `check` asks the registry for the newest published `caniuse-lite` and `node-releases`,
  reads Mozilla's Firefox ESR,
  and proves the downloaded tarballs decode without writing the lock.
  When the network is down (a connection failure,
  timeout or non-200 answer),
  it prints a `live data check skipped: ...` line and exits 0;
  a reachable registry whose data this parser refuses exits 1 with the file and byte offset.

Each takes `--cache-dir DIR` and `--registry URL`;
`update`,
`export` and `resolve` take `--lock PATH`
(default `browserslist-data.lock.json`,
which is the repository-root lock when the command runs from the repository root;
the Pants tasks pass `../../../browserslist-data.lock.json`),
and `update` and `check` take `--mozilla URL`.

## Data files read

The parser for the packed `caniuse-lite` files (`data/agents.js`,
`data/browsers.js`,
`data/browserVersions.js`) is owned by this crate and accepts exactly the JavaScript literal subset those files use,
in one linear pass with a bounded nesting depth.
Numbers may be signed integers or plain decimals.
Anything outside the subset is an error naming the file and the byte offset.

`caniuse-lite` 1.0.30001827 introduced a second packed shape for `agents.js`,
and the parser reads both shapes:

- In the older shape,
  `A` is an object and every non-empty string in `C` is a `browserVersions.js` code.
- In the newer shape,
  `A` is an array,
  `C` holds numbers (counts of empty slots) and space-separated version names,
  and `F` holds release dates as deltas in days,
  including negative numbers.
  Numeric slot counts are bounded by the size of the file,
  and a malformed count,
  version list or shape is refused instead of guessed.

The other files of the package (feature and region tables) use the same compressed encoding in newer releases,
but this crate reads only the three packed files above and `node-releases`'s `data/processed/envs.json`.
From `node-releases`,
only the `version` field of `data/processed/envs.json` is read,
in file order.

## Tests

- `pants --no-pantsd export-codegen //package/browserslist/core-rust:test` runs everything offline with nextest.
  Network behavior is tested against a fake registry on a loopback port.
- `tests/command_line_program.rs` starts the built program:
  for a word it does not know,
  and for `resolve` on a lock of its own with a filled cache and with an empty one.
  The registry it names is refused before a connection is opened.
- `tests/conformance.rs` compares the resolver with the answers npm `browserslist` 4.29.5 gave in a container,
  over the seven lines together and each alone,
  orderings,
  comments,
  Node.js version variants,
  and representative refusals.
  The reference for the Firefox ESR entry is the locked Mozilla value,
  not npm's constant,
  and the reference for the Node.js entries is npm run on pre-release-free Node.js data.
  The cases where that differs from plain npm are checked to differ only in the pre-release node entries.
- `pants --no-pantsd export-codegen //package/browserslist/core-rust:test.live` runs the opt-in live test against the real registry and Mozilla,
  comparing the answer with the same pre-release-filtered,
  locked-ESR reference the conformance suite uses,
  and also decodes the newest published tarballs.
  Only a person running that task starts it;
  no timer or CI job does.
- `pants --no-pantsd export-codegen //package/browserslist/core-rust:lint.clippy` runs Clippy and then the `check` command against the live
  registry and Mozilla.
  The daily update discovers and runs this package task,
  so a publisher's packed-file change is reported there before anyone runs `update` by hand;
  when the network is down the command prints its skip line and exits 0,
  so it does not turn a push or the daily check red for an npm outage.
- `pants --no-pantsd export-codegen //package/browserslist/core-rust:conformance.regenerate` rebuilds `fixtures/data` and
  `conformance/expected.json` from the locked data with a bounded `podman` container (`--memory=2g --cpus=2`).
  The committed `fixtures/data` files are cut from `caniuse-lite` 1.0.30001835 and `node-releases` 2.0.69;
  `browsers.js` is unchanged from the previous fixture,
  and the other three files are byte copies of the tarball members `package/data/agents.js`,
  `package/data/browserVersions.js` and `package/data/processed/envs.json`.
  The container mounts `bin` and the `caught-value/core` package at `/repo/...` paths,
  with a symlink for the workspace import,
  because Node.js strips types only from files outside `node_modules`.
  The oracle records `BrowserslistError.message` bare;
  the class sets `prototype = Error.prototype` without an error slot,
  so `Error.isError` rejects it.
- `pants --no-pantsd run //package/browserslist/core-rust:lint.scripts.oxlint -- bin/oracle-container.ts bin/regenerate-conformance.ts bin/run-command.ts`
  and `pants --no-pantsd export-codegen //package/browserslist/core-rust:lint.scripts.types` check the maintenance scripts;
  a fresh worktree needs `pnpm install --offline --ignore-scripts` first
  (`doc/troubleshooting/oxlint-task-fails-in-worktree-without-node-modules.md`).

## Dependencies

`serde_json`,
`sha2`,
`base64`,
`directories`,
`tracing`,
`flate2`,
`tar`,
and the approved HTTP stack
(`hyper`,
`hyper-util`,
`http-body-util`,
`hyper-rustls`,
`tokio`).
The decision record approves `flate2` and `tar` (own registry fetch) and the HTTP stack.

## License

LGPL-3.0-or-later.

[decision-consequences]: ../../../doc/decision/file-enforcer-rust-rewrite.md#consequences
[node-prerelease-note]: ../../../doc/troubleshooting/browserslist-node-major-prerelease.md#npm-browserslist-4295-resolves-last-1-node-major-versions-to-a-nodejs-pre-release-once-node-releases-2062-lists-one
