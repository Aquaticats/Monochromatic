# Evidence for ICU4X measured against what ships

What the round of 2026-12-20 measured from,
kept so the figures in [the measurement record][record] can be checked.

- `measurements-3.txt`:
  final raw output of the measurement container run.
- `measurements-1.txt` and `measurements-2.txt`:
  superseded runs kept for their failure record and their correction history.
  `measurements-1.txt` sorted the first 500 generated titles instead of the chosen 500 sample
  and used root data that still held a tailoring table.
  `measurements-2.txt` was the first corrected run,
  before the root data script printed the macro count correctly.
- `image-build-6.txt`:
  final image build log;
  `image-build-1.txt` through `image-build-5.txt` are earlier failed or superseded builds kept under their own names.
- `image-inspect.txt`:
  `podman image inspect` output for the final measurement image and the base image.
- `android-internationalization.txt` and `android-17-beta2-blog.txt`:
  text extracts of the two Android documentation pages quoted in the record,
  with their source addresses and extraction time.
- `icu4x-data-management.txt`:
  text extract of the ICU4X data management page quoted in the record,
  with its source address and extraction time.
- `measuring-program/`:
  the container file,
  the Rust harness and size crates,
  the Java harness,
  the pair analysis script,
  the run script,
  the two hard-case lists,
  and `empty-collation-tailoring.rs.data`,
  the empty provider macro used to keep tailoring data out of the root-order-only build.
- `scripts-that-check-the-figures/verify-report-figures.py` and `verify-report-figures-pass.txt`:
  the script that checked the record's figures and quotations against the raw outputs,
  and its passing run.

The container image was removed after the runs.
The names sorted are generated titles or the two committed hard-case lists;
nothing here comes from a real music library.
The machine's host name,
machine id and boot id appear nowhere here;
the container host names in `uname` output are ephemeral container ids.

[record]: ../measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md
