# Raise the limits Google sets for `mvm`

**Written by Claude**,
2026-12-25,
from [Google's page on quotas](https://cloud.google.com/docs/quotas/view-manage?hl=en).

The owner walked these steps on 2026-12-25,
and Google approved both requests within a minute (02:36 and 02:37).
The page says that a request needs approval;
it said so then too.

## What this does

Google allows the project a number of processors over all regions,
and of graphics cards.
When the processors are used up,
the builds and tests of every session wait or go to another provider;
with no card allowed,
no machine with a graphics card can be rented there.
A request costs nothing.
Google answers by mail.

## Why this is done by hand

`gcloud beta quotas preferences create` was tried first,
on 2026-12-25 at 02:27.
Google refused every try with `RESOURCE_EXHAUSTED` for "Quota Increase Requests per day",
although it states 150 of them a day for this project and none had been made.
Why is not known.

## Setup

Status:
DONE

1.  Have `gcloud` signed in on this computer
    (`gcloud config get account` names the account).
2.  Be signed in to the same Google account in the browser.

## Steps

Status:
DONE

1.  Run `xdg-open "https://console.cloud.google.com/iam-admin/quotas?project=$(gcloud config get project)"`.
    Expected:
    the page **Quotas & System Limits** of the project `mvm` uses.
2.  In the field **Filter** type `CPUs (all regions)`.
    Expected:
    a row with that name and today's value.
3.  Select the checkbox of that row.
4.  Click **Edit**.
    Expected:
    the dialog **Quota changes**.
5.  If the dialog takes no value that high,
    select **Apply for higher quota**.
6.  Type the value into **New value**.
    On 2026-12-25 the owner chose 128.
7.  If there is a field **Request description**,
    write what the machines are for.
8.  Click **Done**.
9.  If **Next** appears,
    click it and fill in the contact details.
10. Click **Submit request**.
    Expected:
    the page confirms the request;
    a mail follows when Google reviews it.
11. Do the same for `GPUs (all regions)`.
    On 2026-12-25 the owner chose 1.

A project on a free trial cannot ask for more;
the page says so,
and the billing account has to be upgraded first.

## What to check

Status:
DONE

- `gcloud compute project-info describe --format=json`,
  piped through `jq '.quotas[] | select(.metric == "CPUS_ALL_REGIONS" or .metric == "GPUS_ALL_REGIONS")'`,
  shows the new `limit`.

## Restore

Status:
DONE

- The same steps with the old value.
  A lower value holds at once.
