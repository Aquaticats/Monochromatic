# Test container workflow reference corpus

This directory holds the deterministic TypeScript reference corpus for the
CLI workflow of `package/git-policy/cli/bin/test-native-container.ts`
for issue 6360.

The captured source tree was at commit `e33bbf2bff6febea2a49a0867d0d7f13f4990df0`.
`index.json` records every captured TypeScript source and every fixture file with its byte count and SHA-256 digest.

## Boundary

The corpus freezes one complete CLI run with offline local inert stand-ins:

- argument parsing,
  limit defaults,
  raised process bound and memory line;
- sidecar lock checking through Cargo;
- image tag selection and the pre-build image listing;
- disposable context creation and removal;
- seccomp profile reporting and derivation;
- derived base image resolution,
  pull,
  cache lookup and build;
- source snapshot,
  dependency stand-ins,
  vendoring and Containerfile writing;
- test image build,
  inspect and replaced-image cleanup;
- manifest writes,
  Clippy toolchain lookup,
  suite and Clippy starts;
- `passed.json` on success and the manifest on failure;
- unknown option,
  invalid limit,
  empty filter,
  stale sidecar,
  missing toolchain,
  suite failure and Clippy failure rejections.

The committed `inputs/repository/` template holds the minimal repository-shaped tree the workflow reads.
Sample Rust and manifest sources keep the `.rs.fixture` and `.toml.fixture` suffixes so their bytes stay unchanged
and are materialized only in a disposable folder.

## Fixture cases

- `accepted-default-build-removes-replaced-image`:
  a fresh build removes the untagged image it replaced,
  starts both checks,
  records both container IDs and writes `passed.json`.
- `accepted-filter-limits-seccomp-derived-cached-base`:
  explicit memory,
  CPUs,
  process bound and test filter,
  a cached derived base,
  and a derived seccomp profile written beside the copied host profile.
- `rejected-unknown-option` and `rejected-invalid-limit`:
  option refusals with no command started.
- `rejected-empty-filter`:
  an empty nextest filter refusal with no command started.
- `rejected-stale-sidecar-lock`:
  Cargo calls the check made and the exact diagnostic block.
- `rejected-missing-toolchain`:
  the manifest written before the Clippy toolchain refusal.
- `rejected-suite-failure` and `rejected-clippy-failure`:
  both checks started and removed,
  the final manifest written,
  and no `passed.json`.

## Normalizations and limits

- The disposable case root is `<ROOT>`.
- The test build context is `<CONTEXT>` and the derived base build context is `<BASE_CONTEXT>`.
- The evidence directory is `<EVIDENCE>` and its random run id is `<RUN>`.
- Concurrent `cargo metadata --no-deps` calls are ordered by the wrapper crate list.
- Node uncaught error stacks and source snippets are removed,
  keeping warning lines and the error name and message.
- `CONTAINER_LIMIT_DISK_WEIGHT` is `off`,
  so no host cgroup probe enters the bounds.
- No timing,
  host path outside `<ROOT>`,
  live container,
  image store,
  network or host service appears.

## Limitations

- Every stand-in is inert and answers configured fixture data;
  no real Podman,
  Cargo,
  rustup or image build ran.
- One podman call and one stdout line in each case that builds a test image are not captured:
  the question to the image's Git and its `GATE-GIT=` line,
  which the Rust workflow added after the capture.
  The stand-in answers the release `git --version` printed in a gate test image on 2026-12-23.
  Its recorded command line was edited by hand on 2026-12-24,
  when that container got the suite container's bounds.
- The capture generator was kept in scratch and is not committed.
- The Rust replay exercises the binary with the same fixture template and a native stand-in;
  the TS sources themselves are not run by the Rust tests.
