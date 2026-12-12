# OpenSnitch rejects the system GitHub Copilot client during account lookup

Codex observed this on 2026-12-12T08:16:37+00:00.
This is an unapproved troubleshooting record.
The firewall repair is verified.
Access to a selected model remains a separate question.

## Recognize the failure

The system `copilot` client printed the following lines during its GitHub CLI account check.

```text
# Copilot CLI stderr
Error: Authentication token found but could not be validated.
Failed to fetch GitHub CLI user login: network fetch failed: request failed: error sending request for url (https://api.github.com/copilot_internal/user)
```

The same endpoint answered through `gh api /copilot_internal/user`.
At 2026-12-12T08:16:37+00:00 and 2026-12-12T08:17:07+00:00,
`/var/log/opensnitchd.log` recorded a new deny for the following executable.

```text
# OpenSnitch process.path
/usr/lib/node_modules/@github/copilot/node_modules/@github/copilot-linux-x64/copilot
```

The installed `allow-github-copilot` rule listed several other installations.
The launcher in the system package starts the executable the daemon named.
Changing a GitHub token would leave that rule unchanged.

## Repair and verification

Codex verified the executable's owner and mode were `0:0` and `0755`.
The [companion rule](opensnitch-github-copilot-system-cli.json) matches only this absolute path.
It grants network access whenever this executable runs,
including connections outside GitHub.
It adds no match for the launcher,
other executables or sibling files.
The expression matched the program and refused a prefixed path and a suffixed path.

The daemon reloaded `/etc/opensnitchd/rules/allow-github-copilot-system-cli.json` at 2026-12-12T08:18:32+00:00.
The installed file and the repository copy had identical SHA-256 checksums.
The next command reached model selection.
The client reported `Model "claude-sonnet-4.6" is not available.`
The SDK's `auth.getStatus` answered `isAuthenticated: true` using `gh-cli`.
A subsequent `models.list` call on the same connection returned an empty `models` array.
No review ran through that client.
These answers do not establish why this account was offered no named models.

To withdraw this particular allowance,
remove only the matching companion file from the daemon's rules directory after comparing its checksum.
Confirm the reload in the daemon log and retain the pre-existing `allow-github-copilot` rules.
A future package that starts a different executable needs fresh evidence.
