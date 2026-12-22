/**
 Errors thrown by the terminal recorder.

 Every failure names the input it concerns so a caller can tell an invalid
 scenario, a failed recording step, a refused environment and a private-data
 finding apart.
 */

/**
 Raised when a scenario file does not hold a valid scenario.

 @example
 ```ts
 throw new ScenarioError('scenario step 1 has an unknown kind',);
 ```
 */
export class ScenarioError extends Error {
  /**
   Builds the error with its own name.

   @param message - what is wrong with the scenario
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ScenarioError';
  }
}

/**
 Raised when a scenario step fails while the recorded program runs.

 @example
 ```ts
 throw new ScenarioStepError('scenario "demo" step 2 (waitFor "x") timed out',);
 ```
 */
export class ScenarioStepError extends Error {
  /**
   Builds the error with its own name.

   @param message - what failed and which step it was
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ScenarioStepError';
  }
}

/**
 Raised when the recording environment cannot start or finish a recording.

 @example
 ```ts
 throw new RecordingEnvironmentError('podman is not available',);
 ```
 */
export class RecordingEnvironmentError extends Error {
  /**
   Builds the error with its own name.

   @param message - what the environment could not do
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'RecordingEnvironmentError';
  }
}

/**
 Raised when a cast file cannot be read as an asciicast-v3 document.

 @example
 ```ts
 throw new CastFormatError('line 2 is not an event array',);
 ```
 */
export class CastFormatError extends Error {
  /**
   Builds the error with its own name.

   @param message - what the cast text broke
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'CastFormatError';
  }
}

/**
 Raised when a cast is not written to a package's `asset/readme/` folder.

 @example
 ```ts
 throw new RecordingPathError('output path must end with asset/readme/<name>.cast',);
 ```
 */
export class RecordingPathError extends Error {
  /**
   Builds the error with its own name.

   @param message - the refused output path and the rule
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'RecordingPathError';
  }
}

/**
 Raised when the private-data scan finds a forbidden value in a cast.

 @example
 ```ts
 throw new PrivateDataError('private data found in demo.cast: line 2: host name',);
 ```
 */
export class PrivateDataError extends Error {
  /**
   Builds the error with its own name.

   @param message - the findings without the matched private values
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'PrivateDataError';
  }
}

/**
 Raised when a package's `asset/readme/recordings.json` manifest is missing or
 malformed.

 @example
 ```ts
 throw new RecordingsManifestError('recordings.json lacks "command"',);
 ```
 */
export class RecordingsManifestError extends Error {
  /**
   Builds the error with its own name.

   @param message - what is wrong with the manifest
   
   @param options - optional error cause
   */
  constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'RecordingsManifestError';
  }
}

/**
 Raised when a package's declared build step fails before replay.

 @example
 ```ts
 throw new RecordingBuildError('build step pants exited 1');
 ```
 */
export class RecordingBuildError extends Error {
  /**
   Builds the error with its own name.

   @param message - the build command and what failed
   
   @param options - optional error cause
   */
  constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'RecordingBuildError';
  }
}

/**
 Raised when the command line is incomplete or names an unknown option.

 @example
 ```ts
 throw new CliUsageError('record needs --out <path>',);
 ```
 */
export class CliUsageError extends Error {
  /**
   Builds the error with its own name.

   @param message - what the command line got wrong
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'CliUsageError';
  }
}
