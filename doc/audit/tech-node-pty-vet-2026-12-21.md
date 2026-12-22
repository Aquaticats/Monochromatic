# node-pty 1.1.0 for typing keys into README terminal recordings: technology vet (2026-12-21)

Not final and not approved.
This report was written and checked by this Pi writer in a scoped vet.
No independent reviewer has read it and the owner has not approved it.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  complete scoped vet of the owner's chosen dependency in
  [`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md);
  no hard gate failed for the required Linux x64 path.
- Lifecycle phase:
  hard-gate confirmed and validated for Linux x64;
  not scored,
  because this report vets one dependency the accepted design already chose,
  with a direct PTY comparison at the consumer boundary rather than a new multi-candidate selection.
- What was done:
  read the Pi brief rules,
  the governing skill,
  the accepted design,
  the repository decision for `portable-pty`,
  the repository licence and pnpm settings,
  and repository precedent;
  froze context,
  hard constraints and the compatibility fingerprint;
  checked for prior reports with the subject slug;
  recorded the narrow discovery ledger and candidate ledger;
  cloned `node-pty` at tag `v1.1.0`,
  read its install script,
  postinstall script,
  bindings,
  Unix and Windows sources,
  JavaScript wrapper,
  tests,
  CI and release pipelines;
  verified the npm tarball and dependency checksums;
  checked prebuilt binary contents,
  modes and provenance;
  built an external execution manifest;
  ran pnpm install tests with the repository's Node and pnpm settings in a bounded,
  credential-free container;
  ran the consumer boundary probe,
  the upstream test suite and lint;
  compared the required PTY operations with a Python standard-library helper;
  and probed `script` as a third alternative.
- What is open:
  no GitHub Actions runner was run;
  the macOS and Windows prebuilt binaries were inspected but not executed;
  adoption changes stay for a later authorized change:
  add `allowBuilds` permission for `node-pty`,
  add the dependency,
  and regenerate the lockfile;
  the design's privacy scan and CI replay remain outside this tool vet.

## Report metadata

- Subject:
  `node-pty` 1.1.0.
- Decision scope:
  vet `node-pty` 1.1.0 as the Node library that types keys into the recorded
  shell for README terminal recordings on Linux x64 with the repository's Node 26.15.1 and pnpm 12.30.1 settings,
  and compare it with driving a pseudoterminal without it.
- Started:
  2026-12-22T00:02:00-05:00.
  Last updated:
  2026-12-22T00:27:33-05:00.
  The report path keeps the brief's date,
  2026-12-21.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  `.claude/skills/choosing-technology/SKILL.md` was byte-identical (`cmp`
  printed nothing and both files hash to that value).
- Compatibility fingerprint:
  `824d0548f6774ef06ec57ea6fcdecd45af68b3141344dca45b14fa56da5f8884`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input printed in section "Fingerprint input".
- Active audit owner:
  this Pi run `vet-node-pty-for-readme-recordings-1`,
  in worktree `.claude/worktrees/pi-vet-node-pty-for-readme-recordings`
  on branch `docs/audit-vet-node-pty-for-readme-recordings`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  `rg` over `doc/audit`,
  `doc/decision` and `doc/handover` found no prior node-pty vet report;
  only [`doc/handover/issue-498-bash-poke-promotion.md`](../handover/issue-498-bash-poke-promotion.md)
  mentions that `expect` and `node-pty` were absent from the host tooling.
- Report write:
  the skill's create-new lock under `~/temp/agent/technology-vet-locks/` was
  acquired for the absolute report path and released after the durable write.

## Context and hard constraints

The owner accepted
[`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md)
on 2026-12-21.
The design says `asciinema` records inside a throwaway environment,
`node-pty` types keys into the recorded shell,
and typing waits for expected output rather than a fixed delay.
The measurement section uses recordings of 100 columns by 30 rows.
The design says `node-pty` must pass the repository's vetting before use.
The brief limits this vet to `node-pty` at 1.1.0 on Linux x64 with this
repository's Node and pnpm settings and asks for a comparison with driving a pseudoterminal without it.

Repository facts measured for the deployment:

- Node is `v26.15.1` from the official `node-v26.15.1-linux-x64.tar.gz`,
  SHA-256 `1866b4e5a0116e006cdffd40c32980429760613406df18fa5e8900efd0a662cd`,
  matching `chromapm.lock.json` `tools.node`.
- pnpm is `12.30.1` from `pnpm-linux-x64.tar.gz`,
  SHA-256 `49bb526fbc273538be733746d044ac016f20b12c74bf57dd35f5296c433ca2c2`,
  matching `chromapm.lock.json` `tools.pnpm`.
- `pnpm-workspace.yaml` has `allowBuilds` without `node-pty`,
  `minimumReleaseAge: 1440`,
  `minimumReleaseAgeStrict: true`,
  `minimumReleaseAgeIgnoreMissingTime: false`,
  `trustPolicy: no-downgrade`,
  `nodeLinker: isolated`,
  `virtualStoreType: global`,
  `storeDir: ${HOME}/.local/share/pnpm/store`,
  `strictPeerDependencies: true`,
  and `supportedArchitectures` covering darwin/linux and x64/arm64 with glibc/musl.
- The repository licence in `package.json` is `LGPL-3.0-or-later AND CC-BY-SA-4.0`.
- The repository uses `portable-pty` for `package/terminal/app` by
  [`doc/decision/terminal.md`](../decision/terminal.md);
  the accepted recording design rejected `portable-pty` for key presses
  because it would need a Rust helper beside the TypeScript scenarios.

Hard constraints applied:

- H1:
  licence compatible with `LGPL-3.0-or-later`,
  the repository licence.
- H2:
  source inspectable and mapped to the published npm tarball checksum.
- H3:
  installs and runs on Linux x64 with Node 26.15.1 and pnpm 12.30.1 using the repository settings.
- H4:
  spawns a shell in a PTY,
  types keys after expected output,
  resizes,
  sends Ctrl-C,
  and reports exit status.
- H5:
  uses no credentials,
  host home,
  or repository access inside the recording PTY boundary.
- H6:
  package and runtime dependency are inspectable and free of published vulnerabilities.

Base category:
inspectable open-source local technology.

Overlays:

- High-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  active because the recording scenario and CI replay will run this native
  dependency to spawn a shell inside a throwaway recording environment;
  the boundary holds no credentials and no host home.
- Native,
  Wasm,
  prebuilt binary,
  or generated-code boundary:
  active because Linux x64 compiles `pty.node` from C++ at install time and
  the npm tarball ships prebuilt binaries for macOS and Windows.
- Incumbent dependency replacement:
  not applicable;
  no existing repository tool owns typed key input for recordings.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  or geography:
  not applicable to the library itself;
  the design's throwaway environment,
  invented identity,
  privacy scan and repository-only storage carry that boundary.
- Multi-platform or browser-baseline claim:
  not applicable;
  the brief fixes Linux x64,
  and macOS and Windows are out of scope for this run.
- Managed service and SaaS gates:
  not applicable;
  no hosted component is proposed.

## Discovery and candidate ledger

This is a narrow scoped vet,
not broad discovery.
The brief says the candidates come from the design and general knowledge and
that no broad discovery is asked for,
so no discovery check-in question was owed and no saturation claim is made.
The source classes checked were the npm registry,
the GitHub repository,
the repository's own records and predecessor tools.
The broader web source class was not searched because the brief forbade broad
discovery and the candidates came from the design and general knowledge.

### `node-pty` 1.1.0

- Discovery source:
  the accepted recording design names `node-pty` as the key-press tool;
  the repository's stack research lists `node-pty` 1.1.0 in
  [`stack-node-libraries.md`](../planning/monorepo-manager-route-research/stack-node-libraries.md).
- Base category:
  inspectable open-source local technology.
- Screening:
  pass;
  MIT licence,
  published tarball,
  inspectable source and native build,
  Linux x64 compiles from source,
  npm latest tag is 1.1.0.
- Result:
  finalist,
  hard-gate confirmed and validated on Linux x64.

### Direct PTY helper with Python 3 standard library

- Discovery source:
  general knowledge and the brief's comparison request;
  the repository planning record also mentions Python `pty.openpty` as a tool
  for running tasks in a pseudo terminal.
- Base category:
  custom implementation using an installed standard library.
- Screening:
  pass for Linux x64 operation;
  no third-party package,
  no install script,
  no prebuilt binary.
- Result:
  compared at the consumer boundary as a fallback;
  not promoted as a recommendation because the skill's
  "Existing tools before custom implementation" rule makes a custom driver
  ineligible while `node-pty` passes every hard gate.

### util-linux `script` 2.42.4

- Discovery source:
  general knowledge and the repository handover note that `script` exists on the host.
- Base category:
  inspectable open-source local executable.
- Screening:
  fail for the fixed-size recording requirement;
  `script --help` offers no size or resize option,
  and a real probe with pipe stdin printed `0 0` for `stty size`.
- Result:
  screened out for controlled 100 by 30 recordings.

### `portable-pty`

- Discovery source:
  repository precedent in [`doc/decision/terminal.md`](../decision/terminal.md)
  and the accepted design's rejected list.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail for the scenario language boundary;
  it would need a Rust helper beside the TypeScript scenarios,
  which the accepted design rejected.
- Result:
  not re-vetted as a recording key-press candidate;
  remains the terminal app's PTY dependency.

### Query schedule and records

All queries ran on 2026-12-21 to 2026-12-22 local time.
Filters and sort orders are literal in this list.
Providers are the npm registry,
the GitHub REST API through `gh`,
and local repository searches.

- npm registry:
  `GET https://registry.npmjs.org/node-pty/1.1.0`,
  no filter,
  one document,
  newly discovered candidates:
  none,
  screening survivors:
  `node-pty` 1.1.0.
- npm registry:
  `GET https://registry.npmjs.org/node-pty`,
  dist-tags and all versions,
  201 versions,
  `latest: 1.1.0`,
  `beta: 1.2.0-beta.19`,
  newly discovered candidates:
  none,
  screening survivors:
  `node-pty` 1.1.0.
- npm registry:
  `GET https://registry.npmjs.org/node-addon-api`,
  59 versions,
  `7.1.1` satisfies `^7.1.0`,
  newly discovered candidates:
  `node-addon-api` as runtime dependency,
  screening survivors:
  `node-addon-api` 7.1.1.
- npm tarball downloads:
  `node-pty-1.1.0.tgz` and `node-addon-api-7.1.1.tgz`,
  integrity and SHA-256 checked against the registry,
  survivors unchanged.
- GitHub API:
  `GET repos/microsoft/node-pty`,
  one repository,
  no filter,
  metadata recorded.
- GitHub API:
  `GET repos/microsoft/node-pty/tags?per_page=100`,
  first page,
  tags include `v1.1.0` at `1def5774632305246fe21f0f69e23a664d6c5910`
  and later `v1.2.0-beta.19`.
- GitHub API:
  `gh release list --repo microsoft/node-pty --limit 30`,
  newest first,
  30 releases returned;
  `v1.1.0` is latest stable and `v1.2.0-beta.19` is latest beta.
- GitHub API:
  `GET repos/microsoft/node-pty/releases/tags/v1.1.0`,
  one release,
  no assets,
  no prebuilt downloads.
- GitHub API:
  `GET repos/microsoft/node-pty/security-advisories`,
  one query,
  zero advisories.
- OSV API:
  `POST https://api.osv.dev/v1/query` for `node-pty@1.1.0`,
  zero results.
- OSV API:
  `POST https://api.osv.dev/v1/query` for `node-addon-api@7.1.1`,
  zero results.
- GitHub search:
  `repo:microsoft/node-pty is:issue updated:>=2025-12-21`,
  sorted updated descending,
  `per_page=100`,
  total 161,
  first 100 inspected and top 10 read in full,
  newly discovered candidates:
  none,
  screening survivors:
  none.
- GitHub search:
  `repo:microsoft/node-pty is:pr updated:>=2025-12-21`,
  sorted updated descending,
  `per_page=100`,
  total 394,
  first 100 inspected and top 10 read in full,
  newly discovered candidates:
  none,
  screening survivors:
  none.
- GitHub search:
  `repo:microsoft/node-pty SIGINT`,
  sorted best match,
  `per_page=20`,
  total 14,
  found flaky-test issue #715,
  no new candidate.
- GitHub search:
  `repo:microsoft/node-pty "Node 26" OR "node 26"`,
  sorted best match,
  `per_page=20`,
  total 43,
  found open issues relevant to maintenance and prebuilds,
  no new candidate.
- GitHub API:
  `GET repos/microsoft/node-pty/commits?per_page=15`,
  15 commits,
  no new candidate.
- GitHub API:
  `GET repos/microsoft/node-pty/contributors?per_page=10`,
  10 contributors,
  no new candidate.
- GitHub API:
  specific issues #46,
  #715,
  #852,
  #864,
  #904,
  #919,
  #987,
  #1011,
  #1023,
  #1033 and other top-10 entries,
  and pull requests #954,
  #804,
  #805,
  #1031,
  #1034 and top-10 entries,
  read for maintenance evidence.
- Repository search:
  `rg -n --hidden --glob '!node_modules' --glob '!.git' 'portable-pty|forkpty|openpty|pty\.spawn|node-pty' package doc`,
  found the terminal app's `portable-pty` decision,
  archived fixture comment examples,
  the accepted design,
  and the handover note;
  no prior vet report.
- Broader web search:
  not run;
  rejected because the brief asks for no broad discovery and names the
  candidates from the design and general knowledge.

## Hard gates and evidence

All sources accessed 2026-12-21 to 2026-12-22 unless stated otherwise.
Each claim says whether it rests on a real invocation,
the producer's source,
or registry and API metadata.

### Licence and dependency surface

- Status:
  pass for the consumed Linux path.
- `node-pty` 1.1.0 declares MIT in [`package.json`](https://github.com/microsoft/node-pty/blob/v1.1.0/package.json)
  and its published tarball contains `package/LICENSE`,
  with Christopher Jeffrey,
  Daniel Imms and Microsoft copyright lines.
- The runtime dependency is `node-addon-api ^7.1.0`,
  resolved by pnpm to 7.1.1,
  which declares MIT in its published tarball `LICENSE.md`;
  it has no runtime dependencies.
  The lockfile shows only `node-pty@1.1.0` and `node-addon-api@7.1.1` under packages and snapshots.
- `deps/winpty/LICENSE` is included for the bundled winpty source.
- The published tarball also includes
  `third_party/conpty/1.23.251008001/win10-{x64,arm64}/{conpty.dll,OpenConsole.exe}`
  with no adjacent licence or notice file;
  this is a notice gap for the non-Linux prebuilt payload,
  recorded under the prebuilt gate.
- Lifecycle scripts inspected:
  `install` is `node scripts/prebuild.js || node-gyp rebuild`,
  `postinstall` is `node scripts/post-install.js`,
  and the tarball has no other runtime lifecycle scripts.
- Both MIT licences are compatible with `LGPL-3.0-or-later`.

### Provenance and source mapping

- Status:
  pass for the consumed Linux x64 path;
  conditional for the shipped non-Linux prebuilt payload.
- Tag `v1.1.0` is commit `1def5774632305246fe21f0f69e23a664d6c5910`,
  dated 2025-12-21T06:01:09-08:00,
  with subject `Merge pull request #843 from microsoft/tyriar/v1.1`.
- Published tarball:
  `https://registry.npmjs.org/node-pty/-/node-pty-1.1.0.tgz`,
  npm shasum `161936d45a47751c2e3b694c365e73017417a887`,
  npm integrity `sha512-20JqtutY6JPXTUnL0ij1uad7Qe1baT46lyolh2sSENDd4sTzKZ4nmAFkeAARDKwmlLjPx6XKRlwRUxwjOy+lUg==`,
  and independently computed SHA-256 `c7517f19083ddcb05f276904680eb2b11a6b5ecab778b8e4e5685a6d645b3f60`.
- Tarball `src/`,
  `scripts/`,
  `typings/` and tag clone are identical;
  tarball `package.json` differs from tag only by a missing final newline.
- Building `lib/` from tag source with the repository's Node and TypeScript
  produced files byte-identical to the published tarball `lib/`
  (`diff -qr` printed nothing).
- The `src/unix/pty.cc` C++ source,
  `src/unix/spawn-helper.cc`,
  `binding.gyp`,
  and `scripts/` match the tag exactly.
- Prebuilt payload in the tarball:
  `prebuilds/darwin-arm64/{pty.node,spawn-helper}`,
  `prebuilds/darwin-x64/{pty.node,spawn-helper}`,
  and for each of `win32-arm64` and `win32-x64`:
  `pty.node`,
  `conpty.node`,
  `conpty_console_list.node`,
  `pty.pdb`,
  `conpty.pdb`,
  `conpty_console_list.pdb`,
  `winpty-agent.exe`,
  `winpty.dll`,
  `winpty-agent.pdb`,
  `winpty.pdb`,
  `conpty/conpty.dll`,
  and `conpty/OpenConsole.exe`.
- There is no `prebuilds/linux-x64` or `prebuilds/linux-arm64` directory in the published tarball.
- Prebuilt provenance:
  [`pipelines/prebuilds.yml`](https://github.com/microsoft/node-pty/blob/v1.1.0/pipelines/prebuilds.yml)
  builds the win32 and darwin jobs on main with Node 22.x and `npm ci`;
  its archive step explicitly comments `# Exclude Linux prebuilds for now`
  and leaves the Linux copies commented out at lines 142 to 144.
  [`publish.yml`](https://github.com/microsoft/node-pty/blob/v1.1.0/publish.yml)
  downloads the `prebuilds` artifact from `latestFromBranch` `main` at lines 42 to 51,
  so the artifact is not pinned to tag `v1.1.0` or to a recorded build ID.
- GitHub release `v1.1.0` has no assets and no published checksums or attestations;
  the npm tarball integrity is the only published artifact checksum.
- `third_party/conpty` files came from commit `8e2e156d4b7c` dated 2025-10-29,
  message `Update conpty to 1.23.251008001`,
  part of `microsoft/vscode#224488`;
  the four hashes equal the copied files under `prebuilds/win32-*`.
- The two darwin `spawn-helper` files are mode `0644` in the tarball
  (`-rw-r--r--`),
  matching open issue #919 that stable 1.1.0 lacks the exec bit on macOS.
- Consequence:
  Linux x64 does not consume any prebuilt file;
  it compiles the published C++ source against the published checksum.
  The non-Linux prebuilt files have pipeline provenance but no tag-pinned build record,
  no published checksums,
  and one macOS packaging defect,
  so they are not validated or approved for use.

### Production source audit

- Status:
  pass for the required operations;
  one open Unix write-after-close defect and one open macOS leak are noted.
- `scripts/prebuild.js:17-33` only checks `prebuilds/${process.platform}-${process.arch}`;
  it downloads nothing,
  removes prebuilds only when `npm_config_build_from_source` is set,
  and exits 1 when the directory is absent.
- `binding.gyp:72-94` builds target `pty` from `src/unix/pty.cc`,
  links `-lutil`,
  and uses `cflags` `-Wall`,
  `-O2`,
  `-D_FORTIFY_SOURCE=2`.
- `src/unix/pty.cc:399` calls `forkpty(&master, nullptr, static_cast<termios*>(term), static_cast<winsize*>(&winp))`;
  lines 401 to 409 reset child signal handlers;
  lines 418 to 443 chdir,
  optionally setgid/setuid,
  and `execvp` the requested program;
  lines 503 to 536 implement `ioctl(fd, TIOCSWINSZ, &winp)`;
  lines 611 to 651 read `/proc/<pgrp>/cmdline` for `process`.
- `src/unixTerminal.ts:106` passes the typed args array,
  environment pairs,
  cwd,
  uid/gid defaults,
  encoding flag,
  helper path,
  and exit callback to native `pty.fork`.
  `src/unixTerminal.ts:284-299` sanitizes `TMUX`,
  `TMUX_PANE`,
  `STY`,
  `WINDOW`,
  `WINDOWID`,
  `TERMCAP`,
  `COLUMNS` and `LINES` only when the caller passes `process.env` itself.
- `src/unixTerminal.ts:314-387` queues writes through `CustomWriteStream`
  and calls `fs.write` asynchronously,
  retrying `EAGAIN` with `setImmediate`;
  other write errors clear the queue and call `console.error('Unhandled pty write error', err)`.
  This is the site of open issue #987.
- `src/utils.ts:12-29` loads `pty.node` from `build/Release`,
  `build/Debug`,
  or `prebuilds/<platform>-<arch>`,
  trying parent and current directories,
  and throws with the checked directories when all fail.
- `src/index.ts:30-32` spawns through the platform terminal constructor;
  `src/terminal.ts:198-210` serializes environment pairs as `key=value`.
- `scripts/post-install.js:50-77` only copies Windows conpty files on `win32`;
  on non-Windows it prints `SKIPPED (not Windows)` and exits 0.
- Source quality:
  `src/tsconfig.json` sets `strict: true`;
  `.eslintrc.js` enables TypeScript parser rules,
  camel case,
  explicit return types,
  no-var and no-eval;
  the source spans 1,585 non-test TypeScript lines and 1,944 C/C++ lines including Windows code;
  the Unix consumed path is `src/unixTerminal.ts`,
  `terminal.ts`,
  `index.ts`,
  `utils.ts`,
  `src/unix/pty.cc` and `src/unix/spawn-helper.cc`.
- Error propagation:
  native argument errors throw with usage text;
  `forkpty` failures throw;
  `loadNativeModule` throws naming checked directories;
  write errors are logged rather than thrown,
  and `kill` swallows process.kill errors.
- No fuzzing harness,
  fuzz corpus,
  mutation configuration or coverage configuration was found in the repository file list or CI workflow.

### Tests and CI

- Status:
  pass with a known flaky test.
- Upstream CI:
  [`.github/workflows/ci.yml`](https://github.com/microsoft/node-pty/blob/v1.1.0/.github/workflows/ci.yml)
  runs Node 22.x on ubuntu-22.04,
  macos-14 and windows-2022,
  with `npm ci`,
  `npm test` and `npm run lint`.
- Test files cover event emitter,
  terminal type checks,
  Unix constructor encoding,
  open,
  close,
  SIGINT/SIGHUP/SIGUSR1 handling,
  spawn errors,
  chdir errors and child leak;
  Windows tests exist in the same tree.
- `package-lock.json` in the tag is out of sync with `package.json` for the current npm:
  `npm ci` failed with `Missing: fsevents@2.3.3 from lock file`;
  the package version in the lock root is `1.0.0` while `package.json` is `1.1.0`.
  `npm install --ignore-scripts --no-package-lock` installed the dev dependencies for the validation run.
- Real invocation:
  local build with Node 26.15.1 and the tag source compiled `pty.node`
  and `lib/*.js`;
  `npm run lint` exited 0;
  the upstream test suite passed 19 tests on the rerun;
  the first full run had 18 passing and 1 failing:
  `SIGINT - custom in parent and child`.
- The failing test is upstream issue #715,
  opened 2024-09-13,
  titled `"SIGINT - custom in parent and child" is flaky on Linux (possibly need slow CPU to reproduce)`;
  a targeted rerun passed,
  and a second full-suite rerun passed 19 of 19.
- Open issue #987,
  opened 2026-10-08 and confirmed on Linux node-pty 1.1.0 in a comment,
  reports that writes can continue after the PTY fd closes,
  logging `EIO`/`EBADF` and potentially landing bytes on a reused fd;
  pull request #1031 proposes a Unix fix and is open without maintainer review.
- Omitted suites:
  Windows and macOS tests were not run because the brief scopes this vet to
  Linux x64 and the prebuilt non-Linux payload is not approved;
  Electron and example tests were not run because no Electron consumer is used by the recording scenario.

### Security

- OSV queries for `node-pty@1.1.0` and `node-addon-api@7.1.1` returned no vulnerabilities.
- The GitHub repository security advisories endpoint returned no entries.
- No network calls exist in the runtime Unix source;
  native code reads `/proc/<pgrp>/cmdline` for `process` and executes the requested program.
- `uid` and `gid` options call `setgid` and `setuid` in the child when both are not `-1`;
  the recording scenario should leave them unset.
- The install path invokes pnpm lifecycle scripts and `node-gyp`;
  `allowBuilds` permission is therefore a supply-chain control condition.
- No credentials,
  host home,
  or repository files were mounted in the validation container;
  the container ran with `--network none` for every node-pty script and library invocation.

### Native and prebuilt overlay

- Status:
  pass with named conditions for Linux x64;
  fail for macOS and Windows prebuilt consumption in this vet.
- Linux x64 has no prebuilt binary in the 1.1.0 tarball;
  the install script falls back to `node-gyp rebuild`.
- Source-to-artifact mapping for the Linux build is direct:
  tarball `src/` equals tag commit,
  and a local build of `lib/` equals published `lib/`.
- Build uses Node 26.15.1 official headers,
  pnpm's bundled `node-gyp` 12.3.0
  (or upstream devDependency `node-gyp` 11.5.0 in the clone test),
  Python 3.14.10,
  gcc 16.2.1 and glibc 2.44 in the CachyOS container.
  `node-gyp` fetches `https://nodejs.org/download/release/v26.15.1/node-v26.15.1-headers.tar.gz`
  when no cached headers exist and validates it against the Node release SHASUMS256 file;
  the container test supplied verified cached headers or the verified Node tarball's headers via `npm_config_nodedir`.
- Non-Linux prebuilt binaries are not source-mapped to the tag release,
  lack published per-file checksums and attestations,
  and the darwin `spawn-helper` lacks the exec bit;
  do not consume them under this vet.

### Maintenance audit

- Status:
  active maintenance with a stale stable channel and open Unix fix.
- Latest stable npm version is `1.1.0`,
  published 2025-12-22T13:51:43Z;
  latest beta is `1.2.0-beta.19`,
  published 2026-12-01T02:00:58Z.
  Maintenance merges continue through 2026-12 but stable 1.1.0 has not received the post-release fixes.
- Repository metadata:
  2,072 stars,
  not archived,
  default branch `main`,
  last push 2026-12-15.
- Last 12 months sample:
  161 issues updated,
  394 pull requests updated;
  first 100 fetched of each and top 10 inspected without cherry-picking.
- Recent maintainer work:
  commits in December 2026 include dependabot bumps,
  workflow permission restriction by `dmitrivMS`,
  merge of #1030,
  #1027,
  #1010,
  #1009 by `rzhao271`,
  and releases through beta #19.
  Recent merged pull requests had approvals from `rzhao271`,
  `dmitrivMS` and `osortega`.
- Merge latency sample:
  dependabot PRs created 2026-11-02 merged 2026-12-11,
  one created 2026-12-05 merged 2026-12-11,
  one created 2026-12-10 merged 2026-12-11,
  and #1029 created and merged 2026-12-09.
- Unreviewed external fixes:
  PR #1031 for issue #987 and PR #1028 have no maintainer review;
  PR #954 for issue #904 has no comments or review since 2026-08-17.
- Top open issues from the sample:
  #46 prebuilt binaries open since 2017,
  #852 Linux musl prebuilds open,
  #864 per-arch packages open,
  #904 teardown SIGABRT open,
  #987 Unix write-after-close open,
  #919 spawn-helper exec bit on 1.1.0 open,
  #1033 and #1025 Windows issues open.
- Maintainer concentration:
  contributors list is led by `Tyriar` with 746 contributions;
  recent work is by Microsoft maintainers and dependabot.
  Issue #864 records `Tyriar` saying they left Microsoft,
  so ownership is concentrated in the remaining maintainers.
- Maintenance verdict:
  active upstream and past 12 months of commits and releases,
  but stable 1.1.0 lags the beta channel by a year and has known open Linux write-after-close behavior.

### Human-auditability overlay

- Non-test source:
  1,585 TypeScript lines across 14 files and 1,944 C/C++ lines across 8 files;
  Unix consumed path is a subset of these.
- Runtime dependencies:
  one (`node-addon-api`),
  zero transitive runtime dependencies,
  zero same-author runtime dependencies.
- Control-flow shape:
  native fork/exec/waitpid/thread callback in `pty.cc`,
  Node stream wrapper and write queue in `unixTerminal.ts`,
  Windows ConPTY/winpty code not executed on Linux.
- Boundary concentration:
  process execution and `/proc` read in and near `pty.cc`;
  filesystem writes occur at install time in `node-gyp` and `post-install`;
  no credential or network boundary in runtime code.
- Feature breadth tradeoff:
  the package carries Windows ConPTY,
  winpty sources and prebuilt binaries,
  macOS spawn-helper and pdbs that the Linux recording path never uses;
  this is the main human-auditability cost.
- A direct Python helper would be much smaller and free of third-party dependencies,
  but the repository would own its fork,
  exec,
  waitpid,
  termios and signal code.

## External execution manifest

Approved before running node-pty's scripts or library.
The full manifest is also kept as `keep/execution-manifest-node-pty-1.1.0.md`.

- Candidate and pinned revision:
  `node-pty` 1.1.0,
  tag `v1.1.0` at commit `1def5774632305246fe21f0f69e23a664d6c5910`.
- Artifact checksums:
  tarball SHA-256 `c7517f19083ddcb05f276904680eb2b11a6b5ecab778b8e4e5685a6d645b3f60`,
  npm shasum `161936d45a47751c2e3b694c365e73017417a887`,
  npm integrity `sha512-20JqtutY6JPXTUnL0ij1uad7Qe1baT46lyolh2sSENDd4sTzKZ4nmAFkeAARDKwmlLjPx6XKRlwRUxwjOy+lUg==`;
  `node-addon-api` 7.1.1 SHA-256 `b10455d15a977c0cd17a1cb0eb679e03d939f8ef8d4302eb33e1f78dacc71f82`.
- Inspected command tree:
  package scripts and files listed under "Production source audit";
  install runs `node scripts/prebuild.js || node-gyp rebuild`,
  then `node scripts/post-install.js`;
  `prebuild.js` has no network,
  `node-gyp` runs Python gyp,
  make and g++ and fetches Node headers only when not cached;
  `post-install.js` is a no-op on Linux.
- Expected reads:
  package files,
  `node-addon-api` headers,
  Node headers,
  Python,
  gcc/g++,
  make,
  pnpm binary and store.
- Expected writes:
  fixture `node_modules`,
  `pnpm-lock.yaml`,
  fixture `HOME` store and node-gyp cache,
  package `build/`.
- Expected subprocesses:
  pnpm,
  node,
  Python gyp,
  make,
  g++,
  ld;
  no browser,
  daemon,
  service manager or credential tool.
- Expected network:
  none in the execution phase;
  registry fetch happened in a separate `--ignore-scripts` phase;
  node-gyp header URL is the verified Node release URL and was avoided by cached headers or `npm_config_nodedir`.
- Image and digest:
  `docker.io/cachyos/cachyos-v4:latest`,
  digest `sha256:c32985a57e34295b320e0b00287698d74758d5c74edc4efaa86747126974a001`.
- Limits:
  container `--cpus 2 --memory 2g --pids-limit 512 --blkio-weight 10 --rm`,
  systemd-run scope `CPUQuota=200%`,
  `MemoryMax=3G`,
  `TasksMax=512`,
  `RuntimeMaxSec` set from each bound,
  command timeout 30 to 240 seconds.
- Isolation:
  `--network none` for every execution of node-pty scripts and library;
  `env -i` with only `HOME`,
  `PATH`,
  `LANG`,
  `TMPDIR` and optional `npm_config_nodedir`;
  no host home,
  no repository mount,
  no credentials;
  `/work` is a private scratch fixture,
  `/opt/node`,
  `/opt/pnpm` and `/packages` are read-only.
- Success and failure:
  exit 0 with expected output is a pass;
  any nonzero result is kept whole in `keep/` under a unique filename;
  container runs with `--rm`;
  no host processes remain.

## Validation results

### Fetch and install with repository settings

All commands ran in the bounded container with the verified Node 26.15.1 and
pnpm 12.30.1 binaries and the fixture `pnpm-workspace.yaml` copied from the repository.

- Dependency fetch:
  `pnpm install --ignore-scripts --reporter=append-only` with network in the fetch phase,
  working directory `/work/project`,
  exit 0,
  pnpm reported `Done in 23.9s using pnpm v12.30.1`,
  downloaded two packages (`node-pty@1.1.0` and `node-addon-api@7.1.1`).
  Log kept as `keep/fetch-pnpm-deps-2026-12-22.log`.
- Repository settings without `allowBuilds`:
  `pnpm install --offline --frozen-lockfile --reporter=append-only` with `--network none`,
  exit 1,
  output:
  `Error: ERR_PNPM_IGNORED_BUILDS`,
  `Ignored build scripts: node-pty@1.1.0`,
  help `Run "pnpm approve-builds"`.
  A diff of the fixture `pnpm-workspace.yaml` against the repository copy was empty,
  so pnpm 12.30.1 did not rewrite the workspace file in this run.
  Log kept as `keep/failed-install-no-allowBuilds-run2-2026-12-22.log`;
  the workspace diff kept as `keep/workspace-yaml-diff-after-no-allowBuilds-failure.txt`.
- Repository settings with `allowBuilds: node-pty: true`:
  the same offline command exited 0 in 22 seconds with `npm_config_nodedir=/opt/node`.
  The install script logged `prebuilds/linux-x64 does not exist`,
  `node-gyp@12.3.0`,
  `node@26.15.1 | linux | x64`,
  Python 3.14.10,
  `CXX(target) Release/obj.target/pty/src/unix/pty.o`,
  `COPY Release/pty.node`,
  `postinstall` logged `SKIPPED (not Windows)`,
  and pnpm printed `Lockfile passes supply-chain policies`
  and `1 dependency was built: node-pty@1.1.0`.
  Log kept as `keep/install-allowBuilds-2026-12-22.log`.
- Default node-gyp header cache:
  the same offline install with `HOME=/work/home`,
  no `npm_config_nodedir`,
  and verified Node 26.15.1 headers prefetched into `~/.cache/node-gyp/26.15.1`
  exited 0 in 41.6 seconds and compiled the same `pty.node`.
  Log kept as `keep/install-allowBuilds-cached-node-headers-2026-12-22.log`.
  This confirms the default header path works offline when headers are cached;
  an online install fetches the same headers from the Node release URL.
- Build layout:
  pnpm's global virtual store placed `node_modules/node-pty` as a symlink
  into the fixture store and built `pty.node` under `build/Release`;
  `keep/node-pty-build-layout-2026-12-22.txt`.

### Consumer boundary probe

Working directory `/work/project`,
container network `--network none`,
exit 0,
log kept as `keep/node-pty-consumer-probe-2026-12-22.log`.

- Spawned `/bin/bash --noprofile --norc` at 80 columns by 24 rows with a clean environment and `PS1=PTY_PROMPT> `.
- Waited for `PTY_PROMPT> `,
  wrote `printf 'HELLO-%s\n' OK\r`,
  and saw `HELLO-OK`.
- Wrote `stty size\r` and saw `24 80`.
- Called `resize(100, 30)`,
  wrote `stty size\r`,
  and saw `30 100`.
- Wrote `exit\r` and received exit code 0 and signal 0.

A second probe checked Ctrl-C and kept log `keep/node-pty-ctrlc-probe-run2-2026-12-22.log`.
It typed `sleep 5`,
sent `\x03`,
waited for the new prompt,
typed `exit 0`,
and got exit code 0 and signal 0.
The first run of this probe exited with code 130 because the probe typed bare `exit`,
which in bash inherits the interrupted sleep status;
the failure log is `keep/node-pty-ctrlc-probe-2026-12-22.log`.
The direct probe had the same probe-expectation failure first,
kept as `keep/direct-pty-python-probe-2026-12-22.log`,
and also failed to clear the old prompt from its transcript before waiting;
the corrected run is `keep/direct-pty-python-probe-run2-2026-12-22.log`.

### Upstream suite and lint

Working directory `/work/project`,
container network `--network none`.

- `npm ci --ignore-scripts --no-audit --no-fund` failed on the tag lockfile
  with `EUSAGE` and `Missing: fsevents@2.3.3 from lock file`;
  log kept as `keep/fetch-upstream-npm-ci-2026-12-22.log`.
- `npm install --ignore-scripts --no-audit --no-fund --no-package-lock` exited 0 and installed 299 packages;
  log kept as `keep/fetch-upstream-npm-install-2026-12-22.log`.
- `npm run install && npm run build && npm test` with network disabled:
  `node-gyp@11.5.0` compiled `pty.node`,
  `tsc` built `lib/`,
  mocha ran 19 tests with 18 passing and 1 failing
  (`SIGINT - custom in parent and child`),
  and npm stopped before posttest lint;
  log kept as `keep/upstream-build-test-2026-12-22.log`.
- Targeted rerun of that test passed;
  log kept as `keep/upstream-sigint-rerun1-2026-12-22.log`.
- Full mocha rerun passed 19 of 19 in 4 seconds;
  log kept as `keep/upstream-test-rerun1-2026-12-22.log`.
- `npm run lint` exited 0;
  log kept as `keep/upstream-lint-2026-12-22.log`.
- The failed test matches open flaky issue #715;
  it is not a failure of the typing,
  resize,
  Ctrl-C or exit probes.

### Direct PTY comparison

- `keep/direct-pty-python-probe-run2-2026-12-22.log`:
  a Python 3.14.10 standard-library script of 106 lines used `pty.fork`,
  `os.execvpe`,
  `select`,
  `fcntl.ioctl(TIOCSWINSZ, ...)` and `os.waitpid` to run the same shell checks as the node-pty probe.
  It passed spawn,
  prompt wait,
  typed output,
  initial size 24 by 80,
  resize to 30 by 100,
  Ctrl-C with `sleep 5`,
  and `exit 0` with code 0.
  No install,
  dependency,
  build or network was needed.
- `keep/utillinux-script-size-probe-2026-12-22.txt`:
  container util-linux `script` 2.42.4 printed size `0 0` for `script -qefc "stty size" /dev/null`,
  and `keep/utillinux-script-help.txt` shows no size or resize option;
  `script` cannot set the fixed 100 by 30 recording size from its caller.
- Failed comparison probes and their corrected runs are named under "Consumer boundary probe".

## Comparison with driving a PTY without node-pty

### `node-pty` 1.1.0

Pros:

- First-class Node API for spawn,
  data events,
  write,
  resize,
  kill,
  exit callback and flow control;
  fits the TypeScript scenarios without a helper process or protocol.
- Verified on Linux x64 with the repository's Node 26.15.1 and pnpm 12.30.1
  after adding `allowBuilds: node-pty: true`.
- Linux path builds from published source,
  source and published `lib/` map cleanly to tag `v1.1.0`.
- Maintained upstream with recent commits and beta releases,
  MIT licence,
  one small MIT runtime dependency,
  no published advisories.

Cons:

- Adds a native dependency and install-time C++ compile with Python,
  gcc/g++,
  make,
  node-gyp and Node headers;
  no Linux prebuilt binary in 1.1.0.
- Requires a new `allowBuilds` entry;
  without it pnpm 12.30.1 fails the install.
- Ships non-Linux prebuilt binaries with pipeline-only provenance and a darwin exec-bit defect;
  third_party conpty lacks a notice file.
- Open Unix write-after-close issue #987 and upstream flaky SIGINT test #715;
  stable 1.1.0 lags the beta channel by a year.

### Direct PTY helper with Python 3 standard library

Pros:

- No npm dependency,
  no install script,
  no native build,
  no prebuilt binaries and no lifecycle-script permission.
- Tiny inspectable implementation using `pty`,
  `select`,
  `termios` and `fcntl`;
  the probed implementation passed every required operation.
- Python 3 is present on the host,
  the CachyOS container and Ubuntu CI runner.

Cons:

- Adds a Python runtime dependency and process boundary beside the TypeScript scenario;
  the repository owns and must test the fork,
  exec,
  waitpid,
  EIO,
  signal and resize code.
- Python's `pty` is Unix-only,
  so the helper gives no macOS or Windows path and no upstream maintenance.
- Skill rule "Existing tools before custom implementation" does not make it
  eligible while `node-pty` passes the hard gates.

### Ranking and reasons

- Order:
  `node-pty` > direct Python PTY helper > util-linux `script` (screened out).
- `node-pty` beats the direct helper because it supplies the consumed
  TypeScript API and upstream maintenance without repository-owned native helper code,
  while both passed the consumer boundary.
- The direct helper beats `script` because it preserves direct argv execution,
  fixed initial size,
  live resize and explicit exit status,
  while `script` reported `0 0` size and has no resize option.
- `portable-pty` remains outside this comparison because the accepted design
  rejected a Rust helper beside the TypeScript scenarios.

## Scoring and sensitivity

Score:
not applicable.
This is a hard-gate and source vet of the dependency the accepted design already chose,
with one comparison alternative that the skill's existing-tools rule does not promote while the chosen tool passes.
No frozen weighted criteria or sensitivity matrix are reported because no multi-candidate scored selection is made.
The factual tradeoffs in section "Comparison with driving a PTY without node-pty" order the candidates for this design:
scenario fit and upstream ownership favor `node-pty`,
while supply-chain simplicity and zero install prerequisites favor the direct helper.
If the owner later rejects the `node-pty` conditions,
the direct Python helper is the measured fallback to design and test.

## Limits and open questions

- No GitHub Actions runner was run;
  the validation used the verified Node and pnpm artifacts inside a bounded CachyOS container.
- macOS and Windows prebuilt binaries were inspected but not executed;
  their provenance is not tag-pinned and the macOS 1.1.0 `spawn-helper` lacks the exec bit.
- The upstream test failure was diagnosed against known issue #715 and cleared by two passing reruns;
  it remains an upstream flaky test.
- Open issue #987 affects rapid writes during or after close on Unix;
  the recording scenario should stop writing before exit and wait for the exit event.
- Adoption needs a separate change:
  add `node-pty: true` to `allowBuilds` in `pnpm-workspace.yaml`,
  add the dependency to the scenario package,
  and regenerate the lockfile with pnpm.
- Actual asciinema integration,
  privacy scanning and CI replay are outside this tool vet.

## Fingerprint input

```json
// doc/audit/tech-node-pty-vet-2026-12-21.md
{
  "schemaVersion": 1,
  "subject": "node-pty",
  "decisionScope": "Vet node-pty 1.1.0, the Node library that types keys into the recorded shell for README terminal recordings in doc/planning/terminal-recordings-in-every-cli-readme.md, on Linux x64 with the repository's Node 26.15.1 and pnpm 12.30.1 settings; compare with driving a pseudoterminal without it.",
  "hardConstraints": [
    "H1 license compatible with LGPL-3.0-or-later, the repository license",
    "H2 source inspectable and mapped to the published npm tarball checksum",
    "H3 installs and runs on Linux x64 with the repository's Node 26.15.1 and pnpm 12.30.1 settings",
    "H4 spawns a shell in a PTY, types keys after expected output, resizes, sends Ctrl-C, and reports exit status",
    "H5 uses no credentials, host home, or repository access inside the recording PTY boundary",
    "H6 package and runtime dependency are inspectable and free of published vulnerabilities"
  ],
  "deployment": {
    "architecture": "x86_64",
    "container": "docker.io/cachyos/cachyos-v4:latest sha256:c32985a57e34295b320e0b00287698d74758d5c74edc4efaa86747126974a001",
    "libc": "glibc",
    "node": "26.15.1",
    "os": "Linux",
    "pnpm": "12.30.1"
  },
  "trustBoundary": "PTY driver in a TypeScript scenario running on the host or CI, spawning a shell inside a throwaway recording container; no credentials, host home, or repository mount inside the recording boundary",
  "incumbent": null,
  "baseCategories": [
    "inspectable open-source local technology"
  ],
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ]
}
```

## Result

Usable with named conditions:
`node-pty` 1.1.0 is usable as the key-press
library for the README recording design on Linux x64 with the repository's Node 26.15.1 and pnpm 12.30.1 settings,
provided the conditions in this section hold.
It is not usable as shipped for macOS or Windows recordings without a new vet
of those platforms and their prebuilt payload.

Named conditions:

- Run the recording scenario on Linux x64;
  do not consume the macOS or Windows prebuilt binaries.
- Add `node-pty: true` to `allowBuilds` in `pnpm-workspace.yaml` and regenerate the lockfile;
  without it pnpm fails with `ERR_PNPM_IGNORED_BUILDS`.
- Provide the install build inputs:
  Node 26.15.1 headers (downloaded and checksum-validated by `node-gyp` or cached),
  Python 3,
  `node-gyp` (pnpm 12.30.1 bundles 12.3.0),
  make,
  gcc/g++ and glibc.
- Pin exactly `node-pty` 1.1.0 and verify its npm integrity
  `sha512-20JqtutY6JPXTUnL0ij1uad7Qe1baT46lyolh2sSENDd4sTzKZ4nmAFkeAARDKwmlLjPx6XKRlwRUxwjOy+lUg==`
  or tarball SHA-256 `c7517f19083ddcb05f276904680eb2b11a6b5ecab778b8e4e5685a6d645b3f60`;
  its runtime dependency resolves to `node-addon-api` 7.1.1 with integrity
  `sha512-5m3bsyrjFWE1xf7nz7YXdN4udnVtXK6/Yfgn5qnahL6bCkf2yKt4k3nuTKAtT4r3IG8JNR2ncsIMdZuAzJjHQQ==`.
- Stop writing keys before exiting the shell and wait for the exit event,
  because open issue #987 can write to a closed or reused fd on Unix.
- Keep credentials,
  host home and repository files out of the recording environment;
  the container validation used none.

Lock exactly:

- `node-pty`:
  version `1.1.0`,
  npm integrity `sha512-20JqtutY6JPXTUnL0ij1uad7Qe1baT46lyolh2sSENDd4sTzKZ4nmAFkeAARDKwmlLjPx6XKRlwRUxwjOy+lUg==`,
  tarball SHA-256 `c7517f19083ddcb05f276904680eb2b11a6b5ecab778b8e4e5685a6d645b3f60`.
