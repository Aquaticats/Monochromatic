# Reproducing the split library source rounds fixtures

The capture ran from the repository root at
`86929d2c810ddc67e06ae1cf30f467a7d29a8f37` with Node `v26.15.1`
and TypeScript source state
`9c793d149739949f0625f0e2066e4bed260034a3`.

## Capture steps

1. Create two separate output directories and isolated `HOME`,
   `XDG_RUNTIME_DIR` and fixture-root folders under
   `${HOME}/temp/agent/port-split-library-source-rounds-for-git-6360-scratch`.
2. Unset `DBUS_SESSION_BUS_ADDRESS` for each Node process.
3. Run a scratch TypeScript capture script that imports the live modules from
   `package/git-policy/cli/bin/`,
   materializes each tree in a disposable folder,
   runs its operation and normalizes only the disposable root and the
   operating-system error detail.
4. Write each case to `trees/<case>/case.json` plus each stored sample with
   the `.fixture` suffix,
   then write `index.json` with the assigned and supporting source digests,
   case list and fixture digests.
5. Repeat steps 3 and 4 into the second output directory and compare both
   trees with `diff --recursive`.
   Both captures matched byte for byte.
6. Copy one fixture directory into
   `package/git-policy/cli.container-tests/fixtures/split-library-source-rounds`
   and add this page and `README.md`.

The capture script is kept only in the run scratch `keep/` folder and is not
committed because it is a TypeScript generator.
No live service,
network,
Git repository,
container,
installer or host state was used.

## Recheck

The committed JSON files and tree samples are the durable oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-library-source-rounds/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_library_source_rounds
```

The Rust tests never regenerate the corpus or invoke Node.
