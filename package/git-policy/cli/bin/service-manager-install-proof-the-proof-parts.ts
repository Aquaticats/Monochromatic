/**
 The commit, worktree and wrapper steps of the service-manager install proof.
 */

import { NativeVerificationError, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import {
  nonEmptyLines,
  statusOf,
} from './service-manager-install-proof-answers.ts';
import {
  containerRuntimeDirectory,
  inside,
  type Machine,
  run,
} from './service-manager-machine.ts';

/**
 The folder the release before this one is put in inside the container.
 */
export const olderRelease: string = '/opt/release-old';

/**
 The notes folder the wrapper keeps inside the runtime unit directory.
 */
export const notesFolder: string = `${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli-worktree-notes`;

/**
 How many transient units the machine holds, so a reload of its manager costs what a loaded host's costs.
 */
export const machineUnits = 200;

/**
 What a background commit answered once it ended.
 */
export type WaitedCommit = {
  /**
   The status the commit wrote for itself.
   */
  readonly status: number;
  /**
   The commit's last lines, joined onto one line.
   */
  readonly printed: string;
};

/**
 One commit through one release's wrapper in one worktree.

 @param machine - the machine the commit runs in

 @param release - the folder holding the release's `git`

 @param worktree - the worktree the commit is made in

 @param change - the text the commit writes into its own file

 @param file - the file it changes, so two commits of one worktree do not collide

 @param background - whether to leave it running, writing its status when it ends

 @returns the status line of one that ran to its end, or the line that started the other

 @example
 ```ts
 commit();
 ```
 */
export function commit({
  machine,
  release,
  worktree,
  change,
  file,
  background,
}: {
  readonly machine: Machine;
  readonly release: string;
  readonly worktree: string;
  readonly change: string;
  readonly file: string;
  readonly background: boolean;
}): Promise<string> {
  return inside({
    machine,
    script: [
      `cd ${worktree}`,
      `printf 'base\\n${change}\\n' > ${file}`,
      `${release}/git add ${file}`,
      background
        ? `{ ${release}/git commit --message '${change}' -- ${file}; echo "status=$?"; } > ${containerRuntimeDirectory}/${change}.out 2>&1 & echo started`
        : `set +e; ${release}/git commit --message '${change}' -- ${file} 2>&1 | tail -n 2; echo "status=\${PIPESTATUS[0]}"`,
    ].join('\n',),
  },);
}

/**
 Seeds one worktree with one commit through the older release, so its commit service loads that release's unit text.

 @param machine - the machine the seeding commit runs in

 @param worktree - the worktree the commit is made in

 @throws NativeVerificationError when the commit did not land, naming what the machine printed

 @example
 ```ts
 seedWorktree();
 ```
 */
export async function seedWorktree({
  machine,
  worktree,
}: {
  readonly machine: Machine;
  readonly worktree: string;
}): Promise<void> {
  /**
   The status line the seeding commit printed.
   */
  const seeded: string = await commit({
    machine,
    release: olderRelease,
    worktree,
    change: 'seed',
    file: 'a.txt',
    background: false,
  },);
  if (!seeded.includes('status=0',)) throw new NativeVerificationError(`the older release did not seed ${worktree}: ${seeded}`);
}

/**
 The status a background commit ended with, once it has ended.

 @param machine - the machine the commit ran in

 @param change - the text that names it

 @returns its status and its last lines

 @example
 ```ts
 waited();
 ```
 */
export async function waited({
  machine,
  change,
}: {
  readonly machine: Machine;
  readonly change: string;
}): Promise<WaitedCommit> {
  /**
   What the machine printed when it read the commit's own output file.
   */
  const answer: string = await inside({
    machine,
    script: [
      'set +e',
      'for _ in $(seq 1 2400); do',
      `  grep --quiet '^status=' ${containerRuntimeDirectory}/${change}.out 2>/dev/null && break`,
      '  sleep 0.05',
      'done',
      `tail -n 3 ${containerRuntimeDirectory}/${change}.out 2>/dev/null || true`,
    ].join('\n',),
  },);
  return {
    status: statusOf({ printed: answer, },),
    printed: answer.replaceAll(
      '\n',
      ' | ',
    ),
  };
}

/**
 What:
  The units the manager lists as failed,
  which is what a person sees in `systemctl --user --failed`.

 @param machine - the machine to ask

 @returns the unit names, empty when it lists none

 @example
 ```ts
 failedUnits();
 ```
 */
export async function failedUnits({ machine, }: { readonly machine: Machine; }): Promise<readonly string[]> {
  /**
   What the manager listed.
   */
  const listed: string = await inside({
    machine,
    script: "systemctl --user list-units --state=failed --all --plain --no-legend --no-pager 2>/dev/null | awk '{print $1}'",
  },);
  return nonEmptyLines({ listed, },);
}

/**
 Puts one wrapper in the container as `<folder>/git` and makes it executable.

 Why:
  `podman cp` writes the copy as the container's own user, which is the user every command here runs as, so the release
  that Git starts below this folder is the owner of what it writes and no Git call asks for a capability
  (`containerUser` in `service-manager-machine.ts`).

 @param machine - the machine to put it in

 @param wrapper - the executable to copy

 @param folder - the folder it goes in

 @example
 ```ts
 putWrapper();
 ```
 */
export async function putWrapper({
  machine,
  wrapper,
  folder,
}: {
  readonly machine: Machine;
  readonly wrapper: string;
  readonly folder: string;
}): Promise<void> {
  await inside({
    machine,
    script: `mkdir --parents ${folder}`,
  },);
  await run({ args: [
    'podman',
    'cp',
    wrapper,
    `${machine.container}:${folder}/git`,
  ], },);
  await inside({
    machine,
    script: `chmod +x ${folder}/git`,
  },);
}
