/**
 What a CachyOS container image needs for pacman to run a package's hooks and
 scriptlets.

 pacman runs each of them in a network namespace of its own. A rootless
 container lacks `CAP_SYS_ADMIN`, so it cannot make one: pacman then refuses to
 run the hook and still exits 0, and the package is installed without its users,
 caches and certificates. `DisableSandboxNetwork` (pacman.conf(5)) switches off
 that one part of pacman's sandbox. The filesystem and system call restrictions
 of its download process stay as they are. A virtual machine can make the
 namespace, so nothing here is part of the recipe a virtual machine bake runs.

 @module
 */

/**
 Lines written under `[options]` of `/etc/pacman.conf`: the comment saying why,
 then the option. They stand inside a `sed` replacement inside single quotes, so
 none holds `/`, `&`, a backslash or a single quote.
 */
const SETTING_LINES: readonly string[] = [
  '# mvm: a rootless container cannot make the network namespace pacman runs',
  '# hooks and scriptlets in, so pacman would refuse to run them. With this they',
  '# run with the network of the container.',
  'DisableSandboxNetwork',
];

/**
 Shell command an image build runs, as root, before anything installs packages.
 It fails the build when pacman does not read the option back, as when
 `/etc/pacman.conf` has no `[options]` line.

 @example
 ```ts
 const containerfileLine = `RUN ${PACMAN_HOOKS_IN_A_CONTAINER_COMMAND}`;
 ```
 */
export const PACMAN_HOOKS_IN_A_CONTAINER_COMMAND: string = [
  String.raw`sed --in-place 's/^\[options\]$/&\n`,
  SETTING_LINES.join(String.raw`\n`,),
  "/' /etc/pacman.conf && pacman-conf | grep --quiet --line-regexp DisableSandboxNetwork",
].join('',);
