/**
 The seccomp profile the gate's containers are given, and the arguments that give it to them.

 Podman applies the containers-common default seccomp profile, whose rule for a system call it does not list is
 `SCMP_ACT_ERRNO` with errno 38 (`ENOSYS`). That profile allows `mount`, `mount_setattr` and `move_mount` but not
 `statmount` or `listmount`, so in a gate container `statmount(2)` answers `ENOSYS` exactly as an older kernel would,
 and the sweep's control then reads the live table instead of the kernel's answer
 (`doc/troubleshooting/podman-default-seccomp-blocks-statmount-in-a-container.md`).

 The gate is here to test the product where the product runs, so its containers get the host's own profile with those two
 calls added. Deriving it from what podman reports keeps every other rule the host applies, including the rules a newer
 containers-common adds, which a copy committed here would drift away from.
 */
import {
  copyFile,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  NativeVerificationError,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import {
  type ProfileRule,
  type ProfileText,
  type ReportedSecurity,
  type ParsedJson,
  type DerivedSeccompProfile,
  type GateSyscallProfile,
  theCallsTheMountSweepAsks,
  statmountAllowedVariable,
  theCallsAsOneLineNamesThem,
  podmanQueryDeadlineMilliseconds,
  thisFile,
  parsedJson,
  isReportedSecurity,
  inAlphabeticalOrder,
  mountFamilyRule,
  addedToRule,
  parsedProfile,
} from './native-gate-syscall-profile-the-profile-rules.ts';

export {
  type DerivedSeccompProfile,
  type GateSyscallProfile,
  theCallsTheMountSweepAsks,
  statmountAllowedVariable,
} from './native-gate-syscall-profile-the-profile-rules.ts';

/**
 The profile `profileText` with the sweep's calls added to its mount family's rule.

 @param profileText - the profile as read from disk

 @param profilePath - the file it came from, named in every refusal

 @returns the profile's text and the calls that had to be added

 @example
 ```ts
 const derived = derivedSeccompProfile({ profileText: await readFile(host, 'utf8'), profilePath: host });
 ```
 */
export function derivedSeccompProfile({
  profileText,
  profilePath,
}: {
  readonly profileText: string;
  readonly profilePath: string;
},): DerivedSeccompProfile {
  /**
   The host's own profile, as data.
   */
  const parsed: ProfileText = parsedProfile({
    profileText,
    profilePath,
  },);
  /**
   The rule the two calls are added to.
   */
  const rule: ProfileRule = mountFamilyRule({
    profileText: parsed,
    profilePath,
  },);
  /**
   The calls that rule lacks.
   */
  const missing: readonly string[] = theCallsTheMountSweepAsks.filter(function lacks(call,) {
    /**
     The calls the rule holds, which is an empty list when it names none.
     */
    const held: readonly string[] = rule.names ?? [];
    return !held.includes(call,);
  },);
  if (missing.length === 0)
    return {
      text: profileText,
      added: [],
    };
  /**
   The names the rule holds, which is an empty list when it names none.
   */
  const held: readonly string[] = rule.names ?? [];
  /**
   Every name the rule holds, with the missing calls in their alphabetical places.
   */
  const names: readonly string[] = missing.reduce(
    function withCall(
      soFar,
      call,
    ) {
      return inAlphabeticalOrder({
        names: soFar,
        name: call,
      },);
    },
    held,
  );
  return {
    text: `${JSON.stringify(
      addedToRule({
        parsed,
        replaced: rule,
        names,
      },),
      undefined,
      '\t',
    )}\n`,
    added: missing,
  };
}

/**
 What podman reports about the seccomp filter it applies.

 @param environment - environment the podman client runs in

 @returns the report, as podman printed it

 @example
 ```ts
 const reported = await reportedSecurity({ environment: process.env });
 ```
 */
async function reportedSecurity({ environment }: { readonly environment: NodeJS.ProcessEnv; },): Promise<ReportedSecurity> {
  /**
   The client's report, captured so it can be parsed.
   */
  const reported = await runCommand({
    command: 'podman',
    args: [
      'info',
      '--format',
      '{{json .Host.Security}}',
    ],
    capture: true,
    deadlineMilliseconds: podmanQueryDeadlineMilliseconds,
    env: environment,
  },);
  /**
   What the client printed, without the newline `podman` ends it with.
   */
  const printed: string = reported.stdout
    .trim();
  /**
   What reading that text answered.
   */
  const read: ParsedJson = parsedJson(printed,);
  if (read.kind === 'unread')
    throw new NativeVerificationError(`podman reported its security settings in a form this gate cannot read: ${printed} (${read.said ?? ''})`);
  if (!isReportedSecurity(read.value,))
    throw new NativeVerificationError(`podman reported its security settings in a form this gate cannot read: ${printed}`);
  return read.value;
}

/**
 The seccomp profile that lets the gate's containers make the calls the sweep makes, written beside the run's evidence.

 @param evidenceDirectory - the directory this run keeps its evidence in, which receives the derived profile and a copy
   of the host's own

 @param environment - environment the podman client runs in, which defaults to this process's

 @returns the `podman run` arguments that pass the profile and state it, and the lines to print

 @example
 ```ts
 const profile = await syscallProfileForTheGateContainers({ evidenceDirectory: evidence });
 const limits = [...baseLimits, ...profile.arguments];
 ```
 */
export async function syscallProfileForTheGateContainers({
  evidenceDirectory,
  environment = process.env,
}: {
  readonly evidenceDirectory: string;
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<GateSyscallProfile> {
  /**
   What podman reported about the filter it applies.
   */
  const reported: ReportedSecurity = await reportedSecurity({ environment, },);
  /**
   The statement that the containers allow the calls, which every arm carries.
   */
  const statement: readonly string[] = [
    '--env',
    `${statmountAllowedVariable}=1`,
  ];
  if (reported.seccompEnabled !== true) {
    return {
      arguments: statement,
      lines: [`This host's podman applies no seccomp profile, so the gate's containers already allow ${theCallsAsOneLineNamesThem}.`],
    };
  }
  /**
   The profile podman applies, which it reported.
   */
  const hostProfilePath: string = reported.seccompProfilePath ?? '';
  if (hostProfilePath === '')
    throw new NativeVerificationError(
      `podman reports that it applies a seccomp filter and names no profile file, so this gate cannot derive one that allows ${theCallsAsOneLineNamesThem}; state the profile in the host's containers.conf, or teach ${thisFile} where podman keeps it.`,
    );
  /**
   The host's own profile, as it is on disk.
   */
  const hostProfileText: string = await readFile(
    hostProfilePath,
    'utf8',
  );
  /**
   The host's profile with the sweep's calls added.
   */
  const derived: DerivedSeccompProfile = derivedSeccompProfile({
    profileText: hostProfileText,
    profilePath: hostProfilePath,
  },);
  // The host's own profile is copied beside the derived one, so the delta the gate's containers ran under stays auditable
  // from the run's evidence after the host's containers-common moved on.
  await copyFile(
    hostProfilePath,
    join(
      evidenceDirectory,
      'host-seccomp.json',
    ),
  );
  /**
   The calls the derivation had to add, which is none when the host already allowed them.
   */
  const added: readonly string[] = derived.added;
  if (added.length === 0) {
    return {
      arguments: [
        '--security-opt',
        `seccomp=${resolve(hostProfilePath,)}`,
        ...statement,
      ],
      lines: [`The host's seccomp profile ${hostProfilePath} already allows ${theCallsAsOneLineNamesThem}, so the gate's containers are given it as it is.`],
    };
  }
  /**
   The file the gate's containers are given.
   */
  const profilePath: string = resolve(
    join(
      evidenceDirectory,
      'gate-container-seccomp.json',
    ),
  );
  await writeFile(
    profilePath,
    derived.text,
  );
  /**
   The calls this derivation added, as one line names them.
   */
  const addedAsOneLineNamesThem: string = added
    .join(' and ',);
  return {
    arguments: [
      '--security-opt',
      `seccomp=${profilePath}`,
      ...statement,
    ],
    lines: [
      `The gate's containers allow ${theCallsAsOneLineNamesThem} through ${profilePath}, which is the host's seccomp profile ${hostProfilePath} with ${addedAsOneLineNamesThem} added to the rule that names mount.`,
    ],
  };
}
