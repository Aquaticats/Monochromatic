/**
 The warning and stub share this boundary. Only the returned array may reach
 a diagnostic. Never include the original arguments in error messages.

 @module
 */

//region Bound every substring in a single pass

/**
 The observed `arch-update` has ten distinct characters (3.32 bits).
 Twelve distinct characters already exceed this threshold (3.58 bits).
 */
const maximumBitsPerCharacter = 3.5;
const maximumAlphabet = 2 ** maximumBitsPerCharacter;
const hidden = '[redacted]';

/**
 Hartley entropy is log2 of the alphabet size. Every substring uses a subset
 of this alphabet, and its Shannon entropy cannot exceed that bound either.
 Redact the entire argument when uncertain, including long repetitive text
 with a short random string buried inside. The set stops growing at the cutoff.
 */
function exceedsEntropyLimit(value: string,): boolean {
  const symbols = new Set<string>();
  for (const character of value) {
    if (character === '\uFFFD')
      return true;
    symbols.add(character,);
    if (symbols.size > maximumAlphabet)
      return true;
  }
  return false;
}

//endregion Bound every substring in a single pass

//region Protect short credentials even when their alphabet is small

/** Credential options that can consume the next argument, including VeraCrypt's short forms. */
const credentialOption = /^(?:-[pkH]|--?(?:password|passphrase|passwd|pass|pw|pim|keyfiles?|key|api[-_]?key|secret|token|access[-_]?token|auth|authorization|header|proxy-user|user|pin))$/iu;

/** Attached values, common environment assignments, shell fragments and URL credentials. */
const embeddedCredential = /(?:^-[pkH].|(?:pass(?:word|phrase|wd)?|pw|pim|key(?:files?)?|secret|token|auth(?:orization)?|header|user|pin)[\s:=]|:\/\/[^/\s]*@)/iu;

/**
 Keep the argument boundaries so the caller can distinguish an empty argument
 from a hidden one. Check switches on the original value even when a preceding
 switch has already caused this argument to be hidden.

 @param args - arguments following the program name

 @returns sanitized values safe for the diagnostic record
 */
export function sanitizeArguments(args: readonly string[],): readonly string[] {
  let hideNext = false;
  return args.map(function sanitize(value,) {
    const redact = hideNext || exceedsEntropyLimit(value,) || embeddedCredential.test(value,);
    hideNext = credentialOption.test(value,);
    return redact ? hidden : value;
  },);
}

//endregion Protect short credentials even when their alphabet is small
