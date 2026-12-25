/**
 Masking what the `aws` command prints: ARNs, account numbers and access key ids
 out, beside what every provider's output loses (links, addresses, identifiers,
 account names and tokens).

 @module
 */

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';
import {
  looksMaskedWhole,
  maskProviderTokens,
} from '../mask-provider-identifiers.ts';

/**
 Digits of an AWS account number.
 */
const ACCOUNT_NUMBER_DIGITS = 12;

/**
 Characters of an access key id.
 */
const ACCESS_KEY_ID_LENGTH = 20;

/**
 Prefixes of the ids of a user, a role and a session's principal at IAM, which
 name who is signed in.
 */
const PRINCIPAL_ID_PREFIXES: readonly string[] = [
  'AIDA',
  'AROA',
];

/**
 Fewest characters of such an id.
 */
const PRINCIPAL_ID_LENGTH = 16;

/**
 Words of a host that names who signs in: the address of an organisation's
 sign-in page, and the sign-in pages themselves.
 */
const SIGN_IN_HOST_WORDS: readonly string[] = [
  '.awsapps.com',
  'signin.aws',
  '.app.aws',
];

/**
 Words after which an authorization failure carries an encoded account of who was
 refused what.
 */
const ENCODED_FAILURE_MARKER = 'Encoded authorization failure message:';

/**
 Whether a token is an access key id, long-lived or temporary.

 @param token - one token of output

 @returns whether the token is an access key id
 */
function looksLikeAccessKeyId(token: string,): boolean {
  return (token.length >= ACCESS_KEY_ID_LENGTH)
    && (token.startsWith('AKIA',) || token.startsWith('ASIA',))
    && (token.toUpperCase() === token);
}

/**
 Whether a token names who is signed in, or holds a machine's public address:
 a principal id (with the session name after a colon), a sign-in host, or the
 public name Amazon gives a machine, which spells its address.

 @param token - one token of output

 @returns whether the token is masked whole
 */
function namesAPerson(token: string,): boolean {
  return ((token.length >= PRINCIPAL_ID_LENGTH)
    && PRINCIPAL_ID_PREFIXES.some(function isPrefix(prefix,) {
      return token.startsWith(prefix,);
    },)
    && (token.slice(
      0,
      PRINCIPAL_ID_LENGTH,
    )
      .toUpperCase()
      === token.slice(
        0,
        PRINCIPAL_ID_LENGTH,
      )))
    || SIGN_IN_HOST_WORDS.some(function isThere(word,) {
      return token.includes(word,);
    },)
    || (token.startsWith('ec2-',) && token.includes('.amazonaws.com',));
}

/**
 Replaces every run of exactly as many digits as an account number has, wherever
 it stands inside a token.

 @param token - one token of output

 @returns the token with account numbers masked

 @example
 ```ts
 withoutAccountNumbers('123456789012.'); // '<masked>.'
 ```
 */
export function withoutAccountNumbers(token: string,): string {
  /**
   Text being accumulated.
   */
  const out: string[] = [];
  /**
   Digits read and not yet written.
   */
  const run: string[] = [];
  // One step past the end writes the last run.
  for (let index = 0; index <= token.length; index += 1) {
    /**
     Character at this step, empty past the end.
     */
    const c = token.charAt(index,);
    if ((c >= '0') && (c <= '9')) {
      run.push(c,);
      continue;
    }
    out.push(
      (run.length === ACCOUNT_NUMBER_DIGITS) ? '<masked>' : run.join('',),
      c,
    );
    run.length = 0;
  }
  return out.join('',);
}

/**
 What one token of the `aws` command's output becomes.

 @param token - one token of output

 @returns the token as it may be printed
 */
function maskedAwsToken(token: string,): string {
  if (token.startsWith('arn:',) || looksLikeAccessKeyId(token,)
    || namesAPerson(token,)
    || looksMaskedWhole(token,))
    return '<masked>';
  return withoutAccountNumbers(token,);
}

/**
 Makes what the `aws` command printed safe to show: one line, with every
 identifier masked.

 @param text - text the command printed

 @returns the text as it may be printed or logged

 @example
 ```ts
 maskAwsText('User: arn:aws:iam::123456789012:user/someone is not authorized');
 // 'User: <masked> is not authorized'
 ```
 */
export function maskAwsText(text: string,): string {
  /**
   Where the encoded account of a refusal begins, or -1.
   */
  const encoded = text.indexOf(ENCODED_FAILURE_MARKER,);
  /**
   The text without that account.
   */
  const shown = (encoded === (-1))
    ? text
    : `${
      text.slice(
        0,
        encoded,
      )
    }${ENCODED_FAILURE_MARKER} <masked>`;
  return excerptOfCommandOutput(maskProviderTokens({
    rewriteToken: maskedAwsToken,
    text: shown,
  },)
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function notEmpty(line,) {
      return line !== '';
    },)
    .join(' ',),);
}
