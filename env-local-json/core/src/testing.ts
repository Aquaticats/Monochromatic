/**
 Internal testing seam for identity resolution, the atomic writer, and the
 shape validators.

 This subpath is not part of the reader's public index surface. It exists so
 built-artifact tests can reach the internal modules without importing
 source.

 @module
 */

export {
  EnvLocalJsonAgeIdentityMigrationError,
  EnvLocalJsonDecryptError,
  EnvLocalJsonWriteError,
} from './errors.ts';
export type {
  EnvLocalJsonAgeIdentityMigrationFailureReason,
  EnvLocalJsonWriteFailureReason,
} from './errors.ts';
export {
  MAX_SOPS_OUTPUT_BYTES,
  SOPS_TIMEOUT_MS,
} from './constants.ts';
export {
  runSopsDecrypt,
} from './sops.ts';
export {
  collectChildStdout,
} from './sops-stdout-capture.ts';
export type {
  ChildStdoutCapture,
} from './sops-stdout-capture.ts';
export {
  buildSopsChildEnv,
  defaultAgeIdentityLocations,
  resolveSopsIdentity,
} from './identity.ts';
export type {
  AgeIdentityLocation,
  AgeIdentityLocations,
  BuildSopsChildEnvOptions,
  ResolveSopsIdentityOptions,
  SopsIdentity,
  SopsIdentitySource,
} from './identity.ts';
export {
  migrateAgeIdentity,
} from './migrate-age-identity.ts';
export type {
  AgeIdentityMigrationOutcome,
  MigrateAgeIdentityOptions,
} from './migrate-age-identity.ts';
export {
  assertSopsEnvelope,
  parseDecryptedValues,
} from './store-shape.ts';
export { selectFillInValues, } from './environment.ts';
export {
  isEnvironmentVariableName,
  writeEnvLocalJsonValues,
} from './write.ts';
export type {
  WriteEnvLocalJsonValuesOptions,
} from './write.ts';
export {
  createStreamingRedactor,
  maskedSecretMarker,
  redactText,
} from './redaction.ts';
export type {
  SecretToRedact,
  StreamingRedactor,
} from './redaction.ts';
