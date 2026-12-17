/**
 Parsing and classification of the text lines in one allowed or disallowed input file.
 */
/**
 Checks whether one text is a nonempty run of decimal digits.
 
 @param text - Candidate prefix or AS number text.
 
 @returns Whether every character is `0` through `9`.
 
 @example
 ```ts
 isDecimalDigits('24'); // true
 ```
 */
export function isDecimalDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Checks whether one entry uses conventional case-insensitive `AS<number>` syntax.
 
 @param entry - Trimmed active input entry.
 
 @returns Whether entry denotes an ASN.
 
 @example
 ```ts
 isAsnEntry('AS41231'); // true
 ```
 */
export function isAsnEntry(entry: string,): boolean {
  /**
   Case-normalized candidate used only for syntax classification.
   */
  const normalized = entry.toUpperCase();
  if (!normalized.startsWith('AS',))
    return false;
  /**
   Decimal autonomous-system number text after prefix.
   */
  const numberText = normalized.slice(2,);
  return isDecimalDigits(numberText,);
}

/**
 Checks whether one trimmed entry that reached the domain fallback cannot be a domain name:
 a colon (a mistyped IPv6 address),
 internal whitespace (which no address or domain name contains),
 or a dotted run of digits (a mistyped IPv4 address; DNS has no numeric top-level domain).
 
 @param entry - Trimmed active input entry.
 
 @returns Whether entry is an address-like typo.
 
 @example
 ```ts
 isAddressLikeTypo('192.0.2.256'); // true
 ```
 */
export function isAddressLikeTypo(entry: string,): boolean {
  return (function scan(): boolean {
    /**
     Whether every character seen so far is a digit or a dot.
     */
    let onlyDigitsAndDots = true;
    /**
     Whether a dot was seen in an all-digit-and-dot candidate.
     */
    let hasDot = false;
    for (const character of entry) {
      if ((character === ':')
        || (character === ' ')
        || (character === '\t')
        || (character === '\r')
        || (character === '\f')
        || (character === '\v'))
        return true;
      if (character === '.') {
        hasDot = true;
        continue;
      }
      if ((character < '0') || (character > '9'))
        onlyDigitsAndDots = false;
    }
    return onlyDigitsAndDots && hasDot;
  })();
}

/**
 Splits one input file into trimmed active entries, skipping blank and comment lines.
 
 @param text - Complete input file text.
 
 @returns Trimmed active entries preserving file order.
 
 @example
 ```ts
 activeTextEntries({ text: '# comment\n192.0.2.1\n' });
 // => ['192.0.2.1']
 ```
 */
export function activeTextEntries({ text, }: { readonly text: string; }): readonly string[] {
  return text
    .split('\n',)
    .map(function trimLine(line: string,): string {
      return line.trim();
    },)
    .filter(function isActiveEntry(line: string,): boolean {
      return (line !== '') && (!line.startsWith('#',));
    },);
}

/**
 Names every ASN entry in one input text, normalized to `AS<number>` form.
 
 @param text - Complete input file text.
 
 @returns Distinct uppercase ASN entries in file order.
 
 @example
 ```ts
 textAsnEntries({ text: 'as64500\n192.0.2.1\n' });
 // => ['AS64500']
 ```
 */
export function textAsnEntries({ text, }: { readonly text: string; }): readonly string[] {
  /**
   Distinct normalized ASNs found in the active entries.
   */
  const asns = new Set<string>();
  for (const entry of activeTextEntries({ text, },)) {
    if (isAsnEntry(entry,))
      asns.add(entry.toUpperCase(),);
  }
  return [...asns,];
}
