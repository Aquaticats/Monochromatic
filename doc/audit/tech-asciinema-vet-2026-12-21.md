# asciinema for CLI README terminal recordings: technology vet (2026-12-21)

Not final and not approved (rule `SGO`).
This report vets `asciinema` 3.2.1,
the owner's named terminal recorder in
[`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md),
for the runtime and lock questions the brief asks.
A Pi writer on the writer pool wrote this report and checked only what its sections name;
no independent reviewer has read it,
and the owner has not approved it.

The result is **usable with named conditions**.
The exact version to lock is `3.2.1`,
and the Linux x86_64 GNU release asset to lock is
`https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-x86_64-unknown-linux-gnu` with SHA-256
`1b405bbda565b33c3c4718de67fedc3535580603c0694b1ff3fb04f363430a20`.
The named conditions cover headless input,
the host distribution package preference,
the cast header's timestamp and environment fields,
and direct distribution of a GPL binary.

## Status and what is open

- Status:
  complete as a scoped vet of the owner's named recorder;
  every applied hard gate passed on the consumed recording path,
  with the conditions named in section `Result and conditions`;
  not scored,
  because the owner already chose the candidate and this report does not compare finalists.
- Lifecycle phase:
  hard-gate confirmed and validated for the consumed recording path;
  not adopted,
  and no dependency,
  lockfile,
  package or design document changed.
- What was done:
  read the design and the governing skill whole;
  read the `chromapm` resolver and installer source;
  cloned `asciinema/asciinema` at tag `v3.2.1`
  (commit `70c4af0505fe1dbc7a2170392559d258bd4af92c`);
  audited the release workflow,
  build script,
  dependencies,
  record and cast paths,
  maintenance records and security search;
  downloaded and checksum-verified the Linux x86_64 release asset;
  ran `cargo test --locked --offline` and `tests/integration.sh` on the tag source;
  locked the release through a scratch `chromapm` plan and lock;
  ran headless,
  automatic-headless and pseudo-terminal recording probes inside a bounded
  `docker.io/cachyos/cachyos-v4:latest` container without network or host home.
- What is open:
  whether the pilot's key-press scenarios use a real pseudo-terminal
  rather than `--headless` (the upstream input RPC is not in 3.2.1);
  whether the project wants the host's distribution package or the locked GitHub release asset
  when it runs on this workstation;
  whether the scheduled replay masks the unavoidable wall-clock header timestamp or rewrites it;
  the outcome of the private security report behind issue #748;
  the play block of `tests/integration.sh` skipped because that script run had no controlling terminal;
  macOS and arm64 artifacts were not run here.

## Report metadata

- Subject:
  `asciinema` 3.2.1,
  the terminal recorder for the repository's CLI README recordings
  ([`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md)).
- Decision scope:
  the owner's named recorder for committed scenarios in throwaway environments,
  specifically whether its GitHub release binary can be locked through `chromapm`,
  whether headless recording works inside a CachyOS container,
  and what the cast header reveals about the machine.
- Started:
  2026-12-22T00:04:00-05:00.
  Last updated:
  2026-12-22T00:25:00-05:00.
  The report path uses the brief's date `2026-12-21`;
  the work crossed local midnight to 2026-12-22.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  `.claude/skills/choosing-technology/SKILL.md` is byte-identical (`cmp` printed nothing).
- Compatibility fingerprint:
  `8b1c58113573a3e18164ad110f56e35a1516e46010f10ca94e7e18f6aebab919`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input in section `Fingerprint input`.
- Active audit owner:
  the Pi run `vet-asciinema-for-readme-recordings`,
  in worktree `.claude/worktrees/pi-vet-asciinema-for-readme-recordings`
  on branch `docs/audit-vet-asciinema-for-readme-recordings`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carried the subject slug `tech-asciinema`.
- Base category:
  inspectable open-source local technology.
- Active overlays:
  high-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary;
  multi-platform or browser-baseline claim;
  native,
  Wasm,
  prebuilt binary,
  or generated-code boundary;
  sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  or geography.
- Inactive overlays:
  incumbent dependency replacement,
  because no recorder is in the repository today;
  managed service or SaaS,
  because the recorder is a local executable and the design forbids uploading to asciinema.org.
- Frozen criteria and weights:
  not applicable;
  this is a scoped vet of one owner-chosen tool,
  not a comparison of validated finalists.
- Sensitivity:
  not applicable for the same reason.
- Unresolved preferences:
  none about the candidate choice.
  The named conditions are implementation requirements,
  not a request for another candidate.
- Report write:
  the skill's create-new lock under `${HOME}/temp/agent/technology-vet-locks/`
  was created for this report path and released after the create-new write.

## Fingerprint input

```jsonc
// keep/fingerprint-input.json
{
  "schemaVersion": 1,
  "subject": "asciinema",
  "decisionScope": "Terminal recorder for the repository's CLI README recordings: the owner's named choice in doc/planning/terminal-recordings-in-every-cli-readme.md, recorded inside a throwaway CachyOS container with a committed scenario; decide whether the GitHub release binary can be locked through chromapm, whether headless recording works in a CachyOS container, and what the cast header reveals about the machine",
  "hardConstraints": [
    "H1 license compatible with LGPL-3.0-or-later, the repository license",
    "H2 source inspectable and mapped to the release artifact checksum",
    "H3 the release binary can be locked through chromapm with verified per-platform checksums on the repository's supported platforms",
    "H4 headless recording works inside a bounded CachyOS container without network or host home and environment",
    "H5 the cast header reveals no host folder, host name, user, or environment variable unless explicitly requested",
    "H6 committed scenarios can include key presses typed into the recorded shell as the design requires"
  ],
  "deployment": {
    "architecture": "x86_64-unknown-linux-gnu",
    "consumer": "CLI README terminal recordings in doc/planning/terminal-recordings-in-every-cli-readme.md",
    "containerImage": "docker.io/cachyos/cachyos-v4:latest",
    "os": "Linux",
    "packageManager": "chromapm 0.3.0-alpha.12",
    "tool": "asciinema 3.2.1",
    "toolchain": "Rust stable per release workflow, CachyOS Linux container"
  },
  "trustBoundary": "Runs as a separate GPL-3.0-or-later recorder executable inside a throwaway CachyOS container with invented user, host name and home, no host home mount, no credentials and no network; its cast files are reviewed and committed to this repository",
  "incumbent": null,
  "baseCategories": [
    "inspectable open-source local technology"
  ],
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "multi-platform or browser-baseline claim",
    "native, Wasm, prebuilt binary, or generated-code boundary",
    "sensitive data, privacy, compliance, residency, retention, or geography"
  ]
}
```

The set-valued arrays and deployment keys are sorted by raw UTF-16 code-unit order;
the pretty-printed input above is the same data as the canonical JSON hashed.

## Context and hard constraints

The owner chose `asciinema` on 2026-12-21 in the accepted design
([`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md)).
The design requires a recorder driven by a committed scenario rather than typed by hand,
key presses typed by `node-pty`,
a throwaway Podman container or virtual machine,
no uploads to asciinema.org,
support for reduced motion,
reviewed `.cast` and `.svg` files,
and a cast and README scan for private data.
The design also says `asciinema`,
`node-pty`,
`termsvg` and `asciinema-player` must pass repository vetting before use.

Hard constraints applied:

- H1:
  the license is compatible with `LGPL-3.0-or-later`,
  the repository license (`package/linter/monochromatic-lint/Cargo.toml:6`).
- H2:
  the source is inspectable and maps to the release artifact checksum.
- H3:
  the release binary can be locked through `chromapm`
  with verified per-platform checksums on the repository's supported platforms.
- H4:
  headless recording works inside a bounded CachyOS container without network,
  host home mount or host environment variables.
- H5:
  the cast header reveals no host folder,
  host name,
  user,
  or environment variable unless explicitly requested.
- H6:
  committed scenarios can include key presses typed into the recorded shell,
  as the design requires.

## Discovery and candidate ledger

No broad discovery ran:
the owner named the candidate in the accepted design,
and the brief asks for no broad discovery.
No candidate from general knowledge was added,
because no second recorder met a real need during the work.
The sources used were the owner's design,
the GitHub release and repository APIs,
a source clone at tag `v3.2.1`,
the repository's `chromapm` source and installed binary,
crates.io metadata through `Cargo.lock` and `cargo metadata`,
OSV,
and the GitHub security-advisory API.

### `asciinema` 3.2.1

- Discovery source:
  the owner's named choice in
  [`doc/planning/terminal-recordings-in-every-cli-readme.md`](../planning/terminal-recordings-in-every-cli-readme.md).
- Base category:
  inspectable open-source local technology.
- Screening:
  pass;
  GPL-3.0-or-later Rust source,
  released Linux and macOS binaries,
  inspectable tag source,
  GitHub release workflow with checksums reported by GitHub.
- Result:
  hard-gate confirmed and validated for the consumed recording path,
  with the conditions in section `Result and conditions`.

### Alternatives named by the design

- `termsvg`:
  a visualizer that renders a `.cast` to an animated SVG;
  it does not record terminal sessions,
  so it cannot replace the recorder.
  It remains a separate candidate for the design's image step.
- `tmux`:
  rejected by the design because it redraws the screen itself,
  so the recording would hold its output instead of the CLI's.
- `portable-pty`:
  rejected by the design because it would need a Rust helper beside the TypeScript scenarios.

No ranking among these is made here,
because none is a recorder candidate.

## Evidence records

All URLs and APIs were accessed on 2026-12-22,
except the design read on 2026-12-22.
Labels say what each claim rests on:
source read,
registry or API metadata,
or real invocation.

### Version, provenance and release artifact

- Source read:
  the clone at tag `v3.2.1` has HEAD `70c4af0505fe1dbc7a2170392559d258bd4af92c`,
  and `Cargo.toml:1-9` declares `name = "asciinema"`,
  `version = "3.2.1"`,
  and `license = "GPL-3.0-or-later"`.
- GitHub API:
  release `v3.2.1` was published 2026-06-16T14:38:15Z,
  is not a draft or prerelease,
  and carries five assets:
  `asciinema-aarch64-apple-darwin`,
  `asciinema-aarch64-unknown-linux-gnu`,
  `asciinema-x86_64-apple-darwin`,
  `asciinema-x86_64-unknown-linux-gnu`,
  and `asciinema-x86_64-unknown-linux-musl`.
- Source read:
  `.github/workflows/release.yml:30-50` builds the Linux x86_64 GNU asset on `ubuntu-22.04`,
  the Linux musl and arm64 assets with `cross` or `cargo`,
  and both macOS assets on `macos-latest`;
  lines `82-90` run `cargo build --release --locked --target <target>`,
  rename `target/<target>/release/asciinema` to `asciinema-<target>`,
  and upload it with `gh release upload`.
  `Cargo.toml:52-55` sets release `strip = true`,
  `lto = true`,
  and `codegen-units = 1`.
- Source read:
  `build.rs:14-28` only generates man pages and shell completions under `OUT_DIR` or `ASCIINEMA_GEN_DIR`;
  it performs no network or subprocess action.
  `.cargo/config.toml:1-2` sets `RUST_TEST_THREADS = "1"` and no compiler or linker flags.
- Real invocation:
  `gh release download` fetched `asciinema-x86_64-unknown-linux-gnu`;
  `sha256sum` printed `1b405bbda565b33c3c4718de67fedc3535580603c0694b1ff3fb04f363430a20`,
  equal to the GitHub API `digest` for that asset and to the lock artifact row.
  The file is 7,983,848 bytes.
- Real invocation:
  `asciinema --version` printed `asciinema 3.2.1`;
  `file` reported a stripped 64-bit x86-64 PIE ELF executable,
  dynamically linked;
  `ldd` reported `libc.so.6`,
  `libm.so.6`,
  `libgcc_s.so.1` and the glibc loader.
  `objdump -T` and `readelf --version-info` show the highest required glibc symbol version is `GLIBC_2.34`,
  below the repository minimum glibc 2.39.
- Limit:
  the release workflow uses the moving `dtolnay/rust-toolchain@stable` action and an unpinned runner image,
  so a bit-for-bit rebuild of the asset was not reproduced here.
  The mapping rests on tag,
  release workflow,
  GitHub-reported digest and downloaded checksum,
  not on a reproducible build.
- Status:
  pass for provenance on this artifact,
  with that reproducibility limit named.

### License and dependency surface

- Source read:
  `Cargo.toml:9` declares `GPL-3.0-or-later`,
  and `LICENSE` is the GNU GPL version 3 text;
  `README.md` also says version 3 or later.
  The repository is `LGPL-3.0-or-later` (`package.json`).
  `doc/decision/music-player-third-party-licenses.md` says LGPL-3.0-or-later code may be combined with GPL version 3.
  `asciinema` is run as a separate executable and is not linked into a repository program,
  so its GPL terms do not turn the repository into a GPL work.
  If an image or archive that contains the asciinema binary is ever distributed,
  the GPL notice and corresponding-source obligations must be handled there.
- Real invocation:
  `cargo metadata --locked --offline` resolved 230 packages,
  including `asciinema` 3.2.1.
  The only GPL package is the root `asciinema` package itself.
  The other licenses are MIT,
  Apache-2.0,
  BSD,
  ISC,
  Unlicense,
  BSL-1.0,
  Zlib and 0BSD combinations;
  `r-efi` 5.3.0 is `MIT OR Apache-2.0 OR LGPL-2.1-or-later`.
  No package had an empty or unknown license field.
- Source read and real metadata:
  `Cargo.toml:14-50` names 30 runtime dependencies and four build dependencies.
  `avt` 0.18.0 is the only same-author dependency found by the metadata query
  (`Marcin Kulik <m@ku1ik.com>`,
  also the `asciinema` author);
  it implements the virtual terminal used by the text encoder and streaming path.
  The crate set includes `ring` with compiled C and assembly,
  `rustls` with native roots,
  `reqwest`,
  `axum`,
  `tokio` and `tokio-tungstenite`.
- Source read:
  no npm-style lifecycle script exists in this Rust crate;
  the only build script is `build.rs`,
  which reads its own CLI definitions and writes generated man and completion files.
  Runtime dynamic libraries are only glibc,
  libm and libgcc_s as observed by `ldd`.
- Status:
  pass for the consumed use and for dependency licensing;
  the full transitive license texts were not separately collected for distribution.

### Production source read

- Source read:
  the recording path starts at `src/main.rs:43-67`,
  which builds a `Session` with `stream_local: None` and `stream_remote: None`.
  It reads configuration in `src/config.rs:63-88` from `/etc/asciinema/config.toml`,
  `$HOME/.config/asciinema/defaults.toml`,
  `$HOME/.config/asciinema/config.toml`,
  and `ASCIINEMA_API_URL` or `ASCIINEMA_SERVER_URL`.
  `src/config.rs:232-250` resolves config and state home from `ASCIINEMA_CONFIG_HOME`,
  `XDG_CONFIG_HOME`,
  `HOME`,
  and the matching state variables.
- Source read:
  `src/cmd/session.rs:424-489` chooses the terminal:
  explicit `--headless` or a failed `/dev/tty` open uses `NullTty`;
  otherwise it opens `/dev/tty`,
  reads `TERM`,
  and may query the terminal for its version and colour theme.
  In the `NullTty` branch,
  `term.type_`,
  `term.version` and `term.theme` are all `None`,
  and the size is the fixed size default 80 columns by 24 rows unless overridden.
- Source read:
  `src/cmd/session.rs:535-545` captures only environment variables named by
  `--capture-env` or config `session.capture_env`,
  defaulting to `SHELL`.
  `src/cmd/session.rs:557-563` executes the chosen command through `/bin/sh -c`.
  `src/cmd/session.rs:168-177` records `SystemTime::now()`,
  terminal info,
  idle limit,
  command,
  title and captured env in the session metadata.
  `src/cmd/session.rs:547-555` and `src/notifier.rs:17-94` can start `tmux`,
  `notify-send`,
  `osascript`,
  or a configured `/bin/sh` notification command when notifications are enabled.
- Source read:
  `src/tty.rs:100-117` is `NullTty`:
  `read` returns a never-ready future,
  `write` discards bytes,
  and size is 80 by 24.
  `src/session.rs:146-205` forwards input only from the `tty` reader to the child PTY;
  with `NullTty`,
  `read` never completes and no command-line input path exists.
  `src/tty/default.rs:20-33` opens `/dev/tty`;
  `src/pty.rs:67-104` spawns the child through `forkpty`,
  `execvp`,
  `ioctl` and signal setup.
- Source read:
  `src/file_writer.rs:39-58` writes the v3 header with `timestamp` from `SystemTime::now()`,
  terminal size,
  optional terminal type,
  version and theme,
  optional idle limit,
  command,
  title and env.
  `src/asciicast/v3.rs:252-348` serializes `version`,
  `term` (`cols`,
  `rows`,
  optional `type`,
  `version`,
  `theme`),
  `timestamp`,
  `idle_time_limit`,
  `command`,
  `title`,
  and `env` when non-empty.
- Source read:
  the recording path does not open a network connection.
  Network paths live in upload,
  auth,
  remote stream,
  remote play and remote convert:
  `src/api.rs:83-125` and subsequent API calls,
  `src/util.rs:10-50` for HTTP(S) recording downloads,
  `src/server.rs:96-142` for local streaming,
  and `src/forwarder.rs:32-130` for remote streaming.
  `src/main.rs:42-67` leaves both stream fields unset for `record`.
- Source read:
  the `unsafe` occurrences are in `src/pty.rs` (`forkpty`,
  `ioctl`,
  `SIGPIPE` and `_exit`),
  `src/tty/default.rs` and `src/tty/macos.rs` (`ioctl` and borrowed file descriptors),
  `src/locale.rs` (`setlocale` and `nl_langinfo`),
  and `src/util.rs:75` (`from_utf8_unchecked` after `from_utf8` validated the prefix).
  The warnings from `cargo test` include an unreachable `_exit(1)` after `execvp` in `src/pty.rs:104`.
- Status:
  pass for the consumed recording path;
  the binary contains network and streaming features outside that path,
  so the container boundary and disabled network remain part of the condition.

### Cast header observed from real recordings

- Real invocation:
  inside `docker.io/cachyos/cachyos-v4:latest` with `--network=none`,
  no host mount except the read-only release binary,
  a tmpfs `/work`,
  `HOME=/tmp/demo-home`,
  `USER=demo`,
  `SHELL=/bin/bash`,
  `TERM=xterm-256color`,
  and `LANG=C.UTF-8`,
  `asciinema rec --headless --quiet --window-size 100x30 --command "printf hello" --return /work/demo.cast` exited 0.
  Its header was:
  `{"version":3,"term":{"cols":100,"rows":30},"timestamp":1797915992,"command":"printf hello","env":{"SHELL":"/bin/bash"}}`.
  Its events were output `hello` and exit status `0`;
  `/tmp/demo-home` was not created.
  Log:
  `keep/container-headless-recording.log`.
- Real invocation:
  the same container with `--capture-env ""` produced a header without an `env` field:
  `{"version":3,"term":{"cols":80,"rows":24},"timestamp":1797916122,"command":"printf plain"}`.
  With `--capture-env "SHELL,TERM,USER,HOME"` the header carried exactly those four variables.
  Log:
  `keep/container-header-env-variants-2.log`.
  A first attempt using `--rec-env` was refused with exit 2 because the long help text names
  `--rec-env` while the actual clap option is `--capture-env`;
  its failed output is `keep/container-header-env-variants.log`.
- Real invocation:
  with no `--headless` flag and no TTY,
  the tool selected headless automatically,
  propagated exit status 7 with `--return`,
  and wrote:
  `{"version":3,"term":{"cols":100,"rows":30},"timestamp":1797916379,"idle_time_limit":1.5,"command":"printf hi; exit 7","title":"Demo","env":{"SHELL":"/bin/bash"}}`.
  Log:
  `keep/container-auto-headless-header-fields.log`.
- Real invocation with a pseudo-terminal:
  under `script -qefc` inside the same container,
  a non-headless recording accepted typed input from a delayed pipe,
  wrote an output event containing the input and command result,
  and wrote a header with `term.type` from `TERM`:
  `{"version":3,"term":{"cols":80,"rows":24,"type":"xterm-256color"},"timestamp":1797916546,"command":"read x; printf got:%s\\n $x","env":{"SHELL":"/bin/sh"}}`.
  Log:
  `keep/container-tty-script-recording.log`.
  An earlier `podman run -i -t` probe from a non-TTY pipe printed Podman's warning
  that the input device is not a TTY,
  emitted the terminal inspection query sequences,
  and hung until its scope deadline;
  its failed output is `keep/container-tty-recording.log`.
- Source read:
  in non-headless mode,
  `src/cmd/session.rs:451-478` adds `term.type` from `$TERM`,
  and if the terminal answers XTVERSION and OSC colour queries,
  `term.version` and `term.theme` (foreground,
  background and palette colours).
  In headless mode those fields are absent because `TermInfo` is built with `None`.
- Source read:
  the header never includes hostname,
  username,
  home directory,
  current directory,
  process id or PATH on its own.
  It includes `command` when one was passed or configured,
  `title` when set,
  `idle_time_limit` when set,
  `timestamp` from the wall clock,
  window columns and rows,
  and `env` entries for the requested variable names only.
  The default request is `SHELL`,
  so `--capture-env ""` or a controlled environment is required to omit all environment fields.
  `timestamp` cannot be disabled by a CLI or config option in 3.2.1.
- Status:
  pass for privacy with named conditions;
  mask or rewrite `timestamp` for deterministic replays,
  keep `command` and `title` invented and container-local,
  use `--capture-env ""` or only invented variables,
  and avoid non-headless terminal inspection when only command-driven output is needed.

### Headless recording and key presses

- Real invocation:
  `asciinema rec --headless --quiet --window-size 80x24 --command ...` worked in the CachyOS container,
  wrote a v3 cast,
  set the exit status with `--return`,
  and produced the observed headers and events in section `Cast header observed from real recordings`.
  The release binary also passed v2,
  v3,
  raw and text output,
  exit status 42 propagation and append checks in the same container;
  log `keep/container-record-formats-append-return.log`.
- Real invocation:
  a headless recording of `read x; printf got:%s\\n "$x"` was given `printf x` on stdin
  and ran under `timeout 3s`.
  It exited 124 after writing only header and exit event,
  because headless mode has no input path.
  Log:
  `keep/container-headless-input-hang.log`.
- Source read:
  `NullTty::read` is `std::future::pending().await` in `src/tty.rs:110-112`,
  and `src/session.rs:164-173` is the only path from terminal input to the child.
  `--capture-input` records input only when the terminal supplies it;
  it does not make headless mode read stdin.
- Upstream tracker:
  issue #719,
  reported 2025-12-11 and open on 2026-12-22,
  reports piping stdin to `rec` failing in v3;
  the maintainer replied on 2026-03-01 that an RPC mechanism for sending input,
  markers and similar controls is planned.
  Log of issue and comment:
  `keep/issues-relevant-bodies.log`.
- Conclusion:
  headless recording works inside a CachyOS container for command-driven scenarios.
  It cannot carry the design's key presses by itself.
  A key-press scenario must run asciinema non-headless with a controlling pseudo-terminal,
  or wait for an upstream input RPC.
  The pseudo-terminal probe proves input forwarding works inside the container when a real PTY is present.

### Tests and continuous integration

- Source read:
  `.github/workflows/ci.yml:12-45` runs `cargo build --verbose`,
  `cargo test --verbose`,
  `tests/integration.sh`,
  `cargo fmt --check` and `cargo clippy` on a matrix of `ubuntu-latest` and `macos-latest` with default and MSRV Rust.
  `.github/workflows/release.yml` is the tag release path quoted in section `Version, provenance and release artifact`.
- Source read:
  unit tests are embedded in source modules;
  the checkout contains 16 `#[cfg(test)]` modules and 40 Rust files under `src/`
  totaling 8,611 lines including embedded tests.
  `tests/integration.sh:215-268` exercises record,
  return status,
  append,
  formats and idle-time-limit;
  `tests/integration.sh:271-293` exercises play and requires a controlling terminal;
  later sections cover local stream,
  session,
  cat and convert.
  Search for fuzzing,
  mutation and property-testing harnesses found none in the tag tree.
- Real invocation:
  `cargo test --locked --offline` on the tag clone with the repository's nightly Rust toolchain exited 0 and reported:
  `test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.36s`.
  It emitted one compiler warning about the unreachable `libc::_exit(1)` at `src/pty.rs:104`.
  Log:
  `keep/cargo-test-3.2.1.log`.
- Integration script:
  `tests/integration.sh` on the tag clone exited 0 and reported `Tests run: 66`,
  `Tests passed: 66`,
  `Tests failed: 0`,
  `OVERALL RESULT: SUCCESS`.
  Its play block printed `Skipping play tests: controlling terminal is not available`;
  help,
  version,
  auth,
  record,
  stream,
  session,
  cat and convert checks passed.
  `TMPDIR` was pointed at the run scratch and cargo was forced offline.
  Log:
  `keep/integration-script-3.2.1.log`.
- Not run:
  the macOS and arm64 CI cells,
  the release workflow itself,
  the Nix development shells,
  `cargo fmt --check`,
  `cargo clippy`,
  the play block that needs a controlling terminal,
  and any fuzzing or mutation campaign (none exists upstream).
- Status:
  pass on Linux x86_64 for unit tests,
  the integration script and the consumed recording probes;
  cross-platform claims are inspected from the release matrix and source,
  not executed.

### Maintenance audit

- GitHub API:
  repository `asciinema/asciinema` is not archived,
  license reported `GPL-3.0`,
  created 2011-11-21,
  pushed 2026-12-04.
  Latest release is `v3.2.1` from 2026-06-16;
  releases in 2026 before it were `v3.1.0` on 2026-01-14 and `v3.2.0` on 2026-03-01.
  Recent commits through 2026-12-04 are by `ku1ik`,
  including `Use just to run test suites` and `Migrate CLI integration tests to Bats`;
  release `v3.2.1` predates those changes.
- GitHub API:
  the last 12 months contain 16 issues touched and 23 pull requests touched.
  All 16 issues were inspected for state,
  dates,
  authors and comment counts;
  the 10 most recently updated pull requests were inspected with review and comment counts.
  Only one of those recent pull requests was merged by the maintainer
  (`#745` on 2026-06-16);
  many open ones have no maintainer review or comment,
  including `#749`,
  `#751`,
  `#753`,
  `#756` and `#760`.
- GitHub API:
  contributors are concentrated:
  `ku1ik` has 1,507 contributions,
  the next contributor 78,
  and dependabot 30.
  The project is active in source commits but has slow review and merge of outside pull requests.
- Tracker evidence:
  issue #742 led to the Ubuntu 22.04 release build used by 3.2.1.
  Issue #719 is the open stdin-to-rec regression described in section `Headless recording and key presses`.
  Issue #755 and pull request #760 concern recording to stdout with `-`,
  not the file output used by the design.
  Issue #748 is a public security disclosure request closed on 2026-06-16
  after the reporter was directed to a private report;
  the outcome is not public.
- Security API:
  the repository security-advisory endpoint returned an empty list;
  an OSV query for crates.io package `asciinema` returned `{}`.
  This is weak evidence of no known advisory,
  not proof.
- Classification:
  active single-maintainer project with recent source work,
  a 3.2.1 release from June 2026,
  unreleased fixes through December 2026,
  and slow outside-PR response;
  no hard-gate failure.
  Revisit when the input RPC or a release after 3.2.1 appears.

### Human auditability

- Source read:
  the tag has 40 Rust source files under `src/` and 8,611 lines including embedded tests.
  The largest files are `src/cli.rs` (723 lines),
  `src/asciicast.rs` (614),
  `src/cmd/session.rs` (586),
  `src/api.rs` (588),
  `src/tty/inspect.rs` (618),
  and `src/forwarder.rs` (320).
- Dependencies:
  `Cargo.toml` names 30 runtime dependencies and four build dependencies;
  `Cargo.lock` resolves 230 packages including the root,
  one of them by the same author (`avt`).
  The recording path has no event bus or plugin handshake;
  its process boundary is `/bin/sh -c <command>` in the child PTY,
  plus optional notifier subprocesses.
- Credentials,
  network and filesystem:
  the recording path reads config files and environment variables,
  writes the output file,
  spawns the shell child and optional notifier;
  network code exists for upload,
  auth,
  remote streaming,
  remote play and remote convert and is not called by `record`
  unless streaming fields are set,
  which `main.rs:43-67` leaves unset.
- Trade-off:
  the binary carries a player,
  a local HTTP server,
  WebSocket streaming and a server API client in the same executable,
  so its feature breadth is much larger than a command-only recorder.
  The consumed recording path is small enough to audit,
  and the container boundary,
  empty HOME,
  absent notifier programs,
  disabled network and reviewed output contain the rest.
  An alternative recorder with only recording features would have a smaller surface,
  but none was sought because the owner named this tool.

## Chromapm lock and install

- Source read:
  `package/chromapm/cli/README.md` in the `github:` resolver section says the resolver selects
  the release asset whose name says the platform's OS and CPU,
  prefers bare files after archive formats,
  and records the GitHub-reported `sha256` digest.
  `package/chromapm/cli/src/toolchain/update_github_assets.rs:335-364` scores Linux assets by OS,
  CPU,
  libc and format;
  `package/chromapm/cli/src/toolchain/update_github/releases.rs:246-259`
  uses the `sha256:` digest from the release API.
  `package/chromapm/cli/src/toolchain/install_archive.rs` verifies the download,
  saves a bare file under the declared bin name,
  and does not require an archive wrapper for a single binary.
- Real invocation:
  a scratch plan with
  `{"asciinema":{"request":"github:asciinema/asciinema@latest","route":"archive","bins":["asciinema"]}}`
  was locked by `chromapm 0.3.0-alpha.12 update` under scratch `HOME` and XDG directories;
  it printed `added asciinema 3.2.1`
  and wrote a lock with four platform artifacts:
  `linux-arm64`,
  `linux-x64`,
  `linux-x64-musl` and `macos-arm64`.
  Log:
  `keep/chromapm-update.log`;
  lock copy:
  `keep/chromapm-lock-asciinema-3.2.1.json`.
- Real invocation:
  a second scratch plan pinning `github:asciinema/asciinema@3.2.1`
  resolved to version 3.2.1 and the same Linux x86_64 checksum;
  log `keep/chromapm-update-exact-pin.log`.
- Real invocation:
  `chromapm install --lockfile-only --frozen-lockfile` printed
  `chromapm lock is current: 1 tool, digest verified` and exited 0;
  log `keep/chromapm-lockfile-check.log`.
  `chromapm install --frozen-lockfile` exited 0 and printed `using system packages for asciinema`;
  log `keep/chromapm-install-frozen.log`.
  On this CachyOS workstation the installed distribution package is
  `asciinema 3.2.1-1.1` at `/usr/bin/asciinema` with SHA-256
  `4e481beb3bd654f393fbf9e75e535ad6d598f90a9a926e9080496ac33eba3055`,
  not the GitHub release asset checksum.
- Lock artifacts to write:

```jsonc
// keep/chromapm-lock-asciinema-3.2.1.json (artifacts excerpt)
{
  "linux-arm64": {
    "url": "https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-aarch64-unknown-linux-gnu",
    "sha256": "b516a6d896844c0ffbc96e0a55afe4cbcc79216abde0fc64fdda4e39bee421ea"
  },
  "linux-x64": {
    "url": "https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-x86_64-unknown-linux-gnu",
    "sha256": "1b405bbda565b33c3c4718de67fedc3535580603c0694b1ff3fb04f363430a20"
  },
  "linux-x64-musl": {
    "url": "https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-x86_64-unknown-linux-musl",
    "sha256": "bec9781bc8f297a9d3d74ff60205599507f2abba1183578b8b2f22be4c999214"
  },
  "macos-arm64": {
    "url": "https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-aarch64-apple-darwin",
    "sha256": "1f0c76da7855601df93e5dccdf69b7c683b81beff1411e38b3802de1f5fc7a1c"
  }
}
```

- No `linux-arm64-musl` row is locked because the release names no such asset;
  `macos-x64` is skipped by the resolver's rule against Intel Macs
  (`AGENTS.md` rule `IMB`).
- Status:
  pass:
  the release binary can be locked through `chromapm`.
  The named condition is that this workstation's install prefers the matching distribution package,
  so using the verified release asset requires a host or path without that package match,
  or mounting the checksum-verified release binary directly into the throwaway container.

## Execution manifests and limits

### Source and API inspection

- Candidate and revision:
  `asciinema/asciinema` tag `v3.2.1`,
  commit `70c4af0505fe1dbc7a2170392559d258bd4af92c`.
- Top-level commands:
  `gh repo clone asciinema/asciinema <scratch>/asciinema-source -- --depth 1 --branch v3.2.1`,
  read-only `gh api` calls for releases,
  issues,
  pull requests,
  comments,
  reviews,
  commits,
  contributors and security advisories,
  and an OSV HTTP POST query.
- Inspected before execution:
  the tag was cloned into the run scratch folder,
  outside the repository worktree;
  `Cargo.toml`,
  `build.rs`,
  `.github/workflows/*.yml`,
  `tests/integration.sh`,
  and the record,
  tty,
  session,
  asciicast,
  config,
  notifier and utility sources were read before the container and cargo commands.
- Environment and bounds:
  Commands ran on Linux x86_64 in the run scratch folder,
  wrapped in `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` with CPU,
  memory,
  task and disk limits,
  and `RuntimeMaxSec` deadlines;
  API and clone scopes used 1 or 2 CPUs and 1 to 2 GiB memory.
- Deviation:
  this manifest was reconstructed from the run log after the first read-only API calls;
  source inspection happened before container execution and cargo test.

### Release download and checksum

- Candidate and artifact:
  `asciinema` `v3.2.1` Linux x86_64 GNU asset,
  URL in section `Version, provenance and release artifact`.
- Top-level command:
  `gh release download v3.2.1 --repo asciinema/asciinema --pattern asciinema-x86_64-unknown-linux-gnu --dir <scratch>/fixtures/asciinema-release`,
  then `sha256sum`,
  `chmod +x`,
  `--version`,
  `file`,
  `ldd`,
  `objdump -T` and `readelf --version-info`.
- Expected reads and writes:
  GitHub release asset over HTTPS into the run scratch folder;
  no repository write;
  no credential printed.
- Bounds:
  `systemd-run --scope` with 2 CPUs,
  2 GiB memory,
  1,024 tasks,
  `RuntimeMaxSec=150`.
- Result:
  exit 0;
  checksum equal to GitHub digest;
  log `keep/asciinema-x86_64-unknown-linux-gnu.sha256` and `keep/glibc-floor.log`.

### CachyOS container recording probes

- Candidate and artifact:
  release binary SHA-256 `1b405bbda565b33c3c4718de67fedc3535580603c0694b1ff3fb04f363430a20`.
- Image:
  `docker.io/cachyos/cachyos-v4:latest`,
  local image ID `1cd98ddb314135a74152ea0ca67224f55cde1cff3ee9c2d88c45d7085e361c65`,
  repo digest `docker.io/cachyos/cachyos-v4@sha256:a45d6c3d6ae6dda4cc700d5e29e9f56e9cd05159a5e7f061174b5c57fdfbe1a5`;
  log `keep/container-image.txt`.
- Top-level commands:
  `podman run --rm --network=none --cpus=2 --memory=2g --pids-limit=512 --blkio-weight=10 --security-opt label=disable --tmpfs /work:rw,mode=1777 --env HOME=/tmp/demo-home --env USER=demo --env SHELL=/bin/bash --env TERM=xterm-256color --env LANG=C.UTF-8 --volume <release-binary>:/usr/local/bin/asciinema:ro --workdir /work docker.io/cachyos/cachyos-v4:latest /bin/sh -c <probe>`,
  for headless,
  automatic-headless,
  environment-capture,
  format/append/return and input probes;
  one non-headless probe wrapped the binary in `script -qefc` inside the container.
- Expected reads,
  writes and subprocesses:
  reads the mounted release binary and container system files;
  writes casts only under tmpfs `/work`;
  starts `/bin/sh -c` child commands inside the container;
  no network,
  no host home mount,
  no credentials,
  no repository mount.
- Bounds:
  each container had 1 or 2 CPUs,
  1 or 2 GiB memory,
  256 or 512 processes,
  disk weight 10 and read-only mount,
  inside a scope with `RuntimeMaxSec` 45 or 75 seconds.
  The probes were bounded by 45 to 75 second scopes;
  no probe was intended to run unbounded.
- Success and stop:
  all listed successful probes exited 0 except the deliberate exit-status 7 and 42 probes,
  which returned 7 and 42 with `--return`;
  the headless input probe intentionally ended at its 3 second inner timeout with exit 124.
- Undeclared paths:
  the container had no `/etc/asciinema` and no `asciinema`,
  `notify-send`,
  `tmux` or `osascript` on PATH;
  log `keep/container-environment-check.log`.
  No undeclared command or network endpoint appeared.

### Cargo fetch and tests

- Candidate and revision:
  tag `v3.2.1` clone at commit `70c4af0505fe1dbc7a2170392559d258bd4af92c`.
- Top-level commands:
  `cargo fetch --locked`,
  `cargo metadata --locked --offline --format-version 1`,
  `cargo test --locked --offline`,
  and `tests/integration.sh` with `CARGO_NET_OFFLINE=true` and `TMPDIR` in scratch,
  using the repository's nightly Rust toolchain at
  `/home/user/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo`
  with `CARGO_HOME` and target directories in the run scratch folder.
- Expected reads,
  writes and subprocesses:
  crates.io downloads during `cargo fetch --locked` only;
  offline metadata and test runs after the fetch;
  test build scripts compile native code and run unit tests;
  writes only scratch cargo home and scratch target.
- Bounds:
  fetch scope 2 CPUs,
  2 GiB memory,
  1,024 tasks,
  `RuntimeMaxSec=200`;
  test and integration scopes 4 CPUs,
  4 GiB memory,
  1,024 tasks,
  `RuntimeMaxSec=600`.
- Result:
  `cargo fetch --locked` exited 0;
  `cargo test --locked --offline` exited 0 with 76 passing tests;
  metadata resolved 230 packages and their licenses;
  `tests/integration.sh` exited 0 with 66 assertions passed,
  no failures and the play block skipped for lack of a controlling terminal.
- Limit:
  the release asset itself is prebuilt and was not rebuilt from this tag here;
  the test run verifies the tag source on this host,
  not the release artifact bit for bit.

## Hard-gate outcomes

- Category fit:
  pass;
  inspectable open-source local terminal recorder.
- License:
  pass for use as a separate recorder executable;
  source is GPL-3.0-or-later and the repository is LGPL-3.0-or-later;
  no binary is committed by the design.
  A distributed image containing the binary needs GPL notice and source obligations handled there.
- Source inspectable and mapped to artifact:
  pass with the reproducibility limit named in section `Version, provenance and release artifact`.
- Native,
  Wasm and prebuilt provenance:
  pass;
  source tag,
  release workflow,
  target matrix,
  build script,
  release profile flags,
  GitHub digest and downloaded checksum are recorded;
  dynamic runtime libraries are only glibc,
  libm and libgcc_s;
  the binary requires at most `GLIBC_2.34`.
- Security boundary:
  pass for the consumed recording path with container isolation:
  no credentials in the probe,
  no network in the container,
  no host home mount,
  empty or invented HOME and user,
  no notifier programs in the container,
  and no host variable captured unless requested.
  The record path itself has no network call,
  but the executable also contains network features for other subcommands,
  so the container condition stays required.
- Privacy:
  pass with named conditions:
  header fields are `version`,
  `term` size and optional terminal identity or theme,
  `timestamp`,
  optional `idle_time_limit`,
  `command`,
  `title` and requested `env`;
  no hostname,
  user,
  home folder or PATH is added automatically;
  `timestamp` is wall-clock and always written,
  so deterministic replay must mask or rewrite it;
  `command`,
  `title` and output text are scenario-controlled and must be reviewed and invented;
  `--capture-env ""` or invented variables avoids host environment capture.
- Headless recording:
  pass for command-driven recordings inside the CachyOS container;
  fails for key-press input in `--headless` because `NullTty` never supplies input;
  named condition:
  use non-headless asciinema with a real controlling pseudo-terminal for key presses,
  or wait for the planned input RPC.
- `chromapm` lock:
  pass;
  the GitHub release asset is selectable and lockable with checksums,
  and the lock is fresh and digest-verified;
  named condition:
  on this workstation `chromapm install` uses the distribution package,
  so the release binary must be used where its checksum matters.
- Tests and CI:
  pass for Linux x86_64 unit tests,
  integration script and recording probes;
  full macOS,
  arm64 and Nix matrix cells were not run;
  the integration script passed 66 of 66 checks with its play block skipped for lack of a controlling terminal.

No hard gate failed.

## Scored concerns and evidence limits

No weighted scoring or sensitivity analysis applies:
this is a scoped vet of the owner's chosen recorder.

Concerns a future comparison or review should weigh:

- `--headless` cannot feed key presses,
  and upstream issue #719 shows stdin piping to `rec` regressed in v3;
  the maintainer's planned RPC is not in 3.2.1.
- The cast header always contains a wall-clock timestamp,
  which deterministic replay must mask or rewrite.
- Default environment capture is `SHELL`,
  so an explicit empty or controlled `--capture-env` is required.
- The help text for `--capture-env` mentions `--rec-env`,
  which the parser refuses.
- The release binary on this workstation is shadowed by the matching distribution package in `chromapm install`,
  and the checksums differ.
- The project is a single-maintainer project with slow review of outside PRs;
  fixes after 3.2.1 are unreleased.
- The binary carries upload,
  local server,
  WebSocket streaming and player code not needed for recording.
- GPL-3.0-or-later binaries need license and source handling if redistributed in a container image.

Evidence limits:

- no broad discovery,
  query saturation or comparison ranking,
  by brief;
- no independent second-vendor review;
- no macOS or arm64 execution;
- no release rebuild bit-for-bit;
- full transitive license texts not collected for distribution;
- the private security report behind issue #748 is not public;
- `tests/integration.sh` passed 66 of 66 checks with its play block skipped;
- no `node-pty` run was part of this vet;
  only the container's `script` pseudo-terminal showed non-headless input works.

### Failed and superseded probe logs

- `keep/container-header-env-variants.log`:
  first environment-capture probe,
  refused with exit 2 for using the undocumented `--rec-env` name.
- `keep/container-tty-recording.log`:
  first non-headless probe,
  run through `podman run -i -t` from a non-TTY pipe;
  Podman warned that the input device is not a TTY,
  the process hung in terminal inspection and was ended at the scope deadline.
  The later `script` probe in `keep/container-tty-script-recording.log` succeeded.
- `keep/pr-details-summary.log`:
  first pull-request summary command,
  failed because a `jq` lookup treated an array as an object;
  the corrected summary is `keep/pr-details-summary-fixed.log`.
- `keep/container-headless-input-hang.log`:
  deliberate probe of headless input,
  exited 124 at its inner timeout as described in section `Headless recording and key presses`.

## Integration script result

- Real invocation:
  `tests/integration.sh` on the tag clone under the scope in section `Execution manifests and limits`
  exited 0 and printed `Tests run: 66`,
  `Tests passed: 66`,
  `Tests failed: 0`,
  `OVERALL RESULT: SUCCESS`.
  It printed `Skipping play tests: controlling terminal is not available` for its play block;
  the help,
  version,
  auth,
  record,
  stream,
  session,
  cat and convert checks passed.
  Log:
  `keep/integration-script-3.2.1.log`.

## Result and conditions

**Usable with named conditions.**

Lock version `3.2.1` and these release artifacts through `chromapm`:

- plan row:
  `{"asciinema":{"request":"github:asciinema/asciinema@3.2.1","route":"archive","bins":["asciinema"]}}`,
  or `@latest` with the lock holding `3.2.1`;
- Linux x86_64 GNU asset:
  `https://github.com/asciinema/asciinema/releases/download/v3.2.1/asciinema-x86_64-unknown-linux-gnu`,
  SHA-256 `1b405bbda565b33c3c4718de67fedc3535580603c0694b1ff3fb04f363430a20`;
- other locked platform assets and checksums are in section `Chromapm lock and install`.

Named conditions:

- Run the release binary inside the throwaway container with no network,
  no host home mount,
  invented `HOME`,
  `USER` and `SHELL`,
  and a read-only binary mount.
  The CachyOS base image tested here has no `/etc/asciinema` and no notifier programs.
- For command-driven recordings use `--headless` with `--command`,
  explicit `--window-size`,
  and `--capture-env ""` or only invented variable names.
  This works inside `docker.io/cachyos/cachyos-v4:latest`.
- For key-press recordings do not use `--headless`.
  Give asciinema a controlling pseudo-terminal (the design's `node-pty` must allocate one),
  or wait for the upstream input RPC.
  The `script` probe shows non-headless input works in the container and adds `term.type` from `TERM`.
- Treat `timestamp` as machine clock data:
  mask or rewrite it in replay comparison and review before committing.
  Keep `command`,
  `title`,
  captured `env` and the recorded output invented and free of host paths.
- On this CachyOS workstation `chromapm install` will use the distribution package `asciinema 3.2.1-1.1`,
  not the GitHub release binary.
  Where the lock's release checksum matters,
  use the verified release asset directly in the container or a host without that package match.
- Do not commit the GPL binary to this repository;
  if an image containing it is later distributed,
  carry its license and source obligations there.
- Revisit when a release after 3.2.1 appears or when the planned input RPC lands.

This is a vetting result,
not a product change:
no dependency,
lockfile,
package,
or design document was edited,
and the report is unapproved and non-final.
