# Round 093 of 098 documentation issues with verdicts and loss classes

This file records what a review of the twenty open `documentation` issues of round 093 of 098 found in the tree at `origin/main` commit `0f342f5639` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

Holds: 20.
No longer holds: 0.
Cannot tell: 0.

## Entries

### Issue 6016

Verdict:
`holds`.
Evidence:
`package/mvm/cli/rolldown.node.config.ts:147` reads `` `node:fs/promises`/`node:path`/`node:child_process` and ``,
`:148` reads `TODO: deprecate Optique`,
and `:149` reads `the bin uses @optique/run, so the bundle is node-only.`,
so the marker still splits the module TSDoc sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The spliced marker garbles one source comment and misleads nobody about how the build behaves.

### Issue 6017

Verdict:
`holds`.
Evidence:
`package/mvm/cli/src/cloud-init.ts:173` reads `Windows guests return undefined because they do not use cloud-init.`,
`:176` reads `guest config for distro-specific cloud-init, and whether this is for template creation`,
and `:188` reads `@returns Absolute path to the generated seed ISO, or undefined for Windows guests`,
while `:211` declares `Promise<string | typeof NO_SEED_ISO>` and `:222` reads `return NO_SEED_ISO;`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer following the documented `undefined` return contract handles the `NO_SEED_ISO` symbol as a path.

### Issue 6018

Verdict:
`holds`.
Evidence:
`package/mvm/cli/src/cli.ts:75` reads `TODO: deprecate Optique`,
the first line of the TSDoc at `:74`.
`:142` reads the same marker as the first line of the TSDoc at `:141`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The marker sits in two declaration comments and misleads nobody about the CLI.

### Issue 6024

Verdict:
`holds`.
Evidence:
`package/pi-plugin/terminal-title/src/title-builder.ts:70` reads `@returns formatted title body without prefix`,
`:72` reads `selected registry formatter behavior against tool arguments`,
and `:74` reads `@example`,
so the untagged fragment remains inside the `titleForTool` TSDoc.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The orphaned fragment is leftover comment text and misleads nobody about the title output.

### Issue 6025

Verdict:
`holds`.
Evidence:
`package/rgffplay/cli/README.md:67` reads `` Bun's `child_process.spawn` does not preserve TTY characteristics even with `stdio: 'inherit'` ``
in prose,
while `package/rgffplay/cli/src/index.ts:1` reads `#!/usr/bin/env node`,
`:19` reads `import spawn, { SubprocessError, } from 'nano-spawn';`,
and `package/rgffplay/cli/mise.toml:3` reads `` run = "node src/index.ts" ``.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader seeking the cause is sent to a runtime the package does not use and must check the source for the real one.

### Issue 6030

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher/src/index.ts:54` reads `matcher(['foo', 'bar', 'moo'], ['*oo', '!foo']);` above the object-taking declaration at `:58`,
`:120` reads `isMatch('unicorn', 'uni*'); // => true` above `:124`,
`package/upstream-fork/matcher/src/errors.ts:24` and `:71` call `matcher(1, 'a',)` and `matcher('a', 1,)`,
and `package/upstream-fork/matcher/src/case-fold.ts:239` calls `foldCase('Unicorn', false)`
above the object-taking declaration at `:243`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Anyone copying the examples gets an empty matcher list or a thrown `foldCase` call instead of the shown outcomes.

### Issue 6031

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/README.md:36` to `:44` lists five outcomes ending `or a plain TypeError),`,
`never another failure mode.`,
while `package/upstream-fork/p-map/src/p-map-keyed.ts:414` reads `throw new InvalidKeyedInputError(input,);`
and `package/upstream-fork/p-map/src/errors.ts:219` declares `InvalidKeyedInputError extends TypeError`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the completeness claim must search the source to learn the missing keyed error class.

### Issue 6035

Verdict:
`holds`.
Evidence:
`package/vmsync/cli/HANDOVER.md:131` reads `<table>`,
with rows through `:176` ending at `</table>`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The HTML table breaks rule `MD5` and misleads nobody about the moved files.

### Issue 6036

Verdict:
`holds`.
Evidence:
`package/vmsync/cli/HANDOVER.md:35` reads `pushes tsdown bundle via virtiofs,`,
`:118` reads `` - `tsdown.node.config.ts`: ``,
and `:126` reads `added @monochromatic-dev/config-tsdown,`,
with no note naming the current `rolldown.node.config.ts`;
`package/vmsync/cli/src/lifecycle.expensive.unit.test.ts:8` reads `Uses mvm to create ephemeral VMs, pushes the tsdown-bundled vmsync`,
and `:213` and `:406` still call it the tsdown bundle,
while `package/vmsync/cli/package.json:12` names `@monochromatic-dev/config-rolldown`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the old file and package names must search for the renamed rolldown config and package.

### Issue 6037

Verdict:
`holds`.
Evidence:
`package/vmsync/cli/README.md:1` still reads `# cli-vmsync`,
while `package/vmsync/cli/package.json:3` reads `"name": "@monochromatic-dev/vmsync-cli",`
with no note giving the new name.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The README title is a stale name with no instruction or path broken for its reader.

### Issue 6038

Verdict:
`holds`.
Evidence:
`package/watch-restart/cli/src/hash-cache.ts:51` reads `Files above this size return null`,
`:74` shows `if (hash !== null) cache.set({ path: '/abs/path/to/index.ts', hash, });`,
and `:111` reads `Returns null when the file's size exceeds the configured maxHashSize;`,
while `:123` reads `@returns sha256 hex string, or OVERSIZED when the file is too large`,
`:135` declares `Promise<string | typeof OVERSIZED>`,
and `:142` reads `return OVERSIZED;`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer following the examples treats the `OVERSIZED` sentinel as a hash and stores a symbol in the cache.

### Issue 6046

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/no-policy-switch.unit.test.ts:41` reads `Locates the OpenSnitch daemon config for the rule maintenance command only.`,
and `:42` reads `Locates the OpenSnitch firewall config for the rule maintenance command only.`,
while `package/wg/cli-quicker/src/tunnel.ts:329` calls `installOpenSnitchEndpointAllowance`,
`package/wg/cli-quicker/src/tunnel-cleanup.ts:50` calls `removeOpenSnitchEndpointAllowance`,
`package/wg/cli-quicker/src/opensnitch.ts:76` and `:237` call `resolveOpenSnitchPath`,
and `package/wg/cli-quicker/src/opensnitch-daemon-config.ts:103` and `:213` read the two environment names.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reviewer trusting the record must trace the tunnel callers to find the real blast radius of the two overrides.

### Issue 6051

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/tunnel-table.ts:322` reads `Mutable scan cursor over safe preference range.`
in a TSDoc block directly above another block at `:325` reading `Earliest existing positive rule priority that bypass must precede.`,
which sits above `earliestUsed` at `:327`,
while the cursor itself is declared at `:348` under the comment at `:346`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The orphaned TSDoc block breaks rule `TD2` and misleads nobody about the preference calculation.

### Issue 6052

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/tunnel-bypass-state.unit.test.ts:298` reads `Fresh operating-system temporary path.`,
while `:300` to `:302` builds the path with `mkdtemp(join(`
and `scratchRoot(),`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the comment reasons about `/tmp` lifetime and must inspect the helper to learn the harness scratch root.

### Issue 6053

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/doc/troubleshooting/node-runtime-watcher-upgrade.md:92` cites `tunnel-bypass-watch-service.ts:94` as the current gate location
and `:112` cites `tunnel-bypass-watch-service.ts:311`,
while `package/wg/cli-quicker/src/tunnel-bypass-watch-service.ts:63` and `:285` hold the `readLinuxProcessIdentity` calls,
`:116` declares `stopBypassWatcher`,
and `:288` holds the `processArgumentsMatch` check.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the fix must search the file for the moved lines because the cited lines no longer hold them.

### Issue 6056

Verdict:
`holds`.
Evidence:
`doc/planning/agents-cannot-load-the-host.md:50` reads `1.  **The rule did not bind.**`,
`:81` reads `- **A:` with its closer on `:82` as `guardrail hook rules** (in this repo).`,
`:103` reads `- **B:` with its closer on `:104`,
`:120` reads `- **C:` with its closer on `:121`,
`:133` reads `- **D:` with its closer on `:134`,
and `:139` reads `- **E:` with its closer on `:140`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bold-label bullets and split delimiters break rules `MD6` and `MD8` and mislead nobody about the content.

### Issue 6058

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-merge-with-staged-index.md:64` reads `"Refused" means exit status 2 (or 1 for a fast-forward) with the message above and nothing changed.`,
and `:153` reads `and the alternative below is implemented.`.
The case list pointer at `:157` now names `Measurements: what native Git refuses`,
so two of the four sites remain.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining relative pointers break rule `WR5` while their targets stay findable in the same document.

### Issue 6059

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-commit-timeouts.md:198` reads `The earlier sentence "flags included,`,
continuing at `:199` with `exactly as in Git's partial commit" was wrong about the commit result and is withdrawn.`,
and `:409` reads `fixed above.`.
The query-children pointer at `:262` now names `Where a commit's wall-clock went` after commit `1d25c2a1e6`,
so two of the three sites remain.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining relative pointers break rule `WR5` while their targets stay findable in the same document.

### Issue 6060

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-no-self-invocation-dispatcher.md:80` leads with `- **A shell entry that execs git hook run**:`,
and `:83` leads with `- **Git runs the configured hooks in the shadow under a lock the wrapper holds around the commit**:`,
so the rejected options still stand as bold-label bullets.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bold-label bullets break rule `MD6` and mislead nobody about the rejected options.

### Issue 6062

Verdict:
`holds`.
Evidence:
Prose lines still pass 120 characters outside fenced blocks,
for example `doc/planning/file-enforcer-rust-cutover.md:171` (122 characters) reads `and runs file-enforcer check and mpm-shadow install --lockfile-only --frozen-lockfile on a copy of the repository.`,
`:257` (137 characters) reads `run = "node package/file-enforcer/core/src/toolchain/sync.ts" becomes the task toolchain:install with run = "mpm-shadow install".`,
and `:612` (128 characters) reads `for example # Generated by @monochromatic-dev/config-pnpr (mise run //package/config/pnpr:generate:config); edit its source.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The overlong lines break rule `MD1` and mislead nobody about the instructions.
