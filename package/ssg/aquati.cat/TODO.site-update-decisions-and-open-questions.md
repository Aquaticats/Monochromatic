# Site update: decisions and open questions

Unapproved and non-final.
Started 2026-12-02T20:22:00-05:00 by a Claude Code session grilling the owner on the request
"Update my site /grill-me".
The owner has not declared any of it complete.
This file holds the decisions taken so far, the facts they rest on, and the questions still open.
Nothing has been built yet:
the owner confirms shared understanding before any change.

## Decisions

Each was answered by the owner through the question tool at 2026-12-02T20:36:55-05:00.

- "My site" is aquati.cat,
  built from `package/ssg/aquati.cat`.
  The only other site on this machine,
  `~/xinyanchen-portfolio`,
  is client work.
- Visitor-facing work in scope:
  publish current main,
  refresh content (about,
  resume and contact,
  portfolio pages),
  and fix defects a visitor can see.
  New posts or pages are not in scope.
- Behind-the-scenes work in scope:
  triage the open issues about the site,
  and deploy and infrastructure work.
  Generalizing the generator into a publishable package
  (`TODO.generalize-ssg.draft.md`) is not in scope.
- Deploy route today,
  in the owner's words:
  "Right now I'm doing github releases then running some commands on my Hetzner server."

## Facts measured on 2026-12-02

- The live homepage answers with `Last-Modified: Tue, 12 May 2026 18:15:37 GMT`
  (`curl --include https://aquati.cat/`),
  and the live English index does not link `/en/guess-the-tagline`,
  which main has.
  So the live site is older than main.
- `aquati.cat`,
  `pnpr.c.aquati.cat` and `penpot.c.aquati.cat` resolve to the same address (`dig +short`),
  the Coolify host whose runbook (`doc/runbook/deploy-pnpr-registry.md`)
  records that agents get no host SSH,
  Coolify API or DNS token.
- No GitHub release of `Aquaticats/Monochromatic` has a tag naming the site
  (`gh release list --limit 1000`, tags matched against `ssg`, `aquati` and `site`),
  `mise.toml` has no deploy task,
  and `~/.ssh/config` names no Hetzner host.
  Which release and which server commands the owner uses is still open.
- 86 open issues mention `aquati.cat`
  (`gh issue list --state open --search 'aquati.cat in:title,body' --limit 1000`):
  labels bug 31,
  documentation 30,
  enhancement 24,
  needs-triage 61,
  ready-for-agent 17,
  ready-for-human 8,
  needs-human-review 17.
- `src/content/en/about.mdx` calls the owner an Interactive Media Design student,
  lists the program as 2023 to 2026,
  and says the owner is looking for opportunities.
  `public/resume-no-pii.pdf` was last modified 2026-04-16 on disk.
- Git dates cannot date the content:
  every post's oldest and newest author date is 2026-07-15
  (one is 2026-07-31),
  the date of the bulk rename commit `ece5b7553f`.
- Catalan has 17 posts beside English's 18 (no `guess-the-tagline`);
  Chinese has one (`mdx.mdx`).
- The public page `src/content/en/todo.mdx` says the site "was hastily constructed"
  and lists one item:
  the "-> en" and "-> zh" links need better styling.

## Open questions

Asked in the next round of grilling;
this list is replaced by the answers as they arrive.

- The exact release and server commands of today's deploy.
- Whether to publish main as it stands first,
  or once at the end.
- The owner's current study and work status, for the about and resume pages.
- Whether the public todo page stays.
- Whether changed English pages get Catalan translations in the same change.
- What triage may do to an issue (close, fix, label).
- Which infrastructure items are in scope.
- Which visible defects to fix: waits on a survey of a local build of main.
