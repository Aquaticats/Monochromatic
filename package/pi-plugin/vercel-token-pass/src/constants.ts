/**
 Package constants for the Vercel Token Pass pi extension:
 the provider identity shown beside the built-in Vercel AI Gateway provider,
 the endpoint and wire API that provider uses,
 and the credential homes the seam resolves.

 @module
 */

//region Provider identity

/**
 Provider id pi stores the Token Pass key under and selects models from.
 */
export const VERCEL_TOKEN_PASS_PROVIDER_ID = 'vercel-token-pass';

/**
 Display name pi shows in the model picker and `/login`.
 */
export const VERCEL_TOKEN_PASS_PROVIDER_NAME = 'Vercel Token Pass';

/**
 Chat endpoint base pi streams over,
 the built-in Vercel AI Gateway provider's own
 (`@earendil-works/pi-ai` 1.10.0 `dist/providers/vercel-ai-gateway.js`).
 */
export const VERCEL_TOKEN_PASS_BASE_URL = 'https://ai-gateway.vercel.sh';

/**
 Wire API every built-in Vercel AI Gateway row uses
 (`@earendil-works/pi-ai` 1.10.0 `dist/providers/vercel-ai-gateway.js`).
 */
export const VERCEL_TOKEN_PASS_API = 'anthropic-messages';

//endregion Provider identity

//region Credential seam

/**
 Environment name pi may read the Token Pass key from.
 The built-in provider's `AI_GATEWAY_API_KEY` is deliberately not a fallback:
 the owner keeps the general key on `vercel-ai-gateway` and the Token Pass key here.
 */
export const VERCEL_TOKEN_PASS_CREDENTIAL_ENV = 'VERCEL_TOKEN_PASS_API_KEY';

/**
 Display name pi shows for the credential in status surfaces.
 */
export const VERCEL_TOKEN_PASS_CREDENTIAL_LABEL = 'Vercel Token Pass API key';

/**
 Guidance logged when no credential lands,
 naming every accepted home without exposing any key.
 */
export const VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE: string =
  `No Vercel Token Pass credential resolved, so requests will fail until one lands. Run /login vercel-token-pass (or pi auth login vercel-token-pass --api-key) to store the key in pi's auth.json under "${VERCEL_TOKEN_PASS_PROVIDER_ID}", or export ${VERCEL_TOKEN_PASS_CREDENTIAL_ENV}. Models stay listed meanwhile.`;

//endregion Credential seam
