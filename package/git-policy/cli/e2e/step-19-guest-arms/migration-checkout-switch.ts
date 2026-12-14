/**
 Exchange the populated checkout with an empty mount directory and undo that exact exchange.
 Both paths stay on the home dataset. The copy stays on a second dataset,
 including any work done there after the switch.
 See `doc/runbook/zfs-checkout-migration-and-boot-setup.md`, "Switch the mounts at the same path".
 */

import {
  migrationCheckout,
  migrationCheckoutDataset,
  migrationHomeDataset,
  migrationHomePath,
  migrationNested,
  migrationStaging,
} from './migration-layout-names.ts';
import type { MigrationStep, } from './migration-step.ts';

//region Original checkout and empty mount directory

/**
 Private to root even when the entire home dataset is mounted.
 */
const recovery = `${migrationHomePath}/.before-checkout-migration`;

/**
 This entry receives the original checkout and gives it back on rollback.
 */
const original = `${recovery}/original`;

/**
 Files left out by ordinary Git status must survive on both sides of the exchange.
 */
const verifyTheFiles: readonly string[] = [
  `grep --fixed-strings --line-regexp 'ignored local copy' ${migrationCheckout}/.ignored-local`,
  `grep --fixed-strings --line-regexp 'uncommitted edit' ${migrationCheckout}/tracked.txt`,
  `grep --fixed-strings --line-regexp 'linked edit' ${migrationCheckout}/.claude/worktrees/linked/tracked.txt`,
  `test "$(git -C ${migrationCheckout}/.claude/worktrees/linked rev-parse --show-toplevel)" = ${migrationCheckout}/.claude/worktrees/linked`,
  `git -C ${migrationCheckout} worktree list --porcelain > /root/step19-current-worktrees.txt`,
  'diff --unified /root/step19-migration-source-worktrees.txt /root/step19-current-worktrees.txt',
];

/**
 Refuse a missing entry, a different mount, an inode swap or a single hidden file.
 */
export const requireTheEmptyDirectory: readonly string[] = [
  `test "$(findmnt --noheadings --output SOURCE --target ${migrationCheckout})" = ${migrationHomeDataset}`,
  `test -d ${migrationCheckout} && test ! -L ${migrationCheckout} || exit 1`,
  `test -d ${original} && test ! -L ${original} || exit 1`,
  `test "$(stat --format='%d:%i:%u:%g:%a' ${migrationCheckout})" = "$(cat ${recovery}/empty)"`,
  `test "$(stat --format='%d:%i:%u:%g:%a' ${original})" = "$(cat ${recovery}/before)"`,
  `contents=$(find ${migrationCheckout} -mindepth 1 -maxdepth 1 -printf x -quit)`,
  'test -z "$contents"',
];

/**
 The workstation uses GNU mv. Ubuntu 24.04's coreutils 9.4 lacks --exchange.
 Its guest recipe installs build-essential to build OpenZFS.
 Exercise the same kernel operation there with the system headers.
 Both paths must already exist. Neither path may turn into a copy and a deletion.
 */
const prepareDirectoryExchange: readonly string[] = [
  `mv --help > ${recovery}/move-options`,
  `if ! grep --fixed-strings --quiet -- '--exchange' ${recovery}/move-options; then`,
  `  cc -x c -o ${recovery}/exchange - <<'SWAP_DIRECTORIES'`,
  '#define _GNU_SOURCE',
  '#include <fcntl.h>',
  '#include <stdio.h>',
  '#include <stdlib.h>',
  'int main(int argc, char **argv) {',
  '    if (argc != 3) return EXIT_FAILURE;',
  '    if (renameat2(AT_FDCWD, argv[1], AT_FDCWD, argv[2], RENAME_EXCHANGE) == 0) return EXIT_SUCCESS;',
  '    perror("renameat2(RENAME_EXCHANGE)");',
  '    return EXIT_FAILURE;',
  '}',
  'SWAP_DIRECTORIES',
  'fi',
];

/**
 Once for cutover and once in the opposite direction after proving both identities.
 */
const exchange: readonly string[] = [
  `if test -x ${recovery}/exchange; then`,
  `  ${recovery}/exchange ${original} ${migrationCheckout}`,
  'else',
  `  mv --exchange --no-copy --no-target-directory -- ${original} ${migrationCheckout}`,
  'fi',
];

//endregion Original checkout and empty mount directory

//region The switch

/**
 Only an explicit mount attaches the copy, after the immutable directory passes inspection.
 */
const switchToTheCopy: readonly string[] = [
  `test "$(findmnt --noheadings --output SOURCE --mountpoint ${migrationStaging})" = ${migrationCheckoutDataset}`,
  `test "$(findmnt --noheadings --output SOURCE --target ${migrationCheckout})" = ${migrationHomeDataset}`,
  `test "$(zfs get -H -o value mounted ${migrationNested})" = no`,
  `test "$(zfs get -H -o value canmount ${migrationCheckoutDataset})" = noauto`,
  `mkdir --mode=0700 ${recovery}`,
  ...prepareDirectoryExchange,
  `mkdir --mode=0755 ${original}`,
  `stat --format='%d:%i:%u:%g:%a' ${migrationCheckout} > ${recovery}/before`,
  `stat --format='%d:%i:%u:%g:%a' ${original} > ${recovery}/empty`,
  `test "$(stat --format=%d ${migrationCheckout})" = "$(stat --format=%d ${original})"`,
  `zfs unmount ${migrationCheckoutDataset}`,
  ...exchange,
  ...requireTheEmptyDirectory,
  `chattr +i ${migrationCheckout}`,
  `lsattr -d ${migrationCheckout} > ${recovery}/attributes`,
  `grep --extended-regexp '^[^ ]*i' ${recovery}/attributes`,
  `test -f ${original}/.git/HEAD`,
  'echo "STEP19-MIGRATION protected=yes"',
  `zfs set mountpoint=${migrationCheckout} ${migrationCheckoutDataset}`,
  `test "$(zfs get -H -o value mounted ${migrationCheckoutDataset})" = no`,
  `zfs mount ${migrationCheckoutDataset}`,
  `mount --make-rprivate ${migrationCheckout}`,
  `zfs set canmount=on ${migrationCheckoutDataset}`,
  `test "$(findmnt --noheadings --output SOURCE --mountpoint ${migrationCheckout})" = ${migrationCheckoutDataset}`,
  `test "$(findmnt --noheadings --output PROPAGATION --mountpoint ${migrationCheckout})" = private`,
  ...verifyTheFiles,
  'echo "STEP19-MIGRATION switched=yes"',
];

/**
 Both markers belong with the commands that establish the new checkout and protect the original.
 */
export const theCheckoutSwitchStep: MigrationStep = {
  name: 'switch-the-mounts',
  section: 'Switch the mounts at the same path',
  commands: switchToTheCopy,
  markers: [
    'STEP19-MIGRATION protected=yes',
    'STEP19-MIGRATION switched=yes',
  ],
};

//endregion The switch

//region The rollback

/**
 Restore the directory, keep the staged dataset, and prove work in each is still in its own place.
 */
export const restoreTheOriginal: readonly string[] = [
  `test "$(findmnt --noheadings --output SOURCE --mountpoint ${migrationCheckout})" = ${migrationCheckoutDataset}`,
  `printf 'work after the switch\\n' > ${migrationCheckout}/only-on-the-copy`,
  `zfs set canmount=noauto ${migrationCheckoutDataset}`,
  `zfs unmount ${migrationCheckoutDataset}`,
  ...requireTheEmptyDirectory,
  `zfs set mountpoint=${migrationStaging} ${migrationCheckoutDataset}`,
  `test "$(zfs get -H -o value mounted ${migrationCheckoutDataset})" = no`,
  `chattr -i ${migrationCheckout}`,
  ...exchange,
  `test "$(stat --format='%d:%i:%u:%g:%a' ${migrationCheckout})" = "$(cat ${recovery}/before)"`,
  `test "$(stat --format='%d:%i:%u:%g:%a' ${original})" = "$(cat ${recovery}/empty)"`,
  ...verifyTheFiles,
  `test ! -e ${migrationCheckout}/only-on-the-copy`,
  `git --no-optional-locks -C ${migrationCheckout} status --porcelain=v1 --untracked-files=all --ignored=matching > ${recovery}/status`,
  `diff --unified /root/step19-migration-source-status.txt ${recovery}/status`,
  `zfs mount -o ro ${migrationCheckoutDataset}`,
  `test "$(findmnt --noheadings --output SOURCE --mountpoint ${migrationStaging})" = ${migrationCheckoutDataset}`,
  `grep --fixed-strings --line-regexp 'work after the switch' ${migrationStaging}/only-on-the-copy`,
  `zfs unmount ${migrationCheckoutDataset}`,
  `zfs mount ${migrationNested}`,
  `grep --fixed-strings --line-regexp 'the nested dataset answers' ${migrationCheckout}/package/vm-builder-output/cli-output.txt`,
  `zfs unmount ${migrationNested}`,
  'echo "STEP19-MIGRATION restored=original-and-linked-worktree preserved=copy-and-nested-dataset"',
];

//endregion The rollback
