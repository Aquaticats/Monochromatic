/**
 What rounds 10 and 11 of the crate split are read from: whether one library the plan lifts has left the program crate, or
 only had a manifest written for it.

 A manifest under `package/<job>/core-rust` is a package and never a lift. The file can be written while every file the
 plan places in the library still stands under the program crate's `src` folder, and a manifest written before the files
 move would turn both rounds done with the library still inside the program. So one library reads lifted only when five
 things hold together, and the line names each one that does not:

 - a manifest stands at `package/<job>/core-rust/Cargo.toml` and declares a package, which is the test
   `the-crate-split-rounds-left-sources.ts` makes for every round that asks it;
 - that package holds Rust source of its own, under `package/<job>/core-rust`;
 - none of the files the command's placing gives the library still stands under the program crate's source root, which is
   the reading `placementsIn({ data, tree: placementTreeOf(...) })` answers and the one round 5 counts with;
 - a file stands at every path the placing names for it inside its own package, which is the state round 7 reads for the
   program and which a lift that wrote its files elsewhere inside the package would otherwise leave short of the plan. The
   files are every file the placing gives the library, however it is placed: each row that names it, each file that stands
   in the program crate under the sidecar or split rule, and each file its own files declare beside them;
 - the program's manifest names the library wherever a file of the program names the library's crate. That is the plan's
   own sentence for the last round of the split: "its `Cargo.toml` keeps `[[bin]]`, the one `[[test]]` target for the
   built program, the binstall metadata and the release profile, and loses the dependencies the libraries took"
   (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 11), read beside "It depends on the eight
   libraries in its `Cargo.toml`" (same page, "The program crate"). A program file that names a library's crate is a
   program that depends on it, so the manifest owes that library a dependency line; a program file and a manifest that
   disagree about it are a program that cannot build.

 The line also prints, for each library, how many places the plan's data names it at and how many files the placing gives
 it that still stand in the program crate, so a reader sees how far each lift has come rather than only that it is not done.
 */

export {
  type LiftedLibraryReading,
  liftedLibraryReadingsOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left-the-library-readings.ts';
