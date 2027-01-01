/**
 Shared errno guard, re-exported so every module in this package reaches one
 body through this file.
 */
export { isErrnoException, } from '@monochromatic-dev/type-guard-core/ts';

/**
 Error raised when command-line arguments do not satisfy the command contract.
 
 @example
 ```ts
 throw new CliUsageError('Missing required subcommand: up');
 ```
 */
export class CliUsageError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'CliUsageError';
}

/**
 Error raised when a config file cannot represent a WireGuard interface.
 
 @example
 ```ts
 throw new ConfigError('Config file does not exist: /etc/wireguard/mx.conf');
 ```
 */
export class ConfigError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'ConfigError';
}

/**
 Error raised when CLI cannot enter or complete privileged execution.
 
 @example
 ```ts
 throw new PrivilegeError('Unable to start sudo.');
 ```
 */
export class PrivilegeError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'PrivilegeError';
}

/**
 Error raised when application bypass state is missing,
 corrupt,
 or unsafe to mutate.
 
 @example
 ```ts
 throw new BypassStateError('Bypass state does not match interface.');
 ```
 */
export class BypassStateError extends Error {
  /**
   Stable error type name.
   */
  override name = 'BypassStateError';
}

/**
 Error raised when no physical path can carry exempt traffic.
 
 @example
 ```ts
 throw new BypassRouteError('No physical default route exists.');
 ```
 */
export class BypassRouteError extends Error {
  /**
   Stable error type name.
   */
  override name = 'BypassRouteError';
}

/**
 Error raised when OpenSnitch system-firewall configuration cannot be reconciled safely.
 
 @example
 ```ts
 throw new OpenSnitchConfigError('OpenSnitch firewall config is malformed.');
 ```
 */
export class OpenSnitchConfigError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'OpenSnitchConfigError';
}

/**
 Error raised when active OpenSnitch daemon does not converge to persisted rules.
 
 @example
 ```ts
 throw new OpenSnitchLiveReloadError('OpenSnitch live chain is incomplete.');
 ```
 */
export class OpenSnitchLiveReloadError extends OpenSnitchConfigError {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'OpenSnitchLiveReloadError';
}

/**
 Error raised when existing policy routing would override tunnel selection.
 
 @example
 ```ts
 throw new PolicyRoutingConflictError('Conflicting packet mark is active.');
 ```
 */
export class PolicyRoutingConflictError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'PolicyRoutingConflictError';
}

/**
 Error raised when a config sets `ExemptMark` and the `wg-quicker-exempt` program cannot be found
 in any root-controlled location,
 so the start stops and is rolled back.

 @example
 ```ts
 throw new WatcherMissingError({ message: 'not found', searched: ['/usr/bin/wg-quicker-exempt'] });
 ```
 */
export class WatcherMissingError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'WatcherMissingError';

  /**
   Every root-controlled location that was looked at.
   */
  readonly searched: readonly string[];

  /**
   Creates the error with the words for the person and the places searched.

   @param message - What was not found,
   what was done about it,
   and how to install the program.

   @param searched - Every location that was looked at.

   @example
   ```ts
   new WatcherMissingError({ message: 'not found', searched: [] });
   ```
   */
  public constructor(
    {
      message,
      searched,
    }: {
      readonly message: string;
      readonly searched: readonly string[];
    },
  ) {
    super(message,);
    this.searched = searched;
  }
}

/**
 Error raised when an `up` was interrupted by a signal between two of its steps,
 or while its last step ran.

 A signal's default action ends the process without an exception,
 so nothing would run the rollback that removes a half-configured tunnel;
 this error is thrown at the next step boundary instead,
 which the up's own rollback answers.
 The last step has no next boundary,
 so the refusal after it names the step that had just run.

 @example
 ```ts
 throw new UpInterruptedError({ signal: 'SIGINT', step: 'set the DNS servers' });
 ```
 */
export class UpInterruptedError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'UpInterruptedError';

  /**
   The step the up was about to run, or was running when the signal arrived.
   */
  readonly step: string;

  /**
   Creates the error naming the signal and the step that did not run,
   or the step that ran to its end after the signal arrived.

   @param signal - The signal that arrived.

   @param step - What the up was about to do, or what it was doing.

   @param during - Whether the signal arrived while that step ran.

   @example
   ```ts
   new UpInterruptedError({ signal: 'SIGINT', step: 'add the addresses' });
   ```
   */
  public constructor(
    {
      signal,
      step,
      during = false,
    }: {
      readonly signal: NodeJS.Signals;
      readonly step: string;
      readonly during?: boolean;
    },
  ) {
    super(
      during
        ? `The up was interrupted by ${signal} while it ran ${step}, so it is rolled back: what this up already created is being removed.`
        : `The up was interrupted by ${signal} before it could ${step}, so it is rolled back: what this up already created is being removed.`,
    );
    this.step = step;
  }
}

/**
 What a program this package runs is for, for the message a person reads when it is missing.
 Each entry names the program and what wg-quicker needs it for.
 */
const PROGRAM_PURPOSES: Readonly<Record<string, string>> = {
  cat: 'cat copies the peer configuration into the pipe wg reads; install coreutils and run the command again.',
  sh: 'sh is the POSIX shell wg-quicker uses to pass the peer configuration to wg over a pipe; install a POSIX shell and run the command again.',
  wg: 'wg is WireGuard\'s userspace tool, which wg-quicker runs to configure and inspect the interface; install wireguard-tools and run the command again.',
};

/**
 Error raised when an external command's program could not be started,
 for example because it is not installed.
 The command never ran,
 so there is no exit code to report.

 @example
 ```ts
 throw new CommandSpawnError({ command: 'wg', args: ['addconf'], reason: 'spawn wg ENOENT' });
 ```
 */
export class CommandSpawnError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'CommandSpawnError';

  /**
   Executable whose program could not be started.
   */
  readonly command: string;

  /**
   Arguments the executable would have received.
   */
  readonly args: readonly string[];

  /**
   Creates the error naming the program and the system's reason.

   @param command - Executable that could not be started.

   @param args - Arguments the executable would have received.

   @param reason - What the system said, such as `spawn wg ENOENT`.

   @example
   ```ts
   new CommandSpawnError({ command: 'wg', args: [], reason: 'spawn wg ENOENT' });
   ```
   */
  public constructor(
    {
      command,
      args,
      reason,
    }: {
      readonly command: string;
      readonly args: readonly string[];
      readonly reason: string;
    },
  ) {
    /**
     Fresh copy of the argument list so joining never reads a caller-owned array.
     */
    const rendered: readonly string[] = [
      ...args,
    ];
    /**
     What the missing program is for, when this package knows it.
     */
    const purpose = PROGRAM_PURPOSES[command];
    super(`Command could not be started: ${command} ${rendered.join(' ',)}\n${reason}${
      purpose === undefined ? '' : `\n${purpose}`}`,);
    this.command = command;
    this.args = rendered;
  }
}

/**
 Error raised when an external command was still running at its deadline and was ended,
 so the caller can report the call as unfinished instead of waiting for ever.

 @example
 ```ts
 throw new CommandTimeoutError({ command: 'nft', args: ['list', 'ruleset'], deadlineMilliseconds: 60_000 });
 ```
 */
export class CommandTimeoutError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'CommandTimeoutError';

  /**
   Executable that was ended.
   */
  readonly command: string;

  /**
   Arguments the executable received.
   */
  readonly args: readonly string[];

  /**
   The deadline that passed, in milliseconds.
   */
  readonly deadlineMilliseconds: number;

  /**
   Creates the error naming the command, its arguments and the deadline it passed.

   @param command - Executable that was ended.

   @param args - Arguments the executable received.

   @param deadlineMilliseconds - The deadline that passed.

   @example
   ```ts
   new CommandTimeoutError({ command: 'nft', args: [], deadlineMilliseconds: 60_000 });
   ```
   */
  public constructor(
    {
      command,
      args,
      deadlineMilliseconds,
    }: {
      readonly command: string;
      readonly args: readonly string[];
      readonly deadlineMilliseconds: number;
    },
  ) {
    /**
     Fresh copy of the argument list so joining never reads a caller-owned array.
     */
    const rendered: readonly string[] = [
      ...args,
    ];
    super(
      `Command was still running after ${String(deadlineMilliseconds,)} ms and was ended: ${command} ${rendered.join(' ',)}`,
    );
    this.command = command;
    this.args = rendered;
    this.deadlineMilliseconds = deadlineMilliseconds;
  }
}

/**
 Error raised when an external `ip`, `wg`, or `resolvectl` command exits non-zero.
 
 @example
 ```ts
 throw new CommandError({
   command: 'ip',
   args: ['link', 'add'],
   exitCode: 2,
   stderr: 'RTNETLINK answers: File exists',
 });
 ```
 */
export class CommandError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'CommandError';

  /**
   Numeric exit code reported by the failed command.
   */
  readonly exitCode: number;

  /**
   Standard error emitted by the failed command.
   */
  readonly stderr: string;

  /**
   Creates a command failure carrying exit code and captured stderr.
   
   @param command - Executable that failed.
   
   @param args - Arguments the executable received.
   
   @param exitCode - Numeric exit code the executable reported.
   
   @param stderr - Standard error the executable emitted.
   
   @example
   ```ts
   new CommandError({ command: 'ip', args: ['link'], exitCode: 2, stderr: 'x' });
   ```
   */
  public constructor(
    {
      command,
      args,
      exitCode,
      stderr,
    }: {
      readonly command: string;
      readonly args: readonly string[];
      readonly exitCode: number;
      readonly stderr: string;
    },
  ) {
    /**
     Fresh copy of the argument list so joining never reads a caller-owned array.
     */
    const rendered: readonly string[] = [
      ...args,
    ];
    super(
      `Command failed (${String(exitCode,)}): ${command} ${rendered.join(' ',)}\n${stderr}`,
    );
    this.exitCode = exitCode;
    this.stderr = stderr;
  }
}

/**
 Error raised when `wg addconf` refuses to read the peer configuration from the pipe at `/dev/stdin`.

 The message names the interface, the command and the system's error,
 and every way to allow the read,
 so the person can act on a confinement profile that refuses the pipe.

 @example
 ```ts
 throw new PeerConfigReadError({ interfaceName: 'wg0', stderr: 'fopen: Permission denied' });
 ```
 */
export class PeerConfigReadError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'PeerConfigReadError';

  /**
   Interface whose peer configuration was refused.
   */
  readonly interfaceName: string;

  /**
   Standard error `wg` printed for the refusal.
   */
  readonly stderr: string;

  /**
   Creates the error with the interface, the command and the system's refusal.

   @param interfaceName - Interface whose configuration was refused.

   @param stderr - Standard error the command printed.

   @example
   ```ts
   new PeerConfigReadError({ interfaceName: 'wg0', stderr: 'fopen: Permission denied' });
   ```
   */
  public constructor(
    {
      interfaceName,
      stderr,
    }: {
      readonly interfaceName: string;
      readonly stderr: string;
    },
  ) {
    super(
      `wg could not read the peer configuration for interface ${interfaceName} from /dev/stdin:\n${stderr}\n`
        + `wg-quicker gives the configuration to \`wg addconf ${interfaceName} /dev/stdin\` through a pipe. `
        + 'A system confinement profile for wg, such as AppArmor on Ubuntu 26.04, can refuse to reopen that pipe.\n'
        + 'Check whether AppArmor denied it:\n'
        + '  sudo journalctl -k | grep \'apparmor="DENIED"\' | grep \'profile="wg"\'\n'
        + 'If the log shows an AppArmor denial for dac_read_search or dac_override, allow the capability in the site-specific profile fragment and reload the profile:\n'
        + '  sudo sh -c \'mkdir -p /etc/apparmor.d/local && printf "%s\\n" "capability dac_read_search," >> /etc/apparmor.d/local/wg\'\n'
        + '  sudo apparmor_parser --replace /etc/apparmor.d/wg\n'
        + `Then run \`wg-quicker up ${interfaceName}\` again. `
        + 'If no AppArmor denial appears, the refusal came from something else; the error above is what wg reported.\n'
        + 'To disable the wg profile instead, which removes the confinement it provides, link it into the disable directory and unload it:\n'
        + '  sudo ln --symbolic /etc/apparmor.d/wg /etc/apparmor.d/disable/\n'
        + '  sudo apparmor_parser --remove /etc/apparmor.d/wg',
    );
    this.interfaceName = interfaceName;
    this.stderr = stderr;
  }
}

/**
 Error raised when `down` stopped before it changed anything,
 because a step that can fail (stopping a watcher, reading state) failed first.
 The tunnel is still fully up.

 @example
 ```ts
 throw new TeardownRefusedError('down wg0 stopped before changing anything');
 ```
 */
export class TeardownRefusedError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'TeardownRefusedError';
}

/**
 Error raised when `down` failed after it started removing routing.
 Traffic is blocked when the block could be installed,
 and the message says how to finish.

 @example
 ```ts
 throw new TeardownIncompleteError('down wg0 failed part way');
 ```
 */
export class TeardownIncompleteError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'TeardownIncompleteError';
}

/**
 Error raised when the traffic block of an unfinished `down` is still in place, or cannot be shown gone,
 after the attempt to remove it.
 While the block stands,
 everything that leaves the machine is dropped,
 except the clearnet traffic it was installed to let through,
 so the message names the nft table and the command that removes it.

 @example
 ```ts
 throw new TrafficBlockError('the traffic block is still in place');
 ```
 */
export class TrafficBlockError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'TrafficBlockError';
}

/**
 Error raised when the traffic block of a `down` cannot learn what the routing sends around the tunnel,
 because the state of the application bypass or the kernel's rules cannot be read.
 A block built without that knowledge would cut traffic the routing sends around the tunnel by design,
 so the `down` stops with the tunnel still up.
 It carries a marker property instead of relying on `instanceof`,
 so it is recognized across separately built bundles.

 @example
 ```ts
 throw new ClearnetUnreadableError('the state file is damaged');
 ```
 */
export class ClearnetUnreadableError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'ClearnetUnreadableError';

  /**
   Marker read by {@link isClearnetUnreadable}.
   */
  readonly clearnetUnreadable = true as const;
}

/**
 Tells whether a caught value is the error of a block that could not read what to let through.

 @param error - Caught value.

 @returns Whether it carries the marker.

 @example
 ```ts
 isClearnetUnreadable({ error: new ClearnetUnreadableError('x') }); // true
 ```
 */
export function isClearnetUnreadable({ error, }: { readonly error: unknown; },): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('clearnetUnreadable' in error)
    && (error.clearnetUnreadable === true);
}

/**
 Error raised when the resolver does not finish answering within the time limit.
 It carries a marker property instead of relying on `instanceof`,
 so it is recognized across separately built bundles.

 @example
 ```ts
 throw new ResolverTimeoutError('the resolver did not answer');
 ```
 */
export class ResolverTimeoutError extends Error {
  /**
   Stable error type name rendered by Node.
   */
  override name = 'ResolverTimeoutError';

  /**
   Marker read by {@link isResolverTimeout}.
   */
  readonly resolverTimeout = true as const;
}

/**
 Tells whether a caught value is a resolver timeout.

 @param error - Caught value.

 @returns Whether it carries the timeout marker.

 @example
 ```ts
 isResolverTimeout({ error: new ResolverTimeoutError('x') }); // true
 ```
 */
export function isResolverTimeout({ error, }: { readonly error: unknown; },): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('resolverTimeout' in error)
    && (error.resolverTimeout === true);
}
