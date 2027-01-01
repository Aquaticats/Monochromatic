# Source-move sweep reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source-move sweep,
file report and folder reader before the Rust port.

## Boundary and revision

The captured source revision is `2d62fe86f14607f7458401a242d814985ab8f450`.

The boundary covers these sources under `package/git-policy/cli/bin/`:

- `native-move-every-source-folder.ts` and its `native-move-every-source-folder-*.ts` siblings,
- `native-move-every-source-folder.unit.test.ts`,
- `native-move-source-file-printing-a-runs-report.ts`,
- `native-move-source-file-the-folders-a-sweep-reads.ts`.

The corpus holds three groups:

- `cases/pure-cases.json` holds pure function and option reader cases with inputs and expected outcomes.
- `cases/print-cases.json` holds report printer cases with expected standard output and standard error.
- `cases/<name>/case.json` holds command cases for the sweep,
  file runner and folder runner.
  Each records the fixture arguments,
  the scripted boundary results captured from the live TypeScript,
  and the expected status,
  standard output and standard error.

Supporting trees stand under `bases/` and `trees/`.
Sample Rust sources keep the `.rs.fixture` suffix and manifests keep `Cargo.toml.fixture`,
so repository formatters and discovery do not read them as live crate inputs.
The Rust tests materialize each tree in a disposable folder under the package `target` directory.

The move reports and placement answers in the command cases were captured from the live TypeScript on disposable synthetic fixtures under the run scratch directory.
No live repository source was moved.
The stand-in `git` used during capture was a capture-only Node program and is not committed.

## Normalizations

- The disposable fixture root inside captured output,
  errors and script messages is recorded as `<root>`.
- No other captured text is rewritten.
- Object keys are written in the capture order.
- Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into two separate output directories and `diff -r` reported no difference.

## Limitations and gaps

- The capture generator is not committed.
- The command corpus covers rejected command options that the commands check before reading a tree.
  The unknown-option errors of the three command modules are covered by the option reader cases rather than by process stack traces.
- The command cases connect the sweep and runner logic to scripted move,
  placement and dirty-tree callbacks.
  Concrete move and Git guard implementations are separate port work.
- `<root>` is the only normalized text;
  missing-file operating system messages are recorded as the live TypeScript wrote them inside script messages.
