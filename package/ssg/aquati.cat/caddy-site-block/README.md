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
The block also routes `/hooks/aquati-cat-sysupdate` to the release webhook's receiver on `127.0.0.1:9741`,
but only from GitHub's webhook ranges,
the `hooks` list of `api.github.com/meta` as read on 2026-12-05;
from any other address that path is a missing page,
which the test below asserts from its loopback client
(with the `remote_ip` line removed it answered `502`,
shown 2026-12-05).
If GitHub changes those ranges,
deliveries fail and the five-minute timer still brings each build;
`gh api meta --jq .hooks` lists the current ones.
The receiver and its runbook are in `../server-files-for-sysupdate/` and `../HANDOVER.origin-webhook-setup.md`.

The `route` around the header rules is load bearing:
an unfiltered `header` route is adapted after a matcher-bearing one,
so without it the immutable value loses to `no-cache`.

`pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.caddy-block` serves this file with the toolchain's Caddy over a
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
local ports) and imports this one unchanged,
editing nothing in it.

Two values in the adapted JSON are redirected to the run:
the document root this file names,
because a runner cannot write under `/srv`,
and,
only for a Caddyfile that names a port of its own,
that port,
because whoever wrote it may share the machine with a server already holding it.
Both redirects are counted and required,
so the served configuration is this block's own adaptation plus those values.

An argument names another Caddyfile for the same assertions;
that is how this file was shown failing where the dev `Caddyfile` of the day stood,
before it replaced the development server's own block.
