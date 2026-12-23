# Reproducing the gate scope fixtures

The fixtures were captured from the TypeScript tree at commit `2d62fe86f14607f7458401a242d814985ab8f450`.

## Capture steps

1. Create a scratch folder under `$HOME/temp/agent` with mode `700`.
2. For pure cases,
   import the TypeScript modules with `node --input-type=module-typescript --no-warnings`
   and write each operation's JSON result.
   For local stamp cases,
   run one Node child per fixed time zone with `TZ` set.
   For filesystem cases,
   create disposable folders under the scratch root and record paths with the root replaced by `<root>`.
3. For CLI and direct start cases,
   write a disposable native stand-in named `systemd-run` into a scratch `fake-bin` folder
   and put it first on the child `PATH`.
   Create disposable Git checkouts under the scratch root with plain `git`,
   isolated `HOME` and `XDG_RUNTIME_DIR`,
   and `DBUS_SESSION_BUS_ADDRESS` unset.
   Record the stand-in calls as JSON lines.
4. For replaced image cases,
   write a disposable fake `podman` in the scratch folder and record its argument arrays.
5. Run the whole capture into two separate output folders with separate scratch folders.
   Compare them with `diff -r`;
   both runs must be byte identical.
6. Copy one run's JSON files into this folder.
   The capture generator stays in scratch and is not committed.

## Rechecking the pure unit cases

The committed `unit.json` can be checked without a build for the unit constants,
shell command,
arguments,
labels and names:

```sh
# repository root
node --input-type=module-typescript --no-warnings -e '
import { readFile } from "node:fs/promises";
import { gateTask, gateExitStatusMarker, gateUnitArguments, gateUnitShellCommand } from "./package/git-policy/cli/bin/native-gate-unit.ts";
import { gateLabelOnMainTip, gateLabelProblems, gateLabelStem, gateUnitName, gateUnitNamePrefix } from "./package/git-policy/cli/bin/native-gate-unit-name.ts";
const data = JSON.parse(await readFile("package/git-policy/cli.container-tests/fixtures/gate-scope/unit.json", "utf8"));
const operations = {
  "unit-constants": () => ({ gateTask, gateExitStatusMarker, gateUnitNamePrefix }),
  "gate-unit-shell-command": (input) => ({ shellCommand: gateUnitShellCommand(input) }),
  "gate-unit-arguments": (input) => ({ arguments: gateUnitArguments(input) }),
  "gate-label-problems": (input) => ({ problems: gateLabelProblems(input) }),
  "gate-unit-name": (input) => ({ unit: gateUnitName(input) }),
  "gate-label-stem": (input) => ({ stem: gateLabelStem(input) }),
  "gate-label-on-main-tip": (input) => {
    const label = gateLabelOnMainTip(input);
    return { label, problems: gateLabelProblems({ label }) };
  },
};
for (const c of data.cases) {
  if (!operations[c.operation]) continue;
  const got = operations[c.operation](c.input);
  if (JSON.stringify(got) !== JSON.stringify(c.expected)) throw new Error(`drift ${c.name}`);
}
console.log("unit fixtures match");
'
```

The CLI,
filesystem,
retention and runner cases need the disposable fake programs and scratch folders described in the capture steps;
the reference outputs are the JSON expected values in this folder.
