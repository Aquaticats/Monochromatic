# Reproducing the source placement fixtures

The capture ran from the repository root at source commit `ce365d5d720bc7de3d96568c809fa2a108bbd734`.
A Node process imported the live TypeScript modules
and wrote every case into a fresh disposable tree under
`${HOME}/temp/agent/port-source-placement-for-git-6360-scratch`.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package's test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-placement/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- source_placement
```

The live TypeScript unit suite at the same revision is:

```sh
# package/git-policy/cli.container-tests/fixtures/source-placement/REPRODUCE.md
node package/git-policy/cli/bin/native-source-folder-placement.unit.test.ts
```

The corpus holds placement cases,
old-index splitting cases,
retired top-doc cases,
schema refusals and index `mod` line cases.
It holds no timings or machine identifiers.
The only normalized field is the disposable fixture root inside rejection sentences,
recorded as `<crate>`.
