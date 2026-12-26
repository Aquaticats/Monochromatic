/**
 HTTP Basic credentials and the shared write secret both R2 Workers compare the
 same way.

 A token is read from the `Authorization` header and compared against the
 configured secret in constant time, visiting every code unit of both texts.

 @module
 */

/**
 Prefix of the `Authorization` scheme the Workers accept.
 */
export const BASIC_PREFIX: string = 'Basic ';

/**
 Outcome of reading a request's `Authorization` header.
 */
export type BasicCredentialResult =
  | {
      /**
       Discriminant: a Basic credential was decoded.
       */
    readonly kind: 'credential';
      /**
       User name half, which is a client id for the LFS per-machine path.
       */
      readonly username: string;
      /**
       Password half, which is a client token or the shared write secret.
       */
      readonly password: string;
  }
    | {
      /**
       Discriminant: no header was sent.
       */
      readonly kind: 'absent';
    }
    | {
      /**
       Discriminant: the header names a scheme other than Basic.
       */
      readonly kind: 'other-scheme';
    }
    | {
      /**
       Discriminant: the credential is not base64.
       */
      readonly kind: 'not-base64';
      /**
       Why the decoder refused, which names no part of the header.
       */
      readonly reason: string;
    };

/**
 Parameters for {@link parseBasicCredential}.
 */
export type ParseBasicCredentialParams = {
  /**
   Raw `Authorization` header, or `undefined` when the request carried none.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- a Request's header map answers null for an absent header, which the caller passes through
  readonly header: string | null;
};

/**
 Read the user name and password out of a Basic `Authorization` header.

 The split is at the first colon, because a token may itself contain colons. A credential
 with no colon yields an empty user name and the whole text as the password, which lets a
 caller that sends only a token still match the shared secret.

 @param header - raw `Authorization` header, or `null` when the request carried none

 @returns the decoded pair, or why there is none; no part of the header is echoed

 @example
 ```ts
 parseBasicCredential({ header: `Basic ${btoa('this-machine:s3cr3t')}` });
 // { kind: 'credential', username: 'this-machine', password: 's3cr3t' }
 ```
 */
export function parseBasicCredential({ header, }: ParseBasicCredentialParams,): BasicCredentialResult {
  if ((header === null) || (header === '')) {
    return { kind: 'absent', };
  }
  if (!header.startsWith(BASIC_PREFIX,)) {
    return { kind: 'other-scheme', };
  }
  /**
   Decoded `user:password` text, or the decoder's refusal.
   */
  const decoded = decodeBase64Text({
    encoded: header.slice(BASIC_PREFIX.length,)
      .trim(),
  },);
  if (decoded.kind === 'refused') {
    return {
      kind: 'not-base64',
      reason: decoded.reason,
    };
  }
  /**
   Boundary between the user name and the password.
   */
  const separator = decoded.text
    .indexOf(':',);
  if (separator === (-1)) {
    return {
      kind: 'credential',
      username: '',
      password: decoded.text,
    };
  }
  return {
    kind: 'credential',
    username: decoded.text
      .slice(
      0,
      separator,
      ),
    password: decoded.text
      .slice(separator + 1,),
  };
}

/**
 Outcome of decoding the text after a Basic prefix.
 */
type Base64TextResult =
  | {
      /**
       Discriminant: the text decoded.
       */
    readonly kind: 'text';
      /**
       Decoded text.
       */
    readonly text: string;
  }
    | {
      /**
       Discriminant: the text is not base64.
       */
    readonly kind: 'refused';
      /**
       The decoder's own message, which names no part of the input.
       */
    readonly reason: string;
    };

/**
 Parameters for {@link decodeBase64Text}.
 */
type DecodeBase64TextParams = {
  /**
   Text to decode.
   */
  readonly encoded: string;
};

/**
 Decode base64 text, answering the decoder's refusal instead of throwing.

 @param encoded - text to decode

 @returns the decoded text, or the decoder's message

 @example
 ```ts
 decodeBase64Text({ encoded: 'bGZzOnMzY3Iz' });
 ```
 */
function decodeBase64Text({ encoded, }: DecodeBase64TextParams,): Base64TextResult {
  try {
    return {
      kind: 'text',
      text: atob(encoded,),
    };
  }
  catch (error) {
    return {
      kind: 'refused',
      reason: String(error,),
    };
  }
}

/**
 Parameters for {@link constantTimeEqual}.
 */
export type ConstantTimeEqualParams = {
  /**
   One text to compare.
   */
  readonly left: string;
  /**
   Other text to compare.
   */
  readonly right: string;
};

/**
 Compare two credentials without letting the position of the first difference shorten
 the work.

 Every code unit of both texts is visited, so the run time follows the longer text's
 length alone, and no branch depends on a byte of either value. UTF-16 code units are
 compared, which covers the ASCII credentials this package handles.

 The read is the same shape the tests run: the Workers runtime offers
 `crypto.subtle.timingSafeEqual`, and using it would leave a second comparison path that
 Node, where the tests run, never exercises.

 @param left - one text to compare

 @param right - other text to compare

 @returns `true` when both texts are the same length and every code unit matches

 @example
 ```ts
 constantTimeEqual({ left: 'a3f1', right: 'a3f1' }) === true;
 ```
 */
export function constantTimeEqual({
  left,
  right,
}: ConstantTimeEqualParams,): boolean {
  if (left.length !== right.length) {
    return false;
  }
  /**
   Bitwise OR of every position's difference; zero means the texts match.

   Every position is visited and no branch reads a value, so the run time follows the
   text's length alone. The projection allocates one number per position, which is what
   lets the work stay an expression instead of a mutable accumulator.
   */
  const difference = Array.from(
    { length: left.length, },
    function differenceAt(
      _unused: unknown,
      index: number,
    ): number {
      return (left.codePointAt(index,) ?? 0) ^ (right.codePointAt(index,) ?? 0);
    },
  )
    .reduce(
    function or(
      accumulated: number,
      value: number,
    ): number {
      return accumulated | value;
    },
    0,
    );
  return difference === 0;
}

/**
 Parameters for {@link sharedSecretDecision}.
 */
type SharedSecretDecisionParams = {
  /**
   Password half of the request's Basic credential.
   */
  readonly password: string;
  /**
   Configured shared secret; absent once the change-over completes.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- an unset Worker secret arrives as undefined, and this function's answer is what tells the two states apart
  readonly secret: string | undefined;
};

/**
 How a request stands against the shared write secret.

 - `absent`: no secret is configured, so no shared way in exists.
 - `blank`: a secret was stored empty, which refuses that way in rather than matching
   an empty password.
 - `match`: the password is the secret.
 - `mismatch`: a secret is configured and the password is not it.
 */
export type SharedSecretDecision = 'absent' | 'blank' | 'match' | 'mismatch';

/**
 Compare the presented password against the configured shared write secret.

 @param password - password half of the request's Basic credential

 @param secret - configured shared write secret

 @returns how the request stands against the shared secret

 @example
 ```ts
 sharedSecretDecision({ password: 's3cr3t', secret: 's3cr3t' }) === 'match';
 ```
 */
export function sharedSecretDecision({
  password,
  secret,
}: SharedSecretDecisionParams,): SharedSecretDecision {
  if (secret === undefined) {
    return 'absent';
  }
  if (secret.trim() === '') {
    return 'blank';
  }
  return constantTimeEqual({
    left: password,
    right: secret,
  },)
    ? 'match'
    : 'mismatch';
}

/**
 Parameters for {@link describeMissingCredential}.
 */
export type DescribeMissingCredentialParams = {
  /**
   Why no Basic credential was decoded.
   */
  readonly kind: Exclude<BasicCredentialResult['kind'], 'credential'>;
};

/**
 Say why a request carried no Basic credential, naming nothing the caller sent.

 @param kind - why no Basic credential was decoded

 @returns a phrase for the log line

 @example
 ```ts
 describeMissingCredential({ kind: 'absent' }); // 'no Authorization header was sent'
 ```
 */
export function describeMissingCredential({ kind, }: DescribeMissingCredentialParams,): string {
  if (kind === 'absent') {
    return 'no Authorization header was sent';
  }
  if (kind === 'other-scheme') {
    return 'the Authorization header does not carry the Basic scheme';
  }
  return 'the Basic credential is not valid base64';
}
