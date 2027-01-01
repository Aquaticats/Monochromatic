# Eight more moments a kill of an install or update leaves something behind

Read and tried on 2026-12-31 at `chromapm 0.3.0-alpha.20`.
Written by Claude.
Each case was a real run in a throwaway home,
stopped with `SIGKILL` right before or after one rename,
then the same command again.
The moments the `README.md` already describes under
"What a kill leaves and what the next install does about it"
are left out here.

None of the eight loses an installed tool.
On the owner's computer none of the leftover names was found on the same day
(`~/.local/share/monochromatic-dev/toolchain` and the `.cache` folder of the checkout).
So they are written down and not repaired;
whoever changes one of these places next can take its repair along.

## The next run refuses

- `install --frozen-lockfile <tool>` with a tool new to the plan,
  killed after the plan was written and before the lock was:
  the same command then refuses,
  because the tool is in the plan and not in the lock.
  The refusal names the way out,
  and `install --no-frozen-lockfile <tool>` finishes the work.
  Place:
  `src/toolchain/sync/preparing_the_lock.rs`.
  Repair:
  resolve a row the command names itself before the refusal applies.

## Something stays that costs more than a small file

- An upgrade of a tool this repository publishes,
  killed after `current` was moved and before the older version was removed:
  the older version and its download stay until the next upgrade of that tool,
  and `list` calls the tool in sync.
  Place:
  `src/toolchain/sync/the_sync_itself.rs`,
  where a tool already at its locked version is settled without the removal.
- An install through a package manager,
  killed before its record `.manager-installs.json` was renamed into place:
  the tool stands and works,
  but no record says that `chromapm` put it there,
  so removing its row later leaves it installed.
  The finished record still stands beside it as `..manager-installs.json.<process>.tmp`.
  Place:
  `src/toolchain/manager_installs/the_record/the_text_of_the_file.rs`.

## A small file stays

The next run does its work and ends well in each of these,
and nothing removes the file.

- `.<tool>.<process>.bin` beside a launcher
  (`src/toolchain/launcher/making_the_launcher.rs`).
- `.chromapm.env.json.<process>.tmp`
  (`src/toolchain/tool_env.rs`,
  the one writer of its kind that does not go through `util::write_atomically`).
- `.<link>.tmp.<process>…` in the folder of a postinstall link
  (`src/toolchain/postinstall_links.rs`).
- `.current.tmp.<process>…` beside a `current` link
  (`src/toolchain/published_archive.rs`).
- `.update-hash-<process>` in the downloads folder,
  as large as the asset whose hash `update` was taking
  (`src/toolchain/update_resolve.rs`);
  `chromapm prune` removes it.

## What was tried and is fine

A plain install and its repetition,
the temporary link of the exposure farm,
the plan and lock of `install --lockfile-only` and `update`,
and `update <tool>@<version>` killed at the plan:
the next run finished each one and removed what the kill had left.
