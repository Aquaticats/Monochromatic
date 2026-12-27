/**
 Credential seam for the Vercel Token Pass pi extension:
 one resolution chain over pi's stored credential and one environment name.

 The chain order keeps pi's own `vercel-token-pass` entry first,
 since `/login` and `--api-key` store there,
 then `VERCEL_TOKEN_PASS_API_KEY`,
 and finally absence,
 which still keeps the provider registered and every model listed.
 The built-in provider's `AI_GATEWAY_API_KEY` is not in this chain,
 so the general gateway key stays on `vercel-ai-gateway`.

 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import type {
  ApiKeyAuth,
  ApiKeyCredential,
  Credential,
  ProviderAuthInteraction,
} from '@earendil-works/pi-ai';
import type {
  ForeignBorrowed,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  VERCEL_TOKEN_PASS_CREDENTIAL_ENV,
  VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,
  VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
} from './constants.ts';

//region Types

/**
 Which accepted home answered the credential question.
 */
export type VercelTokenPassCredentialSource =
  | 'pi-credential'
    | 'environment'
    | 'none';

/**
 Outcome of one credential resolution:
 the key when any home answered,
 and which home it came from.
 */
export type VercelTokenPassCredentialResolution = {
  /**
   Resolved key, absent when no home carries one.
   */
  readonly key?: string;
  /**
   Home that answered, `none` when none did.
   */
  readonly source: VercelTokenPassCredentialSource;
};

/**
 Inputs one resolution reads.
 Injected so tests drive every home without touching real secrets.
 */
export type VercelTokenPassCredentialSources = {
  /**
   Value pi resolved from `--api-key` or its `auth.json`.
   */
  readonly credentialKey?: string;
  /**
   Value the launch environment carries under the Token Pass environment name.
   */
  readonly environmentKey?: string;
};

//endregion Types

//region Resolution chain

/**
 Resolve the credential across the accepted homes in order.
 Trimming happens at each home,
 so whitespace never masquerades as a key.

 @param sources - home values

 @returns the first real key and the home it came from

 @example
 ```typescript
 const resolution = resolveVercelTokenPassCredential({ sources });
 ```
 */
export function resolveVercelTokenPassCredential({
  sources,
}: {
  readonly sources: VercelTokenPassCredentialSources;
},): VercelTokenPassCredentialResolution {
  /**
   Pi credential already resolved at the request boundary.
   */
  const credentialKey = sources.credentialKey
    ?.trim();
  if ((credentialKey !== undefined)
    && (credentialKey.length > 0))
    return {
      key: credentialKey,
      source: 'pi-credential',
    };
  /**
   Environment value under the Token Pass environment name.
   */
  const environmentKey = sources.environmentKey
    ?.trim();
  if ((environmentKey !== undefined)
    && (environmentKey.length > 0))
    return {
      key: environmentKey,
      source: 'environment',
    };
  return {
    source: 'none',
  };
}

//endregion Resolution chain

//region Stored credential narrowing

/**
 Whether a stored credential carries an api key field to read.
 Pi's `Credential` union also holds OAuth records,
 whose index signature would answer `key` with a non-string.

 @param credential - credential pi resolved for this route

 @returns `true` only for the api-key record

 @example
 ```typescript
 if (isApiKeyCredential(credential)) {
   // credential.key is the stored key here
 }
 ```
 */
export function isApiKeyCredential(
  credential: ForeignBorrowed<Credential>,
): credential is ApiKeyCredential {
  return credential.type === 'api_key';
}

/**
 Stored api-key value pi resolved for this route,
 expressed as the credential sources fragment it fills:
 absence is the fragment carrying no `credentialKey`,
 so no nullish union crosses the seam.

 @param credential - credential pi resolved, absent when it resolved none

 @returns the sources fragment carrying the stored key when one landed

 @example
 ```typescript
 const sources = { ...storedCredentialSources({ credential: context.credential }) };
 ```
 */
export function storedCredentialSources({
  credential,
}: {
  readonly credential?: ForeignBorrowed<Credential>;
},): VercelTokenPassCredentialSources {
  if (credential === undefined)
    return {};
  if (!isApiKeyCredential(credential))
    return {};
  if (credential.key === undefined)
    return {};
  return { credentialKey: credential.key, };
}

//endregion Stored credential narrowing

//region Pi auth object

/**
 Prompt for the Token Pass key and hand pi the credential it stores under this
 provider id.

 @param interaction - pi's login interaction

 @returns the api-key credential pi saves
 */
async function loginVercelTokenPassApiKey(
  interaction: ProviderAuthInteraction,
): Promise<ApiKeyCredential> {
  interaction.signal
    .throwIfAborted();
  /**
   Key the person typed at the secret prompt.
   */
  const key = await interaction.prompt({
    type: 'secret',
    message: `Enter ${VERCEL_TOKEN_PASS_CREDENTIAL_LABEL}`,
  },);
  interaction.signal
    .throwIfAborted();
  return {
    type: 'api_key',
    key,
  };
}

/**
 What the host's `ApiKeyAuth.resolve` hands back: the resolved key's auth object,
 or `undefined` when no home carries one. Spelled as the host's own return type so
 this file adopts the union pi declares instead of writing one of its own.
 */
type ResolvedPiApiKeyAuth = Awaited<ReturnType<ApiKeyAuth['resolve']>>;

/**
 Pi status labels for the home that answered, keyed by source.
 */
const SOURCE_LABELS: Record<VercelTokenPassCredentialSource, string> = {
  'pi-credential': VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
  environment: VERCEL_TOKEN_PASS_CREDENTIAL_ENV,
  none: 'no credential',
};

/**
 Build the structural api-key auth pi's `Provider.auth` carries.
 `resolve` walks the accepted chain and reports the winning home as pi's
 `source` label;
 `login` lets `/login vercel-token-pass` and `pi auth login` store the key under
 this provider id.
 The key itself is never logged.

 @param logger - package logger, re-tagged for this seam

 @returns the api-key auth object the provider serves

 @example
 ```typescript
 const auth = createVercelTokenPassApiKeyAuth({ logger });
 ```
 */
export function createVercelTokenPassApiKeyAuth({
  logger,
}: {
  readonly logger: Logger;
},): NonNullable<ApiKeyAuth> {
  /**
   Logger tagged for this seam, so records name the credential resolution.
   */
  const l = tagged({
    tag: createVercelTokenPassApiKeyAuth.name,
    l: logger,
  },);
  return {
    name: VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
    login: loginVercelTokenPassApiKey,
    /**
     Resolve the credential through the accepted chain at request time.

     @param input - pi's auth context, stored credential, and abort signal

     @returns the resolved key with its home label,
     or `undefined` when no home answers
     */
    resolve: async function resolveVercelTokenPassApiKey(input,): Promise<ResolvedPiApiKeyAuth> {
      /**
       Logger tagged for this resolve, so records name the entry point.
       */
      const rl = tagged({
        tag: resolveVercelTokenPassApiKey.name,
        l,
      },);
      /**
       Environment value under the Token Pass name, through pi's own env seam.
       */
      const environmentKey = await input.ctx
        .env(VERCEL_TOKEN_PASS_CREDENTIAL_ENV,);
      /**
       Sources fragment the stored credential fills, when pi resolved one.
       */
      const storedSources = storedCredentialSources(input.credential === undefined
        ? {}
        : { credential: input.credential, },);
      /**
       Resolved key and the home it came from.
       */
      const resolution = resolveVercelTokenPassCredential({
        sources: {
          ...storedSources,
          ...(environmentKey === undefined
            ? {}
            : { environmentKey, }),
        },
      },);
      if (resolution.key === undefined) {
        rl.info(VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,);
        return undefined;
      }
      return {
        auth: { apiKey: resolution.key, },
        source: SOURCE_LABELS[resolution.source],
      };
    },
  };
}

//endregion Pi auth object
