# `@monochromatic-dev/scratch-parent`

Directory one monochromatic tool keeps its scratch files under.

This is a small private package of its own because the tools that call it ship:
shipped code must not depend on the test harness,
and a scratch folder is not the logger's subject.
It depends on `@monochromatic-dev/logger-core` for the nearest ancestor `node_modules` lookup
and on `@monochromatic-dev/fs-path-tool-folders` for the user cache folder.

## Usage

```ts
import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';

const directory = await mkdtemp(
  join(
    await scratchParent({ name: 'mytool', },),
    'work-',
  ),
);
```

## Where it points

Inside a project it is `<nearest ancestor node_modules>/.monochromatic/<name>`
when that directory can be written.
Outside any project it is `<user cache>/monochromatic-dev/<name>`,
where the user cache folder comes from `@monochromatic-dev/fs-path-tool-folders`:
an absolute `XDG_CACHE_HOME`,
else `.cache` in the home directory on Linux and macOS,
and on Windows an absolute `XDG_CACHE_HOME`,
else `%LOCALAPPDATA%`,
else `AppData\Local` in the home directory.
On Windows with `%LOCALAPPDATA%` set,
that is `%LOCALAPPDATA%\monochromatic-dev\<name>`.
Scratch an earlier version left under `~/.cache/monochromatic-dev/<name>` on Windows is not moved.
The same user cache is used when the project scratch directory cannot be created or written,
for example on a read-only project mount or a directory whose write permission is denied.
Existing files there are left in place.
The writability check uses `access` on the final directory after `mkdir`,
never by writing a probe file,
because recursive `mkdir` succeeds on an existing directory even on a read-only filesystem.
The check is point-in-time.
A mount or permission change after it can still make the caller's next write fail.
An empty or relative `XDG_CACHE_HOME` is ignored,
as the XDG Base Directory Specification requires.
The same user cache is used when the project's nearest `node_modules` lies inside the system temporary directory,
for example a Pants sandbox rooted under `/tmp`.
The directory is created on demand and its absolute path is returned,
so scratch for a project under the system temporary directory stays outside it.

## Why this package names the system temporary directory

`no-restricted-syntax/no-system-tmpdir`
(`package/oxlint-plugin/no-restricted-syntax/src/rule/no-system-tmpdir.ts`)
bans `os.tmpdir()` because writes there can fill a shared tmpfs.
This package reads it only to keep the scratch parent outside it.
Its import carries one justified disable comment.
The lint config's `systemTmpdirComparisonOverride`
(`package/config/oxlint/src/overrides.ts`) covers only tests that compare against the directory;
adding this production source there would loosen the rule,
so the targeted disable is needed.

`@monochromatic-dev/test-harness-core/scratch-root` keeps its own root:
fixtures must stay outside every checkout and follow `MONOCHROMATIC_TEST_SCRATCH`,
which a project-scoped tool scratch parent must not do.
Neither package calls the other,
because shipped code may not depend on the test harness
and the published harness may not depend on this private package.

## Export

`@monochromatic-dev/scratch-parent` exports `scratchParent({ name })` from the built Node entry,
and `@monochromatic-dev/scratch-parent/ts` exports the TypeScript source
for workspace imports.

## Test

```sh
pants --no-pantsd export-codegen //package/scratch/parent:build
pants --no-pantsd export-codegen //package/scratch/parent:test.unit
```
