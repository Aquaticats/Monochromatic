/**
 What a host command that failed said, masked and cut to a readable message,
 so a diagnostic that names its status also quotes the host's own words.

 @module
 */

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';
import { maskProviderTokens, } from '../mask-provider-identifiers.ts';

/**
 Builds the quoted host text after a failed command's status: its standard
 error and standard output, with identifiers masked and a long answer cut to
 its beginning and end.

 @param stderr - standard error the failed host command answered

 @param stdout - standard output the failed host command answered

 @returns the text after a colon and space, or empty text when the host said nothing

 @example
 ```ts
 hostCommandFailureDetail({ stderr: 'Get-VM: machine missing not found', stdout: '' });
 // ': Get-VM: machine missing not found'
 ```
 */
export function hostCommandFailureDetail({
  stderr,
  stdout,
}: {
  readonly stderr?: string;
  readonly stdout?: string;
},): string {
  /**
   Both streams without surrounding whitespace.
   */
  const said = `${(stderr ?? '').trim()}\n${(stdout ?? '').trim()}`.trim();
  if (said === '')
    return '';
  return `: ${excerptOfCommandOutput(maskProviderTokens({ text: said, },),)}`;
}

/**
 Builds the quoted host text after a failed read of a file: only its standard
 error. The standard output of such a read is what the file holds, and a read
 that broke in the middle would put half of a key into an error message.

 @param stderr - standard error the failed read answered

 @returns the text after a colon and space, or empty text when the host said nothing

 @example
 ```ts
 hostFileReadFailureDetail({ stderr: 'cat: id_ed25519: Input/output error', stdout: 'half of the key' });
 // ': cat: id_ed25519: Input/output error'
 ```
 */
export function hostFileReadFailureDetail({
  stderr,
}: {
  readonly stderr?: string;
  readonly stdout?: string;
},): string {
  return hostCommandFailureDetail(stderr === undefined ? {} : { stderr, },);
}
