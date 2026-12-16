# GNU tar 1.35 extracts nothing and exits 0 when `--strip-components=1` meets a flat archive

A release archive that holds its program at the root,
in no folder,
loses that program under `tar --extract --strip-components=1`:
the command reports success,
and the destination folder stays empty.
The repository's `.github/actions/repo-tools-setup` step met this while learning to install `nextest`,
whose release archives are flat,
and whose installer `cargo-binstall` publishes flat archives too.

## Symptom

Two commands over one archive give different results:

```sh
# the archive cargo-nextest-0.9.152 publishes for Linux x64, whose single member is `cargo-nextest`
tar --extract --gzip --file archive.tar.gz --strip-components=1 --directory bin cargo-nextest
echo "$?"   # 0
ls --almost-all bin   # nothing
```

The same archive with no stripping writes the program.
Nothing on standard output or standard error says the member was skipped,
so the code that ran `tar` fails later instead,
at its first attempt to run a program that is not there.

## Root cause

GNU tar 1.35 drops the requested number of leading path components from each member before writing it,
and a member with exactly that many components has nothing left to write.
`cargo-nextest`'s release archive lists one member,
named `cargo-nextest`
(`gh release view cargo-nextest-0.9.152 --repo nextest-rs/nextest`,
whose assets include the archive and a `.sha256` beside it),
and `cargo-binstall`'s lists `cargo-binstall`.
One component removed from a one-component name leaves an empty name,
and the installed tar skips such a member rather than reporting it.

`tar --help` describes the option in two lines,
and says nothing about a name with fewer components than the number asked for:

```text
      --strip-components=NUMBER   strip NUMBER leading components from file
                             names on extraction
```

So the behaviour here is what the installed binary does,
measured in section `Root cause`,
not a documented promise.

The archives of this repository's own tools hold their program inside one top folder,
as the `mpm-shadow` archive does,
for example `monochromatic-lint-0.5.2-alpha.31-x86_64-unknown-linux-gnu/monochromatic-lint`.
The step's original `--strip-components=1` was right for those,
and wrong for a flat one.

## Verification

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json` (renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the name of its time.

`tar --version` on this host prints `tar (GNU tar) 1.35`.
The archives are the release assets the lock names:
`cargo-nextest` 0.9.152 and `cargo-binstall` 1.29.0 from their rows in `toolchain.lock.json`,
and `monochromatic-lint` 0.5.2-alpha.31 from the `cargo:monochromatic-lint` row.

```sh
# flat archive: one member, the program's own name
curl --fail --silent --show-error --location --output nextest.tar.gz \
  'https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.152/cargo-nextest-0.9.152-x86_64-unknown-linux-gnu.tar.gz'
tar --list --gzip --file nextest.tar.gz          # cargo-nextest
mkdir --parents with-strip without-strip
tar --extract --gzip --file nextest.tar.gz --strip-components=1 --directory with-strip cargo-nextest
tar --extract --gzip --file nextest.tar.gz --directory without-strip cargo-nextest
ls --almost-all with-strip                       # empty
ls --almost-all without-strip                    # cargo-nextest
```

The two shapes answer the option differently:

- Flat archives (`cargo-nextest` 0.9.152 and `cargo-binstall` 1.29.0):
  stripping exits 0 and writes nothing,
  and no stripping writes the program beside nothing else.
- One top folder (this repository's release archives and `mpm-shadow`):
  stripping writes the program,
  and no stripping writes it inside the folder.

Both controls ran on 2026-11-29 in a capped scope,
and each shape's extraction was checked by listing the destination folder.

## Verified workarounds

- Ask `tar --list` what members the archive holds,
  then extract a flat member with no stripping,
  and a folder-nested one with `--strip-components=1`.
  `unpackRootProgram` does this for the installer route,
  and `unpack` keeps the stripping for the archives that need it:

  ```text
  package/monorepo-task/core-exec/src/repo-tools-setup-cargo-installs.ts   # unpackRootProgram
  package/monorepo-task/core-exec/src/repo-tools-setup-archives.ts         # unpack
  ```

  Tradeoff:
  a flat archive fits the nested route only while its member name still ends with the program's own name,
  which a flat member does not,
  and the flat route is the one written for that shape.
  Either way the step proves the file is there after extraction and says so.
- Extract with no stripping at all and run the program from its own path.
  `unpackRootProgram` does this for the flat case,
  and checks that the file is there afterwards.
  Tradeoff:
  the caller has to know the layout,
  which is why the flat route is a function of its own rather than a flag on the nested one.

## What does not work

- Reading `tar`'s exit status:
  it is 0 in both the failing and the working case,
  so a step that only checks `$?` reports success with nothing installed.
- `--wildcards '*/program'` as a layout-independent selector:
  it fails on a flat archive,
  with `tar: */monochromatic-lint: Not found in archive` and exit 2,
  and it matches the nested one,
  which it writes under the member's folder,
  so the caller still has to strip or move the file.
  Measured on 2026-11-29 against both archives above.
- Extracting the whole archive and searching for the program afterwards:
  the folder-nested shape then lands as `<top folder>/program`,
  which no `PATH` entry names,
  so the step would have to move it,
  and a move is a second way to get the layout wrong.

## Upstream filing decision

Not filed,
and none of the six constraints was reached.
GNU tar's behaviour here is the arithmetic of the option,
the installed tool's own help documents the option without promising an error,
and the fix belongs in the caller that knows which archive it downloaded.
That caller is this repository,
and both layouts are handled in the step's own package,
`package/monorepo-task/core-exec`,
in the route that unpacks an archive at its root and the route that strips a folder.

This document is unapproved and non-final:
it records what one round measured,
and the owner declares it done.
