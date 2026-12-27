# After the owner's restart: the environment launcher goes

Written by Claude on 2026-12-27T13:31:00-05:00.
This page holds only what is open.
Why it is done:
[the decision on folders after `cd` and the launcher](../decision/chromapm-adds-folders-to-path-after-cd-and-the-environment-launcher-goes.md)
and [every tool with a hook in every shell](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md).

## What the owner does

1.  Install the new `secret`,
    which asks for the password:

    ```sh
    # in ~/Monochromatic
    ./package/secret-store/cli/target/release/secret install
    ```

2.  Restart the computer.

## What is ready and waits for the restart

The branch `refactor/environment-launcher-the-package-goes` deletes `package/environment/launcher`,
moves the daily update and the driver of the Pi agents to `package/environment/checkout-folders-on-search-path`,
and takes the launcher out of documents and skills.
All its checks passed on 2026-12-27 with `main` of that hour merged in.

It waits because the daily update then gets `JAVA_HOME`,
`ANDROID_HOME`,
`ANDROID_SDK_ROOT`,
`SLINT_EMIT_DEBUG_INFO` and `SLINT_ENABLE_EXPERIMENTAL_FEATURES` from `~/.config/environment.d/50-monochromatic.conf`,
and the service manager of the account reads that file when the owner logs in.

## Steps after the restart

1.  `systemctl --user show-environment` names the five variables.
    Look for their names only.
2.  Merge `main` into the branch,
    build `core-exec` and `subagent-driver` first,
    because their tests read the built files,
    then run their tests,
    `//:check.files` and the package test kinds check with `SINCE=main`.
3.  Merge the branch into `main`.
4.  Run `pants --no-pantsd run //:chromapm.timer.install` when the unit of the daily update has changed,
    and look at the next nightly run (`toolchain-daily-update.service`).
5.  After the new `secret` is installed,
    see with `secret doctor` that each of the four shells has its hook,
    and take out the older `secret` lines of `config.fish`,
    `.bashrc` and `.zshrc` if they are still beside it.
6.  Start a container in a terminal with stand-ins and see that it gets them.

## Questions that wait for the owner

They are in [questions for the owner](questions-for-the-owner.md):
`async-prompt` in fish and zsh,
the tools of a project in the commands of agents,
and copies of fresh files on ZFS.
