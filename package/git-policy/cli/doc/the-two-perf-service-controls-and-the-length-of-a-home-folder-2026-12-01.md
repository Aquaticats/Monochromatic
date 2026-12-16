# The two perf service controls and the length of a home folder

Unapproved and non-final:
the owner declares completion,
and this page records one round's measurement and nothing the owner decided.

## What this page answers

Issue 6840:
two controls of `bin/native-perf-service.unit.test.ts` passed or failed by the length of the account's home folder,
on this workstation and on a rented machine whose home folder is two bytes longer,
and the issue asks which part of the socket's path the home folder decides.

## The path, its parts, and the part the home folder decides

`makeService` builds one worktree's socket in `bin/native-perf-service.ts`:
the runtime directory is `mkdtemp(scratchParent + '/r')` (`:187`),
the socket is `<runtime>/monochromatic-git-policy-cli/<32-digit instance>.sock` (`:255`),
and a path longer than 107 bytes is refused (`:260`,
the kernel's `sun_path` of 108 bytes less the zero that ends the name).
Five parts,
and only the first varies:

- `scratchParent`;
- `/rXXXXXX`,
  8 bytes;
- `/monochromatic-git-policy-cli`,
  29 bytes;
- the separator,
  the instance and `.sock`,
  38 bytes.

The two controls passed `scratchParent` as the fixture tree the test makes,
`mkdtemp(homedir() + '/temp/agent/ps-')`,
so the socket path sat 96 bytes above the home folder.
This workstation's home folder is 10 bytes (`/home/user`),
which gave 106 bytes and fitted;
a rented machine's is 12 (`/home/ubuntu`),
which gives 108 and does not,
and that is the failure the issue quotes.

Measured,
one run under a disposable home folder of 167 bytes:
the refusal printed a path of 263 bytes
(`.../home-longer-than-the-account-s-own/temp/agent/ps-YEwaaO/rsqNWH6/monochromatic-git-policy-cli/0045a04815e8d2a08b51c5c3a7bafbeb.sock`,
`wc -c` gives 263,
and 263 less 167 is the 96 above).

The path is not one the release builds:
`socket_address_of` (`src/native/service/service_address_of_a_worktree.rs:215`) makes it from the session's
runtime directory,
which is `XDG_RUNTIME_DIR` and nothing else
(`src/native/foundation/session_runtime_directory_and_bus_address.rs:155`),
and serves a runtime directory with no room under a Linux abstract name.
`SPEC.md`,
"Where the service listens" decides both forms.
So a person with a long home folder meets nothing different,
and no release code changed.

## The mend

The two controls now take the folder a service's runtime directory stands in from the longest place this account offers
that holds the socket's path,
the package's own `~/temp/agent`,
then `~/temp`,
then the session's `XDG_RUNTIME_DIR`,
and name the 32 bytes they need when none holds it.
That is the shape of `runtime_directory_parent`
(`src/native/testing/runtime_directory_folders.rs:191`),
which is the crate's own answer for a folder that has to be short.

- Red before,
  under a 167-byte home folder:
  the first control refused with the 107-byte sentence,
  and the second failed the assertion on the worktree's name,
  the two the issue quotes.
- Green after,
  under the same home folder,
  under a 134-byte one and under this workstation's own.

## The rented machine

`native:rented:check`,
`clippy` and `test` ran green on one `c3-16-flex` machine whose home folder is `/home/ubuntu`,
and the package's three TypeScript checks ran green on a second one through `native:rented:gate -- checks`,
`test:unit` included,
under that machine's own `HOME`.
Both machines were destroyed.

## A defect of the checks step, for its owner

`native:rented:gate -- checks` on a machine no `gate` call has run on ends before any check starts:

```text
sh: line 8: cd: /home/ubuntu/git-policy-cli-rented/repository: No such file or directory
```

Only `gateScriptOf` unpacks the pushed archive (`bin/native-rented-gate-script.ts:307-312`),
and `checksScriptOf` (`:369`) begins at its own line 8 with `cd` into a tree it never lays down,
so `checks` works only on a machine a `gate` call already unpacked.
Either the checks script unpacks the archive itself,
or the task says the machine it needs is one a gate call prepared.
This round laid the tree down with the three commands that the gate's own script runs,
and made no change to the tool.

Written on 2026-12-01,
after this record:
issue 6852 mends both of that round's findings.
The checks' script now lays the pushed tree down itself,
with the three lines the gate's script uses,
so a `checks` call is a round's first call on a fresh machine too;
and the machine-name prefix is the call's own `--prefix` word,
never a constant of a source file,
so no round's prefix stands in the package.
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
section "The whole gate runs on a rented machine,
one command per run",
says how a round gives it.
