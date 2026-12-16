/**
 Reads one `--property` or `-p` value of a `systemd-run` call for whether it names the
 slice the unit sits in, names some other property, or has a property name the shell may
 compute at run time.

 A property value has the form `Name=Value`. Only its name decides whether the value
 names a slice; the value after `=` may expand at run time without changing that answer.

 @module
 */

//region Types

/**
 What one property value says about where a unit sits.
 */
export type PropertySliceEffect =
  | {
    /**
     The property names `Slice`.
     */
    readonly kind: 'slice';
  }
    | {
    /**
     The property names a fixed property other than `Slice`.
     */
      readonly kind: 'other';
    }
    | {
    /**
     The property name is not a fixed property name, so the shell may compute `Slice`.
     */
      readonly kind: 'unknown';
    /**
     What the value spelling is, for a refusal that names it.
     */
      readonly detail: string;
    };

//endregion Types

//region Property name reading

/**
 Returns whether one character is an ASCII letter.
 
 @param character - single character to inspect
 
 @returns whether the character is `A` to `Z` or `a` to `z`
 
 @example
 ```typescript
 isAsciiLetter('S'); // true
 ```
 */
function isAsciiLetter(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= 'a') && (character <= 'z'));
}

/**
 Returns whether one character is an ASCII letter or digit after the first character.
 
 @param character - single character to inspect
 
 @returns whether the character is `A` to `Z`, `a` to `z` or `0` to `9`
 
 @example
 ```typescript
 isAsciiLetterOrDigit('1'); // true
 ```
 */
function isAsciiLetterOrDigit(character: string,): boolean {
  if (isAsciiLetter(character,))
    return true;
  return (character >= '0') && (character <= '9');
}

/**
 Returns whether a string is a fixed property name: an ASCII letter followed by ASCII
 letters or digits.
 
 @param name - property name before `=`
 
 @returns whether the name is fixed rather than computed by the shell
 
 @example
 ```typescript
 isFixedPropertyName('Slice'); // true
 isFixedPropertyName('$PROP'); // false
 ```
 */
function isFixedPropertyName(name: string,): boolean {
  if (name.length === 0)
    return false;
  if (!isAsciiLetter(name.charAt(0,)))
    return false;
  for (let offset = 1; offset < name.length; offset += 1) {
    if (!isAsciiLetterOrDigit(name.charAt(offset,),))
      return false;
  }
  return true;
}

/**
 Reads one property value spelling for whether it names the unit's slice.
 
 @param value - property value after quote removal
 
 @param sourceText - original source spelling of the property value
 
 @returns whether the property names `Slice`, another fixed property, or an unknown name
 
 @example
 ```typescript
 propertySliceEffect({ value: 'Slice=agent.slice', sourceText: 'Slice=agent.slice' });
 ```
 */
export function propertySliceEffect({
  value,
  sourceText,
}: {
  readonly value: string;
  readonly sourceText: string;
},): PropertySliceEffect {
  /**
   Offset of the `=` between the property name and its value, or -1 when absent.
   */
  const equals = value.indexOf('=',);
  /**
   Property name before the first `=`, or the whole value when there is none.
   */
  const key = (equals === (-1))
    ? value
    : value.slice(
      0,
      equals,
    );
  if (key === 'Slice')
    return { kind: 'slice', };
  if (isFixedPropertyName(key,))
    return { kind: 'other', };
  return {
    kind: 'unknown',
    detail: `the property \`${sourceText}\` has a property name the shell may change at run time`,
  };
}

//endregion Property name reading
