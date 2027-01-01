# Move the Fastly token into the site-publish-fastly environment

Unapproved and non-final:
written by the session on 2026-12-06 for the owner to run.

## What this proves

The `fastly` job of `.github/workflows/site-publish.yml`
now reads the token it publishes with from the environment `site-publish-fastly`,
which accepts runs from `main` only and asks no approval,
instead of a repository secret that a workflow run from any branch can read.
`zizmor`'s auditor persona flagged that repository secret as `secrets-outside-env`,
and the owner's decision is recorded under
[Faster publishes by merging jobs, 2026-12-06T09:19:45-05:00][faster-publishes].

Already done by the session:
the environment exists,
with the deployment branch rule `main` and no reviewer,
and the `fastly` job names it.
Until step 2 below,
GitHub gives that job the repository secret of the same name,
so publishing keeps working throughout.

Bridges tried before this runbook:
GitHub's API and `gh` never return a secret's value,
so the session cannot copy the repository secret into the environment,
and the Fastly token is not to pass through an agent session.
So the token is pasted by you.

## Setup

Status:
TODO

1.  Open a terminal with `gh` installed.
2.  Run `gh auth status`.
    Expected:
    a line starting `✓ Logged in to github.com account`
    for an account with admin rights on `Aquaticats/Monochromatic`.
    If it is missing,
    run `gh auth login` and follow its prompts.
3.  Have the Fastly API token the site publishes with at hand.
    If you no longer hold its value,
    create a new token in the Fastly web interface with the same rights as the one in use:
    a publish writes the service's KV Store and purges the service
    (`VETTING.fastly-static-publisher-2026-12-03.md`,
    "The publish path and the token").

## Steps

Status:
TODO

1.  Run `gh secret set FASTLY_API_TOKEN --env site-publish-fastly --repo Aquaticats/Monochromatic`.
    Expected:
    a prompt ending `Paste your secret:`.
2.  Paste the token and press **Enter**.
    Expected:
    `✓ Set Actions secret FASTLY_API_TOKEN for Aquaticats/Monochromatic`.
3.  Run `gh secret list --env site-publish-fastly --repo Aquaticats/Monochromatic`.
    Expected:
    one row starting `FASTLY_API_TOKEN`,
    dated today.
4.  Run `gh secret delete FASTLY_API_TOKEN --repo Aquaticats/Monochromatic`.
    Expected:
    `✓ Deleted Actions secret FASTLY_API_TOKEN from Aquaticats/Monochromatic`.
5.  Run `gh secret list --repo Aquaticats/Monochromatic`.
    Expected:
    no row starting `FASTLY_API_TOKEN`.
6.  Tell the session the token has moved,
    so the next publish checks it.

### Steps through the web interface

Status:
TODO

The same move with no command to copy.
A command copied from rendered text can carry a non-breaking space:
on 2026-12-06 one did,
and `gh` answered `HTTP 404: Not Found` for a URL holding `Monochromatic%C2%A0`,
changing nothing.
If a pasted command answers that way,
type it instead,
or follow these steps.
The cause,
when the runbook is read in `glow`:
`doc/troubleshooting/glow-pads-inline-code-with-non-breaking-spaces-that-copied-commands-carry.md`.

1.  Open `https://github.com/Aquaticats/Monochromatic/settings/environments` and select **site-publish-fastly**.
    Expected:
    the environment's page lists the deployment branch rule `main`.
2.  Under **Environment secrets**,
    select **Add secret**
    (GitHub's documentation spells it **Add Secret** on one page and **Add secret** on another).
    Expected:
    a form asking for the secret's name and value.
3.  Type `FASTLY_API_TOKEN` as the name,
    paste the token as the value,
    and select **Add secret**.
    Expected:
    `FASTLY_API_TOKEN` is listed under **Environment secrets**.
4.  Open `https://github.com/Aquaticats/Monochromatic/settings/secrets/actions`.
    Expected:
    `FASTLY_API_TOKEN` is listed under **Repository secrets**.
5.  Select the delete button on the `FASTLY_API_TOKEN` row,
    then confirm in the dialog that opens.
    Expected:
    the row is gone.
6.  Tell the session the token has moved,
    so the next publish checks it.

## What to check

Status:
TODO

- `gh api repos/Aquaticats/Monochromatic/environments/site-publish-fastly/deployment-branch-policies --jq '.branch_policies[].name'`
  prints `main`.
- In the next run of `site-publish`,
  the `fastly` job's step **Publish the mirror's own copy** succeeds,
  and the job's page names the environment `site-publish-fastly`.

## Restore

Status:
TODO

- To put the token back at repository level,
  run `gh secret set FASTLY_API_TOKEN --repo Aquaticats/Monochromatic` and paste it.
  Expected:
  `✓ Set Actions secret FASTLY_API_TOKEN for Aquaticats/Monochromatic`.
- To remove the environment's copy,
  run `gh secret delete FASTLY_API_TOKEN --env site-publish-fastly --repo Aquaticats/Monochromatic`.
  Expected:
  `✓ Deleted secret FASTLY_API_TOKEN from site-publish-fastly environment on Aquaticats/Monochromatic`.
- Take the `environment:` line out of the `fastly` job before deleting the environment itself:
  a job that names an environment that does not exist makes GitHub create it again,
  empty and without the `main` rule.

[faster-publishes]:
  TODO.site-update-decisions-and-open-questions.md#faster-publishes-by-merging-jobs-2026-12-06t091945-0500
