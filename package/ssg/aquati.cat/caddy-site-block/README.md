# The Caddy site block

Unapproved and non-final;
built from `../../DESIGN.site-update-of-2026-12.md` (Part 2 step 8) and its section
"Corrections from the second gate read".

- `Caddyfile` is the block the origin's Caddy holds.
  Only its content is pasted into the server's own Caddyfile;
  the server's file also holds private global options and other hosts' blocks,
  so it is never in this repository.
- `tls13` is a stand-in for the server's `(tls13)` snippet,
  which `import tls13` finds by that exact name.
  It exists so `caddy adapt` and the test below resolve the import;
  it is never pasted on the server.

The block sets three cache classes and the not-found page:
`no-cache` for everything,
`immutable` for a name carrying a ten-hex fingerprint,
`no-store` for an error response,
and `handle_errors` serving `404.html`.
The `route` around the header rules is load bearing:
an unfiltered `header` route is adapted after a matcher-bearing one,
so without it the immutable value loses to `no-cache`.

`mise run test:caddy-block` serves this file with the toolchain's Caddy over a
throwaway `dist/` and asserts each class as a response,
on `/`,
a language index,
a clean URL,
an `.html` path,
a fingerprinted asset,
a missing page and a missing fingerprinted asset.
It gives the file a wrapper Caddyfile
(no admin endpoint,
a local certificate authority,
local ports) and imports this one unchanged.

An argument names another Caddyfile for the same assertions;
that is how this file was shown failing where the dev `Caddyfile` of the day
stood,
before it replaced the development server's own block.
