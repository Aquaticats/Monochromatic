# uv 0.13.13 keeps its macOS library cache only where it exists, and ignores a relative `XDG_CACHE_HOME`

## Symptom

A reader who needs the directory uv keeps its cache in
cannot take it from uv's own help or from its storage page on macOS:

- the doc comment on `CacheArgs::cache_dir` says the cache
  "Defaults to `$XDG_CACHE_HOME/uv` or `$HOME/.cache/uv` on macOS and Linux,
  and `%LOCALAPPDATA%\uv\cache` on Windows.",
  while the 0.13.13 release prints only `Path to the cache directory` for `--cache-dir`
  ([`crates/uv-cache/src/cli.rs` lines 24 to 31](https://github.com/astral-sh/uv/blob/d228b22887770685ad2c1110e4d07105c0e3026a/crates/uv-cache/src/cli.rs#L24-L31)),
- [`docs/reference/storage.md` lines 30 to 42](https://github.com/astral-sh/uv/blob/d228b22887770685ad2c1110e4d07105c0e3026a/docs/reference/storage.md#L30-L42)
  lists the same two Unix answers and no macOS one,
- and a macOS machine whose uv predates the XDG convention still keeps its cache in `~/Library/Caches/uv`.

Both statements are true and neither is the whole rule:
on macOS uv asks `~/Library/Caches/uv` first,
and it keeps that directory only when it already exists,
then taking the XDG answer.
A consumer that derives the directory from the environment alone,
as this repository's wrapper did for `git-policy-cli`'s tool-cache exemption,
therefore names a directory uv may not use on macOS.
A consumer that assumes macOS ignores `XDG_CACHE_HOME`
names the wrong directory on a machine that has no `~/Library/Caches/uv`.

The XDG answer has a second rule the specification states and uv implements:
a relative `XDG_CACHE_HOME` is ignored.
`uv cache dir` printed the home cache with `XDG_CACHE_HOME=rel` set,
and it printed the same with `XDG_CACHE_HOME=` set,
so a consumer that takes the value verbatim can name a directory relative to its own working directory.

## Root cause

The order lives in `Cache::from_settings`,
[`crates/uv-cache/src/cli.rs` lines 43 to 74](https://github.com/astral-sh/uv/blob/d228b22887770685ad2c1110e4d07105c0e3026a/crates/uv-cache/src/cli.rs#L43-L74):

```rust
pub fn from_settings(no_cache: bool, cache_dir: Option<PathBuf>) -> Result<Self, io::Error> {
    if no_cache {
        Self::temp()
    } else if let Some(cache_dir) = cache_dir {
        Ok(Self::from_path(cache_dir))
    } else if let Some(cache_dir) = uv_dirs::legacy_user_cache_dir().filter(|dir| dir.exists())
    {
        // If the user has an existing directory at (e.g.) `/Users/user/Library/Caches/uv`,
        // respect it for backwards compatibility. Otherwise, prefer the XDG strategy, even on
        // macOS.
        Ok(Self::from_path(cache_dir))
    } else if let Some(cache_dir) = uv_dirs::user_cache_dir() {
        if cfg!(windows) {
            // On Windows, we append `cache` to the LocalAppData directory, i.e., prefer
            // `C:\Users\User\AppData\Local\uv\cache` over `C:\Users\User\AppData\Local\uv`.
```

Three facts follow from those lines.

1.  `--cache-dir` or `UV_CACHE_DIR` wins over every platform rule.
    `clap` refuses an empty `UV_CACHE_DIR` before this function runs:
    `uv cache dir` with `UV_CACHE_DIR=` exited 2 and printed
    `error: a value is required for '--cache-dir <CACHE_DIR>' but none was supplied`.
2.  The legacy step is filtered by `dir.exists()`,
    so it answers only a machine that already holds that directory,
    and it is asked before the XDG one.
3.  The two directories differ only where the native convention differs from the XDG one,
    which is macOS.

[`crates/uv-dirs/src/lib.rs` lines 43 to 64](https://github.com/astral-sh/uv/blob/d228b22887770685ad2c1110e4d07105c0e3026a/crates/uv-dirs/src/lib.rs#L43-L64)
builds both directories:

```rust
pub fn user_cache_dir() -> Option<PathBuf> {
    etcetera::base_strategy::choose_base_strategy()
        .ok()
        .map(|dirs| dirs.cache_dir().join("uv"))
}

/// Returns the legacy cache directory path.
pub fn legacy_user_cache_dir() -> Option<PathBuf> {
    etcetera::base_strategy::choose_native_strategy()
        .ok()
        .map(|dirs| dirs.cache_dir().join("uv"))
```

Both functions read a directory from `etcetera` 0.11.0,
the version `Cargo.lock` pins,
checked against the crate archive's `sha256` `de48cc4d…`,
whose strategies are chosen per target
([`src/base_strategy.rs` lines 53 to 61](https://github.com/lunacookies/etcetera/blob/07b3f54999e4f3ff0f027de0144c9349d820ce80/src/base_strategy.rs#L53-L61)):

```rust
cfg_if::cfg_if! {
    if #[cfg(target_os = "windows")] {
        create_strategies!(Windows, Windows);
    } else if #[cfg(any(target_os = "macos", target_os = "ios"))] {
        create_strategies!(Apple, Xdg);
    } else {
        create_strategies!(Xdg, Xdg);
    }
}
```

`choose_native_strategy` is the first of that pair and `choose_base_strategy` the second,
so macOS asks the Apple convention for the legacy directory,
and it asks the XDG convention for the current one.
Linux and the other Unix systems ask XDG for both.
The Apple cache directory is the library one and not application support
([`src/base_strategy/apple.rs` lines 67 to 69](https://github.com/lunacookies/etcetera/blob/07b3f54999e4f3ff0f027de0144c9349d820ce80/src/base_strategy/apple.rs#L67-L69)):

```rust
fn cache_dir(&self) -> PathBuf {
    self.home_dir.join("Library/Caches/")
}
```

The XDG strategy ignores a relative value,
which is where the second symptom comes from
([`src/base_strategy/xdg.rs` lines 175 to 204](https://github.com/lunacookies/etcetera/blob/07b3f54999e4f3ff0f027de0144c9349d820ce80/src/base_strategy/xdg.rs#L175-L204)):

```rust
fn env_var_or_none(env_var: &str) -> Option<PathBuf> {
    std::env::var_os(env_var).and_then(|path| {
        let path = PathBuf::from(path);

        // Return None if the path obtained from the environment variable isn’t absolute.
        if path.is_absolute() { Some(path) } else { None }
    })
}

fn env_var_or_default(&self, env_var: &str, default: impl AsRef<Path>) -> PathBuf {
    Self::env_var_or_none(env_var).unwrap_or_else(|| self.home_dir.join(default))
}

fn cache_dir(&self) -> PathBuf {
    self.env_var_or_default("XDG_CACHE_HOME", ".cache/")
}
```

Two earlier readings were wrong,
and the source in section `Root cause` disproves both.

- The doc comment on `legacy_user_cache_dir` says that function uses
  `/Users/user/Library/Application Support/uv` on macOS,
  which would make its first step equal the state directory's.
  The code calls `cache_dir()`,
  the Apple strategy puts `cache_dir()` in `Library/Caches/`,
  and it puts `data_dir()` in `Library/Application Support/`,
  so that comment names the wrong directory.
  The call site comment in `cli.rs` names `Library/Caches` correctly.
- Issue `#4586` of this repository assumed that macOS defaults to `~/Library/Caches/uv`,
  and that macOS does not consult `XDG_CACHE_HOME`.
  macOS consults `XDG_CACHE_HOME` whenever `~/Library/Caches/uv` does not exist,
  so neither a bare XDG answer nor a bare library answer is right,
  and the existence check decides.

## Verification

Versions under test are the release `uv 0.13.13 (x86_64-unknown-linux-gnu)` on this machine,
and the source at `astral-sh/uv` commit `d228b22887770685ad2c1110e4d07105c0e3026a`,
whose commit time is 2026-12-10T14:14:44-05:00.
The macOS answer is read from that source.
No macOS machine was available to run it here,
and the Linux probes in section `Verification` cannot show the Apple strategy.
The order in that commit stands at the same lines in the release under test
(`crates/uv-cache/src/cli.rs` line 48,
`crates/uv-dirs/src/lib.rs` line 53),
and that release prints only `Path to the cache directory` for `--cache-dir`
(`measurements/uv-help-cache-dir-2026-12-10.txt` in this round's scratch folder),
so the sentence about the default comes from the source doc comment.

The harness is the release's own `uv cache dir`,
which prints the directory `Cache::from_settings` chose,
with a disposable `HOME` and an otherwise empty environment:

```sh
# The home every call reads, so no real cache is touched or created.
probe_home=$(mktemp --directory "${HOME}/temp/agent/uv-cache-probe.XXXXXXXX")
uv_bin=$(command -v uv)
# One line per call: the assignments, the printed directory and the exit status.
run() {
  local label="$1"
  shift
  local printed
  local status
  printed=$(env -i PATH=/usr/bin:/bin HOME="$probe_home" "$@" "$uv_bin" cache dir 2>&1)
  status=$?
  printf '%-40s | %s | exit %d\n' "$label" "$printed" "$status"
}
run "no variables"
run "XDG_CACHE_HOME=/xdg" XDG_CACHE_HOME=/xdg
run "XDG_CACHE_HOME= (empty)" XDG_CACHE_HOME=
run "XDG_CACHE_HOME=rel (relative)" XDG_CACHE_HOME=rel
run "UV_CACHE_DIR=/explicit" UV_CACHE_DIR=/explicit
run "UV_CACHE_DIR= (empty)" UV_CACHE_DIR=
```

The run as printed,
with the two remaining calls added,
is `keep/measurements/uv-cache-dir-probes-2026-12-10.txt` in this round's scratch folder.
The results were:

- no variables:
  `$HOME/.cache/uv`,
- `XDG_CACHE_HOME=/xdg`:
  `/xdg/uv`,
- `XDG_CACHE_HOME=` (empty):
  `$HOME/.cache/uv`,
- `XDG_CACHE_HOME=rel` (relative):
  `$HOME/.cache/uv`,
- `UV_CACHE_DIR=/explicit`:
  `/explicit`,
- `UV_CACHE_DIR=rel` (relative):
  `rel`,
  verbatim,
  resolved by the caller's working directory,
- `UV_CACHE_DIR=` (empty):
  exit 2,
  `error: a value is required for '--cache-dir <CACHE_DIR>' but none was supplied`,
- `UV_CACHE_DIR=/explicit XDG_CACHE_HOME=/xdg`:
  `/explicit`.

So the patterns that work are an absolute `UV_CACHE_DIR`,
an absolute `XDG_CACHE_HOME`,
both unset,
and an empty `XDG_CACHE_HOME`.
The patterns that surprise are a relative `XDG_CACHE_HOME`,
which is silently ignored,
a relative `UV_CACHE_DIR`,
which is used relative to the caller's directory,
and an empty `UV_CACHE_DIR`,
which is refused rather than defaulted.

## Verified workarounds

The consumer-side fix is the one in this repository:
`uv_cache_dir` in
`package/git-policy/cli/src/running_the_real_git_program/the_git_repository_and_worktree_one_command_works_on/effective_target.rs`
now asks,
in uv's order,

- `UV_CACHE_DIR` when it is set and not empty,
- on macOS,
  `HOME/Library/Caches/uv` when that directory exists,
- an absolute `XDG_CACHE_HOME`,
  joined with `uv`,
- otherwise `HOME/.cache/uv`,

and a control passes the platform in rather than reading the build's own,
so one Linux run proves both answers.

Tradeoffs,
each a place where the consumer is not uv:

- The macOS legacy step stats the filesystem,
  so the answer changes when the directory appears or is removed,
  exactly as uv's does.
  A machine that runs uv before and after the directory's first creation gets two answers,
  and so does the exemption.
- An empty `UV_CACHE_DIR` is treated as unset,
  where uv refuses to run.
  No uv clone exists in that case,
  so the exemption has nothing to exempt,
  and the conservative reading costs nothing.
- A relative `UV_CACHE_DIR` is kept verbatim,
  as uv keeps it,
  and the exemption then compares it against the invocation's working directory.
  A consumer that needs one answer per machine should resolve it before comparing.
- No Windows answer is implemented,
  because `package/git-policy/cli` does not compile for Windows today.
  uv's Windows default is `%LOCALAPPDATA%\uv\cache`,
  which `user_cache_dir` produces by joining `uv` and then `cache` to `LOCALAPPDATA`.

## What does not work

- Assuming that `~/Library/Caches/uv` is the macOS default:
  uv takes the XDG answer on every macOS machine that has no such directory.
- Assuming that macOS ignores `XDG_CACHE_HOME`:
  it honors that variable whenever the library directory is absent,
  and that is the common case on a fresh install.
- Taking `XDG_CACHE_HOME` verbatim:
  uv drops a relative value,
  so a consumer that keeps it names a different directory than uv uses.
- Reading the directory from `uv --help` or from `docs/reference/storage.md`:
  neither page names the legacy step,
  so neither page can decide a machine that has the directory.
- Trusting the doc comment on `legacy_user_cache_dir` for the directory's place:
  it says application support,
  and the code puts the cache in `Library/Caches`.

## Upstream filing decision

Nothing is filed,
and nothing is drafted to file.
The behavior is uv's documented intent in the code that implements it,
and the only upstream defect found is a stale doc comment with no behavioral effect.

- `.out-of-scope/` holds no entry for `astral-sh/uv` or for this class.
- The duplicate search on 2026-12-10 ran these queries:
  `gh search issues --repo astral-sh/uv "Library/Caches cache directory macOS"`,
  `gh search issues --repo astral-sh/uv "XDG macos cache"`,
  and `gh search issues --repo astral-sh/uv "cache dir default macOS"`.
  Each query returned no result.
  The positive control,
  `gh search issues --repo astral-sh/uv "cache directory"`,
  returned five open issues,
  so the searches ran and found nothing on this topic.
  `gh pr list --repo astral-sh/uv --state all --search "Library/Caches"` returned no pull request describing a fix.
- Constraints 1 and 2:
  the legacy directory is uv's own backwards-compatibility choice,
  made in `Cache::from_settings`,
  so changing it is uv's decision rather than a defect.
  The stale comment on `legacy_user_cache_dir` is wording,
  which upstream can fix,
  and the change would be one line.
- Constraints 3 to 5:
  uv supports both layouts by construction,
  and no maintainer statement,
  doc,
  or tracker thread asks for either to be removed.
- Constraint 6:
  no prototype exists,
  because the only candidate change is a comment correction,
  whose value is documentation and whose effect no test can assert.
- Risk to the poster:
  filing a documentation-only issue from an account with no prior participation in that repository
  is the case a low-effort filter exists for,
  and it buys nothing that this page already records.
  If that comment is ever worth correcting upstream,
  it is worth pairing with a change in the same path.
