/**
 Init-system-specific cloud-init helpers for systemd and OpenRC.
 Generates runcmd and write_files blocks for enabling qemu-guest-agent
 and configuring serial console autologin on Linux guests.
 */

import type { DevToolsCompiledFile, } from './dev-tools-compiled-programs.ts';
import type { InitSystem, } from './registry.ts';

//region Guest agent under a confining SELinux policy

/**
 Path of the systemd drop-in that starts the guest agent through `/usr/bin/env`.
 A distro that confines the agent with SELinux gets this file from cloud-init
 before the agent is enabled.
 */
export const GUEST_AGENT_DROP_IN_PATH =
  '/etc/systemd/system/qemu-guest-agent.service.d/mvm-unconfined.conf';

/**
 Write-files entry that starts `qemu-guest-agent` through `/usr/bin/env`.

 Fedora labels the agent binary `virt_qemu_ga_exec_t` and starts it from
 `/usr/lib/systemd/system/qemu-guest-agent.service`,
 whose unit file the policy turns into the `virt_qemu_ga_t` domain.
 That domain may not read the virtiofs share (`virtiofs_t`),
 write the guest's own files (`admin_home_t`),
 execute a file it wrote (`virt_qemu_ga_tmp_t`),
 or open a TCP connection,
 so every `mvm` route into the guest is refused.

 `/usr/bin/env` is labeled `bin_t`,
 which the policy lets the system manager turn into `unconfined_service_t`;
 `env` then executes the agent in that domain,
 with the same arguments the distro unit passes
 (`/usr/lib/systemd/system/qemu-guest-agent.service`).
 The two `EnvironmentFile` values stay unexpanded here on purpose:
 systemd expands them from `/etc/sysconfig/qemu-ga`,
 exactly as the distro unit does.

 @returns The `write_files` list entry, already indented for cloud-init

 @example
 ```ts
 guestAgentUnconfinedDropInEntry();
 // => '  - path: /etc/systemd/system/qemu-guest-agent.service.d/mvm-unconfined.conf\n    content: |\n      [Service]\n…'
 ```
 */
function guestAgentUnconfinedDropInEntry(): string {
  return `  - path: ${GUEST_AGENT_DROP_IN_PATH}
    owner: root:root
    content: |
      [Service]
      ExecStart=
      ExecStart=/usr/bin/env /usr/bin/qemu-ga --method=virtio-serial --path=/dev/virtio-ports/org.qemu.guest_agent.0 -F\${FSFREEZE_HOOK_PATHNAME} $QEMU_GA_ARGS`;
}

//endregion Guest agent under a confining SELinux policy

//region Guest agent's survival of a command the kernel's OOM killer ends

/**
 Path of the systemd drop-in that keeps the guest agent running when the
 kernel's out-of-memory killer ends a command `mvm` started.
 */
export const GUEST_AGENT_COMMAND_OOM_DROP_IN_PATH =
  '/etc/systemd/system/qemu-guest-agent.service.d/mvm-command-oom.conf';

/**
 Write-files entry that sets `OOMPolicy=continue` on the guest agent.

 Every command `mvm exec` starts is a child of the agent,
 so it lives in the agent's own unit, `qemu-guest-agent.service`,
 and the kernel's out-of-memory killer ends it there when the guest runs out
 of memory: a release build's `rustc` reached 5.4 GB in a guest of 8 GiB.
 systemd's default `OOMPolicy=stop` for a service then stops the whole unit,
 which kills the agent too, and the distro unit's `Restart=always` starts a
 new one.
 The agent keeps every started command's process ID and captured output in
 memory only (`qga/commands.c`, `guest_exec_state`),
 so the stop loses the result of every command started before it:
 `guest-exec-status` then answers that the PID does not exist.
 `OOMPolicy=continue` keeps the agent, which reports the command the kernel
 ended as a signalled exit, 128 plus the signal number.

 @returns The `write_files` list entry, already indented for cloud-init

 @example
 ```ts
 guestAgentCommandOomDropInEntry();
 // => '  - path: /etc/systemd/system/qemu-guest-agent.service.d/mvm-command-oom.conf\n    content: |\n      [Service]\n      OOMPolicy=continue'
 ```
 */
function guestAgentCommandOomDropInEntry(): string {
  return `  - path: ${GUEST_AGENT_COMMAND_OOM_DROP_IN_PATH}
    owner: root:root
    content: |
      [Service]
      OOMPolicy=continue`;
}

//endregion Guest agent's survival of a command the kernel's OOM killer ends

/**
 Both serial consoles return control to the same virsh client on logout.
 */
const LOGOUT_NOTICE = 'Session ended. Press Ctrl+] to disconnect.';

//region Systemd user-data helpers

/**
 Path of the systemd drop-in that keeps the guest agent from starting while
 cloud-init installs its package, before the bake has finished its own steps.
 */
export const GUEST_AGENT_BAKE_GATE_DROP_IN_PATH =
  '/etc/systemd/system/qemu-guest-agent.service.d/mvm-bake-gate.conf';

/**
 Guest path of the marker file a template bake writes once every bake step has
 finished. The host waits for this file before shutting a bake down, so an
 image that already starts the guest agent at boot, as CachyOS Server Edition
 does, still finishes its recipe and cleanup first.
 */
export const GUEST_BAKE_READY_MARKER_PATH = '/run/mvm-bake-ready';

/**
 Generates the `bootcmd` block that gates the guest agent's package-install
 start until the bake's `runcmd` chain removes the gate.

 @param initSystem - target init system, no gate on OpenRC

 @returns cloud-init `bootcmd` block, or empty text for OpenRC

 @example
 ```ts
 templateBootcmd({ initSystem: 'systemd' });
 ```
 */
export function templateBootcmd({
  initSystem,
}: {
  readonly initSystem: InitSystem;
},): string {
  if (initSystem !== 'systemd')
    return '';
  return `bootcmd:
  - [ mkdir, --parents, /etc/systemd/system/qemu-guest-agent.service.d ]
  - [ sh, -c, 'printf "%s\\n" "[Unit]" "ConditionPathExists=${GUEST_BAKE_READY_MARKER_PATH}" > ${GUEST_AGENT_BAKE_GATE_DROP_IN_PATH}' ]
`;
}

/**
 Generates the `power_state` block that powers a bake's guest off when
 cloud-init ends with the bake unfinished and no guest agent running: nothing
 else could tell the host, for example when the agent's package never arrived.
 A guest whose agent runs stays up, so the host can ask it what failed.

 @returns cloud-init `power_state` block

 @example
 ```ts
 templatePowerState();
 ```
 */
export function templatePowerState(): string {
  return `power_state:
  mode: poweroff
  condition: [ sh, -c, 'test ! -e ${GUEST_BAKE_READY_MARKER_PATH} && ! pidof qemu-ga' ]
`;
}

/**
 One `write_files` entry that writes a POSIX shell script into the guest.

 @param script - script text

 @param scriptPath - guest path the script is written to

 @returns cloud-init `write_files` list entry

 @example
 ```ts
 scriptEntry({ script, scriptPath: '/root/mvm-dev-tools-recipe.sh' });
 ```
 */
function scriptEntry({
  script,
  scriptPath,
}: {
  readonly script: string;
  readonly scriptPath: string;
},): string {
  /**
   Script lines indented under the YAML block scalar.
   */
  const body = script.trimEnd()
    .split('\n',)
    .map(function indent(line,) {
      return (line === '') ? '' : `      ${line}`;
    },)
    .join('\n',);
  return `  - path: ${scriptPath}
    owner: root:root
    permissions: '0755'
    content: |
${body}`;
}

/**
 Generates write_files and runcmd entries for enabling qemu-guest-agent on
 systemd distros, running the dev-tools recipe first when the guest carries it
 and the machine-traces removal script right before the guest agent starts.

 @param devTools - recipe script and guest path, when the bake installs the tools

 @param guestAgentIsSelinuxConfined - whether this guest confines the agent

 @param machineTraces - removal script and guest path, when the bake cleans up

 @returns cloud-init write_files and runcmd blocks for systemd

 @example
 ```ts
 templateRuncmdSystemd({ guestAgentIsSelinuxConfined: false });
 ```
 */
function templateRuncmdSystemd({
  devTools,
  guestAgentIsSelinuxConfined,
  machineTraces,
}: {
  readonly devTools?: {
    readonly compiledFiles?: readonly DevToolsCompiledFile[];
    readonly script: string;
    readonly scriptPath: string;
  };
  readonly guestAgentIsSelinuxConfined: boolean;
  readonly machineTraces?: {
    readonly script: string;
    readonly scriptPath: string;
  };
},): string {
  /**
   Drop-ins the guest agent's unit reads when it first starts.
   */
  const dropIns = [
    ...(devTools === undefined ? [] : [scriptEntry(devTools,),]),
    ...(machineTraces === undefined ? [] : [scriptEntry(machineTraces,),]),
    ...(guestAgentIsSelinuxConfined ? [guestAgentUnconfinedDropInEntry(),] : []),
    guestAgentCommandOomDropInEntry(),
  ];
  /**
   Commands that let the guest agent start: the gate goes, then systemd reads
   the units again.
   */
  const openGate = [
    `rm --force ${GUEST_AGENT_BAKE_GATE_DROP_IN_PATH}`,
    'systemctl daemon-reload',
  ];
  /**
   Commands that install the recipe, remove machine traces, trim the disk,
   start the guest agent and only then write the marker, so a failed bake
   never looks ready. A confined guest's agent may already run, started at boot
   before its drop-in stood, and `enable --now` leaves a running unit alone:
   only a restart moves it into the domain that may answer the host.
   */
  /**
   Files from the seed ISO's finished compiled archives copied to where the
   recipe reads them, mounted only when the bake carries any.
   */
  const compiledCopySteps = (devTools?.compiledFiles ?? []).length === 0
    ? []
    : [
      'mkdir --parents /mnt/mvm-seed /root/mvm-dev-tools-compiled',
      'mount --read-only "$(blkid --label cidata --output device | head --lines=1)" /mnt/mvm-seed',
      ...(devTools?.compiledFiles ?? []).map(function copiesOf(file,) {
        return `cp /mnt/mvm-seed/${file.isoName} /root/mvm-dev-tools-compiled/${file.guestName}`;
      },),
      'umount /mnt/mvm-seed',
    ];
  /**
   Commands that install the recipe, clear traces and start the guest agent.
   */
  const bakeSteps = [
    ...compiledCopySteps,
    ...(devTools === undefined
      ? []
      : [`/bin/sh ${devTools.scriptPath} > /root/mvm-dev-tools-bake.log 2>&1`,]),
    ...(machineTraces === undefined ? [] : [`/bin/sh ${machineTraces.scriptPath}`,]),
    ...(((devTools === undefined) && (machineTraces === undefined))
      ? []
      : [
        '(fstrim --all 2>/dev/null || true)',
        'sync',
      ]),
    ...openGate,
    'systemctl enable --now qemu-guest-agent',
    ...(guestAgentIsSelinuxConfined ? ['systemctl restart qemu-guest-agent',] : []),
    `touch ${GUEST_BAKE_READY_MARKER_PATH}`,
  ];
  /**
   Commands run when a bake step failed: the agent starts all the same, so the
   host can ask it what cloud-init recorded, and the step still fails.
   */
  const failureSteps = [
    ...openGate,
    'systemctl restart qemu-guest-agent',
  ];
  /**
   Commands that run the bake chain and then start the guest agent.
   */
  const runcmdLines = [
    `  - /bin/sh -c '${bakeSteps.join(' && ',)} || { ${failureSteps.join('; ',)}; exit 1; }'`,
  ];
  return `write_files:
${dropIns.join('\n',)}
runcmd:
${runcmdLines.join('\n',)}
`;
}

/**
 Generates write_files and runcmd for serial autologin on systemd distros.
 Overrides the serial-getty service for ttyS0 with autologin for the given user.
 
 @param user - Login username for autologin
 
 @returns Cloud-init write_files and runcmd blocks
 
 @example
 ```ts
 vmAutologinSystemd('ubuntu');
 ```
 */
function vmAutologinSystemd(user: string,): string {
  return `write_files:
  - path: /etc/systemd/system/serial-getty@ttyS0.service.d/autologin.conf
    content: |
      [Service]
      ExecStart=
      ExecStart=-/sbin/agetty --autologin ${user} --noclear %I $TERM
      Restart=no
  - path: /home/${user}/.bash_logout
    owner: ${user}:${user}
    content: |
      echo ""
      echo "${LOGOUT_NOTICE}"
runcmd:
  - systemctl daemon-reload
  - systemctl restart serial-getty@ttyS0.service
`;
}

//endregion Systemd user-data helpers

//region OpenRC user-data helpers

/**
 Generates runcmd entries for enabling qemu-guest-agent on OpenRC distros (Alpine).
 
 @returns Cloud-init runcmd block for OpenRC
 
 @example
 ```ts
 templateRuncmdOpenrc(); // => 'runcmd:\n  - rc-update add qemu-guest-agent\n  ...'
 ```
 */
function templateRuncmdOpenrc(): string {
  return `runcmd:
  - /bin/sh -c 'rc-update add qemu-guest-agent && service qemu-guest-agent start && touch ${GUEST_BAKE_READY_MARKER_PATH}'
`;
}

/**
 Generates write_files and runcmd for serial autologin on OpenRC distros (Alpine).
 Appends an agetty entry to `/etc/inittab` and sends SIGHUP to init.
 
 @param user - Login username for autologin
 
 @returns Cloud-init write_files and runcmd blocks
 
 @example
 ```ts
 vmAutologinOpenrc('alpine');
 ```
 */
function vmAutologinOpenrc(user: string,): string {
  return `write_files:
  - path: /etc/inittab
    append: true
    content: |
      ttyS0::respawn:/sbin/agetty --autologin ${user} 115200 ttyS0 vt100
  - path: /home/${user}/.ash_logout
    owner: ${user}:${user}
    content: |
      echo ""
      echo "${LOGOUT_NOTICE}"
runcmd:
  - kill -HUP 1
`;
}

//endregion OpenRC user-data helpers

//region Init system dispatch

/**
 Dispatches to the correct template runcmd generator, {@link templateRuncmdOpenrc}
 or {@link templateRuncmdSystemd}, for the given init system.
 
 @param guestAgentIsSelinuxConfined - Whether the guest confines the agent with SELinux

 @param initSystem - Target init system

 @returns Cloud-init write_files and runcmd block
 
 @example
 ```ts
 templateRuncmd({ guestAgentIsSelinuxConfined: true, initSystem: 'systemd' });
 ```
 */
export function templateRuncmd({
  devTools,
  guestAgentIsSelinuxConfined,
  initSystem,
  machineTraces,
}: {
  readonly devTools?: {
    readonly compiledFiles?: readonly DevToolsCompiledFile[];
    readonly script: string;
    readonly scriptPath: string
  };
  readonly guestAgentIsSelinuxConfined: boolean;
  readonly initSystem: InitSystem;
  readonly machineTraces?: {
    readonly script: string;
    readonly scriptPath: string
  };
},): string {
  if (initSystem === 'openrc')
    return templateRuncmdOpenrc();
  return templateRuncmdSystemd({
    ...(devTools === undefined ? {} : { devTools, }),
    guestAgentIsSelinuxConfined,
    ...(machineTraces === undefined ? {} : { machineTraces, }),
  },);
}

/**
 Dispatches to the correct autologin generator, {@link vmAutologinOpenrc} or
 {@link vmAutologinSystemd}, for the given init system.
 
 @param initSystem - Target init system
 
 @param user - Login username
 
 @returns Cloud-init write_files and runcmd blocks
 
 @example
 ```ts
 vmAutologin({ initSystem: 'systemd', user: 'ubuntu' });
 ```
 */
export function vmAutologin({
  initSystem,
  user,
}: {
  readonly initSystem: InitSystem;
  readonly user: string;
},): string {
  if (initSystem === 'openrc')
    return vmAutologinOpenrc(user,);
  return vmAutologinSystemd(user,);
}

//endregion Init system dispatch
