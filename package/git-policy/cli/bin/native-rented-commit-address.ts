/**
 Which remote URL a rented machine may fetch anonymously, and what a full commit hash looks like.

 The remote URL is read from the repository's own configuration and stripped of userinfo, query and fragment, so no
 credential reaches the machine. SSH and Git URLs become HTTPS because the machine has no key; a local path or file
 URL answers refused, and the archive path answers instead.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 Git's SHA-1 commit hash width in hexadecimal characters.
 */
const SHA1_HEX_LENGTH = 40;

/**
 Git's SHA-256 commit hash width in hexadecimal characters.
 */
const SHA256_HEX_LENGTH = 64;

/**
 The hexadecimal digits a commit hash is written with.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 The sentinel a URL parser returns for text that is no URL.
 */
const NOT_A_URL: unique symbol = Symbol('text that is no URL',);

/**
 A remote URL with credentials removed, or the refusal of a URL the machine cannot fetch anonymously.
 */
export type AnonymousRemoteUrl =
  | {
    /**
     The machine can fetch this URL with no credential.
     */
    readonly kind: 'anonymous';
    /**
     The URL with credentials, query and fragment removed.
     */
    readonly url: string;
  }
    | {
    /**
     The URL is local or unsupported, so the archive path answers.
     */
      readonly kind: 'refused';
    };

/**
 Whether one text is a full Git commit hash: forty or sixty-four lowercase hexadecimal characters.

 @param text - the candidate hash

 @returns whether it is a full SHA-1 or SHA-256 commit hash

 @example
 ```ts
 isFullCommitHashOf({ text: 'a'.repeat(40) }); // true
 ```
 */
export function isFullCommitHashOf({ text, }: { readonly text: string; },): boolean {
  if ((text.length !== SHA1_HEX_LENGTH) && (text.length !== SHA256_HEX_LENGTH))
    return false;
  for (const character of text) {
    if (!HEX_DIGITS.includes(character,))
      return false;
  }
  return true;
}

/**
 One text with every leading slash removed.

 @param text - the text to trim

 @returns the text from its first non-slash character

 @example
 ```ts
 withoutLeadingSlashesOf({ text: '/owner/repo' }); // 'owner/repo'
 ```
 */
function withoutLeadingSlashesOf({ text, }: { readonly text: string; },): string {
  /**
   Where the first character that is not a slash stands, or no place when every character is one.
   */
  const at = text.split('')
    .findIndex(function notASlash(character: string,): boolean {
      return character !== '/';
    },);
  return (at === (-1)) ? '' : text.slice(at,);
}

/**
 Whether a host holds a character an scp-like host cannot.

 @param host - the candidate host

 @returns whether the host is empty or holds whitespace or a separator

 @example
 ```ts
 isNoScpHostOf({ host: 'example.invalid' }); // false
 ```
 */
function isNoScpHostOf({ host, }: { readonly host: string; },): boolean {
  if (host.length === 0)
    return true;
  for (const character of host) {
    if ((character <= ' ') || (character === '/')
      || (character === ':')
      || (character === '@'))
      return true;
  }
  return false;
}

/**
 Whether an account part of an scp-like URL holds only the characters Git accepts there.

 @param account - the text before the at sign

 @returns whether every character is a letter, digit, dot, underscore, tilde or hyphen

 @example
 ```ts
 isAccountTextOf({ account: 'git' }); // true
 ```
 */
function isAccountTextOf({ account, }: { readonly account: string; },): boolean {
  for (const character of account) {
    if (!'0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._~-'.includes(character,))
      return false;
  }
  return true;
}

/**
 The host and path of an scp-like Git URL, or the statement that the text is not one.

 @param text - the trimmed URL text

 @returns its host and path, or no scp-like URL

 @example
 ```ts
 scpPartsOf({ text: 'git@example.invalid:owner/repo.git' });
 ```
 */
function scpPartsOf({ text, }: { readonly text: string; },): {
  readonly kind: 'scp';
  readonly host: string;
  readonly path: string;
} | { readonly kind: 'not-scp'; } {
  /**
   Where the colon separating host from path stands.
   */
  const colon = text.indexOf(':',);
  if (colon <= 0)
    return { kind: 'not-scp', };
  /**
   The hypothetical account and host part before the colon.
   */
  const before = text.slice(
    0,
    colon,
  );
  /**
   Where the optional account's at sign stands.
   */
  const at = before.lastIndexOf('@',);
  /**
   The host after the account and before the colon.
   */
  const host = (at === (-1)) ? before : before.slice(at + 1,);
  if (isNoScpHostOf({ host, },))
    return { kind: 'not-scp', };
  if ((at !== (-1)) && (!isAccountTextOf({ account: before.slice(
    0,
    at,
  ), },)))
    return { kind: 'not-scp', };
  /**
   The repository path with leading slashes removed.
   */
  const path = withoutLeadingSlashesOf({ text: text.slice(colon + 1,), },);
  if (path.length === 0)
    return { kind: 'not-scp', };
  return {
    kind: 'scp',
    host,
    path,
  };
}

/**
 Parse one URL text, or answer the sentinel that says it is no URL.

 @param text - the trimmed URL text

 @returns the parsed URL or {@link NOT_A_URL}

 @example
 ```ts
 parsedUrlOf({ text: 'https://example.invalid/owner/repo.git' });
 ```
 */
function parsedUrlOf({ text, }: { readonly text: string; },): URL | typeof NOT_A_URL {
  if (!URL.canParse(text,))
    return NOT_A_URL;
  return new URL(text,);
}

/**
 The anonymous URL of a configured remote, with userinfo, query and fragment removed.

 Only HTTP, HTTPS, SSH and Git URLs, and Git's scp-like form, can be fetched by the machine. SSH and Git are rewritten
 to HTTPS because the machine has no key; a local path or file URL answers refused, so the archive path answers.

 @param url - the remote URL as the repository configures it

 @returns the anonymous URL or the refusal

 @example
 ```ts
 anonymousRemoteUrlOf({ url: 'git@example.invalid:owner/repo.git' }); // { kind: 'anonymous', url: 'https://example.invalid/owner/repo.git' }
 ```
 */
export function anonymousRemoteUrlOf({ url, }: { readonly url: string; },): AnonymousRemoteUrl {
  /**
   The configured URL without surrounding whitespace.
   */
  const trimmed = url.trim();
  if (trimmed.length === 0)
    return { kind: 'refused', };
  if (!trimmed.includes('://',)) {
    /**
     The scp-like host and path, when the text is one.
     */
    const scp = scpPartsOf({ text: trimmed, },);
    if (scp.kind === 'not-scp')
      return { kind: 'refused', };
    return {
      kind: 'anonymous',
      url: `https://${scp.host}/${scp.path}`,
    };
  }
  /**
   The URL parsed by Node's parser, which separates its credentials from its authority.
   */
  const parsed = parsedUrlOf({ text: trimmed, },);
  if ((typeof parsed) === 'symbol')
    return { kind: 'refused', };
  /**
   Whether the scheme is one the machine fetches over.
   */
  const isHttp = (parsed.protocol === 'http:') || (parsed.protocol === 'https:');
  /**
   Whether the scheme is one rewritten to HTTPS.
   */
  const isSshOrGit = (parsed.protocol === 'ssh:') || (parsed.protocol === 'git:');
  if ((!isHttp) && (!isSshOrGit))
    return { kind: 'refused', };
  /**
   The scheme the machine fetches over.
   */
  const scheme = (parsed.protocol === 'http:') ? 'http:' : 'https:';
  /**
   The authority without credentials; an SSH or Git port is dropped with the rewrite to HTTPS.
   */
  const authority = isHttp ? parsed.host : parsed.hostname;
  if ((authority.length === 0) || (parsed.pathname === '/'))
    return { kind: 'refused', };
  return {
    kind: 'anonymous',
    url: `${scheme}//${authority}${parsed.pathname}`,
  };
}
