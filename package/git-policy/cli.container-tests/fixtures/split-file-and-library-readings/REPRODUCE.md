# Reproducing the split file and library readings fixtures

The capture ran from the repository root at
`d2cc40ed30093e6bcac3a66870dc0ccec9da41ae`
with Node `v26.15.1`.

## Capture steps

1. Create two separate output directories and isolated `HOME`,
   `XDG_RUNTIME_DIR` and fixture roots under the run's scratch folder.
2. Unset `DBUS_SESSION_BUS_ADDRESS` for each Node process.
3. Run a scratch TypeScript capture script that imports the live modules from
   `package/git-policy/cli/bin/` and `the-crate-split-rounds-left-sources.ts`,
   materializes each base and case overlay into a disposable folder,
   runs `roundThree`,
   `roundNine`,
   `roundTen` or `roundEleven`,
   and normalizes only the disposable root,
   operating-system error detail and JSON parser detail.
4. Write each case to `cases/<case>/case.json` plus stored base and overlay
   samples with the `.fixture` suffix,
   then write `index.json` with source digests,
   case names and fixture digests.
5. Repeat steps 3 and 4 into the second output directory,
   and compare both trees with `diff --recursive`.
   Both captures matched byte for byte.
6. Copy one capture directory into
   `package/git-policy/cli.container-tests/fixtures/split-file-and-library-readings`
   and add this page,
   `README.md` and `.gitattributes`.

The capture script stays only in the run scratch `keep/` folder and is not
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
# package/git-policy/cli.container-tests/fixtures/split-file-and-library-readings/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_file_and_library_readings
```

The Rust tests never regenerate the corpus or invoke Node.
