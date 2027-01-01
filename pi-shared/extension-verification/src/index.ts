/**
 One fake Pi extension host and one verification runner for Pi plugins.

 The package is infrastructure rather than an extension: it registers nothing and
 ships to no Pi session. A plugin's `verify:extension` task imports a built
 extension through this package's runner, which calls its factory against this
 package's fake host and compares what it registered.

 @module
 */

//region The host and its recordings

export {
  HandlerLookupError,
} from './a-handler-the-lookup-could-not-read.ts';
export {
  createFakeExtensionHost,
} from './fake-extension-host.ts';
export {
  readingAHandlerOutOf,
} from './reading-a-handler-out-of-a-recording.ts';
export type {
  HostRecording,
} from './the-recording-a-host-keeps.ts';
export type {
  FakeExtensionHost,
  FakeExtensionHostOptions,
} from './what-a-plugin-states-about-its-host.ts';
export type {
  ExtensionEventName,
  ExtensionMemberName,
  RecordedCall,
  RecordedHandler,
  RecordedTool,
  SentMessage,
} from './recorded-call.ts';

//endregion The host and its recordings

//region What a plugin decides for itself

export {
  COMPLETE_PROVIDER_MARKER,
  PROCESS_STATE_HANDLINGS,
  providerIdentity,
} from './policy.ts';
export type {
  InitialThinkingLevel,
  ProcessStateHandling,
  UnexpectedRegistrationHandling,
} from './policy.ts';

//endregion What a plugin decides for itself

//region The check that every plugin's verification calls this package

export {
  PACKAGE_EVERY_VERIFICATION_CALLS,
  fakingSignsInVerificationSource,
  pluginVerificationFiles,
  pluginVerificationsThatFakePiByHand,
} from './the-plugin-verifications-that-fake-pi-by-hand.ts';
export type {
  RefusedVerificationFile,
} from './the-plugin-verifications-that-fake-pi-by-hand.ts';

//endregion The check that every plugin's verification calls this package

//region The module guard

export {
  isExtensionModule,
  missingRequiredExports,
} from './extension-module.ts';
export type {
  ExtensionModule,
  RequiredExports,
} from './extension-module.ts';

//endregion The module guard

//region The runner

export {
  UnexpectedRegistrationError,
  verifyBuiltExtension,
} from './verify-built-extension.ts';
export type {
  RegistrationOutcome,
  VerifiedExtension,
  VerifyBuiltExtensionOptions,
} from './verify-built-extension.ts';
export {
  installProcessState,
} from './the-process-state-a-verification-changes.ts';
export type {
  VerificationProcessState,
} from './the-process-state-a-verification-changes.ts';

//endregion The runner

//region The disposable Pi host

export {
  createDisposableHome,
  disposableHostEnvironment,
  piCliPath,
  readProbeSnapshots,
  removeDisposableHome,
  runDisposableHost,
} from './a-disposable-pi-host.ts';
export type {
  DisposablePiHome,
  HostRun,
} from './a-disposable-pi-host.ts';

//endregion The disposable Pi host
