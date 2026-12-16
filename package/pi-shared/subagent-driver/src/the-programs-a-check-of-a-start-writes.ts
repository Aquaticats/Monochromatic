/**
 The programs the launcher and the driver of one check of a start after a merge to this package's source find on their `PATH`: the two
 service-manager tools, `mise`, Pi, and the `git` the driver alone asks.

 Each is written under the check's scratch folder and answers for this machine only what the check needs: `systemd-run` runs the unit's
 own command in the check's process tree rather than asking this machine's manager for a unit, and `systemctl` names no unit at all.

 @module
 */

import { join, } from 'node:path';
import { shellWordOf, } from './shell-word-of-a-path.ts';
import { writeProgram, } from './the-stand-ins-of-a-check-of-a-start.ts';
import { STAND_IN_PI_BEHAVIOUR_VARIABLE, } from './what-the-stand-in-pi-of-a-check-answers.ts';

//region The programs the launcher and the driver find

/**
 Writes `mise`, which answers the `PATH` the session's own processes get and the node a unit runs.

 @param folder - the folder the program is written in

 @param sessionPath - the `PATH` the session's own processes get

 @param node - the path of the node a unit runs

 @example
 ```ts
 await writeMise({ folder: bin, sessionPath: '/usr/bin', node: '/bin/node', },);
 ```
 */
export async function writeMise({
  folder,
  sessionPath,
  node,
}: {
  readonly folder: string;
  readonly sessionPath: string;
  readonly node: string;
},): Promise<void> {
  await writeProgram({
    folder,
    name: 'mise',
    body: `case "$*" in
  'exec -- printenv PATH')
    printf '%s\\n' '${sessionPath}'
    exit 0
    ;;
  *'command -v node'*)
    printf '%s\\n' '${node}'
    exit 0
    ;;
esac
exit 1
`,
  },);
}

/**
 Writes `systemctl`, which names no unit this machine holds: every question the launcher and the driver ask it is answered for a
 machine with no Pi unit running and no unit of the check's own name.

 @param folder - the folder to write it in

 @example
 ```ts
 await writeSystemctl(bin,);
 ```
 */
export async function writeSystemctl(folder: string,): Promise<void> {
  await writeProgram({
    folder,
    name: 'systemctl',
    body: `case "$*" in
  *'--property=LoadState'*)
    printf '%s\\n' 'not-found'
    exit 0
    ;;
  *'is-active'*)
    printf '%s\\n' 'inactive'
    exit 0
    ;;
esac
printf '%s\\n' ''
exit 0
`,
  },);
}

/**
 Writes `systemd-run`, which runs the unit's own command in this process's place rather than asking this machine's service manager for
 a unit: the last words of a unit command are the driver, and running them here is what makes this check a start of the driver rather
 than a stand-in for one.

 The unit inherits nothing but the words `--setenv` names, as a real unit does. One seam is handed on beside them: the bound of the
 three answers a start waits for, which this package's own tests use and which names no run of this machine
 (`START_UP_ANSWER_MILLISECONDS_VARIABLE`), so the arm whose stand-in Pi never answers is refused inside this check's own bound rather
 than after the shipped two minutes for each answer.

 The unit runs inside a private user and mount namespace of its own exactly when the launcher's unit command carries a path property
 (`ReadOnlyPaths=` or `ReadWritePaths=`), as a real systemd unit does: the launcher's own switch decides whether the checkout is
 enclosed, and this stand-in reads that same unit's words rather than keeping a second switch of its own.

 @param folder - the folder to write it in

 @example
 ```ts
 await writeSystemdRun(bin,);
 ```
 */
export async function writeSystemdRun(folder: string,): Promise<void> {
  await writeProgram({
    folder,
    name: 'systemd-run',
    body: `unitPath=''
unitHome=''
unitLimits=''
startUpAnswers=''
unitWords=''
enclosesTheCheckout=0
for word in "$@"; do
  case "$word" in
    --setenv=PATH=*) unitPath="\${word#--setenv=PATH=}" ;;
    --setenv=HOME=*) unitHome="\${word#--setenv=HOME=}" ;;
    --setenv=PI_RUNS_POOL_LIMITS=*) unitLimits="\${word#--setenv=PI_RUNS_POOL_LIMITS=}" ;;
    --setenv=XDG_RUNTIME_DIR=*) ;;
    --property=ReadOnlyPaths=*|--property=ReadWritePaths=*) enclosesTheCheckout=1 ;;
    --user|--wait|--collect|--quiet|--pipe|--expand-environment=no|--slice=*|--unit=*|--property=*) ;;
    *) unitWords="\${unitWords} \${word}" ;;
  esac
done
# The one bound this check hands on, which is the seam this package's tests use and which no launcher of a real run sets.
startUpAnswers="\${PI_RUNS_START_UP_ANSWER_MILLISECONDS:-}"
# The unit inherits nothing else, which is what a systemd unit gets.
# shellcheck disable=SC2086
if [ "\${enclosesTheCheckout}" = 1 ]; then
  exec unshare --user --map-current-user --mount --propagation private env -i PATH="\${unitPath}" HOME="\${unitHome}" \${unitLimits:+PI_RUNS_POOL_LIMITS="\${unitLimits}"} \${startUpAnswers:+PI_RUNS_START_UP_ANSWER_MILLISECONDS="\${startUpAnswers}"} \${unitWords}
fi
exec env -i PATH="\${unitPath}" HOME="\${unitHome}" \${unitLimits:+PI_RUNS_POOL_LIMITS="\${unitLimits}"} \${startUpAnswers:+PI_RUNS_START_UP_ANSWER_MILLISECONDS="\${startUpAnswers}"} \${unitWords}
`,
  },);
}

/**
 Writes `pi`, which answers `--help` as Pi does and starts the stand-in Pi program for the RPC protocol.

 @param folder - the folder the program is written in

 @param node - the node that runs the stand-in

 @param standIn - the stand-in Pi's own file

 @param behaviour - the behaviour this start's stand-in Pi gets

 @param sessionBusAddress - the session-bus address the account's `gh` reaches its keyring through, when the check has one

 @example
 ```ts
 await writePi({ folder: bin, node: '/bin/node', standIn: '/pkg/src/a-stand-in-pi-that-takes-a-turn.ts', behaviour: 'a-turn', sessionBusAddress: 'unix:path=/run/user/1000/bus' },);
 ```
 */
export async function writePi({
  folder,
  node,
  standIn,
  behaviour,
  sessionBusAddress,
}: {
  readonly folder: string;
  readonly node: string;
  readonly standIn: string;
  readonly behaviour: string;
  readonly sessionBusAddress?: string;
},): Promise<void> {
  await writeProgram({
    folder,
    name: 'pi',
    body: `if [ "$1" = '--help' ]; then
  printf '%s\\n' 'Usage: pi [options]'
  exit 0
fi
exec env ${STAND_IN_PI_BEHAVIOUR_VARIABLE}=${shellWordOf({ word: behaviour, })} ${((sessionBusAddress === undefined) ? '' : `DBUS_SESSION_BUS_ADDRESS=${shellWordOf({ word: sessionBusAddress, })} `)}'${node}' '${standIn}' "$@"
`,
  },);
}

//endregion The programs the launcher and the driver find
