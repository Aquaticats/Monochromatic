/**
 Error type and throwing helper for invalid advisor settings.

 @module
 */

//region Error type

/**
 Settings failure naming the file, key and valid values.

 @example
 ```ts
 throw new AdvisorSettingsError({ filePath, message: `${filePath}: invalid settings` });
 ```
 */
export class AdvisorSettingsError extends Error {
  /**
   Settings file that held the invalid value.
   */
  public readonly filePath: string;
  /**
   Settings key at fault, absent when the whole file is at fault.
   */
  public readonly key?: string;

  /**
   Build a settings failure.

   @param filePath - settings file path named in the diagnostic

   @param key - settings key at fault, omitted for whole-file faults

   @param message - plain diagnostic naming the file, key and valid values

   @param cause - underlying read or parse failure, when one exists
   */
  public constructor(
    {
      filePath,
      key,
      message,
      cause,
    }: {
      readonly filePath: string;
      readonly key?: string;
      readonly message: string;
      readonly cause?: unknown;
    },
  ) {
    super(
      message,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'AdvisorSettingsError';
    this.filePath = filePath;
    if (key !== undefined)
      this.key = key;
  }
}

//endregion Error type

//region Failure helper

/**
 Throw a settings failure naming the file, key and valid values.

 @param filePath - settings file path named in the diagnostic

 @param key - settings key at fault, omitted for whole-file faults

 @param problem - plain description of what was wrong

 @param validValues - plain list of valid ways to fix the value

 @param cause - underlying failure, when one exists

 @throws AdvisorSettingsError always

 @example
 ```ts
 settingsFailure({ filePath, key: 'enabled', problem: 'must be true or false', validValues: 'true or false' });
 ```
 */
export function settingsFailure(
  {
    filePath,
    key,
    problem,
    validValues,
    cause,
  }: {
    readonly filePath: string;
    readonly key?: string;
    readonly problem: string;
    readonly validValues: string;
    readonly cause?: unknown;
  },
): never {
  /**
   Subject clause naming the key when one exists.
   */
  const subject = key === undefined ? 'the settings file' : `"${key}"`;
  throw new AdvisorSettingsError({
    filePath,
    ...(key === undefined ? {} : { key, }),
    message: `${filePath}: ${subject} ${problem}; valid values are ${validValues}`,
    ...(cause === undefined ? {} : { cause, }),
  },);
}

//endregion Failure helper
