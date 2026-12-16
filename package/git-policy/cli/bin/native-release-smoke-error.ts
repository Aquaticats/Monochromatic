/**
 The two errors the release smoke command throws.

 Neither carries a stack trace into the CI log: a person reading a failed release step reads which input was refused and
 what to do about it, never a trace of the command that refused it (`AGENTS.md`, rules `PP4` and `DGT`).
 */

/**
 A build the smoke step refuses: an archive that holds no executable, or one `tar` could not unpack.

 It is about the build and not about the call, so the command exits with the status a failed route exits with.
 */
export class NativeReleaseSmokeError extends Error {
  /**
   Stable class name that tells this command's refusal apart from an unrelated error in a CI log.
   */
  override name = 'NativeReleaseSmokeError';
}

/**
 The command was called wrongly: neither way in, both of them, or an option it does not know.

 No build was read at all, so this is no answer about anything a release builds.
 */
export class NativeReleaseSmokeUsageError extends NativeReleaseSmokeError {
  /**
   Stable class name that tells a misuse of the command apart from a refused build.
   */
  override name = 'NativeReleaseSmokeUsageError';
}
