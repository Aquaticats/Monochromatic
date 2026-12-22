# Split file placement reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript placement reading;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `66113721af6f77512e14ffd87a215a8da8c31e95`.
`index.json` records that revision,
the source files with their byte counts and SHA-256 digests,
the case names and the `cases.json` digest and byte count.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-level-a-data-path-carries.ts`;
- `the-crate-split-rounds-left-placements-one-files-place.ts`;
- `the-crate-split-rounds-left-placements.ts`.

The matching TypeScript unit tests are:

- `the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts`;
- `the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`.

The boundary excludes the placement destination rules and fault checks already
captured under `fixtures/split-placement-destinations`,
the shared placement input readers already captured under
`fixtures/split-placement-inputs`,
and the source path readers already captured under
`fixtures/split-rust-source-paths`.
The placement tree reader,
the per-folder file list reader and round five and
round seven lines belong to other pending groups.

## Cases

`cases.json` holds two kinds of cases.

Pure cases call the level module directly:

- `levelOfDataPaths` over agreeing keys,
  disagreeing keys,
  empty data,
  one decided key,
  a leading separator and short or nested keys;
- `keyOfStandingPath` without a level,
  already under the level,
  adding the level,
  equal to the level and with an empty path;
- `standingTwiceUnder` without a level,
  already under the level,
  present under the level,
  absent and with an empty path set.

Placement cases call `placementsIn` over prepared `PlacementDataWithTheFacts`,
`PlacementTree` and per-folder `SourceFile` records.
The prepared inputs were produced from disposable fixture trees by the live
TypeScript readers,
then serialized for direct replay of the Rust reading.
Each case records one or more `rowOf` or `rowOfTheFileStandingHere` answers,
the target folder standings when the data holds them,
and rejected answers with the TypeScript error name and message.

The named placement cases from the TypeScript unit tests cover:

- a file standing where a planning row or a decided row sends it;
- the split rule in its own folder and across folders;
- a sidecar following a subject placed by a decided row or standing where its
  row sends it,
  and a sidecar whose subject no file names;
- a file its own module's row places;
- two rows naming one place leaving the file unplaced,
  with the fault record itself already covered by the destination corpus;
- a decided row,
  a one-target folder,
  the split rule and a sidecar standing one level up;
- a file standing where its row sends it and a file still under the level;
- one path standing both under the level and one level up,
  refused by name.

Additional placement cases cover:

- a caller without a tree using the data tree and reading the standing-here
  lookup without a standing;
- an old index file the tree does not hold;
- an old index going to its one target;
- an old index split across folders or across a declared subfolder;
- an old index refusal in a folder the move already wrote and one falling to
  the whole folder target;
- an old index of a folder with no target and no standings;
- a test target root named by the manifest;
- prepared facts without a tree or mover;
- the presence and absence of target folder standings in the answer.

## Normalizations

- Object keys are sorted recursively.
  Arrays keep the order the TypeScript returned.
- Map and Set values are written as sorted-key objects and sorted string
  arrays.
- The disposable fixture root in paths is recorded as `<root>`.
- Absent optional fields are omitted rather than written as null.
- No Markdown file is hashed in `index.json`.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate output folders and `diff -r` reported no
  difference.

## Limitations and gaps

- The capture runs the live TypeScript `placementsIn` over prepared facts.
  The prepared facts are recorded in the case input,
  so Rust replay does not need Node or the pending placement tree and data
  readers.
- The capture helper is not committed.
  The committed JSON is the durable oracle.
- Native Windows separators are out of scope;
  `asTheDataWritesIt` is captured with forward slashes only.
- Target folder duplicate precedence follows sorted map order,
  because the JSON maps are written sorted and rebuilt as ordered maps.
- Round five and round seven lines,
  placement faults and destination rules stay in their existing corpora.
- No move,
  host change,
  container run or benchmark was performed.
