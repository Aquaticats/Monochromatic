# Reproducing the machine preparation fixtures

Run from the repository root on Node 26.

## Capture steps

1. Make a disposable folder under `${HOME}/temp/agent` with
   `home`,
   `runtime`,
   `tmp`,
   `cache`,
   `config`,
   `data` and `state`,
   all private to the account.
2. Unset `DBUS_SESSION_BUS_ADDRESS`;
   set `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR`,
   `XDG_CACHE_HOME`,
   `XDG_CONFIG_HOME`,
   `XDG_DATA_HOME`,
   `XDG_STATE_HOME`,
   `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1` for the capture process.
3. Import the listed TypeScript modules by `file://` URL with Node's type stripping and call
   every exported pure function on the inert inputs recorded in `scripts.json`,
   `pid-namespace-controls.json` and `gate-images.json`.
4. Create disposable roots for `repositoryRootEntries` with both,
   current-only,
   earlier-only and no settings file;
   replace each root path by `<case>` in the recorded entries.
5. Create a disposable checkout with `git init --quiet --initial-branch=main .`,
   write `tracked.txt` and `untracked.txt`,
   and add only `tracked.txt`.
   Call `trackedNamesOf` on it and on a folder holding only `a-file.txt`.
6. Put disposable Node stand-ins named `tar` and `mvm` first on `PATH`.
   Both append one JSON line holding `program` and `args` to `CAPTURE_CALLS_FILE` and exit zero.
   Set `MVM_BACKEND=libvirt`.
   Call `pushTheWorktreeSnapshot` with a disposable log folder and the repository root,
   then `pushTheGateSnapshot` with disposable log and checkout folders.
   Record the calls with disposable paths replaced by `<case>` and `<repo>`,
   the list file text and mode,
   and the empty log files and their modes.
7. Call `rentedSnapshotEntries` on the repository root and record its entries with the repository root
   replaced by `<repo>`.
8. Write each JSON file with two-space indentation and one trailing newline,
   then write `index.json` with the source,
   test and dependency digests and each fixture's digest and byte length.
9. Run the whole capture twice into separate disposable output folders and run `diff -r` on them.
   The expected result is no differences.

The capture generator is not committed.

## Pure text recheck

This rechecks the script,
downloaded release line,
PID-namespace control word and gate image bounds cases against the live TypeScript.
It needs no stand-in program and no repository.

```sh
# repository root
node --input-type=module-typescript --no-warnings -e '
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const bin = "./package/git-policy/cli/bin/";
const load = (name) => import(pathToFileURL(process.cwd() + "/" + bin + name).href);
const base = "package/git-policy/cli.container-tests/fixtures/machine-preparation";
const scripts = JSON.parse(await readFile(`${base}/scripts.json`, "utf8"));
const downloaded = await load("native-rented-machine-preparation-downloaded-releases.ts");
const prepare = await load("native-rented-machine-prepare.ts");
const gatePrepare = await load("native-rented-gate-prepare.ts");
const gateScript = await load("native-rented-gate-script.ts");
const pid = await load("native-rented-gate-pid-namespace-controls.ts");
const pidWords = await load("native-rented-gate-pid-namespace-controls-the-control-words.ts");
const gateImages = await load("native-rented-gate-images.ts");
const pins = scripts.fixturePins;
assert.deepEqual(scripts.downloadedReleaseLines.gitManualPagesLines, [...downloaded.gitManualPagesLinesOf()]);
assert.deepEqual(scripts.downloadedReleaseLines.gitLfsLines, [...downloaded.gitLfsLinesOf()]);
assert.deepEqual(scripts.downloadedReleaseLines.pnpmLines, [...downloaded.pnpmLinesOf(pins.pnpm)]);
assert.deepEqual(scripts.downloadedReleaseLines.pantsLines, [...downloaded.pantsLinesOf(pins.pants)]);
assert.deepEqual(scripts.downloadedReleaseLines.launcherLines, [...downloaded.launcherLinesOf()]);
assert.deepEqual(scripts.downloadedReleaseLines.opensshLines, [...downloaded.opensshLinesOf()]);
assert.equal(scripts.prepareScript, prepare.prepareScriptOf({ pins }));
assert.equal(scripts.gatePreparationScript, gatePrepare.gatePreparationScriptOf({ pins }));
for (const c of scripts.lineAsTheAccountCases) assert.equal(gateScript.lineAsTheAccount({ line: c.input }), c.expected);
for (const c of scripts.checkSourceNameCases) assert.equal(gateScript.checkSourceNameOf({ task: c.input }), c.expected);
for (const c of scripts.gateTreeCases) assert.deepEqual([...gateScript.gateTreeLinesOf(c.input)], c.expected);
for (const c of scripts.gateScriptCases) assert.equal(gateScript.gateScriptOf(c.input), c.expected);
for (const c of scripts.checksScriptCases) assert.equal(gateScript.checksScriptOf(c.input), c.expected);
const pidFixture = JSON.parse(await readFile(`${base}/pid-namespace-controls.json`, "utf8"));
for (const c of pidFixture.reasonCases) assert.equal(pid.theCallsOwnReason({ output: c.input }), c.expected);
for (const c of pidFixture.outcomeCases) assert.deepEqual(pid.outcomeOf(c.input), c.expected);
for (const c of pidFixture.controlsRanLineCases) assert.equal(pidWords.controlsRanLineOf({ passed: c.passed }), c.expected);
for (const c of pidFixture.controlsRanCountCases) assert.deepEqual(pidWords.controlsRanCountOf({ text: c.input }), c.expected);
assert.deepEqual([...pidWords.stepEnvironmentWords()], pidFixture.stepEnvironmentWords);
for (const c of pidFixture.controlProgramWords) {
  const control = pidWords.PID_NAMESPACE_CONTROLS[c.input.controlIndex];
  assert.deepEqual(pidWords.controlProgramWordsOf({ control, runAsRoot: c.input.runAsRoot }), c.expected);
}
const images = JSON.parse(await readFile(`${base}/gate-images.json`, "utf8"));
assert.deepEqual(JSON.parse(JSON.stringify(gateImages.gateBoundsForThisRun())), images.gateBounds);
for (const c of images.containerBoundsCases) {
  const before = process.env.CONTAINER_LIMIT_DISK_WEIGHT;
  if (c.input.diskWeightSwitch === "off") process.env.CONTAINER_LIMIT_DISK_WEIGHT = "off";
  else delete process.env.CONTAINER_LIMIT_DISK_WEIGHT;
  const actual = gateImages.containerBoundsOf({ syscallProfile: images.syscallProfile, includeDiskWeight: c.input.includeDiskWeight });
  if (before === undefined) delete process.env.CONTAINER_LIMIT_DISK_WEIGHT;
  else process.env.CONTAINER_LIMIT_DISK_WEIGHT = before;
  assert.deepEqual(actual, c.expected, c.name);
}
console.log("machine preparation text fixtures match");
'
```

The snapshot and Git cases are replayed by the Rust nextest fixtures in
`tests/remote_prepare_fixture_tests.rs`.
Those tests read the committed JSON directly and never regenerate the oracle.
