# Reproducing the rented commit source fixtures

Run all steps from the repository root with Node 26.
Use a disposable directory under `$HOME/temp/agent` and create `home`,
`runtime`,
`tmp` and the four `XDG_` folders inside it.
Unset `DBUS_SESSION_BUS_ADDRESS` for every Node and Git command.

## Capture steps

1. Make the disposable fixture directory and its `home`,
   `runtime`,
   `tmp`,
   `cache`,
   `config`,
   `data` and `state` folders.
2. Write a disposable executable `git` first on the capture `PATH` for the injected-Git group.
   It reads `FAKE_GIT_SCENARIO_FILE`,
   checks that the first two arguments are `-C` and the scripted root,
   looks up the remaining words in the scripted answers array by exact JSON equality,
   prints the scripted standard output and exits with the scripted status.
3. Give the capture process the disposable `HOME`,
   `XDG_RUNTIME_DIR` and `XDG_` folders,
   `GIT_CONFIG_GLOBAL=/dev/null`,
   `GIT_CONFIG_NOSYSTEM=1`,
   and a `PATH` with the disposable Node folder and `/usr/bin:/bin`.
4. Import the TypeScript modules by `file://` URL from `package/git-policy/cli/bin`.
5. Capture the cases of each group:
   - address and checkout text cases call the exported functions directly;
   - injected-Git cases set `FAKE_GIT_SCENARIO_FILE` to a scenario file built from the case `input.answers`,
     prepend the stand-in folder to that process's `PATH`,
     and call the exported async function;
   - repository cases create throwaway bare and checkout repositories with plain `git`,
     isolate `HOME`,
     `XDG_RUNTIME_DIR` and `GIT_CONFIG_GLOBAL`,
     unset `DBUS_SESSION_BUS_ADDRESS`,
     and replace the disposable root,
     bare path and commit hash with `<root>`,
     `<bare>` and `<commit>`;
   - shell-run cases write `commitFetchScriptOf` output from the TypeScript function and run it with `sh -c`
     against a `file://` bare remote with the same isolated environment.
6. Write each JSON file with two-space indentation and one trailing newline.
7. Run the whole capture twice into two separate disposable directories and run `diff -r` on the two outputs.
   The expected result is no differences.

## Recheck of the pure text cases

This checks the address,
environment,
checkout line and push-command cases against the live TypeScript.
It needs no stand-in Git and no repository.

```sh
# package/git-policy/cli.container-tests/fixtures/rented-commit-sources/REPRODUCE.md
node --input-type=module-typescript --no-warnings -e '
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const bin = "./package/git-policy/cli/bin/";
const load = (name) => import(pathToFileURL(process.cwd() + "/" + bin + name).href);
const address = await load("native-rented-commit-address.ts");
const checkout = await load("native-rented-commit-checkout.ts");
const remote = await load("native-rented-commit-remote.ts");
const base = "package/git-policy/cli.container-tests/fixtures/rented-commit-sources";
const addressCases = JSON.parse(await readFile(`${base}/address-cases.json`, "utf8"));
for (const c of addressCases.cases) {
  const got = c.name.startsWith("isFullCommitHashOf:")
    ? { ok: true, value: address.isFullCommitHashOf(c.input) }
    : { ok: true, value: address.anonymousRemoteUrlOf(c.input) };
  assert.deepEqual(got, c.outcome, c.name);
}
const checkoutCases = JSON.parse(await readFile(`${base}/checkout-script-cases.json`, "utf8"));
for (const c of checkoutCases.cases) {
  if (c.name.startsWith("commitCheckoutLinesOf:")) {
    assert.deepEqual(checkout.commitCheckoutLinesOf(c.input), c.outcome.value, c.name);
  } else if (c.name.startsWith("commitFetchScriptOf:{")) {
    assert.equal(checkout.commitFetchScriptOf(c.input), c.outcome.value, c.name);
  } else if (c.name === "anonymousGitEnvironmentLinesOf") {
    assert.deepEqual([...checkout.anonymousGitEnvironmentLinesOf()], c.outcome.value, c.name);
  } else if (c.name === "anonymousGitEnvironmentUnsetLineOf") {
    assert.equal(checkout.anonymousGitEnvironmentUnsetLineOf(), c.outcome.value, c.name);
  } else if (c.name.startsWith("pushCommandOf:")) {
    assert.equal(remote.pushCommandOf(c.input), c.outcome.value, c.name);
  }
}
console.log("rented commit source text fixtures match");
'
```

The remaining groups are replayed by the Rust nextest fixtures in `tests/rented_commit_sources_fixtures.rs`.
Those tests read the committed JSON directly and never regenerate the oracle.
