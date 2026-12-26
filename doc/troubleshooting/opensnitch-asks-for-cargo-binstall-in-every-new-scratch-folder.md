# OpenSnitch 1.9.0 asks for cargo-binstall in every new scratch folder, and an unanswered prompt blocks it

## Symptom

A rehearsal of `.github/actions/repo-tools-setup` on this computer stops after this line:

```text
cargo-binstall:  INFO resolve: Resolving package: 'cargo-about@=0.9.3'
```

Then it repeats a timeout for `https://index.crates.io/config.json`:

```text
Received timeout error from reqwest. Delay future request by 200ms
```

On the desktop,
OpenSnitch shows its prompt for `cargo-binstall` at its full path,
with "Drop" counting down.

## Root cause

The setup unpacks `cargo-binstall` into a new folder under `RUNNER_TEMP` on every run
(`package/monorepo-task/core-exec/src/repo-tools-setup-cargo-installs.ts`).
A rehearsal points `RUNNER_TEMP` at an agent's scratch folder,
so each copy is a program at a new path.
The rules folder already held `allow-cargo-binstall.json`,
and the prompt came all the same.
That file is readable by root only and was not read,
so which paths it covers is not known here.

The denial stood in `/var/log/opensnitchd.log`,
with the path shortened here:

```text
[2026-12-26 08:28:26]  IMP  Added new rule: deny if process.path is '.../tool-rehearsal/tool-PCmiXy/cargo-binstall/cargo-binstall'
```

## Verification

OpenSnitch 1.9.0,
as its prompt's title reads,
with `cargo-about` 0.9.3 as the program to install.

```bash
# run from the repository root; <folder> is a new folder under ~/temp/agent
env TOOLS=cargo-about RUNNER_PLATFORM=Linux-X64 RUNNER_TEMP=<folder> GITHUB_PATH=<folder>/github-path \
  GITHUB_REPOSITORY=Aquaticats/Monochromatic node package/monorepo-task/core-exec/src/repo-tools-setup.ts
```

- Without the rule:
  denied on 2026-12-26,
  and nothing was installed.
- With the rule,
  from another new folder the same day:
  the setup ended with status 0 and printed `cargo-about 0.9.3`,
  and the log showed no new deny.

## Verified workarounds

- [An allow rule][rule],
  installed as `/etc/opensnitchd/rules/000-allow-cargo-binstall-in-agent-scratch-to-crates-io-and-github.json`,
  root-owned,
  mode `600`.
  It lets a program named `cargo-binstall` under an account's agent scratch folder
  reach crates.io and GitHub's download addresses on port 443,
  ahead of other rules.
  The daemon logged `Ruleset changed due to 000-allow-cargo-binstall-in-agent-scratch-to-crates-io-and-github.json, reloading`.
  Tradeoff:
  any program of that name in those folders gets the same access.
- To install a rule from a session,
  tell the owner first,
  then run `sudo /usr/bin/install --mode=600 --owner=root --group=root <saved copy> <rule file>`.
  `sudo` waits for [a touch of the security key](../runbook/sudo-asks-for-a-security-key-touch-or-the-password.md).
  This is for a rule file that does not exist yet:
  [replacing one with `install` loses it](opensnitch-holds-icu4x-datagens-cldr-download-from-github-until-someone-answers.md).
- To remove the rule,
  delete that one file with `sudo` and check that the daemon's log shows `Rule deleted`.

## What does not work

- Installing the rule through `pkexec` from a session's command:
  it ended at once with `Not authorized`,
  and the rule was not installed.
  Why was not looked into,
  because `sudo` is the documented way.
- Rehearsing with the copy of `cargo-about` this computer already has:
  it needs no network,
  and it leaves the download itself untested.

## Upstream filing decision

Nothing to file.

1.  **Upstream's fault:**
    no.
    OpenSnitch asked as it is configured to.
2.  **Can upstream fix it:**
    not applicable,
    because nothing is broken.
3.  **Supported use case:**
    not applicable.
4.  **Contribution welcome:**
    not checked,
    because there is nothing to contribute.
5.  **Likely to be fixed:**
    not applicable.
6.  **Prototyped fix:**
    none is needed.

**Written by Claude** on 2026-12-26.
The owner pointed out that a needed program is to be allowed rather than worked around,
and touched the key for the rule.

[rule]: opensnitch-asks-for-cargo-binstall-in-every-new-scratch-folder-rule.json
