# M7's inputs, as far as they were kept

`rust-toolchain.toml` is option K's file,
copied from `../../m5-option-k-end-to-end/library-rust-toolchain.toml`,
whose content is identical and whose folder
kept it first.

M7's linter configuration (`monochromatic-lint-k.config.jsonc`,
which selected only the closure rule with the
library `lint-closure-k`) was not kept by that round and is not reconstructed here.
The third round's K1 measurement,
`../../third-round-2026-11-28/m15a/`,
keeps its toolchain file's content in
`log/library-file.txt` and the configuration it used in the script `run-measurements.sh`,
which was removed on 2026-11-28 with the round's other scripts
(`git show 2c7ae1ca9e:package/linter/monochromatic-lint/doc/dylint-driver-proposal-evidence-2026-11-28/third-round-2026-11-28/scripts/run-measurements.sh`).
