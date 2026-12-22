# Reproducing the split package contents fixtures

The capture ran from the repository root at source commit
`86929d2c810ddc67e06ae1cf30f467a7d29a8f37` with Node v26.15.1.
The primary TypeScript files were last changed at
`620864ef9052afb4ca69ff7abbe51b21b2e39c91`.
The capture generator is not committed because it is a TypeScript generator.

The steps that produced this corpus were:

1. Start at the captured source revision in a clean checkout.
2. Run a Node module script that imports the two live TypeScript modules
   `the-crate-split-rounds-left-what-a-lifted-package-holds.ts` and
   `the-crate-split-rounds-left-what-the-program-may-take.ts`
   with `--input-type=module-typescript` semantics.
3. Materialize each case's base and overlay files into a fresh disposable folder
   under the run's scratch area,
   stripping the `.fixture` suffix,
   and invoke the public TypeScript functions with those inputs.
4. Write one fresh capture directory holding `bases/`,
   `cases/` and normalized `case.json` records.
5. Run the same capture a second time into a separate fresh directory.
6. Compare the two directories with `diff --recursive`.
   Both captures matched byte for byte.
7. Copy one capture directory to
   `package/git-policy/cli.container-tests/fixtures/split-package-contents`
   and add this page,
   `README.md` and `index.json`.

The generator ran with isolated `HOME` and `XDG_RUNTIME_DIR` under its scratch area.
It created only fixture tree files and `case.json` files inside its output directory.
It started no service,
used no network and changed no file outside its scratch output.
The unreadable-folder case restored the folder's mode before the next case ran.

The case files are the committed oracle.
Run them through the package's Rust test target:

```sh
# package/git-policy/cli.container-tests/fixtures/split-package-contents/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- split_package_contents
```

The live TypeScript unit suites at the same revision are:

```sh
# package/git-policy/cli.container-tests/fixtures/split-package-contents/REPRODUCE.md
node package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts
node package/git-policy/cli/bin/\
the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts
node package/git-policy/cli/bin/\
the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts
node package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
```

The corpus holds program package,
package fact,
source count and fall-short sentence cases.
It holds no timings or machine identifiers.
The normalized fields are the disposable root as `<root>`
and operating-system error detail as `<os-error>`.
