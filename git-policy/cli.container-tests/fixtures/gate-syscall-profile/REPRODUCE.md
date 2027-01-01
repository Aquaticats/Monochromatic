# Reproducing the gate syscall profile fixtures

Run from the repository root.

## Live TypeScript unit test

```sh
# package/git-policy/cli.container-tests/fixtures/gate-syscall-profile/REPRODUCE.md
node --no-warnings package/git-policy/cli/bin/native-gate-syscall-profile.unit.test.ts
```

## Recheck the pure fixture cases

This reads only the checked-in fixture and the TypeScript sources.
It skips the `syscall-profile-for-containers` cases,
which need the disposable fake `podman` program and evidence directory the capture probe used.
It exits zero only when every replayed case matches the live TypeScript functions.

```sh
# package/git-policy/cli.container-tests/fixtures/gate-syscall-profile/REPRODUCE.md
node --input-type=module-typescript --no-warnings -e '
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const dir = join(root, "package/git-policy/cli.container-tests/fixtures/gate-syscall-profile");
const rules = await import(pathToFileURL(join(root, "package/git-policy/cli/bin/native-gate-syscall-profile-the-profile-rules.ts")).href);
const profile = await import(pathToFileURL(join(root, "package/git-policy/cli/bin/native-gate-syscall-profile.ts")).href);
const fixture = JSON.parse(await readFile(join(dir, "cases.json"), "utf8"));
const profileTextOf = async (input) => typeof input.profileFile === "string"
  ? await readFile(join(dir, input.profileFile), "utf8")
  : input.profileText;
const outcomeOf = (fn) => {
  try { return { ok: true, value: fn() }; }
  catch (error) { return { ok: false, error }; }
};
const assertRefusal = (outcome, expected) => {
  assert.equal(outcome.ok, false);
  assert.equal(outcome.error.name, expected.errorName);
  if (expected.message.includes("<json-error>")) {
    const [prefix] = expected.message.split("<json-error>");
    assert.ok(outcome.error.message.startsWith(prefix));
  }
  else assert.equal(outcome.error.message, expected.message);
};
const pretty = (value) => `${JSON.stringify(value, undefined, "\t")}\n`;
let checks = 0;
for (const c of fixture.cases) {
  const input = c.input;
  if (c.operation === "constants") {
    assert.deepEqual([...profile.theCallsTheMountSweepAsks], c.expected.theCallsTheMountSweepAsks);
    assert.equal(profile.statmountAllowedVariable, c.expected.statmountAllowedVariable);
    assert.equal(rules.theCallsAsOneLineNamesThem, c.expected.theCallsAsOneLineNamesThem);
    assert.equal(rules.podmanQueryDeadlineMilliseconds, c.expected.podmanQueryDeadlineMilliseconds);
    assert.equal(rules.thisFile, c.expected.thisFile);
  }
  else if (c.operation === "parsed-json") {
    const result = rules.parsedJson(input.text);
    if (c.expected.kind === "read") {
      assert.equal(result.kind, "read");
      assert.equal(pretty(result.value), c.expected.text);
    }
    else {
      assert.equal(result.kind, "unread");
      assert.ok(result.said.length > 0);
    }
  }
  else if (c.operation === "is-reported-security") {
    assert.equal(rules.isReportedSecurity(input.value), c.expected.result);
  }
  else if (c.operation === "in-alphabetical-order") {
    assert.deepEqual([...rules.inAlphabeticalOrder({ names: input.names, name: input.name })], c.expected.names);
  }
  else if (c.operation === "parsed-profile") {
    const text = await profileTextOf(input);
    const outcome = outcomeOf(() => rules.parsedProfile({ profileText: text, profilePath: input.profilePath }));
    if ("errorName" in c.expected) assertRefusal(outcome, c.expected);
    else {
      assert.equal(outcome.ok, true);
      assert.equal(pretty(outcome.value), c.expected.text);
    }
  }
  else if (c.operation === "mount-family-rule" || c.operation === "added-to-rule" || c.operation === "derived-seccomp-profile") {
    const text = await profileTextOf(input);
    const outcome = outcomeOf(() => {
      if (c.operation === "derived-seccomp-profile") {
        return profile.derivedSeccompProfile({ profileText: text, profilePath: input.profilePath });
      }
      const parsed = rules.parsedProfile({ profileText: text, profilePath: input.profilePath });
      const rule = rules.mountFamilyRule({ profileText: parsed, profilePath: input.profilePath });
      if (c.operation === "mount-family-rule") return rule;
      return rules.addedToRule({ parsed, replaced: rule, names: input.names });
    });
    if (c.expected.errorName !== undefined) assertRefusal(outcome, c.expected);
    else {
      assert.equal(outcome.ok, true);
      if (c.operation === "derived-seccomp-profile") {
        assert.equal(outcome.value.text, c.expected.text);
        assert.deepEqual([...outcome.value.added], c.expected.added);
      }
      else assert.equal(pretty(outcome.value), c.expected.text);
    }
  }
  else if (c.operation === "syscall-profile-for-containers") continue;
  else throw new Error(`unhandled operation ${c.operation}`);
  checks += 1;
}
console.log(`replayed ${checks} pure cases of ${fixture.cases.length}`);
'
```
