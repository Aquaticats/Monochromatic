# node-tar 8's `extract()` returns a promise, so weval 0.5.1's `pipeline(..., tar.extract({cwd, strip, filter}))` throws and `js-compute-runtime` writes no `bin/main.wasm`

Unapproved and non-final.
Written 2026-12-03 by the Pi run `ssg-aquati-cat-fastly-app-tar-advisories-2026-12-03` on its own branch.
Nothing here was filed upstream.

This record covers one failure:
`@bytecodealliance/weval@0.5.1` reads node-tar's version 7 stream API,
and the only node-tar line carrying a fix for the 19 advisories Dependabot opened on `tar@7.5.24` is version 8,
which removed that API.
It is also why `pnpm-workspace.yaml` overrides `@bytecodealliance/weval>tar` to `8.0.5`
and patches that one call.

## Current state

Resolved on 2026-12-20 by `@bytecodealliance/weval` 0.5.2,
published 2026-12-17T18:11:20.949Z.
`weval-0.5.2.tgz`,
`package/archive.js:4` imports `Archive` and `EntryType` from `@napi-rs/tar`,
and `package/archive.js:9` reads the tar.xz archive with `new Archive(buf)`.
Its `package/package.json` declares `@napi-rs/tar: ^1.1.3` and `fflate: ^0.8.3`,
and `package/index.js:8` imports only `./archive.js`,
so weval no longer reads node-tar 7 or 8.
`pnpm-workspace.yaml` therefore drops the override `@bytecodealliance/weval>tar`,
the `patchedDependencies` entry for `@bytecodealliance/weval@0.5.1`,
and `patches/@bytecodealliance__weval@0.5.1.patch`.
`@fastly/js-compute` 4.4.2 asks for `@bytecodealliance/weval: ^0.5.1`,
so a normal dependency update resolves 0.5.2.
The record below keeps its 2026-12-03 text.

## Symptom

A fresh install of the Fastly Compute app
(`package/ssg/aquati.cat/fastly-serve/`) whose `@bytecodealliance/weval@0.5.1` resolves `tar@8.0.5` fails its build:

```text
$ npm run build
> js-compute-runtime ./src/index.js ./bin/main.wasm

TypeError: extract needs input or file
    at xi (file://…/node_modules/tar/dist/esm/server/index.min.js:2:47623)
    at Ke (file://…/node_modules/tar/dist/esm/server/index.min.js:2:47763)
    at Module.To (file://…/node_modules/tar/dist/esm/server/index.min.js:2:52639)
    at decompressArchive (file://…/node_modules/@bytecodealliance/weval/index.js:23:11)
    at async getWeval (file://…/node_modules/@bytecodealliance/weval/index.js:87:3)
    at async getWevalPath (file://…/node_modules/@fastly/js-compute/dist/getWevalPath.js:10:16)
    at async compileApplicationToWasm (file://…/node_modules/@fastly/js-compute/dist/compileApplicationToWasm.js:169:52)
    at async file://…/node_modules/@fastly/js-compute/dist/cli/js-compute-runtime-cli.js:23:5
```

Each `file://…` stands for the run's own scratch folder.
Node prints the offending minified line before such a trace,
which is why the frame numbers are column offsets into one long `server/index.min.js` line.
`bin/main.wasm` is absent after the run.

`bin/main.wasm` is the app the Fastly service deploys and the artifact every later step of the publish reads,
so the failure stops the mirror's build outright.

Who meets it:
any consumer of `@fastly/js-compute@4.4.2`
(or of `@bytecodealliance/componentize-js@0.23.0`,
which reaches weval the same way) that resolves node-tar 8 under weval.
weval's own declaration is `tar: ^7.5.19`
(`weval-0.5.1.tgz`,
`package/package.json:12`),
so a normal install stays on tar 7 and never meets this.
Only a security override to tar 8 meets it,
and that override is what clears those advisories.

## Root cause

### The call weval makes

`weval-0.5.1.tgz`,
`package/index.js:10` imports the package whole:

```js
import * as tar from "tar";
```

and `package/index.js:18-28` calls it as a version 7 stream:

```js
async function decompressArchive(buf, assetSuffix, exeDir, exeName) {
  if (assetSuffix === "tar.xz") {
    const tarBuf = await xz.decompress(buf);
    await pipeline(
      Readable.from(Buffer.from(tarBuf)),
      tar.extract({
        cwd: exeDir,
        strip: 1,
        filter: (filePath) => parse(filePath).base === exeName,
      })
    );
```

`tar.extract(...)` is passed as the last stream of `pipeline`,
so it must be a stream,
and weval never passes an archive to it:
the archive arrives through the pipeline.

That path runs on every platform but Windows
(`package/index.js:65`,
where `assetSuffix` is `zip` for `win32`),
and it runs once per install:
`package/index.js:78-88` downloads
`https://github.com/bytecodealliance/weval/releases/download/v0.5.1/weval-v0.5.1-<platform>.<suffix>`
and extracts the executable,
unless it is already in the package folder.

### What node-tar 7 did

`tar-7.5.24.tgz`,
`package/dist/commonjs/extract.js:84` exports a command built by `make-command.js:5`
(`const makeCommand = (syncFile, asyncFile, syncNoFile, asyncNoFile, validate) => {`),
whose stream form returns an `Unpack` stream:

```js
exports.extract = (0, make_command_js_1.makeCommand)(extractFileSync, extractFile, opt => new unpack_js_1.UnpackSync(opt), opt => new unpack_js_1.Unpack(opt), (opt, files) => {
```

Measured on 7.5.24,
`tar.extract({filter: () => true})` returns an object that is not thenable
(`typeof object | thenable false`),
which is the stream `pipeline` expects.

### What node-tar 8 does

`tar-8.0.5.tgz`,
`package/dist/esm/extract.js:15` is an async function that takes the archive as an option:

```js
export const extract = async (options, files) => {
    const opt = dealias(options);
    const source = opt.input ??
        (opt.file ? readFile(opt.fs, opt.file, opt.maxReadSize) : undefined);
    if (!source)
        throw noInput();
```

`extract.js:5` holds the message weval's run prints:

```js
const noInput = () => new TypeError('extract needs input or file');
```

and `package/dist/esm/server/index.js:71` is the entry point Node resolves for `import * as tar from "tar"`:

```js
export const extract = (opt, files) => core.extract(fill(opt, fs, true), files);
```

So the same call returns a promise that rejects with `TypeError: extract needs input or file`,
and `pipeline` is handed a promise where it wants a stream.

This is not one bad release.
`extract` is `async (options, files)` in every 8.x tarball read for this record:
8.0.0,
8.0.2,
8.0.5 and 8.1.0
(`grep` over `dist/esm/extract.js`,
`export const extract = async (options, files) => {` at line 15 in all four),
and 8.1.0 is `latest` on the registry.

### Why the build meets it

`js-compute-4.4.2.tgz`,
`package/dist/getWevalPath.js:2` imports weval statically,
and `:10` (`return await install();`) calls its default export.
`package/dist/compileApplicationToWasm.js:132` and `:169` are the two places the compiler asks for that path,
unless `--weval-bin` names a binary.
`js-compute-runtime` defaults to the weval route
(`disableAOT` false),
so `npm run build` downloads and extracts the weval binary through weval's own
`tar.extract` call on every fresh install.

## Verification

Versions under test,
each read from its published tarball:

- `tar` 8.0.5,
  `https://registry.npmjs.org/tar/-/tar-8.0.5.tgz`,
  integrity `sha512-iYroSHv/iVs5Bfy7uXCZVTye64oecqEETP3jvxksDcJlf8E3hreHYyhT+Qu7b+JgniditLaQbk4ZujNAnPEX9w==`
  (`pnpm-lock.yaml`).
  Also 8.0.0,
8.0.2 and 8.1.0 for the API shape.
- `tar` 7.5.24,
  `https://registry.npmjs.org/tar/-/tar-7.5.24.tgz`,
  integrity `sha512-to/OxuCk5DeVONcjjODT7aeoRq5NIPPlfPc0tNML+wLlnf6u5BcJz97Uukv3pT3jzorkFhUevylkAiBr+ZmV2w==`.
- `@bytecodealliance/weval` 0.5.1,
  `https://registry.npmjs.org/@bytecodealliance/weval/-/weval-0.5.1.tgz`,
  integrity `sha512-Hb8qRoF3b2UgkZqeDTzaTKGITa31KCLcoyfFstE/uO/aYVUyHweaNDchF4SNrPQfEpiBwRnMUilI4Jbbl8Hl6w==`.
- `@fastly/js-compute` 4.4.2,
  `https://registry.npmjs.org/@fastly/js-compute/-/js-compute-4.4.2.tgz`.
- Node 26.13.1,
pnpm 12.23.0.

Every path above is a file inside the named tarball,
so a reader reproduces a citation by downloading the tarball and reading that path.

### Harness 1: what `extract()` returns

```sh
# in a project that has tar 7.5.24, then tar 8.0.5 installed
node --input-type=module -e "
import * as tar from 'tar';
const r = tar.extract({filter: () => true});
console.log('typeof', typeof r, '| thenable', typeof r?.then === 'function', '| constructor', r?.constructor?.name);
r.on('error', () => {});
r.end();
"
```

Catalog that works (tar 7.5.24):

```text
typeof object | thenable false | constructor Xt
```

Catalog that fails (tar 8.0.5,
with an `unhandledRejection` listener):

```text
typeof object | thenable true | constructor Promise
rejection: TypeError: extract needs input or file
```

### Harness 2: the real build

```sh
# package/ssg/aquati.cat/fastly-serve, after an install whose weval sees tar 8.0.5
npm run build
```

Without the patch it fails with the trace under "Symptom" and writes no `bin/main.wasm`.
With the patch it prints `Wizening the module with its input...` through
`Writing output file... Done.` and writes `bin/main.wasm`
(17,511,251 bytes in the run recorded here).
The size is not reproducible run to run:
two runs of the same build in the same folder hashed differently,
so no claim here compares two artifacts by size or hash.

## Verified workarounds

The one used in this repository,
in `pnpm-workspace.yaml`:

```yaml
overrides:
  '@bytecodealliance/weval>tar': '8.0.5'

patchedDependencies:
  '@bytecodealliance/weval@0.5.1': patches/@bytecodealliance__weval@0.5.1.patch
```

`patches/@bytecodealliance__weval@0.5.1.patch` moves that one call to the shape tar 8 reads,
leaving the download,
the platform table,
the `strip` and the `filter` as weval wrote them:

```diff
-    await pipeline(
-      Readable.from(Buffer.from(tarBuf)),
-      tar.extract({
-        cwd: exeDir,
-        strip: 1,
-        filter: (filePath) => parse(filePath).base === exeName,
-      })
-    );
+    await tar.extract({
+      cwd: exeDir,
+      strip: 1,
+      filter: (filePath) => parse(filePath).base === exeName,
+      input: Readable.from(Buffer.from(tarBuf)),
+    });
```

`input` is the option tar 8's `extract.js:17` reads first,
and it accepts the same readable stream the pipeline was feeding.

What was run,
and what it showed:

- pnpm applied the patch and resolved tar 8.0.5 in a throwaway project holding the app's three dependencies.
  That project's `pnpm-lock.yaml` recorded
  `'@bytecodealliance/weval@0.5.1': 09ef6bdc4d878acdfd1973f8969c8d95af7308b407adf77c5108bb3bfa7a905d`,
  the same hash `pnpm-lock.yaml` in this repository records,
  and the installed `index.js` differed from the tarball's by exactly the diff in section `Verified workarounds`.
- `npm run build` over that install succeeded and wrote `bin/main.wasm`.
- The extracted binary runs:
  weval's default export returned `.../@bytecodealliance/weval/x86_64-linux/weval` at 49,178,024 bytes with mode `755`,
  and the binary answers `weval 0.5.1`.
  So `strip: 1` and `filter` still select the one executable out of the release archive,
  and tar 8 still applies the archive's mode.

Tradeoffs:

- The bytes that run are not the bytes weval published.
  `pnpm-lock.yaml` records the patch hash beside the version,
  so the graph names a modified dependency,
  and a review of weval has to read the patch as well as the tarball.
- The patch is pinned to `0.5.1`.
  A later weval release leaves the entry pointing at a version pnpm no longer installs,
  and its own tar reading may have changed shape as well.
  Run `pnpm install` after a weval bump and read what it says about the patch
  before keeping it.
- The override moves weval off the range it declares (`^7.5.19`),
  so a future tar 8 minor that changes `extract` again arrives through it.
  The lock pins the exact resolution,
and `--frozen-lockfile` keeps it there.

Removal:
weval's own repository already holds the fix and only a release is missing
(see "Upstream filing decision").
Drop both entries when `@bytecodealliance/weval` 0.5.2 or later resolves:
`@fastly/js-compute@4.4.2` asks for `^0.5.1`,
so a normal dependency update picks it up.

## What does not work

- **Overriding only tar,
without the patch.**
  This is the failure this record is about,
measured twice:
  through `pipeline`
  (`TypeError [ERR_MISSING_ARGS]: The "streams" argument must be specified`,
  when the promise is not awaited) and through the awaited call (`TypeError: extract needs input or file`).
- **Any tar 7 release.**
  No 7.x clears the advisories.
  The 19 open alerts carry six ranges,
  all ending below 8.0.0 or below 8.0.2,
  with first patched versions 8.0.0 and 8.0.2:
  `< 8.0.0` (9 alerts),
  `>= 7.5.22, < 8.0.0` (4),
  `>= 7.5.5, < 8.0.0` (3),
  `>= 7.5.0, < 8.0.0` (1),
  `>= 7.0.0, < 8.0.0` (1) and `< 8.0.2` (1).
  The newest 7.x published is 7.5.24.
- **Removing weval from the graph** (`'@bytecodealliance/weval': '-'`).
  `@fastly/js-compute`'s `dist/getWevalPath.js:2` imports it statically,
  so the compiler fails at module load,
not at the weval call.
- **`js-compute-runtime --disable-aot`.**
  It swaps the weval step for wasmtime's wizer,
  so the tar call is never made,
  but the static import stays,
  the AOT step the deployed artifact goes through changes,
  and weval and tar stay in the lock with the advisories still open.
  It answers neither half of the problem.
- **Waiting for `@fastly/js-compute` to move off weval.**
  4.4.2 is the newest release
  (2026-12-02T20:06Z,
registry metadata read 2026-12-03),
  and it asks for `@bytecodealliance/weval: ^0.5.1`.

## Upstream filing decision

**Nothing to file.**
Upstream has fixed this and has not released the fix yet.
`bytecodealliance/weval` pull request 39,
"Remove vulnerable node-tar dependency from the npm downloader",
was merged on 2026-12-02T17:42:26Z and replaces node-tar with `@napi-rs/tar` 1.1.3 in `npm/weval/archive.js`,
`npm/weval/index.js`,
`npm/weval/package.json` and its lock.
Its own body ends:
"A 0.5.2 npm release would let downstream consumers drop their temporary pins."
The newest published npm release is 0.5.1 (2026-10-12T21:28:51Z),
read from the registry on 2026-12-03,
so this record's override and patch are exactly that temporary pin.

Searches run on 2026-12-03:

- `gh search issues --repo bytecodealliance/weval tar` returned two,
neither this bug:
  #38 (open,
per-platform binary packages) and #29 (closed,
the earlier `decompress` vulnerability that PR 32 answered by moving to node-tar).
- `gh pr list --repo bytecodealliance/weval --state all --search tar` returned #40 (open,
checksums for downloaded releases),
  #39 (merged,
this fix),
  #32 (merged,
tar replacing `decompress`),
  #34 (release 0.5.0),
  #30 (closed) and #12 (merged).
- `gh search issues --repo fastly/js-compute-runtime tar` returned #1552 and #289,
both closed and unrelated.
- `.out-of-scope/` holds no entry for node-tar,
weval or an archive extractor.

The six-constraint check,
walked for the record:

1. It is upstream's fault:
   weval's call was written against node-tar 7's API,
   and upstream has since rewritten it (PR 39),
   so the defect is theirs and already owned.
2. Could upstream fix it:
   they did.
3. Are they supporting this use case:
   the downloader is the package's own install path,
not an edge case.
4. Would the repository welcome a contribution:
   not reached,
because there is nothing left to contribute.
5. Will they fix it:
   merged,
awaiting a release.
6. Has a minimal fix been prototyped:
   yes,
this repository's patch,
verified in section `Upstream filing decision`,
   and upstream's own fix is the better one and is the one to wait for.

No GitHub issue,
comment or pull request was opened,
and none should be:
a report of a fixed-but-unreleased bug adds nothing to PR 39.
