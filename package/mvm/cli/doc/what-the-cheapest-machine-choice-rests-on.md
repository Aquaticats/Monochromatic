# What the cheapest machine choice rests on

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19T22:22:53-05:00,
and its report cites no owner acceptance.
What is done:
the virtual provider tries this workstation first while `LXO` admits it and
then orders every fitting Beam and Google Cloud machine in every region each
provider can reach by hourly price.
Prices are read from each provider's own list at the choice or from a dated copy
refreshed daily under `~/.cache/mvm/price-lists/`,
moved by `MVM_PRICE_LISTS_DIR`.
A capacity or quota refusal moves to the next price up,
and the all-full notification fires only after every offer refused.

What is checked:
the repository's unit tests on provider and API stand-ins,
the package's `lint.types`,
`lint` and `test.unit` targets through Pants,
and the red controls recorded below.
No real machine was created and no desktop notification was sent in these
checks.

What is open:
a live create through the virtual provider was not run,
the real desktop notification delivery rests on the existing stand-in,
no invoice was read,
and a full live refresh of Google Cloud's 33,698-SKU catalog was observed only
during this round's price-list reading,
not rerun in the unit tests.

## The owner's decision

The owner wrote on 2026-12-19:
"Always choose the cheapest available machine.
This means we'd have to write more region code,
but it's fine."
The record is
[the owner answers of 2026-12-19](../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md),
section "The cheapest available machine is always chosen".
The same record puts this workstation first while the `LXO` threshold of
`AGENTS.md` admits the work,
and keeps the all-full notification and AWS addition for when every provider is
full.

## Where prices come from

- **Beam**:
  `https://www.beam.cloud/pricing.md`,
  read on 2026-12-19.
  Its "CPU pricing tiers" table publishes the `spot`,
  `shared` and `performance` rates per vCPU-hour and per GiB-hour.
  The parser reads those rows from the pricing list or its dated copy;
  no rate is written into production code.
- **Google Cloud**:
  the Cloud Billing Catalog API's Compute Engine SKUs endpoint,
  `https://cloudbilling.googleapis.com/v1/services/6F81-5844-456A/skus?currencyCode=USD`,
  with its public documentation at
  <https://docs.cloud.google.com/billing/v1/how-tos/catalog-api>.
  The documentation describes an API-key call;
  a read using the existing `gcloud auth print-access-token` bearer token
  answered HTTP 200 for Compute Engine SKUs on 2026-12-19T21:43-05:00.
  The catalog prices plain family CPU and RAM in separate SKUs,
  so the parser normalizes both into hourly rates per family,
  region,
  resource and usage type (`Preemptible` for spot,
  `OnDemand` for standard),
  using each SKU's `baseUnitConversionFactor` to convert gigabytes or gibibytes
  and hours to the same hourly units.
  A machine type's rate is its family's CPU rate times its vCPUs plus its
  family's RAM rate times its GiB.

Both readers keep a dated copy in `~/.cache/mvm/price-lists/`:
`beam.json` and `gcloud-compute.json`.
A copy younger than a day is used without a network request;
a stale copy triggers one refresh.
The daily schedule rests on Google's statement that Spot prices can change up to
once every day,
quoted in
[the Google Cloud planning page](../../../../doc/planning/google-cloud-in-place-of-beam.md),
section "Per-second billing and prices".

## The order and the fallbacks

This workstation is tried first while the two lines of rule `LXO` in `AGENTS.md`
(`LXO_THRESHOLD_PERCENT` for what is in use,
`LXO_JOB_THRESHOLD_PERCENT` for what is in use plus what the job asks) admit the job,
because it costs nothing by the hour.
Then every fitting cloud offer is sorted cheapest first by hourly price.
A workstation passed over only for its load is tried again after the last offer,
because work never waits for room.
Spot is before standard wherever its price is lower;
the Google Cloud plan expands each machine type and zone into its spot and
standard options before sorting,
so a cheaper spot in another region precedes a dearer standard.

A capacity or quota refusal moves to the next priced offer.
A Beam outage and shared-size refusal also move on;
a name-taken or malformed-config refusal stops the chain.
The all-full notification requires this workstation and both cloud providers to
have refused (load alone is no refusal when the workstation then takes the job),
every cloud offer to have been a capacity,
account-quota or quota refusal,
and both providers to have had at least one offer.

A stale dated copy stays usable and its old read date and refresh failure are
named in the answer.
When no dated copy can be read either,
that provider's offers are unpriced and come after every priced offer in
provider order Beam before Google Cloud,
and the answer names that fallback.
Every cloud choice line names the price,
region and price-list read date;
the workstation line names zero hourly charge,
its workstation region and the date of the choice.

## Red controls shown

Each guard was taken away on commit `cd0a7fa7ede`,
rebuilt,
and the local virtual-provider unit test run;
each removal made the named test fail and was restored before the next run.

- **Cheapest across providers**:
  removing the price difference from the offer comparator made
  `chooses the cheapest priced offer across Beam and Google Cloud and names its
  price, region and read date` choose Beam instead of Google Cloud.
- **Next price up after a capacity refusal**:
  removing capacity from the move-on predicate made
  `overflows to Google Cloud on a Beam capacity refusal` and the account-quota
  case stop at Beam with a not-moved refusal.
- **Stale price fallback named**:
  returning no stale fallback note made
  `uses a stale dated copy, names its old read date and refresh failure in the
  answer` fail on the missing stale-line assertion.
- **All-full only when every offer is full**:
  making the all-full predicate ignore the failure kinds made
  `does not tell the owner when Beam failed from an outage rather than being
  full` notify when it must not.
- **All-full only after every offer refused**:
  notifying inside the offer loop made the refusal tests fail before a next
  offer could stand its provider record.

## What rests on what

The price list readers,
offer ordering and fallback lines rest on the unit tests in
`src/backend/price-lists/price-lists.unit.test.ts`,
`src/backend/gcloud/create-offers.unit.test.ts` and
`src/backend/asks-each-place-in-turn/asks-each-place-in-turn.unit.test.ts`,
with stand-in provider responses and dated copies.
The fixture rates in `src/backend/price-lists/fixture.price-lists.ts` are copied
from Beam's `pricing.md` and the Cloud Billing Catalog response read on
2026-12-19,
and are stand-ins that no claim about a live provider rests on.
The Google Cloud SKU field names rest on the Cloud Billing Catalog API
documentation read on 2026-12-19 and the live response shape seen that day.
The Beam tier table shape rests on `https://www.beam.cloud/pricing.md` read on
2026-12-19.
