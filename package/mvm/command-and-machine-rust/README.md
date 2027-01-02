# monochromatic-mvm-command-and-machine

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

What became of a command and its machine:
its status,
a lost connection,
and a machine that is gone with the reason why.

The crate knows no provider and starts no program.
`package/mvm/cli-rust` and `package/run-commit/core-rust` both use it,
and neither uses the other.
The files came from `package/run-commit/core-rust/src/sentences_and_exit_statuses/`
when `mvm` stopped knowing Git
([the decision](../../../doc/decision/run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md)).
The sentences and status numbers are today's program's and must stay as they are;
the tests beside this crate compare them with the TypeScript functions under `package/mvm/cli/src/backend/run-commit/`.
