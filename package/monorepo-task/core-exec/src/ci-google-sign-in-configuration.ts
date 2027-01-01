/**
 The file that lets `gcloud` sign in with the note GitHub gives a running job, so no key is stored anywhere. Google takes
 the note only from this repository's push checks (doc/decision/ci-provider.md).

 Imports nothing, because the step runs with the runner's own Node before anything is installed.

 @module
 */

/**
 What `gcloud auth login --cred-file` reads. It asks GitHub for a new note by itself when an access runs out.
 */
export type GoogleSignInConfiguration = {
  readonly type: 'external_account';
  readonly audience: string;
  readonly subject_token_type: string;
  readonly token_url: string;
  readonly service_account_impersonation_url: string;
  readonly credential_source: {
    readonly url: string;
    readonly headers: Readonly<Record<string, string>>;
    readonly format: {
      readonly type: 'json';
      readonly subject_token_field_name: string;
    };
  };
};

/**
 Builds the configuration.

 @param provider - the sign-in provider's full name at Google, from `projects/` on

 @param account - the address of the account the job becomes

 @param requestUrl - where GitHub hands out the job's note

 @param requestToken - what GitHub asks for before it does

 @returns the configuration to write for `gcloud`

 @example
 ```ts
 googleSignInConfigurationOf({ provider: 'projects/1/p', account: 'a@b', requestUrl: 'https://x/?v=1', requestToken: 't' });
 ```
 */
export function googleSignInConfigurationOf({
  provider,
  account,
  requestUrl,
  requestToken,
}: {
  readonly provider: string;
  readonly account: string;
  readonly requestUrl: string;
  readonly requestToken: string;
},): GoogleSignInConfiguration {
  /**
   Where GitHub hands out the note, asked for a note that names Google as its reader.
   */
  const url = new URL(requestUrl,);
  url.searchParams
    .set(
    'audience',
    `https://iam.googleapis.com/${provider}`,
    );
  return {
    type: 'external_account',
    audience: `//iam.googleapis.com/${provider}`,
    subject_token_type: 'urn:ietf:params:oauth:token-type:jwt',
    token_url: 'https://sts.googleapis.com/v1/token',
    service_account_impersonation_url:
      `https://iamcredentials.googleapis.com/v1/projects/-/serviceAccounts/${account}:generateAccessToken`,
    credential_source: {
      url: url.href,
      headers: { Authorization: `Bearer ${requestToken}`, },
      format: {
        type: 'json',
        subject_token_field_name: 'value',
      },
    },
  };
}
