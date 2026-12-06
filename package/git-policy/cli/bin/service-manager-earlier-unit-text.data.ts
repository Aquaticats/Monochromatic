/**
 The service unit text of an earlier release that the reload proof's fixture writes into the machine.

 It is a data module: a declaration, not logic, which is why the repository linter's line budget does not apply to it
 (`package/config/oxlint/src/overrides.ts`, "Data modules (`*.data.ts`) hold declarations, not logic").
 */
import {
  containerRuntimeDirectory,
} from './service-manager-machine.ts';

/**
 The release whose service unit text the fixture writes into the machine before the steps begin.

 `0.6.1-alpha.14` is a release from before the remedy of 2026-11-12 (`ef1bbc27b6`): its template names a link of its own in
 the notes folder, where every release since names one link of one name, so a machine that installed it carries a text this
 release has to migrate from. `0.6.1-alpha.13` is the other one such a machine can carry, and it names the absolute path of
 its own executable; every release a machine here can hold writes one of those two forms
 (`doc/planning/git-wrapper-reload-remedy.md`, "The migration from the units an earlier release left behind").
 */
export const earlierRelease: string = '0.6.1-alpha.14';

/**
 The folder in the unit directory where the wrapper keeps the notes of the worktrees.
 */
export const notesFolder: string = 'monochromatic-git-policy-cli-worktree-notes';

/**
 The record of the texts the manager was told about, which `0.6.1-alpha.14` kept in that folder as one file of the whole
 runtime directory.
 */
export const earlierRecordFile: string = 'units-the-manager-was-told';

/**
 What:
  The service unit text `0.6.1-alpha.14` wrote, which the fixture puts into the machine.

 Why:
  The proof's steps have to run on a machine carrying a text no release under test wrote, which is every machine that has an
  earlier release installed, and `0.6.1-alpha.14` is the last release before the remedy. Its text differs from this
  release's in one word, the program the `ExecStart` line names: the notes folder's `service-program` pointer here, this
  release's own `/run/user/0/monochromatic-git-policy-cli-bin` link there.

 How this copy is made:
  It is `0.6.1-alpha.14`'s own template, copied whole from
  `package/git-policy/cli/src/native/service/service_units/monochromatic-git-policy-cli@.service` as that file stood at
  `ef1bbc27b6^` (the tree before the remedy, whose file is identical to this one), with the three placeholders filled the
  way that release filled them: the program word is the notes folder's pointer, the Git word is `/usr/bin/git`, and
  `TimeoutStopSec` is `30`, which `0.6.1-alpha.14` worked out from `LONGEST_DELAY_SEEN` times the owner's `3x` margin.
  That release wrote the line into a unit file, and this release writes no unit file at all, so the `30` here stands for
  that release's own arithmetic and nothing this release repeats. The `ExecStart` form is the one recorded in
  `doc/planning/git-wrapper-reload-remedy.md`, "What the merged code measured", for `0.6.1-alpha.14`; the same form was
  built from the template by that release's own `template_of`, in `service_provision_tests.rs`, which this release
  deleted with the layer it tested, and that release's control
  `a_machine_carrying_either_earlier_releases_template_is_brought_over_without_a_reload` ran against it. The comment
  inside that text names the files of the tree it was copied from, and one of them,
  `service_provision_host_and_manager.rs`, is deleted here, so the copy keeps that name word for word: it is what the
  machine carries, not what this release's own sources say.
  It is a stand-in for that release's output, and no claim about the release rests on it beyond the one line this module
  names: that a machine can carry a service text this release did not write.
 */
export const earlierServiceText: string = `# Written by the git wrapper for its commit service (monochromatic-git-policy-cli-unit); the wrapper rewrites this file when it changes.
# One instance per worktree: the instance name is a hash of the worktree's own Git directory (service_instance.rs).
[Unit]
Description=Commit service of one worktree for the git wrapper
Requires=monochromatic-git-policy-cli@%i.socket
After=monochromatic-git-policy-cli@%i.socket

[Service]
# The wrapper replaces the program and Git words below, each written between two at-signs, with absolute paths. The program
# is the wrapper's own executable, started in its service mode by the first three words after it (service_main.rs); the
# manager starts it, never the wrapper. The socket comes from the socket unit, so the service is started again by the first
# connection after an exit or a crash. The instance refuses every message about another worktree.
ExecStart=${containerRuntimeDirectory}/systemd/user/${notesFolder}/service-program monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i
# The journal keeps the identifier it has always shown for this service, also for the lines the manager captures from
# standard error, which would otherwise carry the name of the executable.
SyslogIdentifier=monochromatic-git-policy-cli-service
StateDirectory=monochromatic-git-policy-cli/service/%i
Restart=on-failure
# A stop signals the service alone: the service ends the Git processes it waits on and lets a running branch write finish, up to its
# own stop bound (stop_of_the_service_noticed_by_its_children.rs), so the manager must not signal those Gits itself. The manager
# kills what is left of the unit when the service has exited or when the stop timeout below has passed. The timeout is written from
# the service's stop bounds (service_provision_host_and_manager.rs), above its last-resort alarm; the host's default stop timeout
# never applies, whatever a user's configuration sets it to.
KillMode=mixed
TimeoutStopSec=30
# No resource limits of the wrapper's own: the service and the Git processes it starts get systemd's defaults, the same
# resources plain Git gets. The memory, CPU, task and disk-weight limits this unit once set had no measurement behind
# them, and a memory cap is charged with the page cache those Git processes read the repository's packs and index
# through, so it made them read the same pages from disk again.
`;
