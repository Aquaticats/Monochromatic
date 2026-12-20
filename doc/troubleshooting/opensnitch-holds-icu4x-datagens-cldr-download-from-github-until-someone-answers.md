# OpenSnitch 1.9.0 holds icu4x-datagen 2.4.0's GitHub download until someone answers, leaving it in SYN-SENT

## Symptom

`icu4x-datagen` 2.4.0,
run with `--format baked` and collation,
normalizer and locale markers,
prints that it is downloading Unicode's CLDR release and then prints nothing more:

```text
Downloading https://github.com/unicode-org/cldr-json/releases/download/49.0.0/cldr-49.0.0-json-full.zip
```

Its one TCP connection to github.com on port 443 stays in `SYN-SENT`
(`ss --tcp --processes --numeric` lists it under `icu4x-datagen`),
and the process makes no progress until it is stopped.
On the desktop,
OpenSnitch shows its prompt for the program at its full path,
with "Drop" counting down.

## Root cause

This machine runs OpenSnitch,
which asks the person at the desk before a program it has no rule for makes a connection.
Each agent run builds `icu4x-datagen` into its own scratch folder,
so every run's copy is a program at a new path,
and no rule covers it.
When nobody answers the prompt,
the daemon adds a deny rule for that path,
and the connection's packets are dropped.
A dropped SYN gets no reply,
so the connection waits in `SYN-SENT`.

`/var/log/opensnitchd.log` holds the deny rules from 2026-12-20,
paths shortened here to their scratch folders:

```text
[2026-12-20 19:03:36]  IMP  Added new rule: deny if process.path is '.../icu4x-collator-priced-in-the-real-builds-of-both-music-player-apps-scratch/datagen-install/bin/icu4x-datagen'
[2026-12-20 19:05:04]  IMP  Added new rule: deny if process.path is '.../icu4x-collator-priced-in-the-real-builds-of-both-music-player-apps-scratch/datagen-install/bin/icu4x-datagen'
[2026-12-20 22:05:54]  IMP  Added new rule: deny if process.path is '.../music-player-search-core-orders-names-by-icu4x-root-order-scratch/datagen-target/release/icu4x-datagen'
```

An earlier reading was wrong.
The round that priced the ICU4X collator in both apps' builds reported that the tool's "GitHub download stalled",
and the session took it for trouble on GitHub's side.
The 19:03 and 19:05 lines show that round's own copy of the tool was denied by this firewall at the time it ran.

## Verification

- OpenSnitch 1.9.0,
  as its prompt's title reads;
  `icu4x-datagen` 2.4.0,
  built from crates.io in a run's scratch folder.
- Harness,
  run while the tool waits:

  ```sh
  # run from anywhere
  ss --tcp --processes --numeric | rg 'icu4x-datagen'
  rg 'icu4x-datagen' /var/log/opensnitchd.log
  ```

Blocked on 2026-12-20:

- `icu4x-datagen --format baked --locales @und --markers CollationRootV1 ...`,
  twice in one run and once in another,
  each at a new path.

Ran with no network:

- Taking the baked data files of the published ICU4X 2.4.0 data crates from the local Cargo registry
  (`icu_collator_data`,
  `icu_normalizer_data`),
  which the round that priced the collator did,
  and which both apps then built with.

## Verified workarounds

- Take the data from the Cargo registry,
  as the round that priced the collator did.
  It needs no network and no rule.
  Tradeoff:
  the published files carry every locale's tailoring data,
  so a build that wants the root order alone keeps an emptied tailoring macro in its copy,
  and the files are not what `icu4x-datagen` would write for `--locales @und`.

Not verified:

- An allow rule for the tool,
  saved beside this file as [the rule's JSON][rule].
  It allows a program named `icu4x-datagen` anywhere under an account's agent scratch folder
  to reach github.com and GitHub's download hosts.
  Installing it needs root or the OpenSnitch window,
  so the session could not,
  and nobody has run `icu4x-datagen` under it.
  Tradeoff:
  any program of that name in those folders gets the same access.

## What does not work

- Answering the prompt "once":
  the tool opens more than one connection in a run,
  and the copy at the next run's path asks again.
- Waiting:
  a dropped SYN never completes,
  so the run waits until it is stopped.

## Upstream filing decision

Nothing to file.

1. Is it upstream's fault?
   No.
   OpenSnitch asked as it is configured to,
   and `icu4x-datagen` downloads its sources as documented.
2. Can upstream fix it?
   Not applicable:
   nothing is broken.
3. Supported use case?
   Not applicable.
4. Would the repo welcome a contribution?
   Not checked:
   there is nothing to contribute.
5. Will they likely fix it?
   Not applicable.
6. A prototyped fix?
   None is needed.

[rule]: opensnitch-holds-icu4x-datagens-cldr-download-from-github-until-someone-answers-rule.json
