#!/usr/bin/env node

/**
 Command-line entry of `pants --no-pantsd run //:chromapm.update.daily`: updates the repository toolchain, the
 machine-global toolchain and the pnpm and Cargo dependency locks, and commits what moved.

 The systemd user service `toolchain-daily-update` runs it once a day (`pants --no-pantsd run
 //:chromapm.timer.install` installs the units). Before any step it reads the checkout's folder list once and puts its
 folders in front of the search path it inherited, adding no other variable, so a list its own `chromapm install` step
 writes anew during the run changes no step's search path. A step that fails lands nothing from its group and the owner is told,
 on the desktop and in the journal.
 A toolchain update that ends with the status `chromapm` uses for a tool it held is no failed step: the lock it wrote
 lands, the install and the checks after the update run, and each held tool is named to the owner by its id and the
 reason the command printed, with its first night kept in an issue of this repository. A night whose lookups all failed
 is the step's failure instead, told once, because naming every tool of the plan would say less than naming that event.
 The sequencing rules are in {@link runDailyUpdate}; the steps are in {@link dailyUpdateGroups}.

 Options: `--repository <path>` (default: the current directory) and `--global-lock <path>` (default: the machine-global
 `chromapm.lock.json` under `$XDG_CONFIG_HOME` or `~/.config`).

 @example
 ```bash
 pants --no-pantsd run //:chromapm.update.daily
 ```
 */

import { main, } from './daily-update-process.ts';

process.exitCode = await main(process.argv
  .slice(2,),);
