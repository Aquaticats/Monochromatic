# Split printed manifest names reference fixtures

Status:
unapproved and non-final.
This corpus freezes the TypeScript behavior of the round eight byte-test reading
and its published-name reader before the Rust port.
The captured source revision is `73ee5ac9fa27a4058bafe76b5b2167246d7e7e07`.

## Boundary

The primary TypeScript sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-published-names.ts`
- `the-crate-split-rounds-left-byte-test-declarations-the-code-regions.ts`
- `the-crate-split-rounds-left-byte-test-declarations.ts`
- `the-crate-split-rounds-left-round-eight-libraries.ts`
- `the-crate-split-rounds-left-round-eight-the-byte-test-reading.ts`
- `the-crate-split-rounds-left-round-eight.ts`

The matching TypeScript test is:

- `the-crate-split-rounds-left-round-eight.unit.test.ts`

The corpus also pins the published boundary used by the assigned modules:
the placement modules and the lifted libraries decision.

## Fixture groups

- `trees/base/`:
  the end-state fixture tree of the round eight unit test.
  Rust sources and manifests carry `.fixture` in their names so their bytes stay unchanged.
- `cases/<name>/case.json`:
  the operation request and the normalized expected outcome.
  The cases include every named test of the round eight unit test,
  the refusal of a missing lifted libraries file,
  a shared file that does not stand,
  a list with comments and blank lines,
  and the pure operations of published names and byte-test declarations.
- `cases/<name>/files/`:
  overlay files applied over `trees/base/` before the operation runs.
- `index.json`:
  the captured revision,
  source files,
  case names and each frozen fixture file's byte count and SHA-256 digest.
  Living Markdown files are not hashed.

## Normalizations and limits

- The disposable fixture root is recorded as `<root>`.
- The operating-system detail of an unreadable list is recorded as `<os-error>`.
- Object member order is not significant in compared outcomes;
  arrays keep the TypeScript order.
- No timings,
  machine identifiers or absolute checkout paths appear.
- The TypeScript capture generator is not committed.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference between the two trees.

## Reproduction

See `REPRODUCE.md`.
