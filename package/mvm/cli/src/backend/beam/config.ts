/**
 Beam backend configuration: the command that drives Beam, the machine naming
 rule, the three CPU tiers, and the published hourly rates.

 The backend drives the `beam` command rather than Beam's HTTP interface, so the
 account credential stays in Beam's own configuration file and this backend never
 reads it. Every provider identifier, address and link the command prints stays
 out of mvm's lines and errors: the parser reads only the fields mvm needs and the
 error reporter masks anything that looks like one.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';

//region Command

/**
 Environment variable naming the command that runs `beam`, as a JSON array of
 non-empty strings, as `MVM_VIRSH_COMMAND` names `virsh`.
 */
export const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';

/**
 Advice shown when the `beam` command cannot be found or started.
 */
export const BEAM_REMEDY =
  'The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example ["beam"]).';

/**
 The command mvm runs for every Beam operation: the executable and any leading
 arguments, read from {@link BEAM_COMMAND_ENV} at call time so a test can point it
 at a stand-in.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 beamCommand(); // ['beam']
 ```
 */
export function beamCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[BEAM_COMMAND_ENV] ?? '';
  if (value === '') {
    return ['beam',];
  }
  return parseToolCommand({
    example: JSON.stringify(['beam',],),
    value,
    variable: BEAM_COMMAND_ENV,
  },);
}

//endregion Command

//region Tiers and their limits

/**
 A CPU capacity tier Beam sells for a machine.
 */
export type BeamTier = 'spot' | 'shared' | 'performance';

/**
 The tier a create asks for first: spot capacity, whose machine Beam may preempt
 with thirty seconds' notice.
 */
export const PREFERRED_TIER: BeamTier = 'spot';

/**
 The day the published hourly rates in {@link BEAM_TIER_RATES_USD} were read.

 Beam's command prints no hourly VM tier price, checked on 2026-12-16 against
 `beam-client` 0.2.245 (`package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`), so the
 rates stay written here and every line mvm prints names the day they were read.
 */
export const BEAM_RATES_READ_ON = '2026-12-15';

/**
 The hourly price of one vCPU and one GiB of memory on each tier, in USD,
 excluding tax, as Beam's price page published them on {@link BEAM_RATES_READ_ON}
 (issue 6977).

 Beam's command prints no hourly VM tier price, checked on 2026-12-16 against
 `beam-client` 0.2.245 (`package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`), so
 these published rates stay with the day they were read.

 A figure mvm prints is these rates times the machine's own vCPUs and GiB; Beam
 bills by the millisecond, and an hour of the machine is the whole bill stated in
 one figure. The rates are published prices, not a billed total.
 */
export const BEAM_TIER_RATES_USD: Readonly<Record<
  BeamTier,
  {
    readonly cpuPerHour: number;
    readonly memoryGiBHour: number;
  }
  >> = {
    performance: {
      cpuPerHour: 0.05,
      memoryGiBHour: 0.01,
    },
    shared: {
      cpuPerHour: 0.011,
      memoryGiBHour: 0.0055,
    },
    spot: {
      cpuPerHour: 0.0063,
      memoryGiBHour: 0.00135,
    },
  };

/**
 What an hour of a machine of this size on this tier costs, in USD, at the
 published rates.

 @param memoryGiB - memory the machine has, in gibibytes

 @param tier - tier the machine runs on, or asks for

 @param vcpus - virtual CPUs the machine has

 @returns USD per hour

 @example
 ```ts
 beamHourUsd({ memoryGiB: 4, tier: 'spot', vcpus: 2 }); // 0.018
 ```
 */
export function beamHourUsd({
  memoryGiB,
  tier,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly tier: BeamTier;
  readonly vcpus: number;
},): number {
  /**
   Rates the tier is billed at.
   */
  const rates = BEAM_TIER_RATES_USD[tier];
  return (vcpus * rates.cpuPerHour) + (memoryGiB * rates.memoryGiBHour);
}

/**
 How many decimals an hourly figure is printed with, matching Beam's own setup.
 */
const BEAM_HOUR_DECIMALS = 4;

/**
 Formats an hourly figure the way the create line prints it: four decimals, as
 Beam's own setup prints a VM's hour.

 @param usd - USD per hour

 @returns the figure with four decimals

 @example
 ```ts
 formatBeamHour(0.018); // '0.0180'
 ```
 */
export function formatBeamHour(usd: number,): string {
  return usd.toFixed(BEAM_HOUR_DECIMALS,);
}

//endregion Tiers and their limits

//region Name validation

/**
 Maximum length of a single DNS label (RFC 1123); the full `mvm-<name>` machine
 name must fit within it.
 */
const MAX_LABEL_LENGTH = 63;

/**
 Checks whether `c` is allowed in a hostname label body: ASCII alphanumeric or
 hyphen.

 @param c - single-character string to inspect

 @returns whether `c` is `[A-Za-z0-9-]`

 @example
 ```ts
 isHostnameChar('a'); // true
 isHostnameChar('_'); // false
 ```
 */
function isHostnameChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= 'A') && (c <= 'Z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

/**
 Validates a VM name so the resulting `mvm-<name>` is a valid RFC 1123 label,
 the same rule the other cloud backends apply: non-empty, only `[A-Za-z0-9-]`,
 no leading or trailing hyphen, within the single-label length limit.

 @param name - candidate VM name without the mvm- prefix

 @throws Error when the resulting name is invalid

 @example
 ```ts
 validateBeamName('dev-01'); // OK
 validateBeamName('dev_01'); // throws (underscore)
 ```
 */
export function validateBeamName(name: string,): void {
  /**
   Full machine name; the constraints below apply to this single label.
   */
  const fullName = `${VM_PREFIX}${name}`;
  if (name.length === 0) {
    throw new Error('invalid VM name: must not be empty',);
  }
  if (fullName.length > MAX_LABEL_LENGTH) {
    throw new Error(
      `invalid VM name "${name}": machine name ${fullName} exceeds ${String(MAX_LABEL_LENGTH,)} characters`,
    );
  }
  if (name.startsWith('-',) || name.endsWith('-',)) {
    throw new Error(
      `invalid VM name "${name}": must not start or end with a hyphen`,
    );
  }
  for (const c of name) {
    if (!isHostnameChar(c,)) {
      throw new Error(
        `invalid VM name "${name}": only letters, digits, and hyphens are allowed (no underscores or periods) for Beam machine names`,
      );
    }
  }
}

//endregion Name validation

//region Idle stop

/**
 Environment variable overriding how many idle seconds a Beam machine waits
 before Beam pauses it, so a machine whose maker was killed stops billing compute
 for itself.
 */
export const TTL_ENV = 'MVM_BEAM_TTL_SECONDS';

/**
 How many idle seconds a Beam machine waits before Beam pauses it when the
 environment names none: fifteen minutes.

 Measured on 2026-12-16 against a 1 vCPU, 1 GiB spot machine with
 `beam-client` 0.2.245, in
 `package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md`.
 `beam vm exec --json` holds the client's `keep_alive` activity lease for the
 whole command and sends a touch every `ttl / 3` seconds with a 3 s timeout
 (`beta9/abstractions/vm/__init__.py`), so a command that printed nothing for ten
 minutes through `mvm exec` never paused. `--ttl 2` and `--ttl 3` each paused a
 machine in the middle of a ninety-second silent command, which then exited 1;
 `--ttl 4` held a ninety-second command and a ten-minute silent command, which
 exited 0.

 Four seconds is the shortest limit that held the ten-minute silent command, and
 it is not the default: a connection that stalls for three seconds would pause the
 machine under a running command, and a program started in the background of the
 guest holds no lease at all. The owner decided on 2026-12-16 that a protection
 prefers to allow when it would keep something useful out. Fifteen minutes lets a
 touch fail several minutes long and a background job be asked after at leisure,
 and an idle machine still costs a quarter of an hour at most, where the limit
 before was twelve hours. An idle machine paused 17.9 s after its last command at
 `--ttl 10` and 63.6 s after it at `--ttl 60`.

 A paused machine keeps its files, its processes and its build folder, wakes
 for the next `mvm exec`, `mvm push` and `mvm pull`, and costs no compute on
 Beam's price page. `MVM_BEAM_TTL_SECONDS` replaces this limit with another
 positive whole number of seconds; `mvm destroy` removes a paused machine whole.
 */
export const DEFAULT_TTL_SECONDS = 900;

/**
 Reads how many idle seconds a Beam machine may run before Beam pauses it.

 @returns a positive whole number of seconds

 @throws Error when the variable is set to anything but a positive whole number

 @example
 ```ts
 beamTtlSeconds(); // 900 unless MVM_BEAM_TTL_SECONDS says otherwise
 ```
 */
export function beamTtlSeconds(): number {
  /**
   Value of the variable, empty text when unset.
   */
  const raw = (process.env[TTL_ENV] ?? '').trim();
  if (raw === '') {
    return DEFAULT_TTL_SECONDS;
  }
  /**
   Parsed whole number, or NaN when the text is not one.
   */
  const parsed = Number(raw,);
  if ((!Number.isInteger(parsed,)) || (parsed <= 0)) {
    throw new Error(
      `${TTL_ENV} must be a positive whole number of idle seconds, and "${raw}" is not`,
    );
  }
  return parsed;
}

//endregion Idle stop

//region Destructive operations

/**
 How long a destroy keeps reading the listing for a machine its delete was
 accepted for.

 Measured on 2026-12-15 in issue 6977: `beam vm rm` answered in 20.6 s and
 `beam vm list` showed no machine after it. Five times that measurement is 103 s,
 rounded to two minutes, so a delete Beam is slow about is not called a machine
 still standing while a caller is held at most two minutes before the answer that
 says it stands.
 */
export const DESTROY_TIMEOUT_MS = 120_000;

/**
 Delay between two reads of the listing while a destroy waits for a machine to
 leave it.
 */
export const DESTROY_POLL_MS = 1_000;

/**
 How many reads in a row must find a machine gone before a destroy calls it gone.
 */
export const SETTLED_GONE_READS = 2;

//endregion Destructive operations
