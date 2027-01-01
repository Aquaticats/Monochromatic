# OpenSnitch 1.8.0 auto-reject rules block toolchain updates until a precedence allow covers the install roots

## Symptom

With `DefaultAction = allow` in `/etc/opensnitchd/default-config.json`,
the OpenSnitch UI still decides each unknown program.
When nobody answers the prompt,
the UI's timeout action is the configured default,
and the answer is saved as an exact-path rule named `reject-always-simple-<path>`.
A toolchain update then fails at the network level the first time a program at a new path connects.
The failing connect reports `os error 103` (`ECONNABORTED`).
New versions install into new directories,
so every update creates new paths.
Measured in `/etc/opensnitchd/rules` on 2026-10-31:
reject rules for old mise-era installs (`mise-installs-node-26-10-0-bin-node`,
`zig-0-15-2-zig`,
`git-lfs`,
`rclone`,
`/opt/mise`),
and for two agent worktree builds
(`.claude/worktrees/agent-.../package/file-enforcer/cli/target/debug/file-enforcer` and
`.../browserslist/core-rust/target/debug/monochromatic-browserslist`),
which made an agent's network test fail.

## Root cause

### A non-precedence allow never beats a matching reject

OpenSnitch 1.8.0 selects the rule in `daemon/rule/loader.go`,
tag `v1.8.0`:

- `sortRules` (lines 369 to 377) collects the enabled rules and sorts their names with `sort.Strings`,
  a bytewise sort.
- `FindFirstMatch` (lines 497 to 515) walks that order.
  It keeps the last matching rule,
  and returns at once when a matching rule is a `reject`,
  a `deny`,
  or has `precedence: true`.

Consequences:

- An allow rule without `precedence` loses to any matching reject or deny,
  whatever its name.
  The coordinator's earlier repair of the rustup path,
  `allow-always-simple-var-home-user-cargo-bin-rustup`,
  is a non-precedence allow;
  it takes effect only while no reject rule exists for that path,
  and the rules directory lists none today.
- A precedence allow named after the reject loses to it,
  because the reject is reached first and ends the walk.
- A precedence allow named before the reject wins.
  The daemon saves prompt answers as `reject-always-simple-*`,
  `deny-always-simple-*` and `allow-always-simple-*`,
  all starting with a letter,
  so a `000-` prefix sorts first.
  The host already follows this convention with `000-allow-cargo.json` and `000-allow-localhost.json`.

The GUI sends the saved rule without `precedence` (`ui/opensnitch/dialogs/prompt/__init__.py`,
`_send_rule`),
so an auto-saved reject is never a precedence rule.

### Live reload handles only Write and Remove

`liveReloadWorker` (lines 457 to 490) acts on `fsnotify.Write` for `*.json` by loading the rule,
and on `fsnotify.Remove` by unloading it.
A file renamed into place raises `Create` only and is ignored until the daemon restarts.
Moving a file out of the directory raises a rename event,
not `Remove`,
so the rule stays loaded.
The rule key is the JSON `name`,
while `deleteRule` derives the name from the file name,
so a file must be named `<name>.json`.

### Case-insensitive patterns are lowercased before compiling

`Operator.Compile` in `daemon/rule/operator.go` lowercases `Data` when `sensitive` is false,
then compiles it.
`[A-Z]` becomes `[a-z]` and `\S` becomes `\s`,
and `~/Monochromatic` would only match lowercase input.
A rule that fails to compile is logged and skipped.

## Verified workarounds

`wg-quicker opensnitch-rules apply` writes three precedence allow rules named
`000-allow-monochromatic-toolchain-install-roots`,
`000-allow-monochromatic-toolchain-exposure-links` and `000-allow-monochromatic-toolchain-rust-tools`,
each a case-sensitive RE2 expression on `process.path`.
See [wg-quicker README](../../package/wg/cli-quicker/README.md#opensnitch-toolchain-allowance).

## Verification

The daemon could not be built or run in the session that wrote this record,
so selection was verified two ways:

- By reading `loader.go` and `operator.go` at the `v1.8.0` tag
  (cloned with `gh repo clone evilsocket/opensnitch ... -- --depth 1 --branch v1.8.0`).
- By a model of `FindFirstMatch` in `package/wg/cli-quicker/src/fixture.toolchain-rules.ts`,
  exercised in `opensnitch-toolchain-rules.unit.test.ts`.
  It shows that an auto-saved reject loses to the generated allowance,
  that a non-precedence allow named `000-` loses to the reject,
  and that a precedence allow named `zzz-` loses to it too.
  A model written from the same reading proves the reading consistent,
  not the daemon correct.

After applying the rules to the live host,
confirm with the daemon log:
`Ruleset changed due to 000-allow-monochromatic-toolchain-...json, reloading` for each file,
and no `compil` warning.

## What does not work

- Renaming a temporary file over a rule file:
  the daemon sees `Create` and keeps the old rule.
- A non-precedence allow with a `000-` name:
  the auto-saved reject still ends the walk first.
- A precedence allow with a name that sorts after `reject-`:
  the reject is reached first.
- A case-insensitive pattern containing uppercase letters or class escapes.

## Sources

- OpenSnitch `daemon/rule/loader.go` and `daemon/rule/operator.go`,
  tag `v1.8.0`.
- OpenSnitch wiki,
  [Rules](https://github.com/evilsocket/opensnitch/wiki/Rules#rule-precedence),
  section Rule precedence.

## Chromium build pre-allowance at 2026-11-03T16:13:29+00:00

The user requested pre-allowing the Chromium contribution's network processes.
The live daemon was OpenSnitch `1.8.0` under `opensnitch.service`.
The new rule is `000-allow-chromium-contribution-network`,
stored in `/etc/opensnitchd/rules` with root ownership and mode `0600`.
It uses `action: allow`,
`duration: always`,
`precedence: true`,
and a case-sensitive anchored `process.path` expression.
The selected paths cover the container network helpers and the build's Git,
Python,
curl,
package-manager,
Node,
and CIPD executables.

The final pathname was written directly.
The daemon logged `Ruleset changed due to 000-allow-chromium-contribution-network.json, reloading ...`
at `2026-11-03T15:35:59Z`.
The installed rule's SHA-256 is `16ed85d6d526bd613ca3f9e44c596248073f827302124e02d70700b0f969be89`.

The native Git,
curl,
and CIPD clients completed live read requests in the disposable build environment.
Node and hermetic Python reached the Google source endpoint but received HTTP `503` responses.
Their subsequent requests to the pinned GitHub mirror file returned HTTP `200`;
Git's mirror query also passed.
The failed Google requests remain recorded separately from the successful mirror checks.

This is not evidence that OpenSnitch caused the interrupted bulk fetch.
The existing file named `reject-always-simple-usr-bin-pasta-avx2.json` contained `action: allow` when inspected.
Its filename was not the active decision.
The prior silent Git HTTPS fetch's cause remains unknown.
The [Chromium contribution handover](../handover/chromium-live-histogram-contribution.md)
retains the build state and remaining native validation work.

## Homebrew and Codex allowances at 2026-11-14T09:00:44-05:00

Status:
agent-verified host repair;
owner approval remains open.
Codex installed the rules and ran the checks described here.

### Observed failures and correction

`uupd-manual.service` failed because its Homebrew module reported:

```text
Error: Failed to download https://formulae.brew.sh/api/internal/packages.x86_64_linux.jws.json!
```

The same invocation's Flatpak module completed successfully.
Its interleaved output did not identify a separate Flatpak failure.
The Homebrew curl executable resolved to `/var/home/linuxbrew/.linuxbrew/Cellar/curl/8.23.0/bin/curl`.
Its enabled exact-path rule had `action: reject` and `duration: always`.
Before the repair,
this curl failed to connect to `formulae.brew.sh:443`,
returned exit status `7`,
and reported HTTP `000`.

The daemon log also recorded saved rejects for Codex app-server releases `0.168.0` and `0.169.0`.
When their contents were read during this repair,
both files already contained `action: allow` despite their `reject-` filenames.
The initial filename-based description of those files as current rejects was wrong.
Their exact release paths still did not cover subsequent updates.

### Permanent rules and scope

The host runs OpenSnitch `1.8.0` under `opensnitch.service`.
The installed files are root-owned,
mode `0600`,
in `/etc/opensnitchd/rules`:

- `000-allow-homebrew-curl.json` covers Homebrew curl in any version of its existing Cellar root,
  plus the `opt/curl` spelling.
  The saved copy is [the Homebrew curl rule](opensnitch-homebrew-curl-rule.json).
- `000-allow-codex-updates.json` covers the app-server's release directories,
  the ChatGPT executable,
  pnpm and legacy mise Codex packages,
  and JetBrains Codex ACP installations.
  The saved copy is [the Codex update rule](opensnitch-codex-updates-rule.json).

Both use `action: allow`,
`duration: always`,
`precedence: true`,
and case-sensitive anchored expressions on `process.path`.
They cover both `/home` and `/var/home` spellings.
Version directory names are variable;
the executable names and install roots stay constrained.
They allow outbound destinations for these executables,
including future endpoints those executables contact.
They do not verify the executable's publisher or checksum.

`rpm --query --configfiles opensnitch` does not list either custom rule as a package-owned config file.
They are persistent host configuration,
independent of the Homebrew and Codex version directories.
A relocation to a different install layout or deliberate removal of these files would require a new rule.
No future software update or reboot was performed as part of this verification.

OpenSnitch logged live reloads for both final filenames at `2026-11-14T14:00:44Z`.
The existing precedence-selection explanation in this document applies to these `000-` rules.
The selecting predicate was re-read in
[`daemon/rule/loader.go:497 to 515`](https://github.com/evilsocket/opensnitch/blob/b404c4c6316760fa7bc415509d3f8d747f7dc9cc/daemon/rule/loader.go#L497-L515):

```go
// daemon/rule/loader.go
if rule.Action == Reject || rule.Action == Deny || rule.Precedence == true {
    return rule
}
```

`agent-browser` confirmed that the pinned selection contains this predicate.

### Cleanup and verification

The user then requested deletion of rules that should no longer be present.
The cleanup removed `18` rules covered by the new allowances:
the Homebrew curl reject,
the Codex version-specific entries,
and the older pnpm-only Codex expression.
Each file was read before deletion,
and its SHA-256 was checked again immediately before unlinking it.
The replacement rules were required to be enabled,
permanent precedence allows before any deletion.

The original download probe was:

```sh
# /home/linuxbrew/.linuxbrew/opt/curl/bin/curl
/home/linuxbrew/.linuxbrew/opt/curl/bin/curl \
  --fail --silent --show-error \
  --connect-timeout 10 --max-time 25 \
  --output /dev/null --write-out 'HTTP %{http_code}\n' \
  https://formulae.brew.sh/api/internal/packages.x86_64_linux.jws.json
```

After installing the rules,
the same command returned HTTP `200` and exit status `0`.
Current and hypothetical future release paths matched the expressions;
unrelated users,
unrelated executables,
and suffix lookalikes did not match the fixture cases.

The real Codex `0.169.0` executable was also exercised through its stdio app-server protocol,
using a private disposable Codex home copied from the configured home.
`account/read` with `refreshToken: false` and `account/rateLimits/read` both returned successful responses.
Only response field names were logged;
account identities and credentials were not printed.
This verified the reported account-read boundary and an authenticated network read.
It did not run a model request or restart the user's active Codex session.

After deleting the superseded rules,
the download probe again returned HTTP `200`,
and both Codex account methods again succeeded.
The daemon log recorded deletion of every superseded file at `2026-11-14T14:03:46Z`.
The updater's stale `start-limit-hit` state was cleared with `systemctl reset-failed uupd-manual.service`.
The full system updater was not rerun.

The saved JSON copies matched the installed files by SHA-256.
The Markdown record passed the scoped `lint:monochromatic-lint` task.
Its CommonMark rendering through Pandoc preserved the incident headings,
rule links,
account method names,
and download URL.

### Upstream filing decision

No upstream issue or comment is proposed.
The evidence identifies local application policy rather than an upstream defect:
the matching Homebrew reject was loaded,
and adding the intended allowance changed the same download probe from HTTP `000` to HTTP `200`.
The upstream-fault constraint fails.
Upstream can implement rule changes,
and application rules are an existing supported use case,
but contribution acceptance and maintainer willingness were not investigated because no upstream change is requested.
No upstream source patch was prototyped.
`gh search issues 'precedence reject rules' --repo evilsocket/opensnitch --json number,title,state,url --limit 100`
returned no matches.
No matching OpenSnitch exemption was found in `.out-of-scope/`.

## A temporary registry seed at 2026-12-12T13:23:47+00:00

Codex needed a public registry package in an empty disposable store to test offline worktree repair.
The OpenSnitch log recorded the denial of the fixture's pnpm at `2026-12-12T13:22:34Z`.
The exception was specific to that copy of pnpm and destination port 443.
It allowed any host on that port for that executable while active.
The registry seed completed.
The test guest itself had only loopback.

OpenSnitch loaded the rule at `2026-12-12T13:23:37Z`.
The installed JSON matched the private saved copy in the run's `keep/` directory by byte comparison.
Its name was `000-allow-test-pnpm-for-the-zfs-registry-fixture-on-port-443.json`.
Its SHA-256 was `5a182e31e43558f0e01c7e1e6733d30ddc1ab23b5e935289056bd3532bda7929`.
The enabled precedence rule matched a list with an exact case-sensitive `process.path`
and an exact `dest.port`.
The path under `$HOME/temp/agent/released-git-and-real-zfs-events-2026-12-12`
was `cached-registry-input-on-a-separate-home-dataset/input/tools/bin/pnpm`.
Codex removed the installed file immediately after seeding.
The daemon logged its deletion at `2026-12-12T13:23:47Z`.
Do not reinstall it for the offline check.
An upstream change is unwarranted for this local permission.
This record is unapproved.

## Chromapm release checks at 2026-12-15T03:23:32+00:00

Codex ran the signed `0.3.0-alpha.4` and a candidate from the same version in private test folders.
Both programs printed `no response within 30 seconds` on GitHub release lookups.
The candidate reported `chromapm update: 3 lookups failed; chromapm.lock.json was not written`.

OpenSnitch recorded denials of the signed path at 01:44:51 and 01:45:22 UTC.
Its log recorded denials of the candidate at 03:18:48,
03:19:19 and 03:19:49 UTC.
Neither path was a worktree build or an installation covered by the permanent rules.
The AppArmor audit log had no corresponding denial.
The interrupted body on page two of the installed manager's lookup was a separate event.
Its retry reached GitHub without any rule change.

Codex applied the [owner's program-specific scope][chromapm-program-scope] and saved the evidence under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/reviewed-milestone-20261215/release-page-network/`.
The file `allow-chromapm-verified-page-rehearsal-20261215-031818.json` is the saved copy of the temporary rule.
Its SHA-256 is `ae8404ba8170358283d7e934ae1c31806043845d3460529efdfaabb75cb7584f`.
There was no file of that name to replace.

The rule matched port 443 and a case-sensitive expression for exactly two paths under
`~/temp/agent/git-and-cargo-zfs-ownership-20261214T232703Z/`.
Those were `manager-target/release/chromapm`
and `releases/manager/bins/monochromatic-chromapm-0.3.0-alpha.4-x86_64-unknown-linux-gnu/chromapm`.
The executable hashes in `executables.sha256` record what ran.
The rule matched paths only for those programs and had no precedence over a deny.

The daemon reported the reload at 03:22:22 UTC.
Each program used a separate empty home and a private copy of the project plan and lock.
Both resolved the Git,
Cargo and chromapm prefixes without an API token.
The candidate took 4.18 seconds and the signed program took 5.71 seconds in this single comparison.
Each result matched the live lock byte for byte.
The offline digest checks passed for all 68 tools.

Codex checked the rule's identity and checksum before removing it.
The daemon reported the deletion at 03:23:32 UTC and kept the same process ID.
Both permanent rules still matched their saved copies.
Keep the existing program rules when diagnosing a timeout in a different build folder.
This was a local path decision.
No upstream report was filed.
This note cites no owner review of the change.

[chromapm-program-scope]: ../decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md

## Programs of this repository at paths that change, at 2026-12-16T19:35:57-05:00

`000-allow-monochromatic-built-tools` names the four programs that download tools and data
at the paths `cargo build` gave them inside the checkout.
Builds go to the shared folder `~/.cargo/build` since then,
where each build has a hash of its own in its path,
so the rule no longer took what was built,
and each build asked again.
Agents also unpack released programs in scratch folders of their own below `~/temp/agent`.

At 2026-12-16T19:33:05-05:00 the daemon's log has two denies for the test `live_registry_and_mozilla`
of `package/browserslist/core-rust`,
whose prompt nobody answered in time,
and twelve for `chromapm` at four paths in three scratch folders since 2026-12-14.

`000-allow-monochromatic-programs-at-paths-that-change.json` takes `chromapm`,
`cargo-shadow` and `file-enforcer` in both places,
and `monochromatic-browserslist` with its one test that needs the real network (`live`) in the shared build folder.
Like the rules before it,
it ends in named programs and not in everything this repository builds:
a program that is not named still asks.
It allows every destination,
and it checks no publisher and no checksum.
The saved copy is [the rule for programs at paths that change](opensnitch-programs-of-this-repository-at-paths-that-change-rule.json).

The daemon logged `Ruleset changed due to 000-allow-monochromatic-programs-at-paths-that-change.json, reloading ...`.
The same program that had been denied then reached `registry.npmjs.org` and `product-details.mozilla.org`
and passed in 0.8 seconds with no prompt.
The pattern was also tried on paths it has to leave:
the same file name in the build of another package,
another program of the same package,
the same path below another folder,
and other programs in a scratch folder.

A new test or program of this repository that needs the real network is added to this pattern by name
before an agent is sent to run it.

## The Rust program of mvm added at 2027-01-01T15:18:24-05:00

`mvm` is being rewritten in Rust,
and the new program was not named in `000-allow-monochromatic-programs-at-paths-that-change`:
at 11:17 on 2027-01-01 the firewall asked on the desktop,
and refused when nobody answered.
The owner,
on the question whether the new `mvm` may reach the internet:
"yes."

The rule now also takes `mvm` in the shared Cargo build folder,
in scratch folders of agents,
and below `package/mvm/cli-rust/target` of the checkout and of its worktrees.
The saved copy is the one named in the section before.
The pattern was tried on paths it has to take and on paths it has to leave,
among them a program `mvm` of another package and one in `/tmp`.

The first try did nothing:
the new file was moved over the old one,
and the firewall reloads on a write or a removal only
([why](#live-reload-handles-only-write-and-remove)).
Written in place with `cp`,
it logged `Ruleset changed due to 000-allow-monochromatic-programs-at-paths-that-change.json, reloading ...`.
So a changed rule is **written in place** and never moved there.
The new program then listed the machines at Google and at Beam.

In between the owner allowed the one path `package/mvm/cli-rust/target/debug/mvm` of the checkout in a prompt.
That rule stands beside this one and is no longer needed.

## Stray rules removed at 2026-12-31T13:13:30-05:00

The owner asked:
"Remove stray opensnitch rules."
**Written by Claude**:
what counts as stray.

A rule was removed when all of these held:

- It was an answer saved from a prompt (`allow-always-simple-*`) for one exact path.
- Nothing existed at that path.
- The path cannot come back in ordinary use:
  a finished agent scratch folder,
  a random folder in `/tmp`,
  a build output with a hash or version in its path,
  or a program its package has since renamed.

A missing path alone does not make a rule stray.
These were kept:

- Paths inside containers,
  which the host does not have:
  `/opt/rust-nightly/bin/cargo` and `/usr/local/bin/file-enforcer` come from images this repository builds,
  `/usr/bin/python3.13` may come from one,
  and `/app/...` is how a Flatpak sees itself.
- `~/.cache/Shelly/ivpn-ui/src/.nvm/versions/node/v22.12.0/bin/node`,
  which the `ivpn-ui` package recreates each time it is built.
- Rules that hold a bare name (`beam`,
  `node-MainThread`,
  `pi`,
  `ssh`) where a path is expected.
- Rules written by hand,
  and answers about games that are not installed now.

Each file was read first,
and its SHA-256 was checked again right before `rm`.
The daemon logged `Rule deleted` for every one and kept its process ID.
