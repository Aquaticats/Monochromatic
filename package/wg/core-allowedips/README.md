# @monochromatic-dev/wg-core-allowedips

Generate minimized WireGuard `AllowedIPs` values from allowed and disallowed text.
Inputs may contain IPv4 or IPv6 addresses,
CIDRs,
domains,
and autonomous system numbers in `AS<number>` form.
Blank lines and whole-line `#` comments are skipped.
A domain whose DNS lookup returns `ENOTFOUND`,
or an ASN that contributes no networks,
is warned about and skipped.
Invalid addresses,
CIDRs,
and prefix bounds raise `InputValidationError`,
including CIDR text the dependency parser rejects.
An entry that looks like a mistyped address
(only digits and dots with a dot,
a colon with no CIDR slash,
or internal whitespace)
raises `InputValidationError` instead of being sent to DNS.

```ts
import { generateAllowedIps } from '@monochromatic-dev/wg-core-allowedips';

const value = await generateAllowedIps({
  allowedText: '0.0.0.0/0\n::/0',
  disallowedText: '127.0.0.0/8\n::1/128',
});
```

The result is the minimized exact set difference,
formatted as comma-separated CIDRs with one trailing newline.
Complete subtraction returns an empty string.

## Resolution and cache ownership

Domains resolve through the operating system.
ASN records come from IPinfo Lite and use per-ASN cache files.
One streamed IPinfo Lite pass serves every ASN of one generation,
so distinct ASNs do not each download the database.
The default cache directory is `$WG_ALLOWEDIPS_CACHE_DIRECTORY`,
then `$XDG_CACHE_HOME/wg-allowedips/asn`,
then `~/.cache/wg-allowedips/asn`.
Set `IPINFO_TOKEN` when a missing or expired cache may need a refresh.
A cache file with invalid entries is ignored with a warning naming its path and refreshed from IPinfo Lite,
so a corrupt snapshot does not keep an ASN failing.
A failed cache write is reported without discarding the networks that the live fetch already returned.
Input entries resolve with bounded concurrency,
so a large input does not start one DNS lookup or IPinfo request per entry at once.

Callers with another data owner can construct an ASN adapter with `createAsnLookup({ cacheDirectory, token })`.
The low-level `lookupAsnNetworks({ asn, cacheDirectory, token })` API never infers a workspace path.

## Source imports

Workspace consumers use `@monochromatic-dev/wg-core-allowedips/ts`.
Submodules are available through `@monochromatic-dev/wg-core-allowedips/ts/*`.
No runtime package resolution is required.

## Development

Run the package targets through Pants from the checkout root.

```console
pants --no-pantsd export-codegen //package/wg/core-allowedips:buildAndTest
pants --no-pantsd export-codegen //package/wg/core-allowedips:lint
pants --no-pantsd export-codegen //package/wg/core-allowedips:lint.types
```
