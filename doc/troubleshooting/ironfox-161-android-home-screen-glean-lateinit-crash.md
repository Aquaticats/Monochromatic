# IronFox 161.0 on Android 17 crashes with `lateinit property inner has not been initialized` when the home screen is shown

## Symptom

Opening IronFox's home screen kills the app.
The home screen flashes and disappears,
and Android records a fatal exception whose first frames are identical on every hit:

```text
FATAL EXCEPTION: main
Process: org.ironfoxoss.ironfox, PID: 12120
kotlin.UninitializedPropertyAccessException: lateinit property inner has not been initialized
	at mozilla.telemetry.glean.private.TimingDistributionMetricType.getInner(TimingDistributionMetricType.kt:8)
	at org.mozilla.fenix.home.recentsyncedtabs.RecentSyncedTabFeature$collectAccountUpdates$2.invokeSuspend(RecentSyncedTabFeature.kt:72)
	at org.mozilla.fenix.home.recentsyncedtabs.RecentSyncedTabFeature$collectAccountUpdates$2.invoke(RecentSyncedTabFeature.kt:13)
	at kotlinx.coroutines.flow.FlowKt__TransformKt$onEach$$inlined$unsafeTransform$1$2.emit(Emitters.kt:76)
	...
	at org.mozilla.fenix.home.recentsyncedtabs.RecentSyncedTabFeature.start(RecentSyncedTabFeature.kt:31)
	at mozilla.components.support.base.feature.LifecycleBinding.onStart(ViewBoundFeatureWrapper.kt:8)
	...
	at org.mozilla.fenix.HomeActivity.onStart(HomeActivity.kt:48)
```

A second,
non-fatal variant of the same exception fires on every app start,
from a different call site,
and is swallowed:

```text
E FenixApplication: ApplicationScope: Unhandled error: lateinit property inner has not been initialized
E FenixApplication: kotlin.UninitializedPropertyAccessException: lateinit property inner has not been initialized
E FenixApplication: 	at mozilla.telemetry.glean.private.TimingDistributionMetricType.getInner(TimingDistributionMetricType.kt:8)
E FenixApplication: 	at org.mozilla.fenix.perf.StorageStatsMetrics$report$1.invokeSuspend(StorageStatsMetrics.kt:31)
```

The fatal crash needs the home screen to be shown,
not merely an app restart.
Once home renders,
the process dies before the screen settles.
A launch that reopens into an existing tab,
or into a settings screen the app was left on,
is unaffected.
That is why a crash loop can look intermittent from the launcher.

## Root cause

The chain has three links,
and each is observable on the device.

### A home screen feature records a Glean timing metric

`RecentSyncedTabFeature` starts the metric while it dispatches the loading state:

```kotlin
private fun dispatchLoading() {
    syncStartId?.let { RecentSyncedTabs.recentSyncedTabTimeToLoad.cancel(it) }
    syncStartId = RecentSyncedTabs.recentSyncedTabTimeToLoad.start()
}
```

Source:
`mozilla-firefox/firefox@9c70d5d48c86`,
`mobile/android/fenix/app/src/main/java/org/mozilla/fenix/home/recentsyncedtabs/RecentSyncedTabFeature.kt#L111-L113`.

`start()` runs from the feature's lifecycle hook inside the fragment `onStart`,
so the exception it raises lands on the main thread and takes the process down.
The same file records further metrics when a tab is shown,
and when a tab turns out stale (lines 190,
192 and 196 of that revision).

`StorageStatsMetrics` has the same shape on a background scope,
which `FenixApplication` launches on every start.
Its exception is caught by the application scope handler instead of reaching the main looper:

```kotlin
context.getSystemService<StorageStatsManager>()?.let { storageStatsManager ->
    val appInfo = context.applicationInfo
    val storageStats =
        Metrics.queryStatsDuration.measure {
```

Source:
`mozilla-firefox/firefox@9c70d5d48c86`,
`mobile/android/fenix/app/src/main/java/org/mozilla/fenix/perf/StorageStatsMetrics.kt#L50-L53`.

### The metric's backing object sits in a `lateinit` field

Upstream Glean declares the field without a value,
and fills it lazily on first use:

```kotlin
lateinit var inner: TimingDistributionMetric
...
internal fun getInner(): TimingDistributionMetric {
    if (!this::inner.isInitialized) {
        inner = TimingDistributionMetric(meta!!, timeUnit!!)
    }

    return inner
}
```

Source:
`mozilla/glean@3ba8d2e34a4f`,
`glean-core/android/src/main/java/mozilla/telemetry/glean/private/TimingDistributionMetricType.kt#L25-L45`.

On the crashing build the accessor throws rather than initializing,
so in what IronFox ships the guard is either absent or does not run on this path.
The `getInner(TimingDistributionMetricType.kt:8)` frame plus the Kotlin message is the whole of the evidence here,
and this is the one link the source trace does not close.
What would settle it:
read the Glean source the IronFox build pins,
or disassemble `TimingDistributionMetricType` out of the installed APK.

### IronFox removes Glean and leaves these call sites behind

The patch set carries `patches/a-c-liberate-glean.patch`,
`patches/a-s-liberate-glean.patch` and `patches/fenix-liberate-glean.patch`.
The Fenix patch rewrites `FenixApplication.kt`,
`HomeActivity.kt`,
`Settings.kt` and ten other files,
and neither `RecentSyncedTabFeature.kt` nor `StorageStatsMetrics.kt` is among them:

```sh
rg -o '^(\+\+\+|---) [ab]/\S+' patches/fenix-liberate-glean.patch \
  | sed -E 's#^[+-]{3} [ab]/##' | sort -u
```

Code search over the whole IronFox tree at `967d0250` finds no patch that edits
`recentSyncedTabTimeToLoad` or `queryStatsDuration`.
The runtime agrees:
both call sites execute on the device,
and both throw.

### Earlier reading that was wrong

The first hypothesis was a Glean initialization race of the Mozilla bug 1992617 kind,
which produces this exact exception at startup.
That predicts an intermittent failure that clears once initialization finishes.
The measurement does not support it:
the `StorageStatsMetrics` throw reproduced on six of six cold starts,
with no start recovering a working metric later,
and no line carrying the `glean/Glean` log tag appears in any buffer on this device,
which is what Glean prints when it initializes.
The simpler reading fits every observation:
Glean is not initialized in this build at all,
so each surviving metric call site throws every time it runs rather than only at startup.

## Verification

Device and build under test:

- Pixel 6 (`oriole`),
  Android 17,
  SDK 37,
  `ro.build.type=user`,
  not debuggable.
- IronFox `org.ironfoxoss.ironfox`,
  `versionName=161.0`,
  `versionCode=2016198711`,
  installed `2026-11-30 19:44:45`.
- Signed in to Firefox Sync,
  with `Settings > Homepage` opening screen `Homepage after four hours of inactivity`.

Observed history on 2026-12-02:
eight fatal crashes between `17:59:14` and `18:00:30`,
all identical to the trace in section `Verification`,
then a clean process from `18:03:28`.
Exit history older than the `17:36` boot is unavailable
(`/proc/uptime` read 2309 s at `18:14`),
so nothing before that boot can be claimed.
A ninth fatal crash was produced by this investigation at `18:22:20`.

Harness,
all of it plain `adb`:

```sh
# what crashed, with the full stack
adb shell 'logcat -b crash -d'

# history beyond the crash buffer, with reason and timestamp
adb shell 'dumpsys activity exit-info org.ironfoxoss.ironfox'

# show the home screen without touching the tab tray
adb shell 'am start -a android.intent.action.VIEW -d "fenix://home"'

# a real cold start: `am kill` only acts on a background process
adb shell 'input keyevent KEYCODE_HOME'; sleep 3; adb shell 'am kill org.ironfoxoss.ironfox'
adb shell 'pidof org.ironfoxoss.ironfox'   # empty means killed
adb shell 'am start -W -n org.ironfoxoss.ironfox/.App'

# count fatal exceptions before and after a step
adb shell 'logcat -b crash -d | grep -c "FATAL EXCEPTION"'
```

Patterns that reproduce the fatal crash:

- `Settings > Homepage > Continue` on,
  then `fenix://home`:
  one attempt,
  one fatal crash (count 8 to 9).
  This is the positive control,
  and it is what makes the null results in section `Verification` meaningful.

Patterns that reproduce only the swallowed variant:

- Any cold start,
  six of six attempts:
  one `ApplicationScope: Unhandled error: lateinit property inner has not been initialized` per
  process from `StorageStatsMetrics$report`,
  and no fatal crash.

Patterns that produce nothing:

- Cold start after eight background kills with the home screen never shown (eight attempts).
- `am start -W -n org.ironfoxoss.ironfox/.App` while the process is alive:
  the app restores its previous screen,
  so `HomeFragment` and its `onStart` never run.

## Verified workarounds

Turning off `Settings > Homepage > Continue` stops the fatal crash,
and Sync keeps working.
Applied and verified on this device at `18:22`:

- `Continue` on,
  then `fenix://home`:
  fatal crash,
  count 8 to 9.
- `Continue` off,
  then `fenix://home`:
  home screen rendered,
  process alive,
  count stayed 9.
- `Settings > Homepage > Opening screen` was put back to `Homepage after four hours of inactivity` afterwards.
  It was switched to `Homepage` during the test only because that was the first route tried,
  and the working harness uses `fenix://home` instead,
  which needs no switch.

Tradeoff:
the home screen loses its Continue (jump back in) row while the toggle is off.
Bookmarks,
shortcuts and recently visited stay.
The toggle is a plain preference,
so it can go back on once an IronFox release drops the metric calls.

The setting cannot be changed without the UI on a non-debuggable build,
because the preference file under `/data/user/0/org.ironfoxoss.ironfox` is unreadable to `shell`.
`uiautomator dump` plus `input tap` works and is what was used here:
`Settings` in the overflow menu,
then `Homepage`,
then the `Continue` row at `[0,673][1080,813]`.

Two further workarounds are reported by others on the upstream issue and were not run here:

- Signing out of Firefox Sync stops the crash according to the thread.
  Tradeoff:
  no sync.
- Leaving the opening screen on `Last tab` and never visiting home.
  Tradeoff:
  home features become unreachable,
  and the latent `StorageStatsMetrics` throw stays.

## What does not work

- `am kill` while the app is in the foreground.
  It silently does nothing:
  `pidof` still answers,
  and `am start` reports `LaunchState: WARM`.
  Background the app first,
  then kill,
  then confirm `pidof` is empty,
  or an experiment that "restarted" the app measured nothing.
- `adb shell am start -a android.intent.action.VIEW -d "fenix://settings_homepage"`.
  It does not open the homepage settings screen;
  the launcher stayed in front.
  The overflow menu,
  then `Settings`,
  then `Homepage`,
  works.
- Reading the setting from the shell.
  `run-as` needs a debuggable build,
  and the preference XML is unreadable to `shell`.
- Blaming the Mozilla bug 1992617 race.
  Recorded in section `What does not work` as a disproved hypothesis;
  the failure is deterministic per call site in this build.
- Confirming the GitHub blob links in `agent-browser`.
  `github.com` answered `HTTP 503`,
  then its own 500 page (title `Unicorn! · GitHub`,
  text "We're having a really bad day"),
  so the quoted lines were confirmed instead with
  `gh api "repos/<owner>/<repo>/contents/<path>?ref=<commit>"` piped through `sed -n`,
  at the same commits the links name.
  Codeberg rendered normally in `agent-browser`,
  and issue #470 was read that way.

## Minimal fix prototype

The patch beside this doc is `doc/troubleshooting/ironfox-161-android-home-screen-glean-lateinit-crash.patch`.
It touches two files,
14 insertions and 57 deletions,
and it is written to sit in IronFox's patch stack,
either as a new file under `patches/` or folded into `fenix-liberate-glean.patch`.

What it changes:

- `RecentSyncedTabFeature.kt` loses the `GleanTimerId` and `RecentSyncedTabs` imports,
  the `syncStartId` timer field,
  the two timer calls in `dispatchLoading`,
  and the whole `recordMetrics` function with its single call site.
  Given up:
  the three timings and counts the home card sent to telemetry,
  none of which can be uploaded in this build anyway.
- `StorageStatsMetrics.kt` loses the `StorageStats as Metrics` import,
  the `queryStatsDuration.measure { }` wrapper,
  and the three `accumulate` calls.
  The query itself stays so its failure logging survives,
  and the two KDoc paragraphs that promised Glean reporting are reworded.
  Given up:
  all storage-stat reporting.

Verification run on 2026-12-02 against Firefox 161.0 sources
(`mozilla-firefox/firefox@9c70d5d48c86`,
the tag IronFox 161.0 builds):

```sh
# pristine copies of both files in a scratch repository, then:
git apply --check --verbose doc/troubleshooting/ironfox-161-android-home-screen-glean-lateinit-crash.patch
```

Both files answered `Checking patch ...` and the command exited 0.

```sh
rg -n 'Glean|Metrics\.|RecentSyncedTabs' <the two patched files>
```

The only hit left was a KDoc sentence,
which the patch rewords;
no code reference to a Glean metric remains in either file.

Not verified,
and why:
no behavioural run.
A proof needs the IronFox build itself (`Containerfile` plus the patch stack,
a full Firefox for Android build),
which is hours and tens of gigabytes,
and no Kotlin toolchain is installed here (`kotlinc`,
`ktlint` and `ktfmt` are all absent),
so the patched files were not even compiled.
The failure the patch must prevent cannot be reproduced without that build.
[`.out-of-scope/codeberg.md`](../../.out-of-scope/codeberg.md) also exempts that build while its
only payoff would be a filing on Codeberg,
so the run stays owed and unrun rather than pending.

Scope limit found while writing it:
`mobile/android/fenix/app/src/main/java/org/mozilla/fenix/home/toolbar/ToolbarController.kt` also
imports `org.mozilla.fenix.GleanMetrics.Events` at 161,
so the home path has a second metric user that this patch does not touch.
That is the likely source of the sibling report #470,
"crashes when trying to create new tab or altering URL",
and it belongs in the same upstream fix.

## Policy research

Codeberg's own terms restrict machine-generated content,
and this tracker is hosted there.
The live clause is § 2 (1) 7 in
[`Codeberg/org` `TermsOfUse.md`, line 50](https://codeberg.org/Codeberg/org/src/branch/main/TermsOfUse.md#L50),
quoted exactly:

```text
7. You must not share projects that mostly consist of code written by "generative AI"-tools (including services such as *Claude*, *OpenAI Codex*). Such projects having an unclear copyright status (see requirements § 2 (1) 1 and § 2 (1) 3) and furthermore have little safeguards to ensure that they do not include harmful code (c.f. § 2 (1) 5).
```

The link was opened in `agent-browser` on 2026-12-02 and the quoted sentence is on the page.

Scope matters here:
the clause governs projects hosted on Codeberg,
not comments in someone else's tracker,
and § 2 (2) pairs it with removal of the content and a warning.
The tracker itself now carries the platform banner "LLM-generated content is being restricted",
read on the issue list at 2026-12-02.

IronFox's own policy was checked and is silent:
`CONTRIBUTING.md` at `967d0250`,
the `docs/` files there (`ARCHITECTURE.md`,
`FAQ.md`,
`Features.md`,
`Limitations.md`,
`MAINTAINING.md`,
`Network-Connections.md`,
`NightlyVsRelease.md`,
`README.md`,
`Safe-Browsing.md`),
and `ironfoxoss.org/docs/faq/` were read or searched for AI terms,
and none states a rule about AI-assisted reports or fixes.
The `ironfox-oss/bugs` repository holds issues only and carries no policy files.

Reading of the two together:
nothing written forbids the comment outright.
The clause covers projects hosted on Codeberg,
and this repository lives on GitHub,
so it does not reach our content at all.
What the clause does show is a host that treats machine-generated content as a problem to be restricted,
so a maintainer here may reasonably decline a comment drafted by an agent without any rule to break.
That is a risk to the poster,
not a prohibition,
and it is why constraint 4 above reads unclear rather than met.

## Upstream filing decision

Out of scope by project decision:
[`.out-of-scope/codeberg.md`](../../.out-of-scope/codeberg.md),
added 2026-12-02,
says this project files nothing on Codeberg,
comments included,
because the host restricts machine-generated content and work is moving off Codeberg-hosted projects.
Nothing here is posted.
The audit below is kept as the record of what a filing would have carried,
and as the starting point if that decision is ever lifted.

A duplicate exists,
so the artifact kept here is a comment on [issue 470](https://codeberg.org/ironfox-oss/bugs/issues/470),
not a new issue.
[Issue 471](https://codeberg.org/ironfox-oss/bugs/issues/471) is the same crash and already points at #470.
Both are open,
and four reporters confirm the `Continue` workaround.

Checks run on 2026-12-02:

- Duplicate search:
  the Codeberg API on `ironfox-oss/bugs` with `q=lateinit`,
  `q=inner+has+not+been+initialized` and `q=crash`,
  all states.
  Two hits,
  #470 and #471.
- Work in progress:
  no branch,
  merge request or commit in the mirror names `recentSyncedTabTimeToLoad` or `queryStatsDuration`,
  and no maintainer has commented on #470 or #471 yet.
- Intake:
  #470's body is the project issue form,
  read in full;
  comments on it are plain Markdown.
  `CONTRIBUTING.md` at `967d0250` was searched for `ai`,
  `artificial`,
  `llm`,
  `agent` and `assist`,
  and states no AI-assistance policy.
- Trust or blocklist machinery:
  the first pass searched only the mirror's workflows and policy text,
  which was too narrow.
  Corrected below under "Policy research",
  which finds a live platform rule.
  Re-check on the day of posting.

The 6-constraint walk:

1. Upstream's fault:
   yes.
   Stock Firefox for Android initializes Glean,
   while IronFox removes it and leaves these metric calls in main-thread paths.
2. Can upstream fix it:
   yes.
   Either delete the metric calls in their liberation patch,
   or guard the two call sites,
   and the patch set already rewrites Fenix broadly.
3. Supporting use case:
   yes.
   A home screen with Sync signed in is a default configuration,
   and the reporters on #470 and #471 run it.
4. Would they welcome it:
   unclear,
   and the weakest item.
   The tracker accepts outside reports,
   and the four reporters were answered by other users rather than turned away,
   but the host now restricts machine-generated content (see "Policy research"),
   no project-level AI clause was found either way,
   and no maintainer has spoken on either issue.
5. Will they fix it:
   not shown either way.
   No maintainer comment yet,
   so absence of signal rather than a refusal.
6. Minimal fix prototyped:
   yes,
   in the patch beside this doc (see "Minimal fix prototype").
   It applies cleanly to the Firefox 161.0 sources IronFox builds,
   and leaves no Glean metric reference in either file.
   Its behaviour is unverified,
   because that needs the full Firefox for Android build,
   which was not run here.
   A reviewer should read it as an applicability-checked proposal,
   not a tested fix.

Readiness check,
each item with what was observed:

1. Reproduce on maintained lines:
   161.0 only.
   160.0.1 was not installed and not tested.
2. Prior art read:
   #470,
   #471 and all their comments,
   read in full.
3. Intake read:
   #470's form.
   Its checkboxes belong to a new issue,
   so a comment does not re-certify them,
   and the draft answers them in prose where it can.
4. Automation on a new filing:
   not determined.
5. Duplicate and work-in-progress searches re-run on the day:
   yes,
   above.
6. The reproduction was run exactly as the draft describes,
   on this device.
7. Clean-runner reproduction repository:
   not run.
   The failure needs a physical Android device with Sync signed in,
   and a container cannot host it.

Risk to the poster:
posting puts the account behind a public comment on a project where four other users already reported the same crash.
The account is visible to everyone reading the thread,
and the comment may read as duplicative if it adds nothing.
The host itself is now restricting machine-generated content,
so a maintainer may read an agent-written comment as unwelcome even where no rule forbids it,
and a project may answer that way without warning.
Whether to post is the account owner's decision,
and the project has since settled it:
nothing is filed on Codeberg (see the exemption at the top of this section).
Independently of that,
this doc would not recommend posting:
constraint 4 is unclear rather than met,
and constraint 6 passes only as an applicability-checked prototype,
which is weaker than the standard a filing should carry.

Additive content the thread lacks,
kept in the draft:

- A Pixel 6 on Android 17 instance with `versionCode 2016198711`.
- The trigger is showing the home screen,
  not starting the app:
  `fenix://home` reproduces it on the first attempt,
  and eight background-kill restarts reproduced nothing.
- A second unpatched metric call site,
  `StorageStatsMetrics` line 53,
  which throws on every cold start and is swallowed by the application scope handler,
  making it a latent fatal crash rather than a log line.

Draft comment for #470.
**Do not post**:
`.out-of-scope/codeberg.md` rules out Codeberg filings,
and the owner has not approved posting.

~~~md
Same crash on a Pixel 6 (Android 17, SDK 37) with 161.0, `versionCode 2016198711`, signed in to
Sync. Identical stack, `RecentSyncedTabFeature$collectAccountUpdates$2` into
`TimingDistributionMetricType.getInner`.

Two details that may help narrow it.

The trigger is rendering the home screen, not starting the app. With `Settings > Homepage >
Continue` enabled, `adb shell am start -a android.intent.action.VIEW -d "fenix://home"` crashed it
on the first attempt. Eight background-kill cold starts that never showed home produced no fatal
crash at all, because the app reopens into the restored tab and `HomeFragment.onStart` never runs.
That may be why this reads as "every launch" in some setups and "sometimes" in others.

There is a second unpatched metric call site with the same failure, and it is swallowed instead of
fatal:

```text
E FenixApplication: ApplicationScope: Unhandled error: lateinit property inner has not been initialized
E FenixApplication: 	at mozilla.telemetry.glean.private.TimingDistributionMetricType.getInner(TimingDistributionMetricType.kt:8)
E FenixApplication: 	at org.mozilla.fenix.perf.StorageStatsMetrics$report$1.invokeSuspend(StorageStatsMetrics.kt:31)
```

That fires once per start in my measurements (six of six cold starts). `StorageStatsMetrics.report`
launches on `Dispatchers.IO` from `FenixApplication`, so today the exception dies in the
application scope handler. If that metric call ever moves onto a lifecycle callback, it becomes
the same fatal crash. `patches/fenix-liberate-glean.patch` touches `FenixApplication.kt`,
`HomeActivity.kt` and `Settings.kt` but not `RecentSyncedTabFeature.kt` or
`StorageStatsMetrics.kt`, and no patch in the tree edits `recentSyncedTabTimeToLoad` or
`queryStatsDuration`, so both call sites survive the Glean removal.

Workaround confirmed here as well: `Settings > Homepage > Continue` off, home renders, no crash.
~~~
