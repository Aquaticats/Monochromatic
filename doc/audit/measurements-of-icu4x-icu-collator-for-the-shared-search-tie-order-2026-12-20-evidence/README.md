# Evidence for the measurements of ICU4X's collator

What the round of 2026-12-20 measured from,
kept so the figures in [the measurement record][record] can be checked.

- `measurements-1.txt`:
  the raw output of the run the record's figures come from.
- `timing-summary.json` and `timing-summary.txt`:
  the timings drawn from that output.
- `image-digests.txt` and `icu4j-cldr.txt`:
  the container image the run used and the versions ICU4J reported.
- `measuring-program/`:
  the container file,
  the Rust and Java programs,
  the script that ran them and the hard cases they sorted.
- `scripts-that-check-the-figures/` and `verify-report-figures-pass.txt`:
  the scripts that compared the record's figures with the raw output,
  and their passing run.
  They read from the folder the round worked in.

The container image was removed after the run.
The names sorted are generated;
nothing here comes from a real music library.

[record]: ../measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md
