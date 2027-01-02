# Git 2.98.0 cannot clone `pi` 1.12.0 `git:` extensions into `~/.pi/agent/git` under the AppArmor `git` profile

Recorded 2027-01-01T19:46:17-05:00.
Written by Antigravity.
Status:
local rule loaded on this workstation at 2027-01-01T19:51:01-05:00
by the owner using `sudo` (backup `/etc/apparmor.d/local/git.before-pi-agent-git-2027-01-01`).
Verified with `/usr/bin/git init /home/user/.pi/agent/git/probe-git-init-test` (exit 0).

## Symptom

Running `pi update --extensions` with a `git:` package in `~/.pi/agent/settings.json`
(`git:github.com/Kilo-Org/kilo-pi-provider@v2026.12.0`) fails during clone:

```text
# terminal output
Updating user npm packages...
Updating git:github.com/Kilo-Org/kilo-pi-provider@v2026.12.0...
fatal: could not create work tree dir '/home/user/.pi/agent/git/github.com/Kilo-Org/kilo-pi-provider': Permission denied
Error: git clone https://github.com/Kilo-Org/kilo-pi-provider /home/user/.pi/agent/git/github.com/Kilo-Org/kilo-pi-provider failed with code 128
```

Afterwards `~/.pi/agent/git` contains only `.gitignore`,
because `pi` removes empty parent directories in its error handler.

## Root cause

1. For user-scope `git:` packages,
   `@earendil-works/pi-coding-agent` 1.12.0 resolves the clone root to `join(this.agentDir, "git")`
   (`~/.pi/agent/git`) in `dist/core/package-manager.js:1964-1983`:

   ```js
   // @earendil-works/pi-coding-agent 1.12.0 dist/core/package-manager.js:1975-1984
   getGitInstallRoot(scope) {
       if (scope === "temporary") {
           return undefined;
       }
       if (scope === "project") {
           this.assertProjectTrustedForScope(scope);
           return join(this.cwd, CONFIG_DIR_NAME, "git");
       }
       return join(this.agentDir, "git");
   }
   ```

2. `installGit` writes `.gitignore`,
   creates parent directories with Node (`mkdirSync`),
   runs `git clone`,
   and cleans empty parents on failure
   (`dist/core/package-manager.js:1706-1725`):

   ```js
   // @earendil-works/pi-coding-agent 1.12.0 dist/core/package-manager.js:1706-1725
   const gitRoot = this.getGitInstallRoot(scope);
   if (gitRoot) {
       this.ensureGitIgnore(gitRoot);
   }
   mkdirSync(dirname(targetDir), { recursive: true });
   rmSync(this.getGitUpdateMarkerPath(targetDir), { force: true });
   try {
       await this.runCommand("git", ["clone", source.repo, targetDir]);
       if (source.ref) {
           await this.runCommand("git", ["checkout", source.ref], { cwd: targetDir });
       }
       const packageJsonPath = join(targetDir, "package.json");
       if (existsSync(packageJsonPath)) {
           await this.runNpmCommand(this.getGitDependencyInstallArgs(), { cwd: targetDir });
       }
   }
   catch (error) {
       rmSync(targetDir, { recursive: true, force: true });
       this.pruneEmptyGitParents(targetDir, gitRoot);
       throw error;
   }
   ```

3. `/etc/apparmor.d/git` confines `/usr/bin/git` to `@{user_projects_dirs}`,
   `@{user_cache_dirs}`,
   `@{HOME}/.gitconfig*`,
   `@{HOME}/.netrc`,
   `@{user_config_dirs}/git/{,*}`,
   and `@{HOME}/.ansible/tmp{,**}`.
   `@{user_projects_dirs}` expands to `@{HOME}/@{XDG_PROJECTS_DIR}` and `@{MOUNTS}/@{XDG_PROJECTS_DIR}`
   (`/etc/apparmor.d/tunables/home.d/apparmor.d:60`),
   and `/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local:2` adds only
   `"Monochromatic" "IdeaProjects" "xinyanchen-portfolio" "go"`.
4. Neither `/etc/apparmor.d/git` nor `/etc/apparmor.d/local/git` grants `~/.pi/agent/git`.
   `/var/log/audit/audit.log` is not readable by the unprivileged account (`Permission denied`),
   so the audit log record was not inspected in this session.
   Wait-free filesystem evidence disproves Unix permission causes:
   `/home/user/.pi`,
   `/home/user/.pi/agent`,
   and `/home/user/.pi/agent/git` are owned by `user:user` with mode `0755`,
   plain `mkdir` succeeds there,
   and `/usr/bin/git init` fails with `Permission denied`.

## Verification

Versions under test:
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`,
`apparmor_parser` 5.0.2,
`git version 2.98.0`,
`monochromatic-git-policy-cli 0.6.1-alpha.162`,
and `pi` 1.12.0.

```bash
# host shell
stat /home/user/.pi /home/user/.pi/agent /home/user/.pi/agent/git
mkdir --parents /home/user/.pi/agent/git/probe-mkdir-test && rmdir /home/user/.pi/agent/git/probe-mkdir-test
/usr/bin/git init /home/user/.pi/agent/git/probe-git-init-test
```

### Patterns that work

- `mkdir --parents /home/user/.pi/agent/git/probe-mkdir-test && rmdir /home/user/.pi/agent/git/probe-mkdir-test`:
  exit 0 (`plain mkdir OK`).
- Offline profile parse with the candidate rule appended to a scratch copy of `/etc/apparmor.d/local/git`:
  `apparmor_parser --preprocess --Include="$SCRATCH" --Include=/etc/apparmor.d "$SCRATCH/git"` prints the rule,
  and `apparmor_parser --skip-kernel-load --skip-cache --Include="$SCRATCH" --Include=/etc/apparmor.d "$SCRATCH/git"`
  exits 0.

### Patterns that fail

- `/usr/bin/git init /home/user/.pi/agent/git/probe-git-init-test`:
  `fatal: cannot mkdir /home/user/.pi/agent/git/probe-git-init-test: Permission denied`.
- `pi update --extensions` on `git:github.com/Kilo-Org/kilo-pi-provider@v2026.12.0`:
  `fatal: could not create work tree dir '/home/user/.pi/agent/git/github.com/Kilo-Org/kilo-pi-provider': Permission denied`
  (reported by the owner).

## Verified workarounds

Append the rule to `/etc/apparmor.d/local/git` and reload `/etc/apparmor.d/git`:

```apparmor
# /etc/apparmor.d/local/git (append)
# 2027-01-01: pi clones git: extensions under ~/.pi/agent/git.
# Third-party package hooks stay without an executable grant.
owner @{HOME}/.pi/agent/git{,/**} rwlk -> @{HOME}/.pi/agent/git{,/**},
```

```bash
# host shell
sudo cp --preserve=mode,ownership,timestamps \
  /etc/apparmor.d/local/git \
  /etc/apparmor.d/local/git.before-pi-agent-git-2027-01-01 &&
printf '%s\n' \
  '' \
  '# 2027-01-01: pi clones git: extensions under ~/.pi/agent/git.' \
  '# Third-party package hooks stay without an executable grant.' \
  'owner @{HOME}/.pi/agent/git{,/**} rwlk -> @{HOME}/.pi/agent/git{,/**},' |
  sudo tee --append /etc/apparmor.d/local/git &&
sudo apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git &&
sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

To undo:

```bash
# host shell
sudo cp --preserve=mode,ownership,timestamps \
  /etc/apparmor.d/local/git.before-pi-agent-git-2027-01-01 \
  /etc/apparmor.d/local/git
sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

Tradeoffs:

- Confined `git` gains read,
  write,
  lock,
  and hard-link access to owner-owned entries under `~/.pi/agent/git`.
- Third-party package hooks under `~/.pi/agent/git` stay without an executable grant.
- Temporary `git:` installs in `pi` use `getExtensionTempFolder(this.agentDir)`,
  which resolves to `~/.pi/agent/tmp/extensions` (`dist/core/package-manager.js:100-105`),
  and remain ungranted by this minimal rule.
- Other subdirectories of `~/.pi/agent` (for example `auth.json`,
  `mcp-auth.json`,
  and `sessions`) remain ungranted.
- `/usr/bin/git init /home/user/.pi/agent/git/probe-git-init-test` after reloading the profile:
  exit 0 (`Initialized empty Git repository in /home/user/.pi/agent/git/probe-git-init-test/.git/`),
  then removed.
- `pi update --extensions` itself has not been re-run in this session.

## What does not work

- Changing ownership or mode of `~/.pi/agent/git`:
  the directory is already owned by `user:user` mode `0755` and plain `mkdir` succeeds.
- Relying on `@{user_projects_dirs}`:
  it covers only `XDG_PROJECTS_DIR` entries,
  not dotfiles under `~/.pi`.
- Attempting `sudo --non-interactive` from an agent session:
  fails with `sudo: a password is required`.

## Upstream filing decision

Nothing to file:
this is the intended confinement of the `apparmor.d` `git` profile,
which leaves application-specific dotfile clone directories to each host's `/etc/apparmor.d/local/git`.
`.out-of-scope/` has no entry for AppArmor.
