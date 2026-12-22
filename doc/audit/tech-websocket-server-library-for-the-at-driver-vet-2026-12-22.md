# WebSocket server library for the AT Driver endpoint: technology vet (2026-12-22)

Not final and not approved (rule `SGO`).
This report vets the WebSocket server library for the W3C AT Driver endpoint in `package/nested-wayland-session/cli`.
It recommends `tungstenite` `0.30.0` with named conditions,
ranks `ws-net` `0.10.1` second,
and records the hand-written implementation on `feat/nested-wayland-session-cli-orca-at-driver`
as the replacement baseline.
A Pi writer on the writer pool wrote and checked this report;
no independent reviewer has read it and the owner has not approved it.
Only the project declares work complete.
This vet adopts nothing and changes no code.

## Status and lifecycle phase

- Status:
  complete technology vet with two validated finalists and a stable recommendation;
  no applicable hard gate failed for the recommended candidate.
- Lifecycle phase:
  validated and scored;
  recommendation is separate from adoption.
- What was done:
  read the governing skill,
  the accepted AT Driver decision,
  the planning note,
  the package manifest and dependency catalog policy,
  and the hand-written implementation at commit `679e435a5eb3a889246c926c1201c23e2daefd5b`;
  froze context,
  hard constraints,
  criteria and weights;
  computed the compatibility fingerprint;
  checked prior reports and repository records;
  ran the frozen discovery queries,
  cloned both finalists at their release tags,
  read their source,
  dependency manifests,
  tests,
  CI workflows,
  release metadata and maintenance records;
  ran upstream tests in an offline bounded container;
  built and ran consumer-boundary probes against both finalists;
  and recorded every screened candidate and its exit reason.
- What is open:
  no independent second-vendor review was run;
  the recommended library was not integrated into the compositor because this
  action authorizes only the vetting record;
  the upstream Autobahn suite,
  cargo-fuzz targets,
  all-features TLS paths,
  and non-Linux platforms were inspected but not executed locally;
  `cargo fmt` was unavailable in the container,
  and clippy on the current nightly fails on newer lints rather than on consumed behavior;
  the repository catalog sync and trust check wait for an adoption request;
  the report is not final or approved.

## Report metadata

- Subject:
  WebSocket server library for the AT Driver endpoint in `package/nested-wayland-session/cli`.
- Decision scope:
  vet a synchronous,
  runtime-free WebSocket server library on `127.0.0.1` inside the calloop-based Rust compositor:
  handshake with control over the request path and `Origin` header,
  message size bounds,
  ping and close,
  compared with the hand-written implementation on `feat/nested-wayland-session-cli-orca-at-driver`.
- Started:
  2026-12-22T06:25:00-05:00.
  Last updated:
  2026-12-22T06:56:00-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  `.claude/skills/choosing-technology/SKILL.md` is byte-identical (`diff` printed nothing).
- Compatibility fingerprint:
  `b327f3a5c49cd067fa7896d2685b1fb1067e061f7e324a4d57045a36c355e8ff`.
  It is the SHA-256 of the RFC 8785 canonical JSON printed in section `Fingerprint input`.
  All strings are ASCII,
  set-valued arrays are in raw UTF-16 code-unit order,
  and deployment keys are sorted.
- Active audit owner:
  this Pi run,
  in worktree `.claude/worktrees/nested-wayland-vet-websocket-library`
  on branch `docs/decision-websocket-library-for-at-driver`.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carries the subject slug `tech-websocket-server-library-for-the-at-driver`.
  Repository mentions of WebSocket and AT Driver are the accepted decision,
  the planning note,
  the handover,
  and unrelated records listed in the discovery section;
  none is a prior verdict on this library choice.
- Report write:
  lock path:
  `/home/user/temp/agent/technology-vet-locks/a87f04722db707f65eb5963eb168633ccac237f6e5b07aaa67c6ae9e8708c59d.lock`
  was created with create-new semantics and held one `owner.json` record;
  the final path was created with create-new semantics and the lock was released
  after the write.

## Fingerprint input

```jsonc
// doc/audit/tech-websocket-server-library-for-the-at-driver-vet-2026-12-22.md
{
  "baseCategories": ["inspectable open-source local technology"],
  "decisionScope": "Vet a synchronous, runtime-free WebSocket server library for the W3C AT Driver endpoint on 127.0.0.1 in package/nested-wayland-session/cli: handshake with control over request path and Origin, message size bounds, ping and close, compared with the hand-written implementation on feat/nested-wayland-session-cli-orca-at-driver.",
  "deployment": {
    "architecture": "x86_64",
    "container": "localhost/monochromatic/nested-wayland-session:latest image id eca42f32c1f5751dcd7dcf4eb56be610fefc15e6eb2b42b92a99ae20f0869d0b",
    "os": "Linux",
    "toolchain": "nightly-2026-12-22, rustc 1.103.0-nightly (bd0fb336e 2026-12-21), cargo 1.103.0-nightly (27b02cce6 2026-12-18)"
  },
  "hardConstraints": [
    "H1 synchronous server API works over std TcpStream on 127.0.0.1 with no async runtime",
    "H2 handshake lets the caller inspect and refuse the request path and Origin before 101, with a refusal status",
    "H3 configurable frame and message size bounds reject oversized input from frame headers before unbounded allocation",
    "H4 ping/pong and close handshake with close code and reason are supported",
    "H5 source inspectable and mapped to published crate checksum, license compatible with LGPL-3.0-or-later",
    "H6 release maintained within the last 12 months and no deprecated or abandoned crate"
  ],
  "incumbent": "hand-written src/at_driver/websocket_*.rs on feat/nested-wayland-session-cli-orca-at-driver at 679e435a5eb3a889246c926c1201c23e2daefd5b",
  "overlays": ["incumbent dependency replacement"],
  "schemaVersion": 1,
  "subject": "WebSocket server library for the AT Driver endpoint in nested-wayland-session cli",
  "trustBoundary": "Local loopback AT Driver endpoint on 127.0.0.1 inside package/nested-wayland-session/cli; per-session secret path, browser Origins refused; no credentials, no host speech server access, and no outbound network in the consumed path"
}
```

## Context and hard constraints

The accepted decision
[`doc/decision/nested-wayland-session-orca-support.md`](../decision/nested-wayland-session-orca-support.md)
requires the AT Driver endpoint to be off unless a port is named,
to listen on `127.0.0.1`,
to require a secret in the URL,
and to refuse browser origins.
The planning note
[`doc/planning/nested-wayland-session-orca-support.md`](../planning/nested-wayland-session-orca-support.md)
records the same endpoint and places AT Driver last in the build order.
The task prompt fixes the integration context:
a synchronous,
calloop-based Rust compositor with no async runtime,
handshake control over the request path and the `Origin` header,
message size bounds,
ping and close.

Repository facts measured for the deployment:

- `package/nested-wayland-session/cli/Cargo.toml:1-25` names `monochromatic-nested-wayland-session` `0.7.1`,
  Rust edition 2024,
  license `LGPL-3.0-or-later`.
- The package event loop is Smithay `0.7.0` with calloop;
  `package/nested-wayland-session/cli/Cargo.toml:72-86` explains that zbus calls run on
  `zbus::block_on` and the Smithay loop stays synchronous with no second runtime.
- `rust-catalog.toml:11-17` sets `minimumReleaseAge = 1440`,
  `minimumReleaseAgeStrict = true`,
  and `trustPolicy = "no-downgrade"`;
  adoption must pass that catalog workflow separately.
- The hand-written endpoint on `feat/nested-wayland-session-cli-orca-at-driver`
  at commit `679e435a5eb3a889246c926c1201c23e2daefd5b`
  is a synchronous std-thread implementation with a calloop channel:
  `src/at_driver/loopback_listener_and_connections.rs`,
  `src/at_driver/websocket_http_handshake.rs`,
  `src/at_driver/websocket_frames.rs`,
  and `src/at_driver/websocket_connection_io.rs`.

Hard constraints applied:

- H1:
  a synchronous server API runs over `std::net::TcpStream` on `127.0.0.1` with no async runtime.
- H2:
  the handshake lets the caller inspect and refuse the request path and `Origin` header
  before the `101` response,
  with an HTTP refusal status.
- H3:
  configurable frame and message size bounds reject oversized input from frame headers
  before unbounded allocation.
- H4:
  ping/pong and a close handshake with close code and reason are supported.
- H5:
  source is inspectable,
  maps to the published crate checksum,
  and its license is compatible with `LGPL-3.0-or-later`.
- H6:
  the release is maintained within the last 12 months and is neither deprecated nor abandoned.

Base category:
inspectable open-source local technology.

Overlays:

- Incumbent dependency replacement:
  active,
  because the hand-written WebSocket implementation on the feature branch is the
  parallel implementation this choice would replace if adopted.
- High-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  not applicable;
  the endpoint is local loopback code in the compositor,
  uses a per-session URL secret but no credentials,
  and handles no external account or privileged execution.
- Native,
  Wasm,
  prebuilt binary,
  or generated-code boundary:
  not applicable to the finalists;
  both are crates.io Rust sources with no native or prebuilt artifact.
  The screened `shiguredo_websocket` does pull `aws-lc-rs` and native `aws-lc-sys`,
  but it exits on H3 before the overlay can apply to a finalist.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  or geography:
  not applicable;
  no user data or outbound network is in the consumed path.
- Multi-platform or browser-baseline claim:
  not applicable;
  the deployment is Linux x86_64 and browser Origins are refused.
- Managed service and SaaS gates:
  not applicable;
  no hosted component is proposed.

## Frozen scoring criteria and weights

Criteria were frozen from the context and overlays before finalist ratings.
Weight 5 is highest priority and weight 1 lowest.
No preference was unresolved when the criteria and weights were frozen.
All criteria apply to both finalists;
overlapping evidence is counted once under its primary criterion.

- C1 Requirement fit and handshake control,
  weight 5:
  synchronous runtime-free loopback server,
  path and `Origin` refusal before `101`,
  configurable bounds enforced from headers,
  ping and close behavior,
  verified at the consumer boundary.
- C2 Provenance,
  license and dependency supply chain,
  weight 4:
  checksum-to-source mapping,
  license compatibility,
  normal dependency tree,
  same-author and native and unsafe surface.
- C3 Maintenance,
  maturity and ecosystem,
  weight 4:
  release and commit recency,
  issue and pull request history,
  maintainer concentration,
  adoption and API stability.
- C4 Source quality and test evidence,
  weight 4:
  source size and unsafe count,
  unit,
  integration,
  property and conformance tests,
  fuzzing and lint policy.
- C5 Integration fit and runtime cost in the calloop compositor,
  weight 4:
  direct blocking handshake and message API,
  handshake control ergonomics,
  thread and outbound queue adaptation and extra glue.

## Discovery and candidate ledger

The task prompt named `tungstenite` as the first candidate and directed this
session to consider the skill's other required sources.
That direction is treated as the discovery delegation.
Discovery checked these source classes:

- Category registry:
  crates.io search API with the literal queries below,
  plus crates.io metadata,
  versions,
  owners and dependency endpoints.
- Repository host:
  GitHub repository search and GitHub API for tags,
  releases,
  commits,
  contributors,
  issues and pull requests.
- Broader web search:
  one literal query,
  recorded below,
  through the configured web search provider.
- Repository records:
  `rg` over this worktree for `websocket`,
  `WebSocket`,
  `tungstenite` and `AT Driver`,
  and `git show` reads of the hand-written implementation.
- Incumbent and hand-rolled alternative:
  the hand-written implementation at `679e435a5eb3a889246c926c1201c23e2daefd5b`.

Literal query schedule and results:

- crates.io search API,
  `q=websocket`,
  `per_page=100`,
  total 7882,
  first page screened;
  new relevant candidates included `tungstenite`,
  `fastwebsockets`,
  `websocket`,
  `ws`,
  `soketto`,
  `tokio-tungstenite`,
  `yawc`,
  `ws-net`,
  `shiguredo_websocket`,
  `embedded-websocket`,
  `sockudo-ws`,
  `simple-websockets`,
  `ezsockets`,
  `hyper-tungstenite`,
  `turnloop-websocket`,
  and `websocket-sans-io`.
- crates.io search API,
  `q=websocket server`,
  `per_page=100`,
  total 5260,
  first page screened;
  no additional finalist.
- crates.io search API,
  `q=websocket protocol`,
  `per_page=100`,
  total 3851,
  first page screened;
  no additional finalist.
- crates.io search API,
  `q=rfc6455`,
  `per_page=100`,
  total 66,
  all 66 returned and screened;
  confirmed the Rust library set including `tungstenite`,
  `fastwebsockets`,
  `rust-websocket`,
  and smaller implementations.
- crates.io search API,
  `q=websocket blocking`,
  `per_page=100`,
  total 2410,
  first page screened;
  no finalist beyond `tungstenite` and `ws-net`.
- crates.io search API,
  `q=websocket sync`,
  `per_page=100`,
  total 2039,
  first page screened;
  no finalist beyond `tungstenite` and `ws-net`.
- GitHub search API,
  `q=websocket server language:Rust`,
  `per_page=100`,
  total 895,
  first page screened;
  results were mostly applications,
  examples,
  frameworks and tunnels,
  with no new library survivor.
- GitHub search API,
  `q=rfc6455 language:Rust`,
  `per_page=100`,
  total 15,
  all 15 screened;
  relevant library results were `fastwebsockets`,
  `rust-websocket`,
  `websocket-sans-io`,
  and small projects screened out below.
- GitHub search API,
  `q=websocket synchronous language:Rust`,
  `per_page=100`,
  total 1,
  all screened;
  only `ws_client` client crate,
  not a server library.
- GitHub search API,
  `q=tinyweb language:Rust` and `q=simoom language:Rust`,
  `per_page=10`,
  inspected the matching repositories from the web expansion round.
- Web search,
  literal query `Rust synchronous WebSocket server library no async runtime tungstenite alternative RFC6455 blocking`,
  one expansion round;
  new candidates found and recorded were `tinyweb` `0.11.2` and `simoom` `0.2.0`,
  plus repeats of `tungstenite`,
  `tokio-tungstenite`,
  `fastwebsockets`,
  `tokio-websockets`,
  `ws-rs` and `websocket`.
  Later taxonomy terms were recorded without appending more queries.

Discovery result within these scoped sources:
screening saturation with two validated finalists,
`tungstenite` `0.30.0` and `ws-net` `0.10.1`.
No full web-wide saturation is claimed for the 895-result broad GitHub query beyond
the inspection of its first page and the focused `rfc6455` and crates.io queries;
remaining results were applications and examples rather than WebSocket server libraries.

Repository records checked:
`rg -n -i 'websocket|tungstenite|at driver' doc package/nested-wayland-session/cli` found the accepted decision,
the planning note,
the handover,
and unrelated records such as `doc/decision/codex-shell-worker-limits.md` and
`doc/troubleshooting/agent-browser-print-lifecycle.md`;
no prior vet report or incumbent library choice exists.

### `tungstenite` `0.30.0`

- Discovery source:
  task prompt first candidate,
  crates.io `websocket` and `rfc6455` searches,
  GitHub `rfc6455 language:Rust`,
  and repository general knowledge.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement.
- Screening:
  pass;
  MIT OR Apache-2.0,
  published crate checksum maps to inspected tag `v0.30.0`,
  synchronous stream API with no async runtime dependency,
  callback handshake,
  configurable size limits,
  ping and close,
  active 2026 release and commits.
- Result:
  finalist,
  validated,
  scored,
  recommended with conditions.

### `ws-net` `0.10.1`

- Discovery source:
  crates.io `websocket` search and GitHub `websocket server language:Rust`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement.
- Screening:
  pass;
  Apache-2.0 OR MIT,
  published crate checksum maps to inspected tag `v0.10.1`,
  Sans-IO plus blocking adapter with no async runtime,
  policy-controlled handshake with target and `Origin`,
  size budgets,
  ping and close,
  active December 2026 release.
- Result:
  finalist,
  validated,
  scored.

### `shiguredo_websocket` `2026.3.0` and `2026.4.0-canary.0`

- Discovery source:
  crates.io `websocket` search and GitHub `websocket server language:Rust`.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail H3;
  source `src/websocket_connection_shared.rs:440-443` handles a complete message without checking `max_message_size`,
  while only the fragmented path checks it at lines `446-449` and `476-478`;
  a single frame larger than `max_message_size` but within `max_frame_size` is accepted.
  Upstream fix PR 47,
  `0061 未分割メッセージにも max_message_size を適用する`,
  merged at `d8b26a037e13fb3991ea66215563237dbc60d2dc` on 2026-11-30,
  after the `2026.3.0` release on 2026-05-28 and the `2026.4.0-canary.0` release on 2026-11-25.
  Both published versions have the defect.
  It also pulls `aws-lc-rs` and native `aws-lc-sys` and `shiguredo_http11` and `noflate`.
- Result:
  not a finalist;
  re-vet a release containing PR 47.

### `tokio-tungstenite` `0.30.0`

- Discovery source:
  crates.io search and general knowledge.
- Screening:
  fail H1;
  it is the Tokio binding for `tungstenite`;
  crates.io dependency metadata lists normal `tokio ^1.0.0` with `io-util`
  and `futures-util`,
  and its API is async.
- Result:
  not a finalist.

### `async-tungstenite` `0.35.0`

- Discovery source:
  crates.io search and general knowledge.
- Screening:
  fail H1;
  async binding over `futures-core`,
  `futures-io`,
  `futures-task`,
  and `pin-project-lite`;
  no synchronous server API.
- Result:
  not a finalist.

### `fastwebsockets` `0.8.1` and `0.10.0`

- Discovery source:
  crates.io `websocket` and `rfc6455` searches,
  and GitHub `rfc6455`.
- Screening:
  fail H1;
  normal dependency on `tokio` with `io-util` and async stream API;
  the publisher history has `0.8.1` as newest by date and `0.10.0` as semver maximum.
- Result:
  not a finalist.

### `soketto` `0.8.1`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H1 and H6;
  async futures codec (`futures` normal dependency with `bilock` and `std`),
  and its last release is 2024-12-02,
  more than a year before the vet date.
- Result:
  not a finalist.

### `sockudo-ws` `3.2.0`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H1;
  default features include `tokio-runtime`,
  and its public API is stream and sink based with Tokio and Compio runtimes;
  its optional `futures-core` and `futures-sink` codec does not provide a synchronous blocking server API.
- Result:
  not a finalist.

### `yawc` `0.5.0`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H1;
  normal dependencies include `futures`,
  `hyper` with `client,http1`,
  `hyper-util` with `tokio`,
  and `tokio`;
  its API is async and MPL-2.0 adds license review for no benefit.
- Result:
  not a finalist.

### `ezsockets` `0.7.2`

- Discovery source:
  crates.io `websocket server` search.
- Screening:
  fail H1;
  normal dependencies include `tokio` and `futures` and `tungstenite`;
  it is an async server and client framework.
- Result:
  not a finalist.

### `simple-websockets` `0.1.6`

- Discovery source:
  crates.io `websocket server` search.
- Screening:
  fail H1 and H6;
  normal dependencies include `tokio` with `full` and `tokio-tungstenite`,
  and the last release is 2023-06-14.
- Result:
  not a finalist.

### `embedded-websocket` `0.9.5`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H1;
  its `futures` normal dependency and no_std async interface do not provide a
  synchronous std blocking server API for a loopback `TcpStream`.
- Result:
  not a finalist.

### `hyper-tungstenite` `0.30.0`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H1;
  web socket integration for hyper with normal `tokio` and `tokio-tungstenite`,
  and it is async.
- Result:
  not a finalist.

### `turnloop-websocket` `0.1.0-beta.2`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail category fit and H1 risk;
  it is a Sans-I/O wrapper over `tungstenite 0.30` handshake helpers and
  `turnloop-http` and `turnloop-io` pre-release crates,
  not a standalone competing server implementation.
- Result:
  not a finalist.

### `websocket` (`rust-websocket`) `0.27.1`

- Discovery source:
  crates.io `websocket` and `rfc6455` searches.
- Screening:
  fail H6;
  crates.io description marks it deprecated,
  last release is 2024-03-31,
  and its README says maintainership is sluggish,
  recommends `tungstenite`,
  and names obsolete Hyper 0.10 and Tokio 0.1 dependencies.
- Result:
  not a finalist.

### `ws` `0.9.2` and forks `parity-ws`, `qws`, `solana-ws`

- Discovery source:
  crates.io `websocket` search.
- Screening:
  fail H6;
  `ws 0.9.2` last released 2022-02-15 and repository last pushed 2023-08-18,
  with old `mio 0.6`;
  the forks `parity-ws` 0.11.1 (2021),
  `qws` 0.7.9 (2021),
  and `solana-ws` 0.2.0 (2018) are stale.
- Result:
  not finalists.

### `websocket-sans-io` `0.1.0`

- Discovery source:
  crates.io `websocket protocol` search.
- Screening:
  fail H6 and category fit;
  last release 2023-11-15,
  low-level frame codec without handshake or server policy.
- Result:
  not a finalist.

### `tinyweb` `0.11.2`

- Discovery source:
  web expansion query.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail product category fit;
  it is a synchronous HTTP/1.1 server library whose WebSocket support is an optional
  feature of its own `serve(listener, Config, handler)` thread-pool server
  (`src/server.rs:275-327`),
  where the handler returns `WsResponse` (`src/ws.rs:81-120`).
  It does provide `Request::path` and `Request::headers` (`src/request.rs:17-45`),
  `max_ws_message_size` (`src/server.rs:77,124`),
  ping and close handling (`src/ws.rs:374-461`),
  and `recv_timeout` for polling.
  It is excluded here because it is a complete HTTP server framework with its own accept loop and thread pool,
  not a WebSocket server layer for the compositor's existing listener and calloop channel;
  its very small adoption (crate created 2026-05-28,
  1 GitHub star,
  first published version 0.11.x in 2026) is an additional risk recorded without deciding the category gate.
- Result:
  not a finalist due to product category mismatch.

### `simoom` `0.2.0`

- Discovery source:
  web expansion query.
- Base category:
  inspectable open-source local technology.
- Screening:
  fail product category fit;
  it is an HTTP/1.1,
  HTTP/2 and HTTP/3 server framework with default features including `http1`,
  `http2`,
  `websocket`,
  `io-uring`,
  `watchdog`,
  `guard`,
  and `idle-trim` (`Cargo.toml:43-110`).
  It does provide `Request::path_str` and `Request::header` (`src/request.rs:241,266`),
  `Reply::websocket` (`src/reply.rs:343`),
  `max_ws_message` (`src/limits.rs:108,189`),
  and ping and close in its WebSocket layer (`src/ws.rs:116-130`),
  and source inspection shows a synchronous no-tokio core with a `WsHandle` for cross-thread sends.
  It is excluded here because it is a full HTTP/TLS/QUIC server stack with its own server and loop model,
  not a WebSocket server layer for the compositor endpoint;
  its 2026-11-12 creation date and low adoption are recorded.
- Result:
  not a finalist due to product category mismatch.

### Hand-written implementation on `feat/nested-wayland-session-cli-orca-at-driver`

- Discovery source:
  task prompt and repository branch records;
  inspected with `git show` at commit `679e435a5eb3a889246c926c1201c23e2daefd5b`.
- Base category:
  custom repository implementation,
  not a third-party technology.
- Screening:
  not eligible under the skill's existing-tools-before-custom rule while
  `tungstenite` and `ws-net` pass every hard constraint;
  it is also unmerged work in progress with protocol and test gaps in section
  `Hand-written implementation baseline and replacement parity`.
- Result:
  replacement baseline,
  not recommended as the selected dependency.

## Hand-written implementation baseline and replacement parity

The branch implementation is synchronous,
uses no new dependency,
and already owns the intended endpoint behavior.
Files and consumed responsibilities at commit `679e435a5eb3a889246c926c1201c23e2daefd5b`:

- `src/at_driver/at_driver.rs`:
  binds `127.0.0.1:port`,
  generates the secret,
  registers the calloop channel and speech timer,
  and exposes `AtDriver` state.
- `src/at_driver/loopback_listener_and_connections.rs` (441 lines):
  listener and per-connection threads,
  `Outbound` and `AtDriverEvent`,
  handshake validation and refusal,
  and the secret and origin policy.
- `src/at_driver/websocket_http_handshake.rs` (283 lines):
  bounded HTTP head read,
  header map,
  RFC 6455 accept derivation,
  and refusal and upgrade writes.
- `src/at_driver/websocket_frames.rs` (312 lines):
  frame header and payload reading,
  masking check,
  frame size bound,
  server frame writes,
  close payload helpers.
- `src/at_driver/websocket_connection_io.rs` (239 lines):
  reader loop,
  fragment reassembly,
  ping and pong,
  close handling,
  and writer loop.
- `src/at_driver/random_secret_and_identifiers.rs`:
  random session secret,
  constant-time comparison,
  and hand-written SHA-1 and base64 helpers used by the handshake.

Findings on that baseline:

- Handshake path and `Origin` control are present:
  `loopback_listener_and_connections.rs:295-331` refuses any request with an `origin` header with 403,
  requires exact `/<secret>/session` with 404,
  and checks method,
  upgrade,
  connection,
  version 13,
  and nonempty key.
- H3 gap:
  `websocket_frames.rs:138-157` checks the declared payload length against `MAXIMUM_MESSAGE_BYTES` before allocating,
  and `websocket_connection_io.rs:118-127` checks the fragment sum,
  so the bound is present,
  but the length parser accepts nonminimal length encodings at lines `140-153`
  and does not reject a length above `u16::MAX` encoded in the shorter form.
- H2 gap:
  `loopback_listener_and_connections.rs:324-329` checks only that `Sec-WebSocket-Key` is nonempty;
  it does not validate the base64 16-byte key required by RFC 6455 section 4.2.1,
  unlike `tungstenite` `src/handshake/server.rs:89-99`.
- H4 gap:
  `websocket_connection_io.rs:93-100` extracts any close payload code without validating payload length,
  close code allow-list,
  or UTF-8 reason,
  and `writer_loop` at lines `228-238` writes a close then shuts down without driving a full closing handshake.
- Test coverage:
  the only WebSocket unit tests are `websocket_http_handshake_tests.rs` (13 lines,
  one accept-vector test) and `websocket_frames_tests.rs` (17 lines,
  one close payload test);
  no tests cover handshake refusal,
  path or origin rejection,
  masking or reserved-bit errors,
  fragment limits,
  ping/pong,
  close codes,
  or UTF-8.
- Maintenance:
  custom SHA-1 and base64 and raw frame parsing are repository-owned security
  boundary code with no fuzz or conformance suite;
  the two external finalists already provide these primitives.

Replacement parity inventory if the owner later adopts a library:

- Keep `at_driver.rs` calloop channel and timer wiring.
- Keep the `127.0.0.1` bind and per-session secret generation,
  but move secret path and `Origin` refusal into the library handshake callback
  or policy.
- Keep `Outbound` and `AtDriverEvent` channel types;
  replace `reader_loop` and `writer_loop` with library read and write calls.
- Note the ownership change:
  `tungstenite::WebSocket<TcpStream>` and `ws_net::blocking::WebSocket` own one
  connection state and cannot keep the hand-written two-thread reader and writer split verbatim;
  use one connection thread that polls the outbound channel with a read timeout or nonblocking reads,
  or enqueue writes on that same owner,
  then sends `AtDriverEvent` to the calloop channel as today.
- Retire the hand-written WebSocket modules and their duplicate SHA-1 and base64
  helpers only after the library path covers the existing tests and boundary probe;
  keeping the old implementation beside the library would leave two protocol parsers.

## Evidence records for `tungstenite` `0.30.0`

All metadata accessed 2026-12-22 unless stated.

### Version, provenance and license

- crates.io API `crates/tungstenite/0.30.0`:
  checksum `e48ac77174b19c110a50ab2128b24215ac9cb40e0e12e093fb602d175c569d22`,
  published 2026-07-11T12:50:30Z by `daniel-abramov`,
  license `MIT OR Apache-2.0`,
  rust-version `1.85`.
- GitHub tag `v0.30.0` resolves to commit `7f4aeaf0944992c5664c8fb8e0d54577c7e18020`.
- Downloaded `tungstenite-0.30.0.crate` to
  `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/keep/tungstenite-0.30.0.crate`,
  `sha256sum` equals the crates.io checksum,
  and `diff -qr` between the archive `src` and the tag clone `src` printed nothing.
- License files `LICENSE-MIT` and `LICENSE-APACHE` are present.
- Normal dependency tree from `cargo tree --edges normal --target x86_64-unknown-linux-gnu` in the tag clone:
  `bytes`,
  `data-encoding`,
  `http`,
  `httparse`,
  `log`,
  `rand`,
  `sha1`,
  `thiserror`,
  and their transitive crates,
  27 package entries including root;
  no async runtime and no native or prebuilt dependency.
  Default features are `handshake`;
  TLS features are optional and unused.

### Production source

- Stream server API:
  `src/server.rs:23-67` provides `accept_with_config`,
  `accept`,
  `accept_hdr`,
  and `accept_hdr_with_config` over any `Read + Write` stream.
- Handshake validation:
  `src/handshake/server.rs:37-99` requires method GET,
  HTTP 1.1,
  `Connection: Upgrade`,
  `Upgrade: websocket`,
  version 13,
  and validates the 24-character base64 key to 16 decoded bytes.
- Handshake callback:
  `src/handshake/server.rs:173-195` defines `Callback::on_request` receiving `&http::Request<()>` and `Response`,
  and lines `251-307` invoke it after parsing and before writing the 101 or refusal;
  returning `Err(ErrorResponse)` writes the refusal and returns an HTTP handshake error.
  `Request::uri()` exposes the path and `headers()` exposes `Origin`.
- Bounds:
  `src/protocol/mod.rs:46-105` defines configurable `max_message_size`
  (default 64 MiB),
  `max_frame_size` (default 16 MiB),
  `read_buffer_size` and `write_buffer_size`;
  `src/protocol/frame/mod.rs:161-195` checks `len > max_size` before `in_buffer.reserve(len)`;
  `src/protocol/message.rs:114-135` checks fragment accumulation against the message limit;
  `src/protocol/mod.rs:610-714` enforces frame and message bounds and UTF-8 conversion during read.
- Ping and close:
  `src/protocol/mod.rs:248-339` documents automatic queued pong responses and server close handshake;
  lines `668-676` queue automatic pong on ping;
  lines `718-752` reply to peer close and validate allowed close codes;
  `close(Some(CloseFrame))` queues a close frame with code and reason.
- Error on oversize:
  `src/protocol/frame/mod.rs:181-186` returns `Error::Capacity(CapacityError::MessageTooLong {..})`;
  the caller must send its own close 1009 after this error if a close frame is wanted.
- Source size:
  5,519 Rust source lines under `src`;
  65 test functions across `src` and `tests`;
  5 `unsafe` occurrences in `src` at `src/protocol/frame/utf8.rs:20,28`,
  `src/protocol/frame/mask.rs:26`,
  and `src/utf8.rs:59,99`.

### Tests, CI, fuzzing and maintenance

- Upstream `.github/workflows/ci.yml` runs format,
  clippy,
  cargo hack feature powerset check,
  `cargo test --release`,
  MSRV 1.85 check,
  and Autobahn client and server tests.
- Upstream `autobahn/expected-results.json` records 296 OK,
  2 NON-STRICT,
  3 INFORMATIONAL,
  and 216 UNIMPLEMENTED cases;
  the unimplemented cases are permessage-deflate,
  which the README says is unsupported;
  close behavior is OK for all 514 non-informational cases.
- Fuzz targets exist at `fuzz/fuzz_targets/parse_frame_header.rs`,
  `read_message_client.rs`,
  and `read_message_server.rs` with a large seed corpus;
  the inspected CI workflow does not run fuzzing.
- Maintenance:
  repository created 2017-03-17,
  2,415 GitHub stars,
  480,022,660 crates.io downloads,
  latest commit inspected 2026-11-21,
  latest release `0.30.0` on 2026-07-11.
  In the window updated since 2025-12-22:
  18 issues (10 open) and 57 pull requests (26 open).
  Maintainer contributions are concentrated in `daniel-abramov` (208),
  `alexheretic` (63) and `agalakhov` (30).
  Recent open hardening pull requests include PR 563 `Flush the close reply before a server terminates the connection`
  and PR 572 `Bound each frame by max_message_size before reserving its payload`,
  both open at access;
  PR 563 affects buffered or backpressured streams and is mitigated for this
  loopback raw-`TcpStream` endpoint by the probe below,
  while PR 572 is mitigated by setting both frame and message limits equal.
  Issue 581 reports idle connections retain read and write buffer capacity;
  the endpoint expects one local AT Driver connection,
  so this is a noted cost,
  not a blocker.
  Open issue and pull request count alone was not treated as a health signal;
  release,
  merged fixes,
  tests and source were inspected.

## Evidence records for `ws-net` `0.10.1`

All metadata accessed 2026-12-22 unless stated.

### Version, provenance and license

- crates.io API `crates/ws-net/0.10.1`:
  checksum `e8ae82babc33072442ef71849d50d58b8b19b2d5e2642e5fb4f3b789fd15b7ba`,
  published 2026-12-08T05:08:30Z by `jamesgober`,
  license `Apache-2.0 OR MIT`,
  rust-version `1.85`.
- GitHub tag `v0.10.1` resolves to commit `0fa0c31867d0b3048cfd8e3df437ee89f118cf0f`.
- Downloaded `ws-net-0.10.1.crate` to
  `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/keep/ws-net-0.10.1.crate`,
  `sha256sum` equals the crates.io checksum,
  and `diff -qr` between archive `src` and tag clone `src` printed nothing.
- Runtime dependency tree:
  `mod-rand` `1.1.0` (checksum `dc1b4d8d7792dd9d5f59d9b7c45083646976950b3fb2b0b0fda0ebef71d0ec92`,
  license Apache-2.0),
  and `parse-net` `0.9.3` (checksum `0ce7087f365226e8aa51334ae75dfa17b8081741a8e646219c3d723916851726`,
  license Apache-2.0 OR MIT,
  resolved from the crate's `^0.9.1` requirement) only,
  3 package entries including root.
  Both are same-author James Gober crates with zero third-party dependencies.
  `parse-net` archive `src` is about 24 thousand lines and has `#![forbid(unsafe_code)]`;
  `mod-rand` `src/tier3.rs:90-180` uses raw `extern "C"` declarations and `unsafe` blocks around `getrandom`,
  `uname`,
  and `__errno_location`
  for the OS random tier used by `ws-net/src/keys.rs:58,130,158`
  and `src/handshake.rs:898`.
- Combined inspected source size:
  `ws-net` 11,119 lines under `src`,
  plus 33,213 lines in `parse-net` and `mod-rand`;
  `ws-net` has `#![forbid(unsafe_code)]` at `src/lib.rs:91`.

### Production source

- Handshake policy and control:
  `src/policy.rs:55-78` defines `OriginPolicy`,
  `src/policy.rs:222-240` implements permits,
  and `src/policy.rs:579-590` applies `OriginPolicy` in `AcceptPolicy::check`.
  `OriginPolicy::allow(&[])` accepts a missing `Origin` and rejects every present `Origin`,
  matching the AT Driver policy.
  `src/policy.rs:724-735` returns `Accepted` with public `handshake: ServerHandshake`,
  `response: Vec<u8>`,
  `connection: Connection`,
  and `consumed`;
  `ServerHandshake::target()` and `origin()` expose request path and origin
  (`src/handshake.rs:526-549`),
  and `ServerHandshake::from_head` and `write_response` permit checking the target
  before writing the 101 or writing a custom refusal.
- Blocking adapter:
  `src/blocking.rs:145-215` provides `accept`,
  `accept_with`,
  and `WebSocket::from_upgraded`;
  `src/blocking.rs:379-438` drives reads,
  writes automatic pong and close replies,
  and treats read timeout as pollable.
  The standard `blocking::accept_with` writes the 101 before returning the request,
  so a secret path check must use the lower-level `Acceptor` or `ServerHandshake`
  as the probe does.
- Bounds:
  `src/limits.rs:3-20` documents frame,
  message,
  output,
  input buffer and retained capacity budgets checked from frame headers before payload read;
  `src/limits.rs:86-111` sets frame and message budgets.
  `src/conn.rs:1612` checks declared frame length against `max_frame`,
  and lines `1684-1708` check message accumulation and budget before delivery.
- Ping and close:
  `src/blocking.rs:379-381` documents automatic Pong and Close replies;
  `src/conn.rs` bounds output for Pong and Close and closes with 1009 on bound violations as verified in the probe.
- Tests and CI:
  `tests/attacks.rs` has 30 attack and budget tests,
  `tests/prop.rs` has property tests,
  `tests/autobahn.rs` plus `autobahn/check.py`,
  `tests/budget_audit.rs`,
  `tests/memory.rs`,
  `tests/blocking.rs`,
  and 223 doctests.
  `.github/workflows/ci.yml` runs format,
  clippy default/all/no-default,
  tests default/all/no-default,
  docs,
  examples,
  32-bit check,
  direct Autobahn container strict check,
  12 cargo-fuzz targets for 30 seconds each,
  TLS and net-io interop,
  and `cargo audit` and `cargo deny`.
- Maintenance:
  repository created 2026-10-09,
  0 GitHub stars,
  2,179 crates.io downloads,
  1 contributor,
  12 pull requests all authored by `jamesgober`,
  0 issues,
  latest release `0.10.1` on 2026-12-08,
  latest commit 2026-12-08.
  README marks status pre-1.0 with API frozen only at 1.0.0,
  and the crate has 10 published 0.x releases between 2026-10-12 and 2026-12-08.

## Hard-gate outcomes

`tungstenite` `0.30.0`:

- H1:
  pass;
  synchronous `accept_hdr_with_config` over `std::net::TcpStream`,
  no async dependency in normal tree,
  probe ran on loopback threads.
- H2:
  pass;
  callback sees `Request::uri()` and headers before response,
  probe refused wrong path with 404 and present `Origin` with 403 before 101.
- H3:
  pass with condition;
  set both `max_frame_size` and `max_message_size` to the desired bound;
  probe refused a 200-byte frame at 128-byte limit and a 160-byte fragmented
  message at 128-byte message limit with `Capacity(MessageTooLong)` and delivered nothing.
- H4:
  pass;
  probe completed ping/pong and close handshake with code 1000;
  automatic pong and close reply worked on raw `TcpStream`;
  caller must send close 1009 itself after a capacity error if a close frame is required.
- H5:
  pass;
  MIT OR Apache-2.0,
  crate checksum matches tag source,
  source inspectable.
- H6:
  pass;
  active release and commits in 2026,
  not deprecated.

`ws-net` `0.10.1`:

- H1:
  pass;
  Sans-IO and blocking adapter over `std::net::TcpStream`,
  no async runtime in normal tree,
  probe ran on loopback threads.
- H2:
  pass;
  `Acceptor` and `ServerHandshake` expose target and origin before writing 101,
  `OriginPolicy::allow(&[])` rejects every present `Origin`;
  probe refused wrong path with 404 and present `Origin` with 403 before 101.
- H3:
  pass;
  `Limits` frame and message budgets checked at header before payload read;
  probe refused 200-byte frame and 160-byte fragmented message at 128-byte limits
  and got close frame 1009,
  with nothing delivered.
- H4:
  pass;
  probe completed ping/pong and close handshake with code 1000;
  automatic close reply carried code 1000.
- H5:
  pass;
  Apache-2.0 OR MIT,
  crate checksum matches tag source,
  dependencies are inspectable crates.io sources with matching checksums.
- H6:
  pass;
  release on 2026-12-08 and commit 2026-12-08,
  not deprecated.

Screened exits:
`shiguredo_websocket` failed H3 as recorded;
all async candidates failed H1;
`websocket`,
`ws`,
`parity-ws`,
`qws`,
`solana-ws`,
`websocket-sans-io`,
`simple-websockets` and `soketto` failed H6 or H1;
`tinyweb` and `simoom` exited on product category mismatch;
`turnloop-websocket` exited on category fit as a pre-release wrapper;
the hand-written implementation is the replacement baseline and is not eligible
while existing tools pass every hard constraint.

## Execution manifests and limits

### Finalist validation environment

- Candidates and revisions:
  `tungstenite` `0.30.0` at tag `v0.30.0`,
  commit `7f4aeaf0944992c5664c8fb8e0d54577c7e18020`,
  crate SHA-256 `e48ac77174b19c110a50ab2128b24215ac9cb40e0e12e093fb602d175c569d22`;
  `ws-net` `0.10.1` at tag `v0.10.1`,
  commit `0fa0c31867d0b3048cfd8e3df437ee89f118cf0f`,
  crate SHA-256 `e8ae82babc33072442ef71849d50d58b8b19b2d5e2642e5fb4f3b789fd15b7ba`.
- Clones:
  `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/clones/tungstenite-2026-12-22`
  and `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/clones/ws-net-2026-12-22`,
  cloned with `gh repo clone -- --depth 1 --branch <tag>`.
- Offline build container:
  `localhost/monochromatic/nested-wayland-session:latest`,
  image ID `eca42f32c1f5751dcd7dcf4eb56be610fefc15e6eb2b42b92a99ae20f0869d0b`,
  rootless `podman`,
  `--cpus 2 --memory 2g --pids-limit 512 --blkio-weight 10`,
  `--read-only --tmpfs /tmp:rw,size=256m`,
  `--cap-drop=ALL --security-opt no-new-privileges`,
  `--userns=keep-id`,
  `--network=none` for tests and probes,
  scratch mounted at `/work`,
  no host home or credentials,
  toolchain `rustc 1.103.0-nightly (bd0fb336e 2026-12-21)` and
  `cargo 1.103.0-nightly (27b02cce6 2026-12-18)` from the image.
- Fetch phase:
  dependency archives were fetched on the host with `/usr/bin/cargo fetch`
  against a temporary `CARGO_HOME` under the scratch path;
  endpoints were `index.crates.io` and `static.crates.io`.
  A first attempt to fetch inside the container with `--network=host` hung at
  `Updating crates.io index` and was stopped;
  the final offline phase used the host-fetched registry and verified tests passed with network disabled.
- Inspected before execution:
  each finalist's `Cargo.toml`,
  `README.md`,
  `src/**`,
  `tests/**`,
  `.github/workflows/ci.yml`,
  and for `ws-net` the `parse-net` `0.9.3` and `mod-rand` `1.1.0` sources.
- Bounds and deviations:
  all container runs used `--rm`;
  exact wall time per run was not logged in `keep/*.log`
  (the log carries start timestamps only for fetch and probes);
  `cargo fmt --check` could not run because `cargo-fmt` is absent from the image;
  clippy on the current nightly failed on newer lints,
  not on compile or runtime behavior;
  host fetch ran outside the container;
  fuzzing,
  Autobahn containers,
  TLS features,
  32-bit,
  macOS and Windows were not run.
- Logs:
  `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/keep/fetch-host.log`,
  `fetch-wsnet-probes.log`,
  `tungstenite-tests.log`,
  `ws-net-tests.log`,
  `tungstenite-lint.log`,
  `ws-net-lint.log`,
  `tungstenite-probe.log`,
  `ws-net-probe.log`,
  `tungstenite-tree.log`,
  `ws-net-tree.log`,
  and metadata logs under `keep/`.

### Validation results

`tungstenite` `0.30.0`:

- Command:
  `cargo test --release --offline` in `/work/build/src/tungstenite`,
  inside the offline container with target directory `/work/build/tungstenite-target`,
  exit status 0.
- Result:
  48 unit tests passed,
  0 failed;
  integration suites `auto_pong_flush` 1,
  `client_headers` 1,
  `handshake` 6,
  `no_send_after_close` 1,
  `receive_after_init_close` 1,
  `write` 1,
  `wss_fails_when_no_tls` 1 passed;
  4 doctests passed;
  0 failed.
- Consumer probe:
  `/work/probes/tungstenite-probe`,
  `cargo run --offline`,
  exit status 0,
  log `keep/tungstenite-probe.log`.
  It used only `accept_hdr_with_config` over `std::net::TcpListener`,
  with `WebSocketConfig` limits 128 bytes and raw masked frames.
  Observed lines:
  `PASS wrong-path-404: HTTP/1.1 404 Not Found`,
  `PASS origin-403: HTTP/1.1 403 Forbidden`,
  `PASS accepted-101: HTTP/1.1 101 Switching Protocols`,
  `PASS ping-pong`,
  `PASS text-echo`,
  `PASS close-handshake`,
  `PASS frame-bound: ["accepted", "capacity:MessageTooLong { size: 200, max_size: 128 }"]`,
  and `PASS message-bound: ["accepted", "capacity:MessageTooLong { size: 160, max_size: 128 }"]`.
- Lint:
  `cargo clippy --offline --all --tests -- -D warnings`
  exit status 101 on nightly 2026-12-22 because of deprecation warnings for
  `usize::max_value` in `src/protocol/frame/mod.rs:168` and `src/protocol/message.rs:117` and a newer
  `clippy::unnecessary_to_owned` lint in `src/handshake/client.rs:286`;
  these are lint-only on this newer nightly,
  while `cargo test` built and passed.
  `cargo fmt` was unavailable;
  upstream source is rustfmt-clean per its CI command.

`ws-net` `0.10.1`:

- Command:
  `cargo test --offline` in `/work/build/src/ws-net`,
  inside the offline container with target directory `/work/build/ws-net-target`,
  exit status 0.
- Result:
  20 cargo test targets;
  47 unit tests,
  `attacks` 30,
  `autobahn` 3,
  `backpressure` 15,
  `blocking` 5,
  `budget_audit` 1,
  `closing` 9,
  `echo` 4,
  `feed_all` 4,
  `fixes_0_10` 5,
  `handshake` 19,
  `http_net` 3,
  `keepalive` 10,
  `memory` 1,
  `prop` 18,
  `regressions` 26,
  `wipe` 1,
  and 223 doctests passed;
  28 doctests ignored by upstream,
  plus 1 long-running soak test ignored by upstream;
  0 failed.
- Consumer probe:
  `/work/probes/ws-net-probe`,
  `cargo run --offline`,
  exit status 0,
  log `keep/ws-net-probe.log`.
  It used `Acceptor` with `AcceptPolicy` and `OriginPolicy::allow(&[])`,
  checked `accepted.handshake.target()` before writing `accepted.response`,
  then drove `blocking::WebSocket::from_upgraded`.
  Observed lines:
  `PASS wrong-path-404: HTTP/1.1 404 Not Found`,
  `PASS origin-403: HTTP/1.1 403 Forbidden`,
  `PASS accepted-101: HTTP/1.1 101 Switching Protocols`,
  `PASS ping-pong`,
  `PASS text-echo`,
  `PASS close-handshake`,
  `PASS frame-bound: ["accepted", "protocol:FrameTooLarge"]`,
  and `PASS message-bound: ["accepted", "protocol:MessageTooLarge"]`;
  both bound cases read a close frame with code 1009.
- Lint:
  `cargo clippy --offline --all-targets -- -D warnings` exit status 101 on nightly 2026-12-22 because the newer
  `clippy::new_instead_of_clear` lint fires at `src/conn.rs:386` and `src/keys.rs:88`;
  tests built and passed.
  `cargo fmt` was unavailable in the container.

### Repository package verification

After the vetting probes and the report write,
the package tasks were run in this worktree:
`pants --no-pantsd export-codegen //package/nested-wayland-session/cli:build`,
`...:test`,
`...:lint`,
and `...:lint.clippy` all exited 0;
the test target reported 408 tests passed and 0 skipped,
and the log is `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/keep/pants-tasks.log`.
No code or generated file changed in this run.

### Screened candidates not executed

`shiguredo_websocket` `2026.3.0` and `2026.4.0-canary.0` sources were downloaded from crates.io
and audited at the file and line ranges cited;
not executed because H3 already fails.
`tinyweb` `0.11.2` and `simoom` `0.2.0` archives were downloaded and source screened;
not executed because they exit on product category mismatch.
The hand-written branch code was read from git at commit `679e435a5eb3a889246c926c1201c23e2daefd5b`;
not executed in this report because no product changes are authorized and no
existing test suite covers its WebSocket behavior.

## Scoring and sensitivity

### Ratings

Ratings are from 0 through 4 with confidence and evidence from the sections above.
C5 is medium confidence because the consumer probe exercised the synchronous thread
boundary but did not build inside the compositor's calloop event loop.

`tungstenite` `0.30.0`:

- C1 = 4,
  high confidence:
  all handshake,
  path,
  `Origin`,
  bounds,
  ping and close requirements passed the probe
  and source audit;
  caller sends close 1009 after capacity error.
- C2 = 3,
  high confidence:
  exact checksum and tag,
  permissive license,
  no native and no async runtime,
  27 normal package entries including root,
  reputable crates;
  larger dependency tree than `ws-net`'s count and five `unsafe` sites in own source.
- C3 = 3,
  high confidence:
  nine-year project,
  large adoption,
  2026 release and commits,
  active maintainers and merged fixes,
  but 0.x API and several open hardening pull requests including close-flush and frame-reserve issues.
- C4 = 3,
  high confidence:
  65 tests,
  Autobahn expected results,
  fuzz targets and CI,
  source 5,519 lines,
  but 2 NON-STRICT cases,
  no compression implementation,
  five `unsafe` sites,
  fuzz not wired in inspected CI,
  and lint drift on current nightly.
- C5 = 3,
  medium confidence:
  direct blocking `accept_hdr_with_config` and callback,
  simple `std::net` integration;
  single-owner connection state requires replacing the existing two-thread
  reader and writer split with one polled connection loop.

`ws-net` `0.10.1`:

- C1 = 4,
  high confidence:
  all handshake,
  path,
  `Origin`,
  bounds,
  ping and close requirements passed the probe
  and source audit;
  path check needs the lower-level `Acceptor` rather than `blocking::accept_with`.
- C2 = 2,
  high confidence:
  exact checksum and tag,
  permissive license,
  no runtime and only 3 normal package entries including root,
  but single-author new crate and same-author dependencies totaling over 33 thousand inspected source lines,
  including raw `unsafe` OS calls in `mod-rand`.
- C3 = 1,
  high confidence:
  created 2026-10-09,
  0 stars,
  about 2,179 downloads,
  one contributor and 12 author-owned pull requests,
  zero external issues,
  ten 0.x releases in two months,
  pre-1.0 API explicitly unfrozen.
- C4 = 4,
  high confidence:
  `#![forbid(unsafe_code)]`,
  strong attack,
  property,
  budget,
  memory,
  Autobahn and 223 doctests,
  12 fuzz targets in CI,
  and thorough documentation;
  dependency `mod-rand` contains unsafe FFI and the crate is very new.
- C5 = 2,
  medium confidence:
  blocking adapter exists and `recv_timeout` supports a poll loop,
  but handshake path refusal requires custom `Acceptor` or head parsing,
  and the same single-owner loop adaptation is needed.

### Score arithmetic

Weights:
C1 5,
C2 4,
C3 4,
C4 4,
C5 4.
Maximum score:
(5 + 4 + 4 + 4 + 4) * 4 = 84.

`tungstenite` `0.30.0` baseline:
5*4 + 4*3 + 4*3 + 4*3 + 4*3 = 68;
68 / 84 * 100 = 80.95,
shown as 81.0.

`ws-net` `0.10.1` baseline:
5*4 + 4*2 + 4*1 + 4*4 + 4*2 = 56;
56 / 84 * 100 = 66.67,
shown as 66.7.

Low and high bands from the medium-confidence C5 rating step of 1:

- `tungstenite`:
  C5 2 gives 64 / 84 = 76.2;
  C5 4 gives 72 / 84 = 85.7.
- `ws-net`:
  C5 1 gives 52 / 84 = 61.9;
  C5 3 gives 60 / 84 = 71.4.
  The independent extreme bands do not cross.

### Sensitivity

One input at a time:

- Raise or lower every weight through 1 to 5 one at a time with ratings fixed.
  The raw gap `tungstenite - ws-net` ranges from 6 at C3 weight 1 to 15 at C4 weight 1,
  and every weight test keeps `tungstenite` ahead.
  At C4 weight 5 the gap is 11 because C4 favors `ws-net` by one point.
- Move each medium-confidence rating one step down and up within 0 through 4.
  `tungstenite` C5 2 gives gap 8;
  `ws-net` C5 3 gives gap 8;
  both keep `tungstenite` ahead.
- No low-signal midpoint ratings exist in this baseline.
- Stability statement:
  every defined one-at-a-time test preserves order;
  this does not claim stability under simultaneous multi-input changes,
  for example lowering C3 weight to 1 while also moving C5 ratings against `tungstenite` would reverse the order.

## Pros, cons and ranking

### `tungstenite` `0.30.0`

Pros:

- Direct synchronous stream API and handshake callback in one crate;
  path and `Origin` refusal before 101 is natural and tested.
- Exact provenance and small own source;
  no async runtime and no native dependency.
- Long release history,
  large adoption,
  active 2026 commits and maintainers.
- Configurable frame and message limits enforced before allocation in consumed path;
  ping and close behavior passed the probe.
- Its `Callback` can return status and body for refusal and inspect the full request URI and headers.

Cons:

- Single-owner `WebSocket<S>` does not keep the existing reader and writer thread pair;
  the integration needs one connection thread with polled outbound queue.
- `max_frame_size` must be set alongside `max_message_size` in this release;
  the open PR 572 fix is not released.
- Close reply flush relies on raw `TcpStream` behavior in this release;
  buffered or backpressured streams are affected by open PR 563.
- `Error::Capacity` does not itself send close 1009;
  the connection handler must send it.
- Five `unsafe` sites in source and current-nightly clippy failures;
  no permessage-deflate support,
  not needed for the endpoint.
- 0.x API and several open hardening pull requests.

### `ws-net` `0.10.1`

Pros:

- Very strong own test,
  property,
  attack,
  budget,
  memory,
  Autobahn and fuzz CI,
  and `#![forbid(unsafe_code)]` in the main crate.
- Few runtime crate entries and no async runtime;
  Sans-IO and blocking adapter.
- Limits are documented and checked from headers before payload read;
  probe got explicit 1009 close on both bounds.
- Origin policy is rich and path and request are exposed before 101;
  `recv_timeout` supports a polled loop.

Cons:

- New single-author crate with no external adopters or issue history;
  API explicitly pre-1.0.
- Same-author dependency surface exceeds 33 thousand lines and `mod-rand` uses raw unsafe FFI for OS randomness;
  less independent review.
- Path refusal needs lower-level `Acceptor` because `blocking::accept_with` writes
  the 101 before returning the request.
- Same single-owner connection integration needed.
- Newer crate and smaller adoption increases continuity risk.

### Complete ranking

Ranking:
`tungstenite` `0.30.0` > `ws-net` `0.10.1`.

Adjacent reason:
`tungstenite` ranks above `ws-net` because it matches every required protocol capability
with direct callback handshake control and blocking stream integration,
has far stronger provenance and maintenance maturity,
and avoids the same-author dependency surface and unsafe OS FFI of `ws-net`;
`ws-net`'s stronger test and fuzz evidence and explicit 1009 close behavior do not
offset its single-author immaturity and extra handshake glue under the frozen weights.
The order holds under every one-at-a-time sensitivity test.

## Evidence limits and what was not done

- No independent second-vendor reviewer was run;
  this is a single Pi writer report.
- The selected library was not integrated into `package/nested-wayland-session/cli`
  or built with its calloop event loop because this task requires no code changes.
- Upstream Autobahn container suites and cargo-fuzz runs were not executed locally;
  their CI configuration,
  scripts,
  expected results and fuzz targets were inspected.
- `cargo fmt` could not run in the offline container;
  clippy failed on newer nightly lints for both candidates,
  and the exact clippy output is recorded rather than waived.
- Upstream all-features,
  TLS,
  compression,
  no_std,
  32-bit,
  macOS and Windows paths were not run;
  the consumed endpoint is Linux x86_64,
  loopback,
  no TLS,
  no compression.
- `shiguredo_websocket` was not executed;
  its source defect is decisive at H3.
- `tinyweb` and `simoom` were not executed;
  they exited on product category fit.
- The repository catalog trust workflow was not run;
  checksums and publisher identities were read from crates.io,
  and catalog adoption waits for a separate change.
- Wall time was not logged for every command;
  logs and exact commands are preserved under the scratch path
  `/home/user/temp/agent/vet-websocket-library-scratch-2026-12-22/keep/`.
- The feature branch reference `feat/nested-wayland-session-cli-orca-at-driver` was present at the start of this run;
  the object read for the baseline is commit `679e435a5eb3a889246c926c1201c23e2daefd5b`.
  Concurrent branch state was not modified.

## Result

Recommend `tungstenite` `0.30.0` for the AT Driver WebSocket endpoint when adoption is separately authorized,
with `ws-net` `0.10.1` as the measured fallback if the owner prefers its Sans-IO
test and fuzz posture over maturity and supply-chain independence.
Do not recommend the hand-written branch implementation under the existing-tools rule,
and re-vet `shiguredo_websocket` only after a release contains PR 47.

Named conditions for `tungstenite`:

1. Lock version `0.30.0` with crate SHA-256 `e48ac77174b19c110a50ab2128b24215ac9cb40e0e12e093fb602d175c569d22`,
   tag `v0.30.0`,
   commit `7f4aeaf0944992c5664c8fb8e0d54577c7e18020`.
2. Use `accept_hdr_with_config` on a raw `std::net::TcpStream` with a callback that
   checks `request.uri().path()` against `/<secret>/session`,
   refuses any present `Origin` header with 403,
   refuses wrong path with 404,
   and returns the response only for the accepted path.
3. Set both `max_frame_size(Some(1_048_576))` and `max_message_size(Some(1_048_576))`,
   keep `max_write_buffer_size` greater than `write_buffer_size`,
   and never use `None` for either bound.
4. On `Error::Capacity` or protocol read errors,
   send the close frame with 1009 or 1002 before dropping the connection.
5. Keep the connection on a raw `TcpStream` as the probe did,
   and drive the close handshake and flush on that stream
   to avoid the buffered-stream close-flush issue in open PR 563.
6. Integrate with one thread owning `WebSocket<TcpStream>` and polling the existing outbound channel,
   passing events and outbound messages through the existing calloop channel and
   `AtDriverEvent` and `Outbound` boundary.
7. Run the repository catalog workflow and add the exact dependency only in the separate adoption change;
   this report changes no code,
   dependency,
   lockfile,
   or decision record.
