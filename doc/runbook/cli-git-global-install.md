# Install the cli-git wrapper globally on a machine

## Purpose

Make `git` resolve to the Git policy wrapper in every repository on a machine you control,
so commits outside this checkout get the policy checks and auto-push.
The reasoning and the evidence are in `doc/planning/cli-git-global-install.md` (issue 1796).
The [account toolchain](../../package/chromapm/cli/README.md#project-and-account-configuration)
owns the launcher at `~/.local/bin/git`.
The checkout also has its own link under `.cache/monochromatic-git-policy-cli-bin`.

## Before you start

Use a [bootstrapped checkout](../../README.md#initial-setup).
Check that `~/.local/bin` precedes the system Git directory on your login `PATH`.
Keep any unrelated Git executable there intact.
These steps assume the Linux account plan already includes the wrapper.

## Steps

1.  Check the account plan in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/chromapm.plan.jsonc`.
    Its `tools` entry for `cargo:monochromatic-git-policy-cli` uses the archive request,
    binary and tag prefix in [the repository plan](../../chromapm.plan.jsonc).
    Check that `options.postinstall.when` is `always`.
    Under `options.postinstall.link`,
    keep `sourceBin` as `monochromatic-git-policy-cli` and `linkName` as `git`.
    Omit the checkout-specific `linkDir` so the global installation uses `~/.local/bin`.
2.  From the checkout root,
    run `pants --no-pantsd run //:chromapm.update.global -- cargo:monochromatic-git-policy-cli`.
    This updates the wrapper in the account lock and installs it.
    To restore all tools from an existing account lock,
    use `pants --no-pantsd run //:chromapm.install.global`.
3.  Open a login shell outside the checkout.
    Check that `type -a git` lists `~/.local/bin/git` before the system Git.
    Use `readlink ~/.local/bin/git` to verify the target is the account launcher.

## Verify that auto-push works

In a throwaway repository with a bare remote,
commit with an explicit pathspec
(`git commit --message test file.txt`) and compare `git rev-parse HEAD` with the remote branch.
A pathspec-less commit and `git add .` are rejected by the wrapper's policies on purpose.

## Roll back

Restore the previous account plan and lock.
Remove `~/.local/bin/git` only if it is still the wrapper link created by this installation.
Restore any prior link and check `type -a git` again.
The repository's own per-worktree link is separate and stays in place.
