/**
 Package constants for the NeuralWatt pi extension:
 Pi's model defaults as a build reads them from the installed Pi,
 the identity pi displays,
 and the credential guidance text.

 @module
 */

import { NEURALWATT_API_KEY_ENV, } from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';

//region Pi schema defaults

/**
 Pi's default context window for a model that declares none, and its default
 output cap beside it: both are read from the installed Pi at build by
 `pants --no-pantsd export-codegen //package/pi-plugin/neuralwatt:generate.pi-default-limits`, through
 Pi's public `ModelRuntime`, so this repository types neither number. The owner's
 answer of 2026-11-30 ("Generate at build",
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`)
 decided this, and a build whose installed Pi cannot answer fails and says so
 rather than falling back to a typed number.
 */
export {
  PI_DEFAULT_CONTEXT_WINDOW as PI_SCHEMA_DEFAULT_CONTEXT_WINDOW,
  PI_DEFAULT_MAX_TOKENS as PI_SCHEMA_DEFAULT_MAX_TOKENS,
} from './generated/pi-default-limits.ts';

//endregion Pi schema defaults

//region Cost rates

/**
 Zero price rate one missing pricing field serves.
 `ModelCost` in `@earendil-works/pi-ai` 1.5.0 requires four finite numbers and
 carries no unknown marker,
 so the zero display is the recorded acceptance in
 `doc/planning/neuralwatt-pi-plugin.md`.
 */
export const NEURALWATT_COST_RATE_ZERO = 0;

//endregion Cost rates

//region Provider identity

/**
 Display name pi shows for the route,
 matching the DSH plugin's route presentation.
 */
export const NEURALWATT_PROVIDER_NAME = 'NeuralWatt';

//endregion Provider identity

//region Credential seam

/**
 Display name pi shows for the credential in status surfaces.
 */
export const NEURALWATT_CREDENTIAL_NAME = 'NeuralWatt API key';

/**
 Environment variable `@monochromatic-dev/env-local-json-core` consults for its
 store path override.
 The reader honors the name itself,
 so this package only inspects it to decide whether an explicit path is safe.
 */
export const ENV_LOCAL_JSON_PATH_VARIABLE = 'ENV_LOCAL_JSON_PATH';

/**
 Guidance logged when no credential resolves,
 naming every accepted home so the remediation is actionable without reading
 code.
 */
export const NEURALWATT_CREDENTIAL_GUIDANCE: string = `No NeuralWatt credential resolved, so requests will fail until one lands. Store ${NEURALWATT_API_KEY_ENV} in the sops/age-encrypted .env.local.json store, or hand it to pi (--api-key or pi's auth.json), or export ${NEURALWATT_API_KEY_ENV}. Models stay listed meanwhile.`;

//endregion Credential seam

//region Credential memory bounds

/**
 Store reads one resolution attempts before it serves the credential it
 already resolved, or reports absence.

 A warm decryption of the repository store measures 17.6 to 23.4 ms over
 eleven reads, and the first read in a fresh process 1.1 s, while the reader
 bounds one sops invocation at 15 s (`SOPS_TIMEOUT_MS` in
 `@monochromatic-dev/env-local-json-core`). One retry covers a stall of a
 single sops window; two windows plus the retry delay stay inside
 {@link STORE_READ_DEADLINE_MS}.
 */
export const STORE_READ_ATTEMPTS = 2;

/**
 Pause between store read attempts, short enough to stay negligible beside
 the 15 s sops window a failed attempt already spent.
 */
export const STORE_READ_RETRY_DELAY_MS = 250;

/**
 Wall clock a cold resolution may spend on store reads: two sops windows of
 15 s plus the retry delay, rounded up, so a stalled first read delays one
 request instead of failing the session.
 */
export const STORE_READ_DEADLINE_MS = 32_000;

/**
 How long one store read stands before a request revalidates it in the
 background.

 pi-ai reports a response only after a successful status
 (`dist/api/openai-completions.js` calls `onResponse` after the client
 returns a response, so a rejected key throws before any callback runs),
 which leaves the revalidation window as the way a rotated key reaches the
 process. One warm decryption measures 17.6 to 23.4 ms, so one read a minute
 costs a fraction of a core while a rotation lands within a minute.
 */
export const CREDENTIAL_REVALIDATION_INTERVAL_MS = 60_000;

//endregion Credential memory bounds
