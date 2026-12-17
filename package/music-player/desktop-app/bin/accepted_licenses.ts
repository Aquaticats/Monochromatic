/**
 * Reads the accepted-license list out of an `about.toml` text, in the order it declares.
 *
 * Only the `accepted = [...]` array counts: the `targets` array uses the same two-space indentation and must not
 * appear in the notice intro that names the accepted licenses (issue 3648).
 */
export function acceptedLicenses(aboutConfig: string): string[] {
  const acceptedHeader = aboutConfig.match(/^\s*accepted\s*=\s*\[/m);
  if (acceptedHeader?.index === undefined) {
    throw new Error('about.toml has no accepted list');
  }
  const afterHeader = aboutConfig.slice(acceptedHeader.index);
  const arrayStart = afterHeader.indexOf('[');
  const arrayEnd = afterHeader.indexOf(']', arrayStart);
  if (arrayEnd < 0) {
    throw new Error('about.toml accepted list is not closed');
  }
  const body = afterHeader.slice(arrayStart + 1, arrayEnd);
  const licenses: string[] = [];
  for (const match of body.matchAll(/"([^"]+)"/g)) {
    const value: string | undefined = match[1];
    if (value === undefined) {
      continue;
    }
    licenses.push(value);
  }
  if (licenses.length === 0) {
    throw new Error('about.toml accepted list is empty');
  }
  return licenses;
}
