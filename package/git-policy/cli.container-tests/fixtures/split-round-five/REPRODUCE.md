# Reproducing the split round five fixtures

The capture ran from the repository root at
`d2cc40ed30093e6bcac3a66870dc0ccec9da41ae` with Node `v26.15.1`.

## Capture steps

1. Create two separate output directories,
   isolated `HOME`,
   `XDG_RUNTIME_DIR` and fixture-root folders under
   `${HOME}/temp/agent/port-split-round-five-for-git-6360-scratch`.
2. Unset `DBUS_SESSION_BUS_ADDRESS` for each Node process.
3. Run a scratch TypeScript capture script that imports the live modules from
   `package/git-policy/cli/bin/`,
   writes each assigned case tree,
   materializes it in a disposable folder,
   reads the crate sources and calls `roundFive`.
4. Normalize only the disposable root,
   the JSON parser detail and operating-system error detail as recorded in `README.md`,
   then write each case to `trees/<case>/case.json` and each stored sample with
   the `.fixture` suffix.
5. Write `index.json` with the captured TypeScript source digests,
   the case list and every fixture data file's digest and size.
6. Repeat steps 3 to 5 into the second output directory and compare both trees
   with `diff --recursive`.
   Both captures matched byte for byte.
7. Copy one fixture directory into
   `package/git-policy/cli.container-tests/fixtures/split-round-five`
   and add this page and `README.md`.

The capture script is kept only in the run scratch and is not committed because
it is a TypeScript generator.
No live service,
network,
Git repository,
container,
installer or host state was used.

## Recheck

The committed JSON files and tree samples are the durable oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-round-five/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_round_five
```

The Rust tests never regenerate the corpus or invoke Node.
