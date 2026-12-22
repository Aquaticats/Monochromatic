/**
 The profile rules and their shape readers for the gate syscall profile.
 */

import { NativeVerificationError, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 The calls the standing-mount sweep asks the kernel by a mount's number.

 `statmount(2)` is the call the sweep makes; `listmount(2)` is the sibling call of the same uapi, and the profile carries
 both so a control or a later step that lists mounts is not denied where the product may run.
 */
export const theCallsTheMountSweepAsks: readonly string[] = [
  'listmount',
  'statmount',
];

/**
 The variable a run's containers carry when their seccomp profile allows those calls.

 The controls read it (`ALLOWED_IN_CONTAINERS_VARIABLE` in
 `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/standing_mount_source_call_refusal.rs`): a run that states the allowance must
 see the call answer, and every other run prints one line naming the control that did not run.
 */
export const statmountAllowedVariable = 'CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS';

/**
 The two calls as one line names them.

 It is derived from {@link theCallsTheMountSweepAsks} rather than written out, so a call added to that list reaches every
 line this module prints.
 */
export const theCallsAsOneLineNamesThem: string = theCallsTheMountSweepAsks
  .join(' and ',);

/**
 Milliseconds the two short podman calls this module makes may take.

 `podman info` is a read of the host's own store and files and answers in well under a second on every recorded gate;
 the bound is here so a store another session holds cannot hold the gate open.
 */
export const podmanQueryDeadlineMilliseconds = 60_000;

/**
 The name this file is, as a refusal points a reader at it.
 */
export const thisFile = 'bin/native-gate-syscall-profile.ts';

/**
 One rule of a seccomp profile: the calls it names and what it does with them.
 */
export type ProfileRule = {
  /**
   What the rule does with the calls it names, such as `SCMP_ACT_ALLOW`.
   */
  readonly action?: string;
  /**
   The calls it names.
   */
  readonly names?: readonly string[];
  /**
   The capabilities the rule applies to, empty or absent when it always applies.
   */
  readonly includes?: Readonly<Record<string, unknown>>;
  /**
   The capabilities the rule skips, empty or absent when it always applies.
   */
  readonly excludes?: Readonly<Record<string, unknown>>;
};

/**
 One parsed seccomp profile, holding the rules it applies.
 */
export type ProfileText = {
  /**
   The rules, in the order the profile applies them.
   */
  readonly syscalls?: readonly ProfileRule[];
};

/**
 What podman reports about the seccomp filter it applies.
 */
export type ReportedSecurity = {
  /**
   Whether podman installs a filter at all.
   */
  readonly seccompEnabled?: boolean;
  /**
   The profile file podman applies, as it reports it, empty when it applies none.
   */
  readonly seccompProfilePath?: string;
};

/**
 What reading a piece of JSON answered.
 */
export type ParsedJson = {
  /**
   Whether the text was JSON this reader could parse.
   */
  readonly kind: 'read' | 'unread';
  /**
   The value the text held, present when the text was JSON.
   */
  readonly value?: unknown;
  /**
   What the parser said, present when the text was not JSON.
   */
  readonly said?: string;
};

/**
 A seccomp profile with the sweep's two calls added to the rule that allows the mount family.
 */
export type DerivedSeccompProfile = {
  /**
   The profile's text, ready to be written as the file podman is given.
   */
  readonly text: string;
  /**
   The calls this derivation had to add, in the profile's order, empty when the profile already allowed all of them.
   */
  readonly added: readonly string[];
};

/**
 The seccomp profile the gate's containers are given, and how they are told about it.
 */
export type GateSyscallProfile = {
  /**
   The `podman run` arguments that pass the profile and state it.
   */
  readonly arguments: readonly string[];
  /**
   The lines the gate prints, one per fact a person needs to read the run's log.
   */
  readonly lines: readonly string[];
};

/**
 Read a piece of JSON without throwing, so a caller can refuse in its own words.

 @param text - the text to parse

 @returns the value, or what the parser said

 @example
 ```ts
 parsedJson('{"syscalls":[]}');
 ```
 */
export function parsedJson(text: string,): ParsedJson {
  try {
    return {
      kind: 'read',
      value: JSON.parse(text,),
    };
  }
  catch (error) {
    return {
      kind: 'unread',
      said: String(error,),
    };
  }
}

/**
 Whether a parsed JSON value is an object this module can read a named field from.

 @param value - a value `JSON.parse` produced

 @returns true when the value is a JSON object

 @example
 ```ts
 isRecord(JSON.parse('{}')); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Whether a parsed JSON value is a seccomp rule this module may read.

 @param value - one element of a profile's `syscalls` list

 @returns true when every field the derivation reads has its documented type

 @example
 ```ts
 isProfileRule({ action: 'SCMP_ACT_ALLOW', names: ['mount'] }); // true
 ```
 */
function isProfileRule(value: unknown,): value is ProfileRule {
  if (!isRecord(value,))
    return false;
  /**
   The rule's action, which is a word when it is there.
   */
  const { action, } = value;
  if ((action !== undefined) && ((typeof action) !== 'string'))
    return false;
  /**
   The rule's call names, which are words when they are there.
   */
  const { names, } = value;
  /**
   Whether the names, where they are there, are all words.
   */
  const namesAreWords: boolean = Array.isArray(names,) && names.every(function isText(name,) {
    return (typeof name) === 'string';
  },);
  if ((names !== undefined) && (!namesAreWords))
    return false;
  return [
    'includes',
    'excludes',
  ].every(function isRecordOrAbsent(field,) {
    /**
     The rule's field of this name, which is a record when it is there.
     */
    const narrowing = value[field];
    return (narrowing === undefined) || isRecord(narrowing,);
  },);
}

/**
 Whether `names` holds `mount`, which is what makes a rule the mount family's.

 @param rule - the rule to read

 @returns true when the rule names the call that marks its family

 @example
 ```ts
 namesTheMountCall({ rule: { action: 'SCMP_ACT_ALLOW', names: ['mount'] } }); // true
 ```
 */
function namesTheMountCall({ rule }: { readonly rule: ProfileRule; },): boolean {
  /**
   The calls the rule names, which is an empty list when it names none.
   */
  const held: readonly string[] = rule.names ?? [];
  return held.includes('mount',);
}

/**
 Whether a parsed JSON value is a seccomp profile this module may derive from.

 @param value - a value `JSON.parse` produced from a profile file

 @returns true when the value holds rules, each of a shape this module reads

 @example
 ```ts
 isProfileText({ syscalls: [] }); // true
 ```
 */
function isProfileText(value: unknown,): value is ProfileText {
  if (!isRecord(value,))
    return false;
  /**
   The profile's rules, which are a list of rules when they are there.
   */
  const { syscalls, } = value;
  if (syscalls === undefined)
    return true;
  return Array.isArray(syscalls,) && syscalls.every(isProfileRule,);
}

/**
 Whether a parsed JSON value is podman's report about the filter it applies.

 @param value - a value `JSON.parse` produced from podman's own output

 @returns true when the two fields the gate reads have their documented types

 @example
 ```ts
 isReportedSecurity({ seccompEnabled: true, seccompProfilePath: '/usr/share/containers/seccomp.json' }); // true
 ```
 */
export function isReportedSecurity(value: unknown,): value is ReportedSecurity {
  if (!isRecord(value,))
    return false;
  /**
   Whether podman installs a filter, which is a truth value when it is reported.
   */
  const { seccompEnabled, } = value;
  if ((seccompEnabled !== undefined) && ((typeof seccompEnabled) !== 'boolean'))
    return false;
  /**
   The profile file podman applies, which is a path when it is reported.
   */
  const { seccompProfilePath, } = value;
  return (seccompProfilePath === undefined) || ((typeof seccompProfilePath) === 'string');
}

/**
 Whether one rule's `includes` and `excludes` leave it always applied.

 A rule narrowed by a capability would allow an added call only in a container holding that capability, which a gate
 container does not, so such a rule cannot carry the sweep's calls.

 @param rule - the rule to judge

 @returns true when nothing narrows the rule

 @example
 ```ts
 unconditionalRule({ rule: { action: 'SCMP_ACT_ALLOW', names: ['mount'] } }); // true
 ```
 */
function unconditionalRule({ rule }: { readonly rule: ProfileRule; },): boolean {
  /**
   The capabilities the rule requires, which an absent list leaves empty.
   */
  const required: readonly string[] = Object.keys(rule.includes ?? {},);
  /**
   The capabilities the rule skips, which an absent list leaves empty.
   */
  const skipped: readonly string[] = Object.keys(rule.excludes ?? {},);
  return (required.length === 0) && (skipped.length === 0);
}

/**
 The calls a rule names with `name` among them.

 The allow list of a containers-common profile is one rule naming several hundred calls in alphabetical order, so a name
 added at the end would be the one line of the file that reads out of order.

 @param names - the calls the rule already names

 @param name - the call to add

 @returns a new list holding every name once, in alphabetical order

 @example
 ```ts
 inAlphabeticalOrder({ names: ['mount', 'move_mount'], name: 'listmount' }); // ['listmount', 'mount', 'move_mount']
 ```
 */
export function inAlphabeticalOrder({
  names,
  name,
}: {
  readonly names: readonly string[];
  readonly name: string;
},): readonly string[] {
  /**
   The names with this one among them.
   */
  const together: readonly string[] = [
    ...names,
    name,
  ];
  return together.toSorted(function inOrder(
    one: string,
    two: string,
  ) {
    return one.localeCompare(
      two,
      'en',
    );
  },);
}

/**
 The rule of `profileText` the sweep's calls are added to: the one that allows a whole family of mount calls.

 An allow rule that names `mount` is that family's rule, and only an unconditional one can carry the added calls.

 @param profileText - the profile as parsed from its file

 @param profilePath - the file it was read from, named in the refusal

 @returns the rule to add the calls to

 @example
 ```ts
 const rule = mountFamilyRule({ profileText, profilePath: '/usr/share/containers/seccomp.json' });
 ```
 */
export function mountFamilyRule({
  profileText,
  profilePath,
}: {
  readonly profileText: ProfileText;
  readonly profilePath: string;
},): ProfileRule {
  /**
   The rules the profile holds, which is an empty list when it names none.
   */
  const rules: readonly ProfileRule[] = profileText.syscalls ?? [];
  /**
   The rule that allows the mount family, when the profile holds one.
   */
  const rule = rules.find(function allowsTheMountFamily(candidate,) {
    /**
     Whether the rule allows the mount family and nothing narrows it to a capability.
     */
    const allows: boolean = (candidate.action === 'SCMP_ACT_ALLOW') && namesTheMountCall({ rule: candidate, },);
    return allows && unconditionalRule({ rule: candidate, },);
  },);
  if (rule === undefined)
    throw new NativeVerificationError(
      `The seccomp profile ${profilePath} holds no unconditional SCMP_ACT_ALLOW rule that names mount, so this gate cannot tell where to allow ${theCallsAsOneLineNamesThem}; give the host's podman a containers-common profile, or teach ${thisFile} where the mount family's rule is.`,
    );
  return rule;
}

/**
 A parsed profile with one rule's names replaced.

 @param parsed - the host's profile

 @param replaced - the rule whose names change

 @param names - the names that rule then holds

 @returns the profile object to write, every other rule as parsed

 @example
 ```ts
 addedToRule({ parsed, replaced: rule, names: ['listmount', 'mount', 'statmount'] });
 ```
 */
export function addedToRule({
  parsed,
  replaced,
  names,
}: {
  readonly parsed: ProfileText;
  readonly replaced: ProfileRule;
  readonly names: readonly string[];
},): ProfileText {
  /**
   The rules the profile holds, which is an empty list when it names none.
   */
  const rules: readonly ProfileRule[] = parsed.syscalls ?? [];
  /**
   Every rule, with the mount family's replaced and every other one kept as the host had it.
   */
  const syscalls: readonly ProfileRule[] = rules.map(function withNames(candidate,) {
    if (candidate !== replaced)
      return candidate;
    return {
      ...candidate,
      names,
    };
  },);
  return {
    ...parsed,
    syscalls,
  };
}

/**
 Parse a profile's text, refusing in words that name the file.

 @param profileText - the profile as read from disk

 @param profilePath - the file it came from

 @returns the profile as data

 @example
 ```ts
 parsedProfile({ profileText: await readFile(host, 'utf8'), profilePath: host });
 ```
 */
export function parsedProfile({
  profileText,
  profilePath,
}: {
  readonly profileText: string;
  readonly profilePath: string;
},): ProfileText {
  /**
   What reading the file's text answered.
   */
  const read: ParsedJson = parsedJson(profileText,);
  if (read.kind === 'unread')
    throw new NativeVerificationError(`The seccomp profile ${profilePath} is not JSON this gate can read: ${read.said ?? ''}`);
  if (!isProfileText(read.value,))
    throw new NativeVerificationError(`The seccomp profile ${profilePath} is not a seccomp profile this gate can read`);
  return read.value;
}
