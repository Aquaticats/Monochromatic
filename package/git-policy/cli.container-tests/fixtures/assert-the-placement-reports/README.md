# Fixtures for the placement report controls

These trees are the deterministic inputs of `tests/assert_the_placement_reports.rs`.

- `movers-base`:
  A small crate whose source folder holds two modules with planning rows and one file with a decided row,
  plus one target folder that only rows name,
  so the reporter's row,
  group and decided shapes can be read without the live repository's thousands of files.
- `outer-index-base`:
  The outer index case from the placement guide:
  a folder whose `mod` line declares a subfolder whose file lands in another target folder.
  The tree reader names no folder for the index and the mover retires it without placing it.

The expected outcomes were checked first against the TypeScript implementation
`package/git-policy/cli/bin` at revision `0b697af5a5f776069bcaab1e25d8bbf6fbbafc9d`
with a closed inert `PATH`.
