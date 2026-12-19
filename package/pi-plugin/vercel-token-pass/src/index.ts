/**
 Pi extension entry point for the Vercel Token Pass provider.

 The factory registers provider `vercel-token-pass` ("Vercel Token Pass")
 beside Pi's built-in `vercel-ai-gateway`,
 with the featured Token Pass models copied at load time from Pi's built-in
 Vercel catalog and the route's own key resolved from the `vercel-token-pass`
 entry of Pi's `auth.json` or `VERCEL_TOKEN_PASS_API_KEY`.
 The built-in provider stays registered on the general gateway key.

 @module
 */

import type {
  ExtensionAPI,
} from '@earendil-works/pi-coding-agent';
import type {
  ForeignBorrowed,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  createVercelTokenPassApiKeyAuth,
} from './credential.ts';
import {
  createVercelTokenPassProvider,
} from './provider.ts';

export {
  createVercelTokenPassApiKeyAuth,
  isApiKeyCredential,
  resolveVercelTokenPassCredential,
  storedCredentialSources,
  type VercelTokenPassCredentialResolution,
  type VercelTokenPassCredentialSource,
  type VercelTokenPassCredentialSources,
} from './credential.ts';
export {
  loadVercelTokenPassModels,
  type VercelAiGatewayCatalog,
  type VercelAiGatewayModelRow,
  type VercelTokenPassModel,
} from './models.ts';
export {
  createVercelTokenPassProvider,
  type VercelTokenPassProvider,
} from './provider.ts';
export {
  VERCEL_TOKEN_PASS_API,
  VERCEL_TOKEN_PASS_BASE_URL,
  VERCEL_TOKEN_PASS_CREDENTIAL_ENV,
  VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,
  VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
  VERCEL_TOKEN_PASS_PROVIDER_ID,
  VERCEL_TOKEN_PASS_PROVIDER_NAME,
} from './constants.ts';
export {
  VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS,
  VERCEL_TOKEN_PASS_FEATURED_MODEL_SOURCES,
} from './featured-models.data.ts';

//region Extension entry

/**
 Register the Vercel Token Pass provider beside Pi's built-in Vercel AI Gateway
 provider.
 The provider lands from Pi's installed catalog before any event fires and
 registers no event handlers or commands.

 @param pi - pi extension API

 @example
 ```typescript
 import extension from '@monochromatic-dev/pi-plugin-vercel-token-pass';
 extension(pi);
 ```
 */
export default function vercelTokenPassProviderExtension(
  pi: ForeignBorrowed<ExtensionAPI>,
): void {
  /**
   Package logger every seam re-tags.
   */
  const l = tagged({ tag: 'pi-plugin-vercel-token-pass', },);
  /**
   Credential seam the provider resolves per request.
   */
  const apiKeyAuth = createVercelTokenPassApiKeyAuth({ logger: l, },);
  /**
   Provider carrying the featured catalog built from Pi's built-in rows.
   */
  const { provider, } = createVercelTokenPassProvider({
    logger: l,
    apiKeyAuth,
  },);
  pi.registerProvider(provider);
}

//endregion Extension entry

//region Re-tagged logger type

/**
 Logger shape the seams accept, re-exported so consumers type their own
 injection.
 */
export type VercelTokenPassLogger = Logger;

//endregion Re-tagged logger type
