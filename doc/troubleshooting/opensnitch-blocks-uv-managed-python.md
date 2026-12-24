# OpenSnitch 1.8 blocks newly downloaded `uv`-managed Python interpreters until answered

## Symptom

Observed 2026-12-23 on CachyOS with `opensnitch-git` `1.8.0.r224.a1353848-1.1`.
After `uv venv --python 3.11` installed `cpython-3.11.18-linux-x86_64-gnu`,
a Python process inside that environment hung indefinitely while downloading speech-model weights.
`/var/log/opensnitchd.log` recorded repeated auto-deny rules:

```text
# /var/log/opensnitchd.log
[2026-12-24 00:40:05]  IMP  Added new rule: deny if process.path is '/home/user/.local/share/uv/python/cpython-3.11.18-linux-x86_64-gnu/bin/python3.11'
[2026-12-24 00:40:41]  IMP  Added new rule: deny if process.path is '/home/user/.local/share/uv/python/cpython-3.11.18-linux-x86_64-gnu/bin/python3.11'
[2026-12-24 00:41:17]  IMP  Added new rule: deny if process.path is '/home/user/.local/share/uv/python/cpython-3.11.18-linux-x86_64-gnu/bin/python3.11'
```

## Root cause

`/etc/opensnitchd/rules/` already contained `allow-uv.json` and single-version Python rules
(`allow-always-simple-usr-bin-python3-13.json`,
`allow-always-simple-usr-bin-python3-14.json`,
and `allow-always-simple-home-user-local-share-uv-python-cpython-3-13-18-linux-x86-64-gnu-bin-python3-13.json`),
which matched exact paths only.
When `uv` downloaded a different CPython version into `~/.local/share/uv/python/cpython-3.11.18-linux-x86_64-gnu/`,
no existing rule matched the new binary path.
When the desktop OpenSnitch prompt timed out unanswered,
the daemon added temporary deny rules and dropped outbound packets silently.

## Verification

- `opensnitch-git` `1.8.0.r224.a1353848-1.1` with live rules in `/etc/opensnitchd/rules/`.
- Before adding the rule:
  Python `3.11` downloading model checkpoints stalled with `Added new rule: deny` in `/var/log/opensnitchd.log`.
- After installing the rule:
  `/var/log/opensnitchd.log` logged `Ruleset changed due to 000-allow-uv-managed-python.json, reloading ...`,
  and `python3.11` immediately downloaded `DeepFilterNet3`,
  `ResembleAI/resemble-enhance`,
  and `faster-whisper` checkpoints over HTTPS without prompts or denials.

## Verified workarounds

Installed `/etc/opensnitchd/rules/000-allow-uv-managed-python.json` (`root:root`,
mode `0600`)
with `precedence: true` so it overrides any unanswered session deny rule.
Its saved copy is [the rule JSON](opensnitch-blocks-uv-managed-python-rule.json) beside this file,
verified identical with `cmp`.

```json
// /etc/opensnitchd/rules/000-allow-uv-managed-python.json
{
 "name": "000-allow-uv-managed-python",
 "action": "allow",
 "duration": "always",
 "operator": {
  "operand": "process.path",
  "data": "^/home/user/\\.local/share/uv/python/cpython-[^/]+/bin/python[0-9.]+$",
  "type": "regexp",
  "list": [],
  "sensitive": true
 },
 "enabled": true,
 "precedence": true,
 "nolog": false
}
```

Tradeoff:
any CPython interpreter installed by `uv` under `~/.local/share/uv/python/` gains outbound network access
matching the existing `python3.13` and `python3.14` allow rules.
To remove it,
delete `/etc/opensnitchd/rules/000-allow-uv-managed-python.json` with `sudo`
and confirm `/var/log/opensnitchd.log` logs `Rule deleted`.

## What does not work

- Waiting for the stalled download:
  dropped SYN packets hang until client timeout.
- Adding a single-version exact-path rule:
  every future `uv` CPython minor or patch release hits the same timeout.

## Upstream filing decision

Nothing to file.

1.  Upstream's fault:
    no.
    OpenSnitch behaved as configured when encountering a new binary path.
2.  Upstream can fix it:
    not applicable;
    no defect in OpenSnitch or `uv`.
3.  Supported use case:
    not applicable.
4.  Contribution welcome:
    not checked.
5.  Likely to fix:
    not applicable.
6.  Prototyped fix:
    none needed;
    local firewall policy solves it.
