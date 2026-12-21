/**
 Name of the user unit mvm runs libvirt's session daemon in, without `.service`.

 All clients of the user session share this service. A second `systemd-run`
 for the same name fails and mvm waits for the daemon the first starter began.
 Keep the name independent of per-user paths so a caller can identify the
 shared service without loading a guest's configuration.
 */
export const SESSION_DAEMON_UNIT = 'mvm-libvirt-session';

/**
 Identifies requests worth comparing to the full standard command.
 */
export const SESSION_DAEMON_UNIT_OPTION: string = `--unit=${SESSION_DAEMON_UNIT}`;

/**
 Name of the daemon that tool becomes.
 */
export const DAEMON_NAME = 'virtqemud';

/**
 Seconds the session daemon may stay idle before it exits.

 Basis: libvirt forks its own session daemon with `--timeout=120` (libvirt 12.9
 `src/rpc/virnetsocket.c`, `virNetSocketForkDaemon`), so a daemon mvm starts
 behaves like the one `virsh` used to start. The daemon does not count a
 running domain as idle (`virNetDaemonAddShutdownInhibition`,
 `src/rpc/virnetdaemon.c`), so guests keep it up.
 */
export const SESSION_DAEMON_IDLE_TIMEOUT_SECONDS = 120;

/**
 Renders the arguments `systemd-run` gets: the unit name with its settings, then
 the daemon command, then the daemon's idle timeout.

 @param daemon - Command that runs `virtqemud`, then its leading arguments

 @param memoryMax - Cap on the memory of every guest together, as the decided
 fraction of the machine's memory is read at start time

 @returns Arguments after the executable name

 @example
 ```ts
 startArguments({ daemon: ['virtqemud'], memoryMax: '47364M' }); // => ['--user', '--unit=mvm-libvirt-session', ..., 'virtqemud', '--timeout=120']
 ```
 */
export function startArguments({
  daemon,
  memoryMax,
}: {
  readonly daemon: readonly string[];
  readonly memoryMax: string;
},): readonly string[] {
  return [
    '--user',
    SESSION_DAEMON_UNIT_OPTION,
    // Removes the unit when the daemon exits, so the fixed name is free for the next start.
    '--collect',
    // Keeps the manager from reading a `${NAME}`, a whole `$NAME` or a `$$` in the daemon command or its arguments; a daemon
    // path holding a dollar then reaches virsh's daemon as it was written.
    '--expand-environment=no',
    `--property=MemoryMax=${memoryMax}`,
    // `continue`: a guest the kernel kills for the cap must not stop the daemon and every other guest.
    '--property=OOMPolicy=continue',
    // `cgroup`: the unit stays up while any guest process lives after the daemon exits, as it did before the unit
    // existed. systemd.service(5) on systemd 262: "If set to cgroup, the service will be considered running as long as
    // at least one process in the cgroup has not exited".
    '--property=ExitType=cgroup',
    ...daemon,
    `--timeout=${String(SESSION_DAEMON_IDLE_TIMEOUT_SECONDS,)}`,
  ];
}
