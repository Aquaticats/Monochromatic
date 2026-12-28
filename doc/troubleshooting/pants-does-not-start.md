# Pants 2.34.0 from the lock does not start when its build root is not writable, its config is missing, or the host platform has no artifact

Status:
unapproved and non-final.
The probe under `Verification` ran on Pants 2.33.2;
the repository has locked Pants 2.34.0 since 2026-12-20.

## Symptom

Running the locked `pants` from a checkout fails in three states met while measuring it:

- from a directory with no `pants.toml` or `BUILD` file above it,
  Pants prints:

  ```text
  pants.option.errors.ParseError: No build root detected for the current directory of /. Pants detects the build root by looking for at least one file from pants.toml, BUILDROOT, BUILD_ROOT in the cwd and its ancestors. If you have none of these files, you can create an empty file in your build root.
  ```

- from a checkout mounted read-only,
  it prints:

  ```text
  OSError: [Errno 30] Read-only file system: '/work/.pants.d'
  ```

  after the scheduler starts and `pants_loader` reaches `initialize_stdio`.

- on a platform with no artifact row,
  such as macOS arm64 or Linux musl,
  `chromapm` refuses to install the row with wording built by `artifact_for_host` in
  `package/chromapm/cli/src/toolchain/install_support/the_artifact_row_of_this_host.rs`:
  `the toolchain lock has no artifact for pants on <platform>.`

## Root cause

The locked row is Linux glibc and macOS arm64.
The `pants` row of `chromapm.plan.jsonc` pins `github:pantsbuild/pants@2.34.0`,
and `chromapm.lock.json` records `linux-x64`,
`linux-arm64` and `macos-arm64`.
The release has no Windows or Linux musl asset,
and issue 1797 closed macOS provisioning rows as not planned
under the owner's standing instruction to ignore Windows and macOS.
Pants also requires a build root and writes `.pants.d` (its work directory link and daemon pid files) under
that root:
the run folders themselves live under `~/.cache/pants/workdirs` since `pants_physical_workdir_base` is set in `pants.toml`
(`doc/runbook/pants.md` section "Where Pants writes its work directory and run folders"):
the read-only failure happened when the container bind-mounted the fixture read-only.
The config file the generator branch owns must name `pants_version = "2.34.0"`,
matching the lock,
and `pants.toml` here carries the locked-tool settings (`pantsd_max_memory_usage`,
the local-store bounds and `[anonymous-telemetry] enabled = false`).

## Verification

Probed in a `podman` container from the image `localhost/wp-pants-base:2.33.2` with 2 CPUs,
4 GiB,
1024 processes and `--network none`,
with a fresh `HOME` and the locked asset mounted at `/opt/pants/pants`.
The Pants release asset was version `2.33.2` from tag `release_2.33.2`;
the lock carries its SHA-256 and URL.

Working catalog:

- `/opt/pants/pants --version` printed `2.33.2`,
  `pants export-codegen ::` ran the fixture `adhoc_tool` and wrote `dist/codegen`,
  all with no network and no `scie-pants` launcher.
- With the merged fixture `pants.toml`,
  `pants help-advanced anonymous-telemetry` printed
  `current value: False (pants.toml)` and `pants export-codegen ::` succeeded.
- A fresh-home start left `~/.cache/nce` (208,529,717 bytes),
  `~/.cache/pex` (389,778,501 bytes) and the shared `~/.cache/pants/lmdb_store` (1,404,224 bytes after start,
  1,556,480 after the task,
  1,568,768 after a warm repeat);
  the store holds 96 files.
- `strace -f -e trace=network` over start,
  task and daemon exit showed two `AF_INET` `connect` calls to `127.0.0.1` only,
  and no external address or name lookup.
- Removing `.pants.d/pids` after the 5-second pidfile grace made the daemon log
  `The scheduler was invalidated: Exception('Could not read pants pidfile at ...')` and exit cleanly with
  `Exiting pantsd`.

Failing catalog:

- the read-only bind mount printed the `OSError` quoted in Symptom.
- running from `/` with no build root printed the `ParseError` quoted in Symptom.
- `chromapm update` recorded no `linux-x64-musl`,
  `linux-arm64-musl`,
  `macos-arm64` or Windows row for Pants because
  the release names no such asset and the resolver records only the four Linux platform ids.

## Verified workarounds

- Run `mise run chromapm:install -- --frozen-lockfile` from the checkout to place the locked asset and rebuild the
  `pants` exposure link.
  Tradeoff:
  it needs the network only if the verified download is not already under `<toolchain root>/downloads/pants/2.34.0/`.
- Run Pants only on a writable checkout with `pants.toml` and a `BUILD` file at or above the working directory.
  Tradeoff:
  a read-only checkout or a directory outside the build root cannot run Pants.
- Stop a stale daemon by removing its checkout's `.pants.d/pids` directory (verified in Verification),
  or leave it to the `claude-cpu-cap` watcher,
  which ends an idle `pantsd` after ten minutes.
  Tradeoff:
  the daemon logs one pidfile invalidation error while exiting,
  and a new client can start another daemon
  before the old one has finished leaving.
- On macOS,
  Windows or Linux musl,
  run the repository's tasks through the current `task-run` route instead of Pants.
  Tradeoff:
  that route is the stopgap the migration removes last.

## What does not work

- `pants --pantsd-shutdown`,
  `pants kill-pantsd` and `pants clean-all` are not goals in the installed 2.34.0 release;
  Pants answers `Unknown goal: kill-pantsd`.
- Pants has no idle timeout option:
  `pantsd_timeout_when_multiple_invocations` bounds a wait for a busy daemon,
  not an idle one,
  and `pantsd = false` would drop the warm daemon that makes repeated runs fast.
- The `scie-pants` launcher downloads a real Pants program and CPython on first start;
  this repository locks the release's `pants` asset instead,
  which already embeds CPython,
  the PEX and the native engine.
- No release candidate is installed:
  `pants.toml` and the lock both name the stable `2.34.0`.

## Upstream filing decision

Nothing to add upstream.
The failures are this repository's platform scope,
build root and locked-tool configuration,
not a Pants defect.
Walking the six constraints:

1.  Upstream's fault:
    no,
    the platform gaps are the repository's and Pants' release assets are explicit.
2.  Upstream fix possible:
    not applicable,
    since there is no upstream failure.
3.  Upstream supports this use case:
    not applicable.
4.  Upstream welcomes a contribution:
    not applicable to a repository configuration question;
    no outside filing is made.
5.  Upstream likely to fix:
    not applicable.
6.  Minimal prototype:
    not applicable.

No upstream issue or pull request is filed or drafted.
