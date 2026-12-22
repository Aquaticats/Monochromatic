# Reproducing the split remaining command fixtures

The capture ran from the repository root at
`73aaa824c7045586738cd5319d9ea6e426156007`
with Node `v26.15.1`.

## Capture steps

1. Create two separate output directories and isolated `HOME`,
   `XDG_RUNTIME_DIR` and `TMPDIR` under the run's scratch folder.
2. Unset `DBUS_SESSION_BUS_ADDRESS` for each Node process and put
   `monochromatic-lint` and Node on `PATH`.
3. Run a scratch TypeScript capture script that:
   - writes the end-state fixture tree from the test's own constants;
   - plants each fault or control overlay into a fresh copy;
   - runs the live TypeScript `readEveryRound` and `lineOf`;
   - captures the live TypeScript command's output for default-linter cases
     and for the refusal and fixture-path cases;
   - captures the default linter response,
     or records the stand-in response for the two stand-in cases;
   - normalizes only the disposable root and the JSON parser detail;
   - stores overlay files with the `.fixture` suffix;
   - writes `index.json` with source and fixture digests,
     excluding Markdown files.
4. Repeat step 3 into the second output directory.
5. Compare both trees with `diff --recursive`.
   Both captures matched byte for byte.
6. Copy one capture directory into
   `package/git-policy/cli.container-tests/fixtures/split-remaining-command`
   and add this page,
   `README.md` and `.gitattributes`.

The capture script stays only in the run scratch folder and is not committed
because it is a TypeScript generator.
No live service,
network,
Git repository,
container,
installer or host state was used.

## Recheck

The committed JSON files and tree samples are the durable oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-remaining-command/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_remaining_command
```

The Rust tests never regenerate the corpus or invoke Node.
