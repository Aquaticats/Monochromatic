# monochromatic-mvm-run-commit

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

What one `mvm run-commit` decides,
sends to its machine and says to the person,
for whatever provider rents the machine.

The crate knows no provider.
It names none,
depends on no crate that does,
and starts no program:
whoever uses it hands in what Git answered,
what the folder holds and what the machine printed.
The compiler refuses code that mixes a provider in,
because this crate cannot see one.
`package/mvm/cli-rust` holds the providers and uses this crate.

Today the TypeScript program in `package/mvm/cli` still answers every `run-commit`.
The pieces move here one by one,
each compared with that program,
in the order of [the plan](../../../doc/planning/mvm-run-commit-in-rust.md).
What a piece does and which files of the TypeScript program it replaces stands in the top comment of its folder below `src`.
