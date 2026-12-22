# Reproducing the manifest dependency syntax fixtures

Status:
unapproved and non-final.
The capture generator is not committed because it is a TypeScript generator.
It ran from the repository root at
`41063927c02320efe81bf309daab4bad328c72aa` with Node v26.15.1.

The steps that produced this corpus were:

1. Start at the captured source revision in a clean checkout.
2. Run the generator against the five `the-crate-split-rounds-left-*manifest*.ts` modules
   and the declared path dependency module.
3. Write one fresh output directory under the run's scratch folder.
4. Run the same generator a second time into a separate fresh output directory.
5. Compare the two directories with `diff --recursive`.
   Both captures matched byte for byte.
6. Copy one capture directory to
   `package/git-policy/cli.container-tests/fixtures/split-manifest-syntax`
   and add this page and `README.md`.

The generator ran with isolated `HOME` and `XDG_RUNTIME_DIR` under its scratch area.
It created only `cases.json` and the `manifests/<case>/Cargo.toml.fixture` files.
It read no live repository files other than the TypeScript modules above,
started no service,
used no network and changed no file outside its scratch output.
