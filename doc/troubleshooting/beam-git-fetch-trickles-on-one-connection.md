# A Git fetch from GitHub trickles on one connection while new connections are quick

A `git fetch --depth=1` on a Beam machine can crawl at some 70 kilobytes a second for minutes on one TCP connection,
while new fetch connections on the same machine finish in 5 to 40 seconds.
A single-connection crawl was seen from a GitHub runner to GitHub on 2026-12-26,
so it is not Beam alone;
nobody has shown where the brake is.

## Symptom

On 2026-12-28 two `mvm --backend beam run-commit` runs stayed in setup with the machine idle while Git still held an established connection to GitHub.
The first,
`j7e-words`,
began around 16:32 and was still running after 25 minutes;
only its idle machine and running fetch were recorded.
The second,
`j7k-compile`,
began at 16:59:06;
at 22:07:12 UTC (`up 486s`) it still ran:

```text
pid 898 /opt/mvm-dev-tools/git/libexec/git-core/git-remote-https origin https://github.com/Aquatic wchan do_select
pid 921 /opt/mvm-dev-tools/git/libexec/git-core/git --shallow-file /root/mvm-run-commit/repository wchan anon_pipe_read
-r--r--r-- 1 root root 36757503 22:07:12 tmp_pack_byP4F0
```

The socket to GitHub was in state `01` (`ESTABLISHED`) in `/proc/net/tcp`,
the pack temporary file had 36,757,503 bytes with its modification time equal to the look,
about 480 seconds after the fetch began at 21:59:08.
That is about 75 kilobytes a second.
The connection still stood when the bytes slowed to that rate.
The person saw nothing from the guest because the fetch had no low-speed bound and no retry.

## Root cause

Git passes `http.lowSpeedLimit` and `http.lowSpeedTime` to libcurl.
In [`http.c` at commit `b8df996`](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/http.c#L503-L510),
Git reads both settings:

```c
if (!strcmp("http.lowspeedlimit", var)) {
	curl_low_speed_limit = git_config_int(var, value, ctx->kvi);
	return 0;
}
if (!strcmp("http.lowspeedtime", var)) {
	curl_low_speed_time = git_config_int(var, value, ctx->kvi);
	return 0;
}
```

[`http.c` lines 1273 to 1278](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/http.c#L1273-L1278) sets the curl options only when both are positive,
and [lines 1532 to 1533](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/http.c#L1532-L1533) lets `GIT_HTTP_LOW_SPEED_LIMIT` and `GIT_HTTP_LOW_SPEED_TIME` override the config values:

```c
if (curl_low_speed_limit > 0 && curl_low_speed_time > 0) {
	curl_easy_setopt(result, CURLOPT_LOW_SPEED_LIMIT,
			 curl_low_speed_limit);
	curl_easy_setopt(result, CURLOPT_LOW_SPEED_TIME,
			 curl_low_speed_time);
}
```

```c
set_long_from_env(&curl_low_speed_limit, "GIT_HTTP_LOW_SPEED_LIMIT");
set_long_from_env(&curl_low_speed_time, "GIT_HTTP_LOW_SPEED_TIME");
```

curl checks the moving transfer speed in [`progress.c` lines 130 to 169](https://github.com/curl/curl/blob/3c8da1a462ffed831a2760da2da3df2f87b7e43d/lib/progress.c#L130-L169),
with `pgrs_speedcheck` comparing `current_speed` against the limit and returning `CURLE_OPERATION_TIMEDOUT` after the configured time:

```c
  if(data->progress.current_speed >= 0) {
    if(data->progress.current_speed < data->set.low_speed_limit) {
      if(!data->state.keeps_speed.tv_sec)
        /* under the limit at this moment */
        data->state.keeps_speed = *pnow;
      else {
        /* how long has it been under the limit */
        timediff_t howlong =
          curlx_ptimediff_ms(pnow, &data->state.keeps_speed);

        if(howlong >= data->set.low_speed_time * 1000) {
          /* too long */
          failf(data, "Operation too slow. Less than %" FMT_OFF_T
                " bytes/sec transferred the last %u seconds",
                data->set.low_speed_limit, data->set.low_speed_time);
          return CURLE_OPERATION_TIMEDOUT;
```

`Curl_pgrsCheckX` in [`progress.c` lines 735 to 743](https://github.com/curl/curl/blob/3c8da1a462ffed831a2760da2da3df2f87b7e43d/lib/progress.c#L735-L743) runs that check only while the request is not done,
and [`transfer.c` lines 392 to 396](https://github.com/curl/curl/blob/3c8da1a462ffed831a2760da2da3df2f87b7e43d/lib/transfer.c#L392-L396) marks the request done once no more send or receive is wanted:

```c
  if(!CURL_REQ_WANT_IO(data))
    data->req.done = TRUE;

  result = Curl_pgrsCheckX(data, pnow);
```

```c
CURLcode Curl_pgrsCheckX(struct Curl_easy *data,
                         const struct curltime *pnow)
{
  CURLcode result;

  result = pgrs_update(data, pnow);
  if(!result && !data->req.done)
    result = pgrs_speedcheck(data, pnow);
  return result;
}
```

While `index-pack` works after the last byte,
the request is done and the speed check no longer runs.
While GitHub prepares a pack before sending bytes,
the request is active and `progress_calc` measures zero or low bytes;
two healthy fetches below carried nothing for their first 20 seconds,
so the time must be longer than that.
The earlier idea that a limit of 1,000 bytes a second would suit every machine was wrong:
the live look showed 75 kilobytes a second,
above that limit,
so it would not have ended the crawl.

## Verification

Host Git under test:
`git version 2.98.0`;
the Beam guest used `/opt/mvm-dev-tools/git/libexec/git-core/git-remote-https` and its exact version was not recorded.

The local harness is the unit test `package/mvm/cli/src/run-commit-fetch-stall.unit.test.ts`.
It starts a loopback smart HTTP server around `git http-backend`,
then runs the generated guest scripts with a real Git and a shortened low-speed time from a test environment variable.
Working catalog:
a healthy first fetch checks out with no retry line and status 0;
a failed fetch whose next try answers removes a half-written `shallow.lock` and checks out;
the script gives a rented machine 1,000,000 bytes a second and a Hyper-V machine 100,000 bytes a second.
Failing-before-the-fix catalog:
a server that sends the first bytes and then stops,
and a server that sends one byte at a time,
both end every fetch attempt,
print one line per try,
and exit with the command-not-started status 125 after three tries.

Real Beam measurements on five fresh machines near Dallas on 2026-12-28,
from 25 downloads on connections of their own
(15 fetches of this repository,
five files from Cloudflare,
five archives of another repository from GitHub):

- 14 of the 15 fetches of this repository's 288 MB pack took 5 to 40 seconds.
- One crawled:
  it fetched 4.9 MB from GitHub in 75 seconds (65 KB/s) from its first second on,
  and the second and third fetch on that same machine,
  started right after it,
  took 15 seconds each.
- One of the five downloads from Cloudflare crawled too:
  that machine had 5 MB from `speed.cloudflare.com` in 40 seconds (125 KB/s),
  while its three GitHub fetches took 5 to 15 seconds each.
- Two healthy fetches carried nothing for their first 20 seconds while GitHub prepared the pack,
  then ran at full speed;
  a window under half a minute would end healthy fetches.

The same crawl from GitHub's own runner to GitHub is recorded in the comment above `env:` in
[`.github/workflows/push-checks.yml` lines 94 to 104](../../.github/workflows/push-checks.yml#L94-L104):
in run 51904811099 one Rust test machine took 674 seconds for the 228 MB that nine other machines had in at most 39 seconds,
about 6 MB each second for the quick ones.
The Google control at 17:09 had three quick GitHub fetches on one machine taking 40,
40 and 50 seconds,
with their first 20 seconds carrying almost nothing while GitHub prepared the pack.
So crawling single connections were seen from Beam to GitHub (twice in runs and once in the measurement),
from Beam to Cloudflare once,
and from GitHub's runner to GitHub once.
Nobody has shown where the brake is,
and the raw socket picture from inside Beam's network was not seen:
what happens on the path between a guest and GitHub is unknown.

## Verified workarounds

Use Git's low-speed abort at the value the repository's GitHub workflows use:
`GIT_HTTP_LOW_SPEED_LIMIT=1000000` and `GIT_HTTP_LOW_SPEED_TIME=60` on rented data-centre machines.
It ends the crawls seen (65,
75 and 125 KB/s) and none of the healthy fetches,
and the 60 second window outlasts the 20 second quiet preparation of healthy fetches.
For a machine behind the owner's own line (Hyper-V,
libvirt,
UTM,
Podman),
use `100000` bytes a second for 60 seconds:
a local fetch took about 200 seconds for the repository,
or about 1.4 MB/s,
so the rented value could end a healthy local fetch,
while 100 KB/s is far below that healthy rate.
On failure,
remove a half-written `.git/shallow.lock` and retry the fetch up to three times on the same machine,
because a new connection on the same machine went at full speed again;
this changes nothing about the checkout when the first fetch is healthy.

## What does not work

- A low-speed limit of 1,000 bytes a second does not end the observed 75 KB/s trickle.
- A low-speed window of 20 seconds or less ends healthy fetches that wait 20 seconds for GitHub to prepare the pack.
- Taking another machine on the first slow transfer is unnecessary for the connection crawl:
  a second connection on the same machine went quickly,
  while the first connection on the same machine crawled.

## Upstream filing decision

It is not a Git defect:
where the connection is held back is unknown,
and Git's documented low-speed abort works as its source says and is used here as the workaround.
No upstream issue or comment was filed.
