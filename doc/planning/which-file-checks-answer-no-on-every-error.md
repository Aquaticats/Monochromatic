# Which file checks answer no on every error

Status:
unapproved working note,
not a decision (SGO).
Investigation run 2026-12-30.
No code changed.

Question:
which file probes that turn every failed look into "nothing there" make their caller do harm when the look fails?
A failed look is `EACCES`
or `EIO`
or `ELOOP`
or `EMFILE`
or `ENAMETOOLONG`
or `ESTALE`.
Nothing there is `ENOENT` or `ENOTDIR`.
A check is wrong when its caller deletes
or overwrites
or downloads
or builds again,
reports a false cause to the person,
or goes on without something it needed.
A search among several candidates that skips what it cannot use is right.
So is a check whose caller tries the path right after and reports that error.

## What follows

No check destroys something that cannot be made again,
and no run is known in which one of them went wrong.
What the wrong ones cost is a false reason in a message,
or a file that is made again.
So nobody goes through them for their own sake:
whoever changes one of these files next gives its check the small change named here.

## Command D re-run

Command D of [issue 619](https://github.com/Aquaticats/Monochromatic/issues/619)
now prints 85 declarations under `package/` with `*.ts` and not `*.test.ts`.

- Current count is 85 declarations.
- The count at `2026-12-25T23:59:51-05:00`
  (`afbca5da02c`) was 79.
- The issue states 78.
- All 31 listed probes still exist at their listed files and names.
- `package/git-clone-size/cli/README.md` says `Quiet` since 2026-12-26.
  Its `pathExists` is left out.
- Removed since 25 December:
  `package/terminal/app/bin/run_a_ghostty_fetch_command.ts` `pathExists`
  and `package/vmsync/cli/src/config.ts` `pathExists`.
- Added since 25 December:
  `package/monorepo-task/core-exec/src/forbidden-strings-scan-fixture-machine-reads.ts:100` `executableFile`,
  `package/monorepo-task/core-exec/src/namespace-machine-setup-checkout-file-times.ts:67` `pathExists`,
  `package/terminal-recording/recorder/src/recording-image.ts:212` `fileExists`,
  `package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-check-fixture-removes-its-folders.ts:93` `pathExists`,
  `package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-module-step-check-run.ts:81` `pathIsThere`,
  `package/zfs/request-to-openzfs-kernel-device/e2e/holding-the-add-suite-signal-and-create-claims.ts:59` `fileExists`,
  `package/zfs/request-to-openzfs-kernel-device/e2e/the-zfs-add-tests-build-check-build-step-claims.ts:80`
  `pathIsThere`.
  One more is `package/zfs/request-to-openzfs-kernel-device/the-gate-builds-values.ts:147` `pathExists`.
- Seven of the eight added probes treat only `ENOENT` as absent.
  The fixture probe `executableFile` still returns false for every `access` error.
  Its caller searches `PATH` candidates for the scanner and then the built scanner.
- Two listed files changed since 25 December only in error text and shell selection:
  `package/mvm/cli/src/libvirt-tools.ts`
  and `package/pi-plugin/bash-poke/src/shell-resolution.ts`.
  Their probe code did not change.

## Wrong checks

### `package/ssg/aquati.cat/src/image/convert.ts:53` `fileExists`

- Returns false for every `access` error after logging the unexpected error.
- Caller:
  `maybeConvert` at line 145 calls `convertToAvif` whenever it gets false.
- Effect:
  a denied or looping existing AVIF path is rebuilt and overwritten
  or fails during conversion,
  after the caller already announced the conversion.
- Shown:
  `ssg fileExists(loop)=false`,
  then `maybeConvert info: converting .../no-such-input.png -> .../fixtures/loop`
  before the conversion threw.
- Smallest change:
  return false only for `ENOENT` or `ENOTDIR` through `errorCodeIn`.
  Rethrow the rest.

### `package/music-player/desktop-e2e/src/files.ts:39` `pathExists`

- Returns false for every `access` error.
- Caller:
  `session.ts:174` writes the default `session.json` when it gets false.
  `run-preconditions.ts:40` and `:45` report the release binary
  or compositor as missing when they get false.
- Effect:
  an unreadable session file is overwritten with defaults,
  and an unreadable binary or compositor produces the false cause
  that it does not exist.
- Shown:
  `music pathExists(loop)=false`.
- Smallest change:
  keep `access` in a `try`,
  use `errorCodeIn` with `ENOENT` and `ENOTDIR`,
  and rethrow the rest.

### `package/imitated-storage/core/src/whether-path-exists.ts:24` `pathExists`

- Uses `Promise.allSettled([stat(path)])` and turns any rejection into false.
- Caller:
  `imitated-storage/guest-main.ts:133` rebuilds the library when it gets false.
  `imitated-storage/app-session.ts:209` polls the socket until the deadline
  and reports the module as absent.
- Effect:
  a denied or looping library path is recreated,
  and a denied socket look ends as "socket never appeared".
- Shown:
  `imitated-storage pathExists(loop)=false`.
- Smallest change:
  use `try { await stat(path) } catch (error)`
  and return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.

### `package/dependency-catalog/cli-tighten/src/index.ts:173` `pathExists`

- Catches every `stat` error and returns false.
- Caller:
  lines 204 to 214 test `node_modules` and `.pnp.cjs`,
  then throw when both are false.
- Effect:
  a denied or looping install path reports that no install exists
  and tells the person to run `pnpm install`,
  which downloads or builds again.
- Shown:
  running the program in a scratch workspace with looping `node_modules` printed
  `Error: No install found (node_modules and .pnp.cjs both absent). Run 'pnpm install' before catalog-tighten.`
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow or report the caught error.

### `package/pi-plugin/guardrail/src/pi-runtime-verifier-literal-rm-checks.ts:210` `pathExists`

- Returns false for every `access` error.
- Caller:
  `requireAbsent` at line 286 passes when it gets false.
  `requireWritten` at line 303 throws when it gets false.
  `recordedToolCalls` at line 328 returns an empty list when it gets false.
- Effect:
  a denied path passes the "no file left" check,
  fails "write landed" with a false cause,
  and reads no recorded calls.
- Shown:
  `requireWritten(loop) threw: the permitted write left no file at .../loop`,
  `requireAbsent(loop) returned without throwing`,
  and `recordedToolCalls(loop).length=0`.
- Smallest change:
  use `errorCodeIn` with `ENOENT` and `ENOTDIR`
  and rethrow other errors.

### `package/ide/app/bin/inspect-bundle.setup.ts:268` `isFile`

- Catches every `lstat` error and returns false.
- Caller:
  `crate-license-check.ts:59` and `:63`,
  `inventory-check.ts:35`,
  `license-texts-check.ts:108` and `:218`,
  `old-cache-check.ts:207`
  and `parser-cache-checks.ts:102` turn false into a `demand` failure.
- Effect:
  a denied or looping existing file is reported as missing,
  with messages such as "run the notices task" or "missing from the build inputs".
- Shown:
  `ide isFile(loop)=false` and `ide isFile(denied)=false`.
- Smallest change:
  use `errorCodeIn` with `ENOENT` and `ENOTDIR` on the `lstat` error.
  Rethrow the rest.

### `package/ide/app/bin/inspect-bundle.setup.ts:283` `isDirectory`

- Catches every `lstat` error and returns false.
- Caller:
  `license-texts-check.ts:159` demands a missing license directory.
  `lone-copy-and-files.ts:128` demands an unpacked runtime.
  `concurrent-start-checks.ts:212` treats it as empty
  and passes the "no files unpacked" check.
- Effect:
  a denied or looping existing directory is reported as missing or skipped.
- Shown:
  `ide isDirectory(loop)=false` and `ide isDirectory(denied)=false`.
- Smallest change:
  the same `errorCodeIn` check and rethrow.

### `package/env-local-json/core/src/discovery.ts:107` `isRegularFile`

- Returns false for every `stat` error.
- Caller:
  `walkForStore` at lines 256 and 530 uses false to skip the candidate store
  and continue the walk or return `NO_STORE_FOUND`.
- Effect:
  `read-env-local-json.ts:331` to `:339` returns an absent result with no values,
  and discovery can use an outer store instead of the nearer unreadable one.
- Shown:
  `resolveStorePath=NO_STORE_FOUND` with `.env.local.json` as a loop at the repository root.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/monorepo-task/core-exec/src/lint-monochromatic-lint-rust-locks.ts:196` `isRegularFile`

- Returns false for every `stat` error.
- Caller:
  `directoryHolding` at line 227 walks to the parent when it gets false,
  and `lockDirectoryOfRustFile` at lines 265 and 273 picks the nearest `Cargo.toml` and `Cargo.lock`.
- Effect:
  an unreadable package manifest is skipped
  and the file is mapped to the parent package's lock,
  so the linter fetches the wrong lock.
- Shown:
  `rustLockDirectoriesForLint={"fetchAll":false,"directories":["."]}`
  with `pkg/Cargo.toml` as a loop and a parent `Cargo.lock`,
  where the expected directory was `pkg`.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/mutation-test/cli-cargo-mutants/src/rust-crate-modules.ts:267` `exists`

- Logs the error for non-missing codes but still returns false.
- Caller:
  `declaredFiles` at lines 364 and 383 and 409 omits the module or picks another candidate.
  `scanTargetModules` at line 438 feeds `rust-test-scope.ts:120` and `:237` and `:286`.
- Effect:
  an unreadable module is left out of the module tree used for mutation-test scope,
  even though the comment says the error shows when the file is read,
  because a false result prevents that read.
- Shown:
  `Cannot access .../lost.rs, so the module scan treats it as absent: Error: ELOOP...`
  and `scanTargetModules modules=[.../lib.rs,.../kept.rs]` with `lost.rs` missing.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Throw the rest.

### `package/mutation-test/cli/src/container/worktree.ts:151` `pathExists`

- Returns false for every `access` error.
- Caller:
  `symlinkPackageNodeModules` at line 247 returns early when it gets false.
- Effect:
  an unreadable baked `package/.../node_modules` is skipped,
  so the container work tree goes on without that package's dependency links
  and later tests fail with missing modules.
- Shown:
  `worktree pathExists(loop)=false`.
- Smallest change:
  use `errorCodeIn` with `ENOENT` and `ENOTDIR`
  and rethrow other errors.

### `package/mvm/cli/src/backend/local-toolchain.ts:41` `isExecutableFile`

- Returns false for every `access` error.
- Caller:
  `toolCommandExists` at line 76 checks a configured absolute executable directly.
  `checkLocalToolchain` at lines 194 and 196 reports "virsh is not found" or "qemu-img is not found".
- Effect:
  a configured executable that fails with `EACCES` or `ELOOP` is reported as missing.
- Shown:
  `checkLocalToolchain reason="virsh is not found; qemu-img is not found"` with both tools configured to the loop path.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/mvm/cli/src/backend/local-container-toolchain.ts:67` `isExecutableFile`

- Returns false for every `access` error.
- Caller:
  `executableExists` at line 96 checks a configured absolute executable directly.
  `checkLocalContainerToolchain` at line 161 reports it as not found.
- Effect:
  a configured Podman executable that fails with `EACCES` or `ELOOP` is reported as missing.
- Shown:
  `checkLocalContainerToolchain reason=".../loop is not found"` with `MVM_PODMAN_COMMAND` set to the loop path.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/monorepo-task/core-exec/src/daily-update-image-machine-probe.ts:123` `executableFile`

- Returns false for every `access` error.
- Caller:
  `executableOnPath` at line 160 checks an absolute word directly.
  `resolveBackendCommand` at lines 390 to 397 reports it as not found.
- Effect:
  a configured backend executable that fails with `EACCES` or `ELOOP` is reported as missing.
- Shown:
  `resolveBackendCommand configured loop={"ok":false,"reason":".../loop is not found"}`.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/monorepo-task/core-exec/src/daily-update-image-machine-probe.ts:193` `fileExists`

- Returns false for every `access` error.
- Caller:
  `hasStoredCredentials` at lines 475 and 503 and 507 reports no Beam or Google Cloud credentials when it gets false.
  `daily-update-image-backends.ts:174` returns that reason
  as why the backend is unusable.
- Effect:
  an unreadable credentials file produces the false cause
  that no credentials are configured.
- Shown:
  `hasStoredCredentials beam={"ok":false,"reason":"no Beam credentials are configured in ~/.beam/config.ini"}`.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts:30` `exists`

- Returns false for every `access` error.
- Caller:
  `findRepositoryRoot` at line 55 and `nearestToolchainChannel` at line 82 use false to climb past a marker.
  `runCargo` at lines 121 to 123 then falls back to the lock version.
- Effect:
  an unreadable `rust-toolchain.toml` is skipped
  and cargo runs with the lock's channel.
  An unreadable `pants.toml` walks past the checkout root.
- Shown:
  with `pkg/rust-toolchain.toml` as a loop,
  the program printed `RUSTUP_TOOLCHAIN=lock-version`.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Rethrow other errors.

### `package/mutation-test/cli-cargo-mutants/src/campaign-lock.ts:51` `isDirectory`

- Logs the caught error and then returns false for every `stat` error.
- Caller:
  `acquireCampaignLock` at line 78 throws at line 79 with "is not a directory,
  so there is nothing to claim".
- Effect:
  a denied or looping evidence directory is reported as not a directory.
- Shown:
  `Cannot examine ...: Error: ELOOP...`
  and `acquireCampaignLock threw: .../loop is not a directory, so there is nothing to claim.`
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Throw a tooling error carrying the caught error for other codes.

## Wrong checks whose answer does no harm

### `package/upstream-fork/conf/src/file-io.ts:103` `pathExists`

- Uses `existsSync`,
  so every failure is false.
- Caller:
  `conf.ts` writes an empty store when a watched file is not there.
- Effect:
  none.
  `createConf` reads the file first,
  and that read throws on every failure but a missing file.
- Shown with `createConf({ watch: true })` and a stored value,
  after the first version of this page had called it the worst case:
  a folder with mode 0 and a file with mode 0 ended in `EACCES`,
  a loop of links in `ELOOP`,
  and the stored value and the link stood unchanged.

### `package/pi-shared/subagent-driver/src/worktrees-of-a-finished-branch.ts:145` `folderIsThere`

- Discards the caught error and returns false for every `stat` error.
- Caller:
  `removeWorktreesOfBranch` at line 214 skips worktree removal with `continue`
  when it gets false.
- Effect:
  a denied or looping worktree folder is silently left behind instead of removed or reported kept.
  Nothing is deleted or overwritten or reported as a false cause,
  so no loss follows.
- Shown:
  `folderIsThere(loop)=false`.
- Smallest change:
  return false only for `errorCodeIn` with `ENOENT` and `ENOTDIR`.
  Log and rethrow other errors.

## Right checks

### `package/mvm/cli/src/libvirt-tools.ts:163` `isExecutable`

- Used by `isOnPath` at line 207 to scan `PATH` directories.
- Skips an inaccessible candidate.
  `resolve` at line 311 falls back to Flatpak or the bare name.
- Verdict:
  right.
  A search among candidates.

### `package/monorepo-task/core-exec/src/ci-push-checks-oxlint-import-resolution.ts:52` `isFile`

- Used at line 119 over the ordered candidate list from line 113.
- Skips a candidate it cannot stat and tests the remaining import candidates.
- Verdict:
  right.
  A search among candidates.

### `package/env-local-json/core/src/sops-executable.ts:66` `isExecutableFile`

- Used at line 153 over every `PATH` candidate and extension.
- Picks the first executable or throws `EnvLocalJsonSopsMissingError` at line 164.
- Verdict:
  right.
  A search among candidates.

### `package/wg/cli-quicker/src/application-exemption-command.ts:59` `isExecutableFile`

- Used by `firstExecutable` at line 144 over ordered candidates from line 313.
- Skips unusable candidates and returns the first executable or `COMMAND_NOT_FOUND`.
- Verdict:
  right.
  A search among candidates.

### `package/wg/cli-quicker/src/fixture.required-programs.ts:40` `isExecutableFile`

- Used at line 110 over `PATH` directories for each required program.
- Reports names with no executable directory.
  It is a fixture search among candidates.
- Verdict:
  right.

### `package/linter/monochromatic-lint-closure/bin/cargo-with-lock-toolchain.ts:41` `isExecutable`

- Used by `findProgram` at line 104 and `findRealCargo` at line 115 to scan `PATH` directories.
- Skips unusable candidates.
  If none is found the error names the search path.
- Verdict:
  right.
  A search among candidates.

### `fileExists` in the proposal quotations script

- File and line:
  `the-proposals-quotations-checked.ts:182` under
  `package/linter/monochromatic-lint/doc/a-survey-of-line-breaks-at-no-semantic-boundary/figures-the-proposal-derives/`

- Used by `trimmedLinesAt` at line 200 to return `ABSENT_FILE`.
- `findMatch` at lines 245 to 251 continues to the next candidate or root.
  It is a candidate search.
- Verdict:
  right.

### `package/music-player/desktop-e2e/src/compositor-path.ts:86` `isExecutable`

- Used by `installedCompositorPath` at line 138 over candidates from `PATH`.
- Picks the first executable or throws naming the searched folders at line 160.
- Verdict:
  right.
  A search among candidates.

### `package/pi-plugin/bash-poke/src/shell-resolution.ts:86` `executableExists`

- Used by `executablesOnPath` at line 126 over `PATH` candidates,
  called at lines 352 and 369.
- Skips unusable candidates.
  When none is executable it falls back to the bare shell name.
- Verdict:
  right.
  A search among candidates.

### `package/terminal-exec/cli/src/validate.ts:78` `executableExists`

- Used at lines 214 and 236 to reject a desktop entry with `NO_TERMINAL`.
- Resolution moves to the next terminal entry.
  It is a search among candidates.
- Verdict:
  right.

### `package/crate-release/cli/src/program-executable.ts:27` `isExecutableFile`

- Used at line 167 over the candidate list of checkout and system directories.
- Throws at line 183 when no candidate is executable.
  It is a search among candidates.
- Verdict:
  right.

## Probe note

Every quoted line is from a run on 2026-12-30 in scratch fixtures under `${HOME}/temp/agent`.
Each fixture used either a self-referential symbolic link (`ELOOP`) or a `chmod 000` directory (`EACCES`).
No code was changed.
Open:
the quoted `isFile` and `isDirectory` lines come from calling the real exported functions
with fixture paths supplied by the environment.
