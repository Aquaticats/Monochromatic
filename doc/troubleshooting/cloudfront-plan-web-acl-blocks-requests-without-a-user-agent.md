# CloudFront's plan web ACL answers 403 to a request with no User-Agent, which Node's https sends by default

Recorded 2026-12-04T08:18:05-05:00,
during the aquati.cat site update's CloudFront switch
(`package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md`,
step 17).
Visitors never meet this:
every browser sends a `User-Agent`.
Scripts and checks written with `node:https` or `node:http` do.

## Symptom

`publish:verify` reported:

```text
FAILED https://amazon.aquati.cat/site-build.json answered 403
FAILED https://mirror.amazon.aquati.cat/site-build.json answered 403
```

while `curl https://amazon.aquati.cat/site-build.json` answered 200 with the manifest.
The 403 body is CloudFront's own error page,
with `x-cache: Error from cloudfront`,
not the S3 origin's.
The workflow's `verify` job printed the same lines before the switch,
when the distribution still pointed at the Caddy origin,
so the origin plays no part.

## Root cause

The distribution carries a web ACL created with the CloudFront plan
(`WebACLId` names `CreatedByCloudFront-…` in `aws cloudfront get-distribution-config`).
Its rules,
from `aws wafv2 get-web-acl --scope CLOUDFRONT --region us-east-1`:

```text
AWS-RateBasedRule-IP-300-CreatedByCloudFront
AWS-AWSManagedRulesAmazonIpReputationList
AWS-AWSManagedRulesCommonRuleSet
AWS-AWSManagedRulesKnownBadInputsRuleSet
```

The core rule set holds [`NoUserAgent_HEADER`][crs]:
"Inspects for requests that are missing the HTTP User-Agent header.
Rule action:
Block".
`node:https` sends no `User-Agent` unless the caller sets one,
and `package/ssg/aquati.cat/publish/http-get.ts` set none.

[crs]: https://docs.aws.amazon.com/waf/latest/developerguide/aws-managed-rule-groups-baseline.html#:~:text=NoUserAgent_HEADER

## Verification

Measured 2026-12-04 against `https://amazon.aquati.cat/site-build.json`,
three rounds each:

- plain `curl`:
  `200`;
- `curl --user-agent '' --header 'Accept:'`:
  `403`;
- `node:https` `get` with no headers:
  `403`,
  `x-amz-cf-pop: AMS58-P6`,
  CloudFront's HTML error page.

## Verified workaround

Send a `User-Agent` from every scripted request.
`httpGet` in `package/ssg/aquati.cat/publish/http-get.ts` sends `user-agent: aquati.cat-publish-verify`
(commit `46fc3002f5`).
The verify suite's fake edge (`package/ssg/aquati.cat/publish/verify-remote.unit.test.ts`) answers 403 without one,
so the suite went red on the old `httpGet` and passes with the fix.
Tradeoff:
none for the check;
a name like this one is still a name the rate rule counts.

## What does not work

Removing the core rule set from the plan's web ACL would let header-less scripts through
and drop the plan's other core protections with it,
for a problem that only scripts have.

## Upstream filing decision

Nothing to file:
the rule is documented and does what it says,
and the defect was this repository's script.
`.out-of-scope/` holds no entry for AWS WAF.
