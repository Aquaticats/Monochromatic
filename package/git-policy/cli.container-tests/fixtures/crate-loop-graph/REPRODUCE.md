# Reproducing the crate loop graph fixtures

The capture script is deliberately not committed because it is a TypeScript
generator.
It ran from the repository root at
`ce365d5d720bc7de3d96568c809fa2a108bbd734`
with Node v26.15.1 and wrote every fixture file listed by `index.json`.

The steps that produced this corpus were:

1. Start at the captured source revision in a clean checkout.
2. Run the generator with one fresh output directory under
   `$HOME/temp/agent/port-crate-loop-graph-for-git-6360-scratch`.
   The generator creates disposable fixture trees under that scratch area,
   imports the live `package/git-policy/cli/bin/the-crate-split-loops-*.ts`
   modules,
   and invokes the live
   `package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts`
   script for the command cases.
3. Run the same generator a second time into a separate fresh output
   directory.
4. Compare the two directories with `diff --recursive`.
   Both captures matched byte for byte.
5. Copy one capture directory to
   `package/git-policy/cli.container-tests/fixtures/crate-loop-graph`
   and add this page and `README.md`.

The generator ran with an isolated `HOME` and `XDG_RUNTIME_DIR` inside its
scratch work base for every child command.
It read no real Git repository,
started no service,
used no network and changed no file outside its disposable scratch work base.
