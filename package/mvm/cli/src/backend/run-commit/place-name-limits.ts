/**
 Name limits and random suffix widths for each place a `run-commit` machine,
 template or disk goes to, read from that place's own documentation and put
 beside the rule they come from.

 @module
 */

//region Shapes

/**
 One place's name limits and suffix widths.

 @example
 ```ts
 const limits: PlaceNameLimits = BEAM_PLACE_NAME_LIMITS;
 ```
 */
export type PlaceNameLimits = {
  /**
   Longest machine name after `mvm-` (or the full name where mvm adds no prefix).
   */
  readonly machineNameMaxChars: number;
  /**
   Longest template or disk name after `mvm-` where mvm adds its prefix.
   */
  readonly templateNameMaxChars: number;
  /**
   Hexadecimal digits in the random suffix of a machine name.
   */
  readonly machineRandomHexDigits: number;
  /**
   Hexadecimal digits of the worktree digest in a template name.
   */
  readonly templateHashHexDigits: number;
};

//endregion Shapes

//region The places

/**
 Beam's full machine name limit, `mvm-` included: Beam's configuration page
 says "A name must begin with a lowercase letter and contain at most 24
 lowercase letters, digits, or hyphens"
 (`https://docs.beam.cloud/v2/vm/configuration`, section "Names and IDs", read
 on 2026-12-25); a real create refused a 25-character name, and its template
 names use the same 24-character rule, while `validateBeamName` checks the
 name with `mvm-` in front.
 */
export const BEAM_FULL_NAME_MAX_CHARS = 24;

/**
 The random digits one Beam machine name carries: 4 hexadecimal digits are
 16^4 = 65,536 suffixes. Two runs started at once collide with chance 1 in
 65,536, and the loser sees Beam's name-already-exists refusal and asks again
 with fresh digits, so 4 digits keep two runs apart where only 20 characters
 remain after `mvm-`.
 */
export const BEAM_MACHINE_RANDOM_HEX_DIGITS = 4;

/**
 Beam's name limits with `mvm-` counted, as mvm's Beam validation counts it.
 */
export const BEAM_PLACE_NAME_LIMITS: PlaceNameLimits = {
  machineNameMaxChars: BEAM_FULL_NAME_MAX_CHARS - 'mvm-'.length,
  machineRandomHexDigits: BEAM_MACHINE_RANDOM_HEX_DIGITS,
  templateHashHexDigits: 8,
  templateNameMaxChars: BEAM_FULL_NAME_MAX_CHARS - 'mvm-'.length,
};

/**
 Google Compute Engine's name limit for instances and disks: at most 63
 lowercase letters, digits and hyphens, starting with a letter and ending with
 a letter or digit (`https://cloud.google.com/compute/docs/instances/naming-rules`,
 read on 2026-12-25); mvm puts `mvm-` in front of both, so 59 remain.
 */
export const GCLOUD_FULL_NAME_MAX_CHARS = 63;

/**
 The random digits one Google Cloud machine name carries: 8 hexadecimal digits
 are 16^8 = 4,294,967,296 suffixes, so two simultaneous runs almost never
 collide even before mvm asks again with fresh digits on a name-taken refusal.
 */
export const GCLOUD_MACHINE_RANDOM_HEX_DIGITS = 8;

/**
 Google Cloud's name limits with `mvm-` counted.
 */
export const GCLOUD_PLACE_NAME_LIMITS: PlaceNameLimits = {
  machineNameMaxChars: GCLOUD_FULL_NAME_MAX_CHARS - 'mvm-'.length,
  machineRandomHexDigits: GCLOUD_MACHINE_RANDOM_HEX_DIGITS,
  templateHashHexDigits: 8,
  templateNameMaxChars: GCLOUD_FULL_NAME_MAX_CHARS - 'mvm-'.length,
};

/**
 AWS's machine name length after `mvm-`: at most 51 lowercase letters, digits
 and hyphens (`AWS_MAX_NAME_LENGTH`, `../aws/machine-settings.ts`; Amazon
 EventBridge Scheduler allows 64 characters and `mvm-`, a hyphen and eight
 characters of the machine's id take thirteen,
 `https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html`,
 read on 2026-12-25).
 */
export const AWS_PLACE_NAME_LIMITS: PlaceNameLimits = {
  machineNameMaxChars: 51,
  machineRandomHexDigits: 8,
  templateHashHexDigits: 8,
  templateNameMaxChars: 51,
};

/**
 The local libvirt and container route name limit: no provider limit applies,
 and these names are file and domain names, kept within the same 63-character
 shape so a name moved between places stays valid.
 */
export const LOCAL_PLACE_NAME_LIMITS: PlaceNameLimits = {
  machineNameMaxChars: 63,
  machineRandomHexDigits: 8,
  templateHashHexDigits: 8,
  templateNameMaxChars: 63,
};

//endregion The places

//region Reading one

/**
 The name limits of one provider word a port names.

 @param provider - provider word, such as `beam`, `gcloud`, `aws` or `libvirt`

 @returns its limits, local limits for any other provider word

 @example
 ```ts
 nameLimitsOfProvider('beam').machineRandomHexDigits; // 4
 ```
 */
export function nameLimitsOfProvider(provider: string,): PlaceNameLimits {
  if (provider === 'beam')
    return BEAM_PLACE_NAME_LIMITS;
  if (provider === 'gcloud')
    return GCLOUD_PLACE_NAME_LIMITS;
  if (provider === 'aws')
    return AWS_PLACE_NAME_LIMITS;
  return LOCAL_PLACE_NAME_LIMITS;
}

//endregion Reading one
