# Reproducing the snapshot source fixtures

The capture ran from the repository root at source commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
A Node process copied the captured TypeScript modules byte for byte into a disposable synthetic project
under `${HOME}/temp/agent/port-snapshot-files-for-git-6360-scratch`,
materialized one small fixture tree per case under that project,
and called the live TypeScript functions.
The fixture trees matched the repository layout below `package/` and the package working directory.
Two complete runs wrote into separate output directories and `diff -r` reported no difference.
The capture helper stayed in scratch and is not committed.

Verify the committed corpus against its index and the Rust port with:

```sh
# package/git-policy/cli.container-tests/fixtures/snapshot-files/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_snapshot
```

The TypeScript source files listed in `source.json` are at that revision.
The capture never used the network,
real Cargo metadata,
real Cargo vendoring or the pinned `cargo-nextest` archive.
All Cargo responses were inert stand-ins that recorded their argument array and working directory,
and the `copyNextest` download was a fake `fetch` returning fixed bytes or a status code.

The only normalizations are the `<root>` placeholder for each disposable case root,
sorted JSON object keys,
three-digit octal permission bits,
and sorted copied-path lists for rejected copy cases.
The case working directory is recorded relative to `<root>`.
No timings or machine identifiers appear in the fixtures.
