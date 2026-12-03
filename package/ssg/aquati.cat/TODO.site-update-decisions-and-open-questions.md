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

## Decisions of the second round

Each was answered by the owner through the question tool at 2026-12-02T20:46:51-05:00.

- Today's deploy steps:
  "I don't remember, you come up with your own ideas."
  So the deploy route is designed afresh,
  and the design is put to the owner.
- Publish once at the end,
  after the content refresh and the defect fixes,
  not now and again later.
  The session had recommended publishing main first,
  because the live site is about seven months behind and a first publish would test the route early;
  the owner's choice saves one round of server steps,
  and the route is first exercised at the end.
- The owner has graduated and is looking for work.
  The about page,
  the resume and contact page and the portfolio intro are rewritten from that.
- The public todo page is removed (English and Catalan, and its tag page).
- Every English page this update changes gets its Catalan copy translated in the same change.
- Triage covers only the issues whose effect a visitor can see:
  those get fixed,
  and every other issue stays open and untouched.
- Infrastructure in scope:
  a repeatable deploy,
  a check after each publish that the mirrors serve the same build as the origin,
  and, in the owner's words,
  "And make CloudFront and Fastly serve their own static copies."
  The certificate watch of issue 675 is not in scope.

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

- What the mirrors' own copies are for (serving at their own names when the origin is down,
  or also taking over `aquati.cat` itself).
- Where the resume PDF's source lives,
  since `public/resume-no-pii.pdf` also says "student" and the repository holds only the PDF.
- How new work since April shows,
  given that new pages are out of scope.
- The graduation date and honours to state.
- The deploy and mirror design:
  waits on a research run (`pi-ssg-aquati-cat-deploy-and-mirror-own-copies-research-2026-12-02`).
- Which visible defects to fix:
  waits on a survey run of a local build of main
  (`pi-ssg-aquati-cat-visible-defect-survey-of-main-2026-12-02`).

## Stated without a question

- Links to `github.com/Aquaticat/Monochromatic` in the content name the repository's old place;
  it is now `github.com/Aquaticats/Monochromatic`,
  so the refresh points them there.
- A removed page answers with the site's own not-found page.
