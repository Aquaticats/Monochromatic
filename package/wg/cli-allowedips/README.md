# wg-allowedips

Generate the comma-separated value for a WireGuard `AllowedIPs` setting from allowed and disallowed address sets.
The command computes:

```text
union(allowed) − union(disallowed)
```

It does not infer a full-tunnel universe from disallowed entries.

## What it does

`head allowed.txt disallowed.txt` shows both files;
`wg-allowedips` subtracts the disallowed `10.0.0.0/9` and `2001:db8::/127`
from the allowed `10.0.0.0/8` and `2001:db8::/126`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/subtract-disallowed-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/subtract-disallowed-in-zsh-still-light.svg">
<img src="asset/readme/subtract-disallowed-in-zsh-animated-light.svg" width="924" alt="Terminal recording: head shows allowed.txt and disallowed.txt, then wg-allowedips subtracts 10.0.0.0/9 and 2001:db8::/127 from 10.0.0.0/8 and 2001:db8::/126 and prints 10.128.0.0/9, 2001:db8::2/127.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/subtract-disallowed-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/subtract-disallowed-in-bash-still-light.svg">
<img src="asset/readme/subtract-disallowed-in-bash-animated-light.svg" width="924" alt="Terminal recording in bash: head shows allowed.txt and disallowed.txt, then wg-allowedips subtracts 10.0.0.0/9 and 2001:db8::/127 from 10.0.0.0/8 and 2001:db8::/126 and prints 10.128.0.0/9, 2001:db8::2/127.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/subtract-disallowed-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/subtract-disallowed-in-fish-still-light.svg">
<img src="asset/readme/subtract-disallowed-in-fish-animated-light.svg" width="924" alt="Terminal recording in fish: head shows allowed.txt and disallowed.txt, then wg-allowedips subtracts 10.0.0.0/9 and 2001:db8::/127 from 10.0.0.0/8 and 2001:db8::/126 and prints 10.128.0.0/9, 2001:db8::2/127.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/subtract-disallowed-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/subtract-disallowed-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/subtract-disallowed-in-pwsh-still-light.svg">
<img src="asset/readme/subtract-disallowed-in-pwsh-animated-light.svg" width="924" alt="Terminal recording in PowerShell: head shows allowed.txt and disallowed.txt, then wg-allowedips subtracts 10.0.0.0/9 and 2001:db8::/127 from 10.0.0.0/8 and 2001:db8::/126 and prints 10.128.0.0/9, 2001:db8::2/127.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
`head allowed.txt disallowed.txt` shows both files;
`wg-allowedips` subtracts the disallowed `192.0.2.128/25` from the allowed `192.0.2.0/24`;
because loopback is not covered,
it warns on standard error and still prints the value:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/uncovered-loopback-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/uncovered-loopback-in-zsh-still-light.svg">
<img src="asset/readme/uncovered-loopback-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: head shows allowed.txt with 192.0.2.0/24 and disallowed.txt with 192.0.2.128/25, then wg-allowedips prints 192.0.2.0/25 and warns that 127.0.0.0/8 and ::1/128 are uncovered.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/uncovered-loopback-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/uncovered-loopback-in-bash-still-light.svg">
<img src="asset/readme/uncovered-loopback-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: head shows allowed.txt with 192.0.2.0/24 and disallowed.txt with 192.0.2.128/25, then wg-allowedips prints 192.0.2.0/25 and warns that 127.0.0.0/8 and ::1/128 are uncovered.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/uncovered-loopback-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/uncovered-loopback-in-fish-still-light.svg">
<img src="asset/readme/uncovered-loopback-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: head shows allowed.txt with 192.0.2.0/24 and disallowed.txt with 192.0.2.128/25, then wg-allowedips prints 192.0.2.0/25 and warns that 127.0.0.0/8 and ::1/128 are uncovered.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/uncovered-loopback-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/uncovered-loopback-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/uncovered-loopback-in-pwsh-still-light.svg">
<img src="asset/readme/uncovered-loopback-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: head shows allowed.txt with 192.0.2.0/24 and disallowed.txt with 192.0.2.128/25, then wg-allowedips prints 192.0.2.0/25 and warns that 127.0.0.0/8 and ::1/128 are uncovered.">
</picture>
</a>

</details>

`head allowed.txt` shows the mistyped address;
it is refused before any DNS lookup:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/mistyped-address-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/mistyped-address-in-zsh-still-light.svg">
<img src="asset/readme/mistyped-address-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: head shows allowed.txt with 192.0.2.256, then wg-allowedips refuses it after printing part of its minified source and a stack trace.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/mistyped-address-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/mistyped-address-in-bash-still-light.svg">
<img src="asset/readme/mistyped-address-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: head shows allowed.txt with 192.0.2.256, then wg-allowedips refuses it after printing part of its minified source and a stack trace.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/mistyped-address-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/mistyped-address-in-fish-still-light.svg">
<img src="asset/readme/mistyped-address-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: head shows allowed.txt with 192.0.2.256, then wg-allowedips refuses it after printing part of its minified source and a stack trace.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/wg/cli-allowedips/asset/readme/mistyped-address-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/mistyped-address-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/mistyped-address-in-pwsh-still-light.svg">
<img src="asset/readme/mistyped-address-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: head shows allowed.txt with 192.0.2.256, then wg-allowedips refuses it after printing part of its minified source and a stack trace.">
</picture>
</a>

</details>

Known issue:
the minified source before the message and the stack trace are
[issue 7204](https://github.com/Aquaticats/Monochromatic/issues/7204).

The recordings use documentation addresses only.

## Usage

```console
$ wg-allowedips --allowed allowed.txt --disallowed disallowed.txt
10.128.0.0/9, 2001:db8::2/127
```

Both long options are required.
The command accepts no positional inputs or short aliases.
Its stdout contains only the value,
not `AllowedIPs =`.

## Input files

Each file contains one entry per line.
An entry can be:

- an IPv4 address;
- an IPv6 address;
- an IPv4 CIDR block;
- an IPv6 CIDR block;
- an autonomous system number in `AS<number>` form;
- a domain.

Surrounding whitespace is trimmed.
Blank lines and trimmed lines beginning with `#` are skipped.
Comments must occupy the whole line;
inline comments are not supported.

A range means a CIDR block such as `10.0.0.0/8`.
Start-to-end syntax is unsupported.

Example allowed file:

```text
# Private IPv4
10.0.0.0/8

# Documentation IPv6 range
2001:db8::/126
```

Example disallowed file:

```text
10.0.0.0/9
2001:db8::/127
127.0.0.0/8
::1/128
```

## Domains

Each domain is resolved once for that input entry through Node's operating-system lookup with `{ all: true }`.
Every returned IPv4 and IPv6 address contributes one host route.
Results therefore reflect hosts-file,
split-horizon,
and other operating-system resolution behavior at that moment.

A hostname whose answers rotate between resolutions contributes only the addresses current at generation time.
Measured on 2026-10-06,
`huggingface.co` returned three distinct address sets within ten minutes behind CloudFront,
so a generated value can omit every address a later client actually connects to.
Applications that must stay outside the tunnel regardless of destination need the `wg-quicker`
`ExemptMark` cgroup exemption instead of a domain entry.

The command does not add DNS caching,
retries,
TTL handling,
or resolver configuration.
A lookup returning `ENOTFOUND` writes one warning to stderr for that domain and contributes no addresses.
Other lookup failures fail the command before it writes a result.
An entry that looks like a mistyped address
(only digits and dots with a dot,
a colon with no CIDR slash,
or internal whitespace) fails validation before any DNS lookup.

## Autonomous system numbers

ASN entries use case-insensitive `AS<number>` syntax,
for example `AS41231`.
Each entry contributes every network and single address assigned to that ASN by the [IPinfo Lite database][ipinfo-lite].
The same expansion works in allowed and disallowed inputs.
An ASN contributing no networks writes one warning to stderr for that entry and contributes nothing.
IPinfo Lite coverage is incomplete for some vendors:
[missing OpenAI and Anthropic ASNs](../../../doc/troubleshooting/ipinfo-lite-missing-openai-anthropic-asns.md)
records the measured 2026-10-06 gaps and the workarounds that replaced them.

ASN resolution comes from `@monochromatic-dev/wg-core-allowedips` through a static source import.
Fresh `cache_AS<number>.txt` snapshots avoid network access.
All ASNs of one generation share one streamed IPinfo Lite download.
Snapshot entries are validated before use,
and refreshes replace snapshots atomically.
A snapshot holding an invalid entry is ignored with a warning naming its path and refreshed,
so a corrupt snapshot does not keep an ASN failing.
The cache directory is `$WG_ALLOWEDIPS_CACHE_DIRECTORY`,
then `$XDG_CACHE_HOME/wg-allowedips/asn`,
then `~/.cache/wg-allowedips/asn`.
An absent or expired snapshot refreshes from IPinfo using `IPINFO_TOKEN`.
A failed refresh uses a valid stale snapshot when available and fails when no valid snapshot exists.
A failed snapshot write does not discard the networks the live fetch already returned.
Input entries resolve with bounded concurrency,
so a large input does not start one lookup per entry at once.
No runtime workspace-package lookup is required.

IP address data is powered by [IPinfo][ipinfo] and used under CC-BY-SA-4.0.

## Loopback coverage

The disallowed networks should cover the complete IANA-designated loopback space:
IPv4 [`127.0.0.0/8`][iana-ipv4-special] and IPv6 [`::1/128`][iana-ipv6-special].
Coverage is semantic,
so broader disallowed CIDRs satisfy the check.
When any loopback addresses remain uncovered,
the command writes one warning to stderr listing the uncovered remainder.
The warning does not change set subtraction or stdout.

## Output

The result is a minimized,
sorted set of explicit CIDRs joined by `, ` and terminated by one newline.
Individual IPv4 and IPv6 addresses become `/32` and `/128` routes.

Complete subtraction succeeds and writes nothing to stdout.
An empty disallowed file returns the minimized allowed set.
An allowed file that contributes no addresses is an error.
A reader that closes standard output early (for example `head`) ends the write with `EPIPE`,
which the command treats as a closed consumer and exits quietly.

## Validation

CIDR syntax is parsed by `cidr-tools`.
The command separately validates the original address text with Node's `isIP` and rejects prefixes above 32 for
IPv4 or 128 for IPv6.

Missing options,
unreadable files,
invalid CIDRs,
invalid family bounds,
address-like entries that cannot be domain names,
and resolver failures other than `ENOTFOUND` propagate as command failures.
The command does not add an exit-code taxonomy.

## Shared library

Address-set parsing,
lookup seams,
ASN cache access,
and generation live under `package/wg/core-allowedips`.
This package owns only command-line parsing,
file reads,
and stdout output.
Both `wg-allowedips` and `wg-quicker` import the shared TypeScript source statically.

## Development

Run the package checks through Pants from the checkout root.

```console
pants --no-pantsd export-codegen //package/wg/cli-allowedips:lint
pants --no-pantsd export-codegen //package/wg/cli-allowedips:lint.types
pants --no-pantsd export-codegen //package/wg/cli-allowedips:test.unit
pants --no-pantsd export-codegen //package/wg/cli-allowedips:build
```

`buildAndTest` rebuilds the consumed artifacts before running unit and built-CLI tests:

```console
pants --no-pantsd export-codegen //package/wg/cli-allowedips:buildAndTest
```

[iana-ipv4-special]: https://www.iana.org/assignments/iana-ipv4-special-registry/iana-ipv4-special-registry.xhtml
[iana-ipv6-special]: https://www.iana.org/assignments/iana-ipv6-special-registry/iana-ipv6-special-registry.xhtml
[ipinfo]: https://ipinfo.io
[ipinfo-lite]: https://ipinfo.io/developers/ipinfo-lite-database
