# Asking Amazon without the `aws` program

**Written by Claude**,
2026-12-26.
Unapproved and non-final:
no owner acceptance or rejection is recorded.
Done and checked:
the call inventory,
the sign-in stores read without their values,
a trial that ran against Amazon on 2026-12-26,
this ranking,
and step 3 (see "Step 3:
what holds now").
Open:
the sign-in-ended path was not triggered live,
writes were not trialled,
and the choosing-technology audit stopped at the candidates in this page.

The task is the first step of the Amazon half of task 290,
whose Google half is "Reach and change Google's machines without `gcloud`" (task 247,
on `main`).
Another author changes `package/mvm/cli/src/backend/aws/runner.ts` and
`package/mvm/cli/src/backend/aws/calls-in-line.ts` now;
this page changes no file of `package/mvm/cli/src/backend/aws`.
The trial stands in the run's scratch folder;
its scripts and its report are copied into that folder's `keep/`.

## The calls mvm makes today

Every `runAws` and `tellAws` call in `package/mvm/cli/src/backend/aws`,
with its service,
its operation,
and whether it reads or changes.
The line is the call's own line in the worktree.

### Calls through `ec2`

- `reads.ts:85` `runAws`,
  `ec2 describe-regions`,
  reads.
- `reads.ts:282` `runAws`,
  `ec2 describe-instance-types`,
  reads.
- `reads-kept-prices.ts:164` `runAws`,
  `ec2 describe-spot-price-history`,
  reads.
- `machines-found.ts:47` `runAws`,
  `ec2 describe-instances`,
  reads.
- `standing-in-region.ts:51` `runAws`,
  `ec2 describe-security-groups`,
  reads.
- `standing-in-region.ts:78` `runAws`,
  `ec2 describe-vpcs`,
  reads.
- `standing-in-region.ts:198` `runAws`,
  `ec2 describe-images`,
  reads.
- `fleet-request.ts:236` `runAws`,
  `ec2 describe-launch-templates`,
  reads.
- `stored-image-store.ts:263` `runAws`,
  `ec2 describe-images` of mvm's stored images,
  reads.
- `stored-image-store.ts:318` `runAws`,
  `ec2 describe-images` by image id,
  reads.
- `standing-in-region.ts:100` `runAws`,
  `ec2 create-default-vpc`,
  changes.
- `standing-in-region.ts:139` `runAws`,
  `ec2 create-security-group`,
  changes.
- `fleet-request.ts:132` `runAws`,
  `ec2 create-launch-template`,
  changes.
- `fleet-request.ts:206` `tellAws`,
  `ec2 delete-launch-template`,
  changes.
- `fleet-request.ts:304` `runAws`,
  `ec2 create-fleet`,
  changes.
- `machines-found.ts:219` `runAws`,
  `ec2 terminate-instances`,
  changes.
- `machines-found.ts:228` `tellAws`,
  `ec2 wait instance-terminated`,
  reads (polls inside one `aws` process).
- `create-stored-image.ts:116` `runAws`,
  `ec2 create-image`,
  changes.
- `stored-image-store.ts:376` `tellAws`,
  `ec2 deregister-image`,
  changes.
- `stored-image-store.ts:396` `tellAws`,
  `ec2 delete-snapshot`,
  changes.

### Calls through `scheduler`

- `machine-end.ts:424` `runAws`,
  `scheduler list-schedules`,
  reads.
- `machine-end.ts:338` `runAws`,
  `scheduler create-schedule`,
  changes.
- `machine-end.ts:387` `tellAws`,
  `scheduler delete-schedule`,
  changes.

### Calls through `service-quotas`

- `reads.ts:124` `runAws`,
  `service-quotas list-service-quotas`,
  reads.
- `reads.ts:135` `runAws`,
  `service-quotas get-aws-default-service-quota`,
  reads (only when the list does not carry the quota code).

### Calls through `pricing`

- `reads-kept-prices.ts:316` `runAws`,
  `pricing get-products`,
  reads.

### Calls through `iam` and `sts`

- `aws-machine-roles.ts:194` `runAws`,
  `sts get-caller-identity`,
  reads.
- `aws-machine-roles.ts:220` `runAws`,
  `iam get-instance-profile`,
  reads.
- `aws-machine-roles.ts:330` `runAws`,
  `iam get-role-policy`,
  reads.
- `leftovers.ts:59` `runAws`,
  `iam get-instance-profile` and `iam get-role`,
  reads.
- `aws-machine-roles.ts:143` `tellAws`,
  `iam create-role`,
  changes.
- `aws-machine-roles.ts:168` `tellAws`,
  `iam put-role-policy`,
  changes.
- `aws-machine-roles.ts:293` `tellAws`,
  `iam create-instance-profile`,
  changes.
- `aws-machine-roles.ts:305` `tellAws`,
  `iam add-role-to-instance-profile`,
  changes.

### `aws` processes outside `runAws` and `tellAws`

`package/mvm/cli/src/backend/aws/session-manager-connection.ts` starts
`aws ssm start-session` as the proxy command of every `ssh` and `scp`;
it is one `aws` process per connection and is not counted in the call list of this page.
The stored-image bake worker starts its own `runAws` calls in a background task.

### How often one command makes them

`R` is the number of enabled regions.
The account used in the trial had 23 enabled regions on 2026-12-26;
the README's figure of 70 for a cold listing used 17.
"Kept" means the kept offers file holds a fresh answer
(`reads.ts`,
`reads-kept-prices.ts`,
`kept-offers-file.ts`).

One `sizes`:

- With every kept answer fresh:
  1 call,
  `ec2 describe-regions`.
- Cold,
  with the account's quota list carrying both quota codes:
  `2 + 4R` calls,
  which is 94 for 23 regions and 70 for 17.
  That is 1 region read,
  1 instance-type read,
  and per region 2 quota reads,
  1 spot read,
  1 on-demand price list read.
- Cold,
  where every quota list misses its code:
  `2 + 6R` calls,
  since each quota adds a default read.

One `list` (`awsList` in `list.ts`):

- `1 + R` calls,
  all reads:
  `describe-regions` and one `describe-instances` per region.
- 24 calls for 23 regions and 18 for 17.

One `create`,
steady account (roles,
network rules and default network already stand),
kept answers fresh,
first offer accepted:

- 10 calls:
  1 region read,
  1 `iam get-instance-profile`,
  1 `iam get-role-policy`,
  1 `ec2 describe-instances`,
  1 `ec2 describe-security-groups`,
  1 `ec2 describe-images`,
  1 `ec2 create-launch-template`,
  1 `ec2 create-fleet`,
  1 `scheduler create-schedule`,
  1 `ec2 delete-launch-template`.
- 4 of those change:
  create launch template,
  create fleet,
  create schedule,
  delete launch template.
- A cold offers read adds `1 + 4R` calls,
  93 more for 23 regions and 69 for 17.
- A first create on an account without the roles adds `sts get-caller-identity`,
  `iam create-role` and `iam put-role-policy` for both roles,
  plus the instance profile create and add-role calls when the profile is missing.
- `scheduleTheEnd` repeats `scheduler create-schedule` while Amazon says the role is not known yet,
  a pause apart,
  up to 120 s.

One `run-commit`,
steady account,
kept answers fresh,
one attempt,
machine boots plain Ubuntu and starts the bake beside itself:

- 15 calls:
  the 10 of one `create`,
  1 `ec2 describe-images` for stored images (`storedDevToolsImage: true`),
  and on destroy 1 `ec2 describe-instances` in the recorded region,
  1 `ec2 terminate-instances`,
  1 `ec2 wait instance-terminated`,
  1 `scheduler delete-schedule`.
- With no record,
  or with no machine in the recorded region,
  destroy adds `1 + R` calls to read the regions and list machines in each.
- Expired stored images add one deregister and one snapshot delete per image and snapshot.
- Each `ssh` and `scp` connection of the command stream and the file pull adds one `aws ssm start-session` process.
- The background bake adds its own calls outside this count.

## How a request is signed and where the keys come from

### The sign-in and its files

`package/mvm/cli/src/backend/aws/config.ts:31` names the profile `mvm`
(`AWS_PROFILE_ENV` replaces it),
and `config.ts:50` names `us-east-1` for account-wide reads.
The profile in `~/.aws/config` is an IAM Identity Center profile:
`[sso-session mvm]` holds the start address,
region and registration scopes,
and `[profile mvm]` holds the session name,
account,
role and region.
None of those values is repeated in this page.

What the sign-in leaves on disk,
read on 2026-12-26 with only field names and expiry values printed:

- `~/.aws/sso/cache/<digest>.json` holds the SSO access token,
  its client registration and refresh token,
  `startUrl`,
  `region`,
  `clientId`,
  `clientSecret`,
  `expiresAt`,
  `refreshToken` and `registrationExpiresAt`.
  Measured:
  the token written at 17:41:31 UTC expires at 18:41:31 UTC,
  one hour later;
  its registration expires on 2027-03-25.
  A second file in that folder holds only the client registration.
- `~/.aws/cli/cache/<digest>.json` holds `ProviderType: "sso"` and `Credentials` with `AccessKeyId`,
  `SecretAccessKey`,
  `SessionToken`,
  `Expiration` and `AccountId`.
  Measured:
  written 2026-12-26 at 09:12:05 UTC and `Expiration` 21:12:05 UTC,
  twelve hours later.
  `aws configure export-credentials --profile mvm` printed the same `Expiration`,
  so it reused that file while the credentials were valid.
- `~/.aws/cli/cache/session.db` is the CLI's SQLite session cache;
  nothing in this task reads it.

The installed AWS CLI source gives the lifetimes and the cache key:

- `awscli/botocore/tokens.py:182` refreshes the SSO access token with the refresh token
  when less than 15 minutes remain,
  and `tokens.py:285` refuses to refresh when the registration has expired.
  It saves the refreshed token back into `~/.aws/sso/cache`.
- `awscli/botocore/credentials.py:2287` builds the `cli/cache` key as the SHA-1 of the minified JSON of `roleName`,
  `accountId` and `sessionName`,
  and writes the `ProviderType` and `Credentials` record seen in the file.
- The SSO role credentials' own lifetime comes from the permission set,
  which is twelve hours in the measurement in "The sign-in and its files";
  the SSO token that renews them lived one hour at that write and carries a refresh token whose registration expires in March 2027.
- `aws configure export-credentials` uses the CLI's normal credential resolution
  (`awscli/customizations/configure/exportcreds.py:260`) and prints `AccessKeyId`,
  `SecretAccessKey`,
  `SessionToken`,
  `Expiration` and `Version`;
  one call cost 0.382 to 0.442 s of processor time,
  1.976 to 2.285 s of wall time and about 53 to 54 MiB peak memory on this computer.

When the sign-in has ended,
the CLI's own error words are matched against the lists at `package/mvm/cli/src/backend/aws/failure.ts:71` and `failure.ts:84`,
and become `AwsSignInError` with one of the lines at `failure.ts:185`, `failure.ts:190` and `failure.ts:197`:
`nobody is signed in to AWS: type \`aws sso login --profile mvm\`...`,
`no AWS profile of the asked name is set up: ...`,
or `the AWS sign-in has ended: type \`aws sso login --profile mvm\``. A direct path must keep exactly these lines.
`export-credentials` wraps the original CLI message as
`Unable to retrieve credentials: <message>` (`exportcreds.py:274`),
so its stderr carries the same words and the same matching works after that prefix is stripped.

### Signing a request

EC2 Query and the JSON services both use AWS Signature Version 4:

- the canonical request is the method,
  the path,
  the sorted query,
  the lowercase sorted headers,
  the signed header names and the SHA-256 of the body;
- the credential scope is `<date>/<region>/<service>/aws4_request`,
  with the region before the service (the first trial run had these two swapped and Amazon answered `AuthFailure`;
  the comparison against the CLI's debug output found the order);
- the string to sign is `AWS4-HMAC-SHA256`,
  the timestamp,
  the scope and the hash of the canonical request;
- the signature is an HMAC-SHA-256 chain from `AWS4` plus the secret key through date,
  region,
  service and `aws4_request`;
- the session token travels as the signed header `x-amz-security-token`;
- POST bodies use `application/x-www-form-urlencoded; charset=utf-8` for EC2 Query,
  `application/x-amz-json-1.1` with `x-amz-target` for Service Quotas and Price List Query.

The trial's `signedFetch` with `node:crypto` in the scratch folder is 62 lines
from the hash helper through the request,
and it answered real requests for `ec2`,
`service-quotas` and `pricing`.

### Candidates for signing

Catalog entries found in `pnpm-workspace.yaml`:
`aws4fetch` at line 127,
`fast-xml-parser` at line 367,
and `@lezer/xml` at line 88.
No `@aws-sdk` or `@smithy` package is in the catalog.

- **`node:crypto` by hand** (not chosen;
  see the ranking):
  zero dependencies,
  62 trial lines for signing and sending,
  uses the runtime's own HMAC and SHA-256,
  and the repository already sends Google Cloud's HTTPS requests with `fetch` in
  `package/mvm/cli/src/backend/gcloud/gcloud-https-request-url.ts:71`.
  Cost:
  the canonical request and its signing traps are ours to test;
  the trial caught the scope order only by comparing against the CLI.
- **`aws4fetch`** (1.0.20,
  MIT,
  zero runtime dependencies):
  single source file of 441 lines,
  exports `AwsV4Signer`,
  signs with WebCrypto `crypto.subtle` (`src/main.js:343`),
  and carries AWS's SigV4 test suite of 31 requests.
  Last release 2024-08-28,
  last push 2024-12-06,
  33 open issues on 2026-12-26,
  and its WebCrypto HMAC chain is asynchronous per step.
  Pros:
  a tested signer and header normalization for zero dependencies.
  Cons:
  an unmaintained dependency for code the trial wrote and proved in 62 lines.
- **`@smithy/signature-v4`** (5.7.6,
  Apache-2.0,
  the maintained home of `@aws-sdk/signature-v4`):
  3 direct dependencies (`tslib`,
  `@smithy/core`,
  `@smithy/types`) and their transitive packages,
  107 KB unpacked for that package alone.
  `@aws-sdk/signature-v4` 3.374.0 carries the npm deprecation notice pointing to `@smithy`.
  `@aws-sdk/client-ec2` 3.1197.0 has 9 direct dependencies and is 19.4 MB unpacked,
  and brings the whole EC2 model and protocol handling.
  Pros:
  Amazon's own maintained signer and protocol support.
  Cons:
  a dependency tree larger than the code mvm needs to replace,
  and it still leaves the choice of keeping credentials and parsing outside it.
- **Reading `~/.aws/cli/cache` directly and signing by hand**:
  no `aws` process at all,
  as `gcloud-configuration.ts` reads gcloud's own token database.
  Cons:
  the cache key is the CLI's private construction
  (`botocore/credentials.py:2287`),
  the file holds `AccountId` beside the credentials,
  and when the cached role credentials expire mvm must run the SSO OIDC refresh and
  `sso get-role-credentials` itself or start `aws` anyway;
  that is more code and more secret-bearing paths than one `export-credentials` call an hour.

### Candidates for keeping the keys

- **One `aws configure export-credentials` call per hour** (chosen):
  mvm starts the CLI once when it has no credentials in memory,
  reads the JSON from the child's standard output,
  keeps them in memory only,
  and repeats the call when they are near `Expiration` or after a rejected-token answer.
  Nothing new is written to disk.
  The child uses the same profile and the same refresh logic the CLI already runs,
  so the Identity Center sign-in is unchanged.
  Cost measured:
  0.382 to 0.442 s processor time and 1.976 to 2.285 s wall time once per hour,
  which is below one `aws ec2` call's own 0.85 to 1.1 s processor time;
  every later request in the hour starts no process.
  `MVM_AWS_COMMAND` names the command,
  so the existing stand-in tests still apply.
- **Reading `~/.aws/cli/cache` and `~/.aws/sso/cache` on disk**:
  starts no process,
  and `~/.aws/cli/cache` answered the same credentials and expiration as `export-credentials`.
  Cons:
  the key hash and record shape are CLI internals,
  the SSO token lived one hour while the role credentials lived twelve,
  and an expired SSO token needs a refresh call to `sso-oidc` and a role-credentials call to `sso`
  before the keys are usable.
  The saved process per hour is a fraction of the cost of one call mvm now makes per operation.

## The answers

- **EC2 Query is XML.**
  The response root is `<ActionResponse>`,
  lists are wrapped in a `...Set` or `...Info` element with `<item>` children
  (`instanceTypeSet`,
  `spotPriceHistorySet`,
  `regionInfo`),
  and element names are lower camel (`instanceType`,
  `vCpuInfo`,
  `defaultVCpus`,
  `sizeInMiB`).
  The CLI's JSON names are its modelled member names (`InstanceTypes`,
  `VCpuInfo`,
  `DefaultVCpus`,
  `SizeInMiB`),
  so a direct path maps the lower-camel tags to the fields `records.ts` reads,
  not the whole model.
  List answers page:
  `DescribeInstanceTypes` answered 100 types and a `nextToken` per page,
  1480 types in all;
  the first trial run read one page and compared 100 types against 1480.
- **Service Quotas and Price List Query are JSON.**
  `service-quotas list-service-quotas`,
  `service-quotas get-aws-default-service-quota`
  and `pricing get-products` answer `application/x-amz-json-1.1` with `x-amz-target`,
  and their parsed fields already match what `records.ts` reads.
  The pricing endpoint is `api.pricing.<region>.amazonaws.com`,
  not `pricing.<region>.amazonaws.com`;
  the trial's first all-regions run got a CloudFront 403 until the host matched
  the CLI's endpoint from its installed model.
- **What parses XML:**
  - **A hand parser** (not chosen;
    see the ranking):
    the trial's `parseXml` and entity decoder are 66 lines,
    one linear pass with an element stack,
    skipping attributes and processing instructions,
    and keeping text and children.
    It reads only what `records.ts` needs and leaves out the model.
    Cost:
    tests for entities,
    attributes,
    self-closing tags and nested repeats (`STB`),
    and the field mapping is ours to test against real captures.
  - **`fast-xml-parser`** (5.12.2,
    MIT,
    catalog entry at `pnpm-workspace.yaml:367`):
    6 direct dependencies,
    1.34 MB unpacked,
    active releases in December 2026,
    and the workspace already carries security overrides for its older versions
    (`pnpm-workspace.yaml:365`).
    Pros:
    full XML handling and entity support out of the box.
    Cons:
    a dependency tree for a response shape with no attributes and a few nested lists,
    and options for number coercion and attribute handling that must be pinned.
  - **`@lezer/xml`** (1.0.7,
    MIT,
    catalog entry at `pnpm-workspace.yaml:88`):
    3 dependencies,
    46 KB unpacked.
    Pros:
    a maintained incremental parser with a syntax tree.
    Cons:
    the tree still needs a mapping to records,
    so the project lines saved over the hand parser are small.
  - **Amazon's own protocol parsers** come with `@aws-sdk/client-ec2` and its service model:
    the most complete option and the largest dependency,
    at 19.4 MB unpacked and 9 direct dependencies,
    for fields mvm reads as seven values per type.

## The trial

Reads only:
nothing was created,
changed or deleted at Amazon.

Environment on 2026-12-26 UTC:
this computer,
`aws-cli/2.37.9`,
Node v26.15.1,
region `us-east-1`,
profile `mvm`,
23 enabled regions,
a spot Standard quota of 32 vCPUs and 778 spot-askable types.
Credentials came from one `aws configure export-credentials --profile mvm` call.
Each arm ran as its own process measured by `wait4` rusage:
peak resident set in KiB,
user plus system processor time in seconds,
and wall time.
The arms took turns in five rounds per operation,
with the order reversed on every other round.
No key,
token,
account number,
ARN or start address was printed.

### Same answers

- `describe-instance-types` with `--include-unsupported-in-region`:
  1480 types from the CLI and 1480 from the direct path,
  none missing,
  none extra,
  and no mismatch in `name`,
  `vcpus`,
  `memoryGiB`,
  `architectures`,
  `burstable`,
  `usageClasses` or `virtualization`.
  The direct path followed `nextToken` until the last page.
- `describe-spot-price-history` with the same 778 types and start time:
  768 types with a price from each path,
  none missing,
  none extra,
  and no mismatch in zone or price.
  Every `since` value is the same instant,
  but the CLI prints `2026-12-26T12:00:00+00:00` where the XML text is `2026-12-26T12:00:00.000Z`;
  all 768 differ as strings and none as instants.
  `records.ts` already parses the value with `Date.parse` for ordering and only keeps the string;
  the build picks one form and pins it in its tests.

### Time and memory, five rounds each

`describe-instance-types`,
medians with the range over five runs:

- `aws` CLI:
  1.085 s processor time (0.921 to 1.198),
  7.423 s wall (4.842 to 10.928),
  113,004 KiB peak memory (112,656 to 115,232).
- Direct HTTPS from Node:
  0.400 s processor time (0.377 to 0.420),
  2.069 s wall (1.981 to 2.286),
  160,616 KiB peak memory (158,152 to 163,548).

`describe-spot-price-history`,
medians with the range over five runs:

- `aws` CLI:
  0.901 s processor time (0.846 to 0.917),
  7.980 s wall (6.500 to 8.668),
  106,232 KiB peak memory (103,516 to 106,572).
- Direct HTTPS from Node:
  0.227 s processor time (0.223 to 0.231),
  1.227 s wall (1.183 to 1.347),
  97,080 KiB peak memory (92,652 to 99,948).

Reading the numbers:

- Direct calls used about a third of the CLI's processor time on instance types
  and a quarter on spot prices,
  and answered in about a third of the wall time on both.
- Peak memory is per process.
  The CLI's own peak is about 101 to 113 MiB,
  matching the 99 to 110 MiB the brief measured before anything is asked.
  The direct instance-type process peaked higher because the trial kept the whole XML tree of each page
  and all 1480 records in memory,
  while a one-line Node process already peaks at about 79 to 81 MiB on this computer.
  A build converts each page and drops the tree;
  the direct spot process,
  where the tree is smaller,
  already peaked below the CLI.
- The CLI's wall time includes its own startup and connection handling;
  both arms ran against the same live Amazon endpoints,
  one after the other.

### All regions at once, the direct way

One Node process read `describe-regions`,
then `describe-instance-types`,
then for all 23 regions in parallel the two quotas,
the spot price history for the types within that region's spot limit,
and the on-demand price list:

- status 0,
- 23 regions,
- 1480 instance types,
- 5993 spot types summed across regions,
- 2300 on-demand price products summed across regions,
- 0.937 s processor time,
  6.401 s wall,
  259,412 KiB peak memory.

That is the read work one cold `sizes` does but for the price list,
of which the trial read only the first page of each region
(2300 of the 19,199 products a cold `sizes` reads),
so its wall time is no figure for a whole `sizes`.
Before the switch a cold `sizes` starts 94 `aws` programs for 23 regions (`2 + 4R`),
about 85 s of processor time in all,
94 times the CLI's measured 0.9 s each.
The README measured 41 s wall for 70 starts over 17 regions on 2026-12-25.
The trial's peak memory here is an upper bound:
all 23 responses' trees were held while the `Promise.all` ran;
converting per page and keeping only records lowers it.

## Ranking

The candidates are complete routes,
not only signers,
because the cost and risk of signing,
parsing and credentials add up.

- A.
  Hand SigV4 with `node:crypto`,
  hand XML parser,
  one `aws configure export-credentials` call per hour.
  Pros:
  no new dependency,
  62 trial lines of signing and 66 of XML,
  proven against real EC2,
  Service Quotas and Pricing answers,
  every secret stays in mvm's memory only,
  and the existing sign-in errors keep their words.
  Cons:
  our tests must cover the SigV4 vectors and XML edge cases.
- B.
  `aws4fetch`,
  `fast-xml-parser`,
  one `export-credentials` call per hour.
  Pros:
  a tested signer (AWS's 31-request SigV4 suite) and a maintained XML parser,
  both already in the pnpm catalog (`pnpm-workspace.yaml:127` and `:367`),
  so LCR uses them and neither adds a dependency the repository does not carry.
  Cons:
  the options the parser is trusted with,
  and a signer unchanged since 2024
  for a signing scheme that has not changed either;
  what a review still has to look at is named beside the ranking.
- C.
  `@smithy/signature-v4` plus a hand or library XML parser,
  one `export-credentials` call per hour.
  Pros:
  Amazon's maintained signer,
  Apache-2.0.
  Cons:
  at least 3 direct dependencies and their transitive packages for 62 lines of trial code,
  while XML mapping is still mvm's.
- D.
  Reading `~/.aws/cli/cache` and `~/.aws/sso/cache` directly,
  hand SigV4 and hand XML parser.
  Pros:
  no `aws` process at all,
  even once an hour.
  Cons:
  the cache key and record are CLI internals,
  the file holds the account number beside the keys,
  and an expired SSO token needs mvm to run the OIDC refresh and role-credentials calls itself,
  which is more secret-bearing code than route A for a process saved once an hour.

Ranking after the session's decision of 2026-12-26:
B > A > C > D.

- B beats A because `aws4fetch` and `fast-xml-parser` stand in the pnpm catalog
  (`pnpm-workspace.yaml:127` and `:367`),
  and LCR in `AGENTS.md` says a library of the catalog is used whenever that leaves fewer lines of our own;
  neither adds a dependency the repository does not carry,
  and a signer unchanged since 2024 signs a signing scheme that has not changed either.
  A review still has to look at two things:
  `fast-xml-parser` runs with entities off (`processEntities: false`,
  only the five XML entities and numeric references decoded in our code) and with numbers and
  dates kept as text (`parseTagValue: false`,
  `parseAttributeValue: false`,
  typed only by the EC2 model table);
  and the signer's source and tests are read at the pinned commit.
- A beats C because both answer the trial with no smithy stack,
  and A's own lines stay small beside C's dependency tree.
- C beats D because C reuses Amazon's maintained signer and keeps the CLI as the one owner of the credential format,
  where D reimplements the CLI's private cache key and an SSO refresh flow to save one measured 2 s call an hour.

Within the chosen route (B):

- Keys:
  `export-credentials` once per hour beats direct cache reading for the same reason as C over D.
- XML and signing:
  `aws4fetch` and `fast-xml-parser` from the catalog,
  the parser with the two options a review must confirm.

The choosing-technology gates were walked narrowly:
the catalog entries and npm metadata of the five candidates were read,
`aws4fetch` was cloned at f279a7ea80611b6f601617d7b3234054990165ae and its source and test suite were read,
and `@smithy/signature-v4`,
`@aws-sdk/client-ec2`,
`fast-xml-parser`,
`@lezer/xml` and `aws4fetch` were screened by registry metadata,
not cloned or run.
A full discovery sweep and the report under `doc/audit/` were not done in this one-hour run.

## Steps to build it

Each step lands by itself and keeps the CLI path working.

1. **Credentials and a signed request,
   with tests only.**
   Add a credential provider that starts one `export-credentials` call per profile and keeps
   the JSON in memory until near `Expiration`,
   masking every value in logs and errors,
   and a signed request through `aws4fetch`.
   Tests cover the signed request headers and retry pauses,
   the credential cache lifetime,
   the `MVM_AWS_COMMAND` stand-in,
   and the mapping of `export-credentials` stderr and HTTP auth failures to the exact
   `AwsSignInError` lines at `failure.ts:185`,
   `failure.ts:190` and `failure.ts:197`.
   No caller changes;
   nothing reads network in tests.
2. **Answers,
   with tests only.**
   Add the `fast-xml-parser` reader with entities off and text values typed by the EC2 model table,
   the `nextToken` loops,
   and the JSON readers for Service Quotas and Pricing.
   Tests use real captures of each answer with all identifiers left out,
   compare the records with what `records.ts` builds from the CLI JSON,
   and cover entities,
   self-closing tags,
   repeated lists,
   empty pages and pagination.
3. **Reads over HTTPS.**
   (landed 2026-12-26;
   see "Step 3:
   what holds now".)
   Route every read in the inventory through the signed request,
   with a fall back to `aws` with one line for a call the direct path does not understand or a token it cannot obtain,
   as the gcloud HTTPS path does.
   This step touches the read callers and `runner.ts` only after the other author's
   runner and call-line changes have landed.
   A test counts the `aws` processes one cold `sizes` and one `list` start:
   one for the keys and none else.
4. **Writes that the read path clears the way for.**
   Move `ec2` query writes over the same signed request:
   create and delete launch template,
   create security group and default network,
   create fleet,
   terminate instances with its `wait` replaced by the same `describe-instances` polling,
   create and deregister images and delete snapshots,
   and `scheduler` create,
   delete and list schedules.
   Each write keeps its current reconciliation and refusal handling;
   `create-fleet` and the other creates keep their existing retry and lost-answer paths.
   `scheduler` is a REST-JSON API and needs its own request shapes,
   not trialled here.
5. **IAM and STS,
   then the bake worker.**
   Move `iam get-instance-profile`,
   `iam get-role-policy`,
   `iam get-role`,
   `iam create-role`,
   `iam put-role-policy`,
   `iam create-instance-profile`,
   `iam add-role-to-instance-profile`
   and `sts get-caller-identity` over the same path (IAM and STS are Query XML too).
   Move the stored-image bake worker's calls.
   Update the package README's "How long a listing takes" and call counts,
   and add a whole `run-commit` test that counts `aws` processes,
   leaving only `aws ssm start-session` for SSH and SCP and the deliberate fallbacks.

## Step 3: what holds now

Written by Claude,
2026-12-26;
unapproved and non-final.

- **Every read the direct path knows** goes over HTTPS through `src/backend/aws/read-aws.ts`:
  `ec2 describe-regions`,
  `ec2 describe-instance-types`,
  `ec2 describe-spot-price-history`,
  `ec2 describe-instances`,
  `service-quotas list-service-quotas`,
  `service-quotas get-aws-default-service-quota`
  and `pricing get-products`.
  The seven readers are the only place Amazon's answers are read.
- **Writes,
  IAM,
  STS and `ec2 wait`** stay on the `aws` program,
  for steps 4 and 5.
- **A call the direct path does not know** (such as `describe-security-groups`,
  `describe-vpcs`,
  `describe-images`,
  `describe-launch-templates`,
  `scheduler list-schedules`) goes to the program without a word,
  because a rental makes several of them each time and nobody can act on it.
- **The way back** to the program,
  with one warn line naming the read and why,
  is for arguments it does not understand,
  keys it cannot obtain,
  and an answer it cannot read.
  A refusal of Amazon's,
  including an ended sign-in and a throttling that outlasted its attempts,
  is thrown as `failure.ts` words it and is not asked again through `aws`.
- **`MVM_AWS_COMMAND`** keeps its meaning:
  with it set,
  every read goes through that command as before,
  decided in that one place and said in the package README.
- **Bounds**:
  the program line keeps six at once;
  the direct reads have their own line of 24 signed requests at once,
  derived from the trial's 259,412 KiB peak for 23 regions at once against the about 650 MiB six programs take.
- **Kept files** keep their form and shape (`KEPT_OFFERS_SHAPE` stays 1):
  a kept file written before this change is read,
  and the file written now carries the CLI's `+00:00` time spelling.
- **One program per cold `sizes` and `list`**:
  the single `aws configure export-credentials` call for the keys;
  a test counts the programs started.
- **Measured against Amazon on 2026-12-26**,
  reads only,
  five turns each with cold kept files in a scratch data folder,
  run from source with `node`,
  medians:
  `list` went from 8.7 s,
  24 programs and 544 MiB to 2.9 s,
  one program and 105 MiB;
  `sizes` went from 49.9 s,
  94 programs and 660 MiB to 35.8 s,
  one program and 332 MiB.
  The direct `sizes` took longer than the 2026-12-26 trial's 6.4 s because of the price list:
  a cold listing asks 207 price list pages (nine per region,
  100 products each,
  152.8 MB of answers,
  19,199 products in the kept file),
  whose 668 s of summed waiting across the 24 places make about 30 s of wall time.
  The trial's script asked one page per region and did not follow `NextToken`,
  so its 2,300 products were 100 per region,
  not the complete list;
  the old `aws` path also fetched all 207 pages (the before kept file held the same 19,199 products).
  Our side added two 1 s throttling pauses in that run;
  the 24-place line waited 24.5 s summed,
  not on the critical path.
  A test with the local server counts the pages and the pause of one cold `sizes`.
- **Not done here**:
  no machine was made at Amazon,
  and the writes of steps 4 and 5 were not moved.

## Step 4: what holds now

Written by Claude,
2026-12-26;
unapproved and non-final.

- **The machine's ec2 and scheduler changes** go over HTTPS through
  `src/backend/aws/write-aws.ts` and its direct writers:
  `ec2 create-default-vpc`,
  `ec2 create-security-group`,
  `ec2 create-launch-template`,
  `ec2 delete-launch-template`,
  `ec2 create-fleet`,
  `ec2 terminate-instances`,
  `ec2 create-image`,
  `ec2 deregister-image`,
  `ec2 delete-snapshot`,
  `scheduler create-schedule`
  and `scheduler delete-schedule`.
- **The remaining rental reads** moved too:
  `ec2 describe-security-groups`,
  `ec2 describe-vpcs`,
  `ec2 describe-images`,
  `ec2 describe-launch-templates`
  and `scheduler list-schedules`.
- **Amazon's `ClientToken`**,
  read from the installed CLI's EC2 and Scheduler
  service models on 2026-12-26,
  is taken by `CreateLaunchTemplate`,
  `CreateFleet`,
  `CreateSchedule`
  and `DeleteSchedule`.
  Each change makes one token before its first attempt and sends the same body
  over every attempt,
  including another try after an unreadable accepted answer.
  Other changes name what makes a repeat harmless
  (the same instance ids,
  image id,
  snapshot id or launch template id;
  or the unique security group name,
  whose duplicate the caller already reconciles),
  and the default network and image creates look by `describe-vpcs` and by
  name plus `mvm` tag after an uncertain answer
  instead of repeating.
- **No uncertain answer falls back** to the `aws` program.
  The fallback is only for `MVM_AWS_COMMAND`,
  arguments the direct path does not understand,
  and keys it cannot obtain before any request leaves.
- **The wait** after `ec2 terminate-instances` polls `ec2 describe-instances`
  by instance id over HTTPS until every state is `terminated`,
  bounded by the call deadline.
- **IAM and STS** stay on the `aws` program (step 5).
  The stored image's create and delete moved,
  so the background bake worker uses the same direct image calls,
  while its IAM and STS calls remain on `aws`.
- **Tests** with `fixture.aws-direct-server.ts` count the `aws` programs one
  whole run-commit starts,
  cover a create answer cut after Amazon accepted it,
  a throttled create,
  capacity,
  quota and outage refusals,
  and the end of a machine without `aws ec2 wait`.
- **Measured against Amazon on 2026-12-26**,
  one `mvm --backend aws run-commit --vcpus 2 --memory 4 -- 'true'` each,
  from source with `node`,
  old code on `main` and new code on this branch,
  three turns:
  old,
  new,
  new:
  old 163 s wall,
  19 `aws` programs
  (one credentials call,
  two IAM reads,
  seven `ssm start-session`,
  nine ec2 or scheduler calls),
  setup 104.84 s,
  longest setup part asking,
  booting and first connection 56.09 s,
  0.000303 USD;
  new turns 125 s and 128 s wall,
  10 `aws` programs each
  (one credentials call,
  two IAM reads,
  seven `ssm start-session`,
  no ec2 or scheduler call),
  setup 87.59 s and 88.15 s,
  longest setup part 43.93 s and 46.09 s,
  0.000253 USD and 0.000255 USD.
  All used a `c5a.large` spot machine in `eu-west-3a` booting the stored
  dev-tools image,
  ended with exit code 0 and destroyed their machine.
  The control group's peak memory was not measured in this run
  (the shell had no `/usr/bin/time`);
  the printed run report's per-machine peak was 1.65 GiB.
- **Direct fixture scheduler action**:
  the four direct run-commit controls failed because the fixture's
  `schedulerActionOf` read any path with a schedule name as `GetSchedule`,
  including `POST /schedules/<name>`;
  the program was right and the fixture wrong.
  The action now follows the method,
  and the controls print the child's stderr when their exit status differs.
  Those four controls were not yet rerun to green after that fixture fix.
- **One change,
  one send**:
  `write-aws.unit.test.ts` now counts the distinct changes received by the
  local server plus the stand-in `aws` program in four cases:
  a 5xx with no code on a fleet create,
  a lost answer before a failed credential refresh,
  a failed look after an uncertain image create,
  and an unexpected error after Amazon answered.
  All four read `2` on the old code and `1` after the fix,
  with the direct path falling back only for `AwsNotSentError`.
  Full suite,
  `lint.types` and a further real Amazon run were not finished
  before this turn ended.

## Step 5: what holds now

Written by Claude,
2026-12-27;
unapproved and non-final.

- **IAM and STS go over HTTPS**:
  `sts get-caller-identity`,
  `iam get-instance-profile`,
  `iam get-role-policy`,
  `iam get-role`,
  `iam create-role`,
  `iam put-role-policy`,
  `iam create-instance-profile`
  and `iam add-role-to-instance-profile`
  are read through `readAws` or changed through `writeAws`
  (`src/backend/aws/aws-direct-iam-sts.ts`),
  signed for the global endpoints `iam.amazonaws.com` and `sts.amazonaws.com`
  in `us-east-1`.
  The quotes from Amazon's endpoint references and botocore's endpoint rules
  stand beside the code and the model tables
  (`iam-answer-shapes.json`,
  `sts-answer-shapes.json`).
- **Repeats and uncertain answers**:
  `PutRolePolicy` adds or updates an inline policy,
  so repeating it is harmless
  and it is asked again after a throttling or lost answer.
  `CreateRole`,
  `CreateInstanceProfile` and `AddRoleToInstanceProfile` answer
  `EntityAlreadyExists` when repeated;
  after an uncertain answer they look with `GetRole` or `GetInstanceProfile`
  and throw the uncertain failure when what they made does not stand.
- **The bake worker** uses the same direct IAM and STS calls,
  so it starts no `aws` program for them.
- **What stays on `aws`**:
  `configure export-credentials` for the keys
  and `ssm start-session` for every SSH and SCP connection.
- **Controls**:
  the local Amazon server answers IAM and STS Query XML through the machine
  stand-in;
  `run-commit.unit.test.ts` checks a whole run-commit starts `aws` only for
  the keys and the connections;
  `write-aws.unit.test.ts` checks a lost answer to `create-role` makes one role
  and looks it up with `GetRole`;
  all tests under `src/backend/aws`,
  `lint.types`,
  `build` and `oxlint` on the
  changed files passed on a rented machine on 2026-12-27.
- **Measured against Amazon on 2026-12-27**,
  from source with `node`,
  one `run-commit --vcpus 2 --memory 4 -- true` each,
  taking turns old,
  new,
  old,
  new:
  old started 7 `aws` programs in each turn
  (1 `configure export-credentials`,
  1 `iam get-instance-profile`,
  1 `iam get-role-policy`,
  4 `ssm start-session`),
  new started 5
  (1 `configure export-credentials`,
  4 `ssm start-session`);
  wall seconds were 126.6,
  140.1,
  130.2 and 117.0,
  so the two arms differ by less than the spread here and no time claim is made.
  Each turn exited 0 and destroyed its machine.
- **Not triggered live on the steady account**:
  `sts get-caller-identity`,
  IAM writes and the role-creation lookups.
  The real run read IAM through HTTPS;
  the write shapes are covered only by
  the local server and unit controls.

## What is open

- **Sign-in ended live**:
  the trial did not expire the session.
  The error strings for `export-credentials` come from the installed CLI's source
  (`exportcreds.py:274`) and the existing `failure.ts` lists,
  not from a run with an ended sign-in.
  The HTTP 401 and 403 codes for an expired token
  (`ExpiredToken`,
  `InvalidClientTokenId`,
  `UnrecognizedClientException`) are listed in `failure.ts` without a live capture on this path.
- **Writes**:
  only reads were trialled in the first trial.
  Step 4 moved the EC2 and scheduler changes;
  step 5 moved IAM and STS and a real run-commit read IAM over HTTPS,
  but IAM writes and `sts get-caller-identity` were not triggered against
  Amazon on the steady account.
- **Throttling**:
  the trial's direct script retried `429`,
  `5xx` and `Throttling` responses with a quadratic pause up to eight attempts;
  the all-regions run succeeded and printed no retry count,
  so how often retries occur and whether the policy matches the CLI's `AWS_MAX_ATTEMPTS` of 10 is unmeasured.
- **Memory of the direct instance-type read**:
  the trial's 157 MiB peak is an upper bound from keeping the whole XML tree;
  the per-page conversion is a design choice not yet measured.
- **Choosing-technology depth**:
  only `aws4fetch` was cloned and read;
  the other candidates were screened from registry metadata and installed CLI source,
  and the full discovery checklist and vet report were not run.
- **`since` form**:
  the direct XML carries `.000Z` where CLI JSON carried `+00:00`.
  Step 3 fixed the CLI's `+00:00` form (with microseconds only when the instant
  has them) as the one the direct reader writes,
  pinned in its tests;
  the kept file accepts either spelling of a time and a file written before the change is read,
  and the file written now carries the old form.
- **Session Manager**:
  `aws ssm start-session` stays the way SSH and SCP reach a machine;
  replacing it is not part of this task and is not planned here.
- **Machines**:
  none was rented and none stands to destroy.
