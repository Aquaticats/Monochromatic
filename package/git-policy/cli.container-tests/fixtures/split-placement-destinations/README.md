# Split placement destinations reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript placement destination rules;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `01d55b912ae30d722a780a88bb96adcc417120cd`.
`index.json` records that revision,
the source files with their byte counts and SHA-256 digests,
the test sources,
the case count and the `cases.json` digest and byte count.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts`;
- `the-crate-split-rounds-left-placement-rules-the-placement-index.ts`;
- `the-crate-split-rounds-left-placement-rules.ts`;
- `the-crate-split-rounds-left-placements-where-a-row-puts-a-file.ts`;
- `the-crate-split-rounds-left-placement-faults.ts`.

The matching TypeScript unit tests are:

- `the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts`;
- `the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`.

The boundary excludes the placement-tree and placement-data producers,
the sidecar follow rule,
the twice-under-level tree refusal,
and rounds five and seven.
Those belong to the pending placement inputs and placement tree groups.

## Cases

`cases.json` holds pure-value cases for these operations:

- folder rules:
  `folderNameOf`,
  `standingKeyOf`,
  `spelledFolderOf`,
  `targetFolderUnderSource`,
  `wholeFolderAtOf`;
- placement index,
  split and one-target rules:
  `placementIndexIn`,
  `splitFrom`,
  `oneTargetOf`;
- row lookup:
  `placeOf`,
  `placementIn`;
- reporting:
  `targetPathOf`,
  `crateOfRow`,
  `lastNameOf`;
- fault checks:
  `faultsOf`.

Cases named in sentence form come from the two TypeScript unit tests and cover
the parts of those tests that reach this group's functions.
The remaining cases cover every branch of the five modules,
including absent stands,
missing shelves,
duplicate rows at one place,
rows at neither end,
empty targets,
targets without a slash,
three-segment targets,
and files that no rule places.

## Normalizations

- Object keys are sorted;
  maps are built in that sorted key order before the TypeScript runs.
  Arrays keep the order the TypeScript returned.
- Absent optional fields are omitted rather than written as null.
- Inputs record the level the TypeScript derives from the data's path keys.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- No Markdown file is hashed in `index.json`.

## Limitations and gaps

- These five modules are pure and throw no errors;
  rejection and absence are represented by omitted rows,
  empty maps,
  missing target keys and fault records.
- `lastNameOf` uses Node's POSIX `basename` behavior;
  native Windows path separators are not captured.
- `faultsOf` sorts places with TypeScript's `localeCompare`;
  the corpus uses ASCII place names whose order matches codepoint order.
- The sidecar follow rule,
  the twice-under-level path refusal and the round five and round seven lines
  need the pending placement tree and placement data modules.
- The capture generator is not committed;
  the committed JSON is the durable oracle.
- No move,
  host change,
  container run or benchmark was performed.
