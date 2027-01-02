# Android 17 ART sampling profiler stops an app for good at `am profile start --sampling 500`

Status:
unapproved and non-final.
Written by Claude on 2027-01-02 from the measurements of 2027-01-02,
the ANR report and logcat of 2027-01-02 03:37:04,
and the Android Open Source Project at the branch and commits named under "Root cause".
Open:
whether a longer recording at 1000 microseconds still fills the per-thread buffer,
whether `--streaming` avoids the hang on this tablet,
and no ART prototype or upstream filing was made.
The project's owner decides whether anything is filed.

## Symptom

On a Samsung Galaxy Tab S4 (Snapdragon 835) running Android 17 build `CP2A.260605.016`,
recording `dev.monochromatic.musicplayer` version 20106 (`0.2.1-alpha.6`)
with `am profile start --sampling 500` while Search built its rows made the app stop answering for good.
In four of four recordings the app never answered again,
and the trace file stayed at 0 bytes.

Android reported the stop at 2027-01-02 03:37:04.452 as an input dispatching timeout for process 12704:

```text
# ANR report, 2027-01-02 03:37:04.452, process 12704, app dev.monochromatic.musicplayer v20106
Subject: Input dispatching timed out (78512c6 dev.monochromatic.musicplayer/dev.monochromatic.musicplayer.MainActivity is not responding. Waited 5000ms for MotionEvent(deviceId=-1, eventTime=78316899000000ns, source=TOUCHSCREEN, displayId=0,action=DOWN, actionButton=0x00000000, flags=0x0, metaState=0x00000000, buttonState=0x00000000, classification=NONE, xPrecision=1.0, yPrecision=1.0, xCursorPosition=nan, yCursorPosition=nan, pointers=[0: (640.0, 1971.0)]), policyFlags=0x6b000000).
Timeout: 5000
```

While it stood still the process used no measurable processor time:
the ANR's CPU usage list does not name process 12704,
and every thread of the process appears in the ANR's waiting channels as `futex_wait_queue_me`,
`do_sigtimedwait`,
`do_sys_poll`,
`binder_ioctl`,
`pipe_read` or `do_epoll_wait`.
The logcat of the same moment named the same thread as the owner of both ART locks:

```text
# logcat, 2027-01-02 03:37:04.490
01-02 03:37:04.490 I/tic.musicplayer(12704): Mutator lock exclusive owner tid: 12868
01-02 03:37:04.490 I/tic.musicplayer(12704): ThreadList lock owner tid: 12868
```

Thread 12868 is the sampling profiler.
The ANR report of 03:37:14.873 shows it waiting in `Mutex::ExclusiveLock` inside `SuspendAllInternal`:

```text
# ANR report, 2027-01-02 03:37:14.873, process 12704, symbol names with addresses omitted
"Sampling Profil" sysTid=12868
  #00 pc ... /apex/com.android.runtime/lib64/bionic/libc.so (syscall+28)
  #01 pc ... /apex/com.android.art/lib64/libart.so (art::Mutex::ExclusiveLock(art::Thread*)+548)
  #02 pc ... /apex/com.android.art/lib64/libart.so (art::ThreadList::SuspendAllInternal(art::Thread*, art::SuspendReason)+76)
  #03 pc ... /apex/com.android.art/lib64/libart.so (art::ThreadList::SuspendAll(char const*, bool)+144)
  #04 pc ... /apex/com.android.art/lib64/libart.so (art::TraceWriter::FlushAllThreadBuffers()+276)
  #05 pc ... /apex/com.android.art/lib64/libart.so (art::TraceWriter::PrepareBufferForNewEntries(art::Thread*)+56)
  #06 pc ... /apex/com.android.art/lib64/libart.so (art::Trace::LogMethodTraceEvent(art::Thread*, art::ArtMethod*, art::TraceAction, unsigned long, unsigned long)+224)
  #07 pc ... /apex/com.android.art/lib64/libart.so (art::Trace::CompareAndUpdateStackTrace(art::Thread*, std::__1::vector<art::ArtMethod*, std::__1::allocator<art::ArtMethod*>>*)+692)
  #08 pc ... /apex/com.android.art/lib64/libart.so (art::GetSample(art::Thread*, void*)+148)
  #09 pc ... /apex/com.android.art/lib64/libart.so (art::Trace::RunSamplingThread(void*)+612)
```

The app's main thread sits in a futex inside `GetStringUTFChars` while drawing Search rows:

```text
# ANR report, 2027-01-02 03:37:14.873, process 12704, main thread symbols with addresses omitted
"tic.musicplayer" sysTid=12704
  #01 pc ... /apex/com.android.art/lib64/libart.so (art::ConditionVariable::WaitHoldingLocks(art::Thread*)+140)
  #02 pc ... /apex/com.android.art/lib64/libart.so (art::JNI<false>::GetStringUTFChars(_JNIEnv*, _jstring*, unsigned char*)+1868)
  #03 pc ... /system/lib64/libhwui.so (android::android_view_RenderNode_create(_JNIEnv*, _jobject*, _jstring*)+76)
```

The traces of a start and of scrolling two lists at 500 microseconds were written whole in two of two runs.
Only the recording that ran while Search built its rows stopped the app,
in four of four recordings.
The same Search input produced no stop with a 1000-microsecond or 2000-microsecond interval,
with one recording of each,
and the app never stopped in four runs without a recorder.

## Root cause

The deadlock is in ART's non-streaming sampling profiler.
It needs a full per-thread trace buffer and the interval only decides how soon that buffer fills.
The code path below is from AOSP `platform/art` at commit
`b753cf97923c3695338d21466fa14c57b480a59a` (`android17-release`) and `platform/frameworks/base` at commit
`94b4c163b7dfe5ce3607f7bb8456f9573f7de57d` (`android17-release`),
both read on 2027-01-02.

### The command chooses the non-streaming recorder

`am profile start` without `--streaming` leaves `mStreaming` false,
opens the trace file empty for writing,
and passes the sampling interval and that stream flag into a `ProfilerInfo`
([`services/core/java/com/android/server/am/ActivityManagerShellCommand.java:1319-1424`](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/am/ActivityManagerShellCommand.java#1319)):

```java
// services/core/java/com/android/server/am/ActivityManagerShellCommand.java
mSamplingInterval = 0;
mStreaming = false;
// ...
if (opt.equals("--streaming")) {
    mStreaming = true;
} else if (opt.equals("--sampling")) {
    mSamplingInterval = Integer.parseInt(getNextArgRequired());
}
// ...
profileFile = getNextArgRequired();
fd = openFileForSystem(profileFile, "w");
// ...
profilerInfo = new ProfilerInfo(profileFile, fd, mSamplingInterval, false, mStreaming,
        null, false, flags, mLongRunningMethods, mDurationMicros);
```

In the app,
`ActivityThread.Profiler.startProfiling` passes that `streamingOutput` flag to `VMDebug.startMethodTracing`
with a default buffer of 8 MiB
([`core/java/android/app/ActivityThread.java:1116-1119`](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/java/android/app/ActivityThread.java#1116)):

```java
// core/java/android/app/ActivityThread.java
int bufferSize = SystemProperties.getInt("debug.traceview-buffer-size-mb", 8);
VMDebug.startMethodTracing(profileFile, profileFd.getFileDescriptor(),
        bufferSize * 1024 * 1024, mProfilerFlags, samplingInterval != 0,
        samplingInterval, streamingOutput);
```

The native bridge turns `streamingOutput == false` into `TraceOutputMode::kFile`
and `samplingInterval != 0` into `TraceMode::kSampling`
([`runtime/native/dalvik_system_VMDebug.cc:129-137`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/native/dalvik_system_VMDebug.cc#129)):

```cpp
// runtime/native/dalvik_system_VMDebug.cc
TraceOutputMode outputMode =
    streamingOutput ? TraceOutputMode::kStreaming : TraceOutputMode::kFile;
Trace::Start(fd,
             bufferSize,
             flags,
             outputMode,
             samplingEnabled ? Trace::TraceMode::kSampling : Trace::TraceMode::kMethodTracing,
             intervalUs);
```

`TraceMode::kSampling` starts the thread named `Sampling Profiler`.
Its loop takes a global suspension and the thread list lock,
then walks every thread and calls `GetSample`
([`runtime/trace.cc:390-419`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#390)):

```cpp
// runtime/trace.cc
void* Trace::RunSamplingThread(void* arg) {
  // ...
      gc::ScopedGCCriticalSection gcs(self,
                                      art::gc::kGcCauseInstrumentation,
                                      art::gc::kCollectorTypeInstrumentation);
      ScopedSuspendAll ssa(__FUNCTION__);
      MutexLock mu(self, *Locks::thread_list_lock_);
      runtime->GetThreadList()->ForEach(GetSample, the_trace);
```

The `ScopedSuspendAll` constructor calls `ThreadList::SuspendAll`
([`runtime/thread_list.cc:1950-1952`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/thread_list.cc#1950)),
which suspends the other threads and takes the mutator lock exclusively
([`runtime/thread_list.cc:910-938`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/thread_list.cc#910)):

```cpp
// runtime/thread_list.cc
void ThreadList::SuspendAll(const char* cause, bool long_suspend) {
  // ...
    SuspendAllInternal(self);
    // All threads are known to have suspended (but a thread may still own the mutator lock)
    // Make sure this thread grabs exclusive access to the mutator lock and its protected data.
    // ...
      if (Locks::mutator_lock_->ExclusiveLockWithTimeout(
              self, NsToMs(thread_suspend_timeout_ns_) / kNumWakeups, 0)) {
```

So while the sampling loop walks the thread list it already holds two locks:
`mutator_lock_` exclusively,
from `ScopedSuspendAll`,
and `thread_list_lock_`,
from line 417 of `runtime/trace.cc`.

### A full per-thread buffer calls a second global suspension

`GetSample` records the sampled thread's stack and passes it to `CompareAndUpdateStackTrace`,
which calls `LogMethodTraceEvent` for every frame that entered or exited since the previous sample
([`runtime/trace.cc:327-342`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#327) and
[`runtime/trace.cc:378-385`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#378)):

```cpp
// runtime/trace.cc
for (auto old_it = old_stack_trace->begin(); old_it != old_rit.base(); ++old_it) {
  LogMethodTraceEvent(thread, *old_it, kTraceMethodExit, thread_clock_diff, timestamp_counter);
}
// Iterate bottom-up over the new trace from the point where they differ, emitting entry events.
for (; rit != stack_trace->rend(); ++rit) {
  LogMethodTraceEvent(thread, *rit, kTraceMethodEnter, thread_clock_diff, timestamp_counter);
}
```

Each traced thread has a fixed per-thread buffer of `512 * 1024` entries
([`runtime/trace.cc:84`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#84)).
When a thread's buffer has no room for the next record,
`LogMethodTraceEvent` calls
`PrepareBufferForNewEntries` ([`runtime/trace.cc:1893-1902`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1893)):

```cpp
// runtime/trace.cc
size_t required_entries = GetNumEntries(clock_source_, action);
if (*current_entry_ptr - required_entries < method_trace_buffer) {
  // This returns nullptr in non-streaming mode if there's an overflow and we cannot record any
  // more entries. In streaming mode, it returns nullptr if it fails to allocate a new buffer.
  method_trace_buffer = trace_writer_->PrepareBufferForNewEntries(thread);
```

In non-streaming mode that method calls `FlushAllThreadBuffers`
([`runtime/trace.cc:1462-1472`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1462)):

```cpp
// runtime/trace.cc
uintptr_t* TraceWriter::PrepareBufferForNewEntries(Thread* thread) {
  if (trace_output_mode_ == TraceOutputMode::kStreaming) {
    // In streaming mode, just flush the per-thread buffer and reuse the
    // existing buffer for new entries.
    FlushBuffer(thread, /* is_sync= */ false, /* free_buffer= */ false);
    DCHECK_EQ(overflow_, false);
  } else {
    // For non-streaming mode, flush all the threads to check if we have space in the common
    // buffer to record any future events.
    FlushAllThreadBuffers();
  }
```

`FlushAllThreadBuffers` takes a `ScopedSuspendAll` again and then locks `thread_list_lock_`
([`runtime/trace.cc:1440-1444`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1440)):

```cpp
// runtime/trace.cc
void TraceWriter::FlushAllThreadBuffers() {
  ScopedThreadStateChange stsc(Thread::Current(), ThreadState::kSuspended);
  ScopedSuspendAll ssa(__FUNCTION__);
  {
    MutexLock mu(Thread::Current(), *Locks::thread_list_lock_);
```

That second `ScopedSuspendAll` calls `ThreadList::SuspendAll` again,
which calls `SuspendAllInternal`.
The first thing `SuspendAllInternal` does is lock `thread_list_lock_` again
([`runtime/thread_list.cc:980-1003`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/thread_list.cc#980)):

```cpp
// runtime/thread_list.cc
void ThreadList::SuspendAllInternal(Thread* self, SuspendReason reason) {
  // self can be nullptr if this is an unregistered thread.
  Locks::mutator_lock_->AssertNotExclusiveHeld(self);
  Locks::thread_list_lock_->AssertNotHeld(self);
  Locks::thread_suspend_count_lock_->AssertNotHeld(self);
  // ...
  for (int iter_count = 1;; ++iter_count) {
    {
      MutexLock mu(self, *Locks::thread_list_lock_);
      MutexLock mu2(self, *Locks::thread_suspend_count_lock_);
```

ART's `thread_list_lock_` is a default `Mutex`,
created without `recursive = true`
([`runtime/base/locks.cc:217-219`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/base/locks.cc#217) and
[`runtime/base/mutex.h:168-179`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/base/mutex.h#168)).
The header says a `Mutex` is not reentrant unless `recursive` is true,
and `Mutex::ExclusiveLock` waits in a futex while the mutex is held
([`runtime/base/mutex.cc:454-500`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/base/mutex.cc#454)):

```cpp
// runtime/base/mutex.cc
void Mutex::ExclusiveLock(Thread* self) {
  // ...
  if (!recursive_ || !IsExclusiveHeld(self)) {
    // ...
      if (futex(state_and_contenders_.Address(), FUTEX_WAIT_PRIVATE, cur_state,
                enable_monitor_timeout_ ? &timeout_ts : nullptr , nullptr, 0) != 0) {
```

The sampling thread is therefore waiting for `thread_list_lock_` while holding that same lock.
No other thread can release it:
the lock is owned by the sampling thread itself,
in the wait shown in the ANR stack.
It also holds `mutator_lock_` exclusively from the outer `ScopedSuspendAll`,
so the app's other threads cannot run or acquire the mutator lock.
The ANR's main thread is in `ConditionVariable::WaitHoldingLocks` inside `GetStringUTFChars`,
and the logcat names tid 12868 as the owner of both locks.

### Why the trace stays empty and the app never runs again

`am profile start` had already opened the trace file with `"w"`,
so it existed empty from the start.
The default flags are 0 (`ProfilerInfo.DEFAULT_FLAGS = 0`),
which select trace format V1
([`core/java/android/app/ProfilerInfo.java:43-45`](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/java/android/app/ProfilerInfo.java#43) and
[`runtime/trace.h:464-465`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.h#464)).
In non-streaming format V1 the trace writer keeps the record bytes in its in-memory buffer
until tracing stops
([`runtime/trace.cc:1687-1690`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1687)):

```cpp
// runtime/trace.cc
if (trace_output_mode_ != TraceOutputMode::kStreaming) {
  // In non-streaming mode we only flush to file at the end, so retain the earlier data. If the
  // buffer is full we don't process any more entries.
  buffer_index = cur_offset_;
```

The header is also kept in memory in that mode,
being written at start only for streaming or format V2
([`runtime/trace.cc:1044-1048`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1044)):

```cpp
// runtime/trace.cc
if (output_mode == TraceOutputMode::kStreaming || trace_format_version_ == Trace::kFormatV2) {
  // Flush the header information to the file. We use a per thread buffer, so
  // it is easier to just write the header information directly to file.
  WriteToFileLocked(buf_.get(), kTraceHeaderLength);
  cur_offset_ = 0;
}
```

In format V1 the file is written only by `FinishTracing`,
and `StopTracing` sets the stop flag and joins the sampling thread before it calls `FinishTracing`
([`runtime/trace.cc:796-819`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#796) and
[`runtime/trace.cc:1201-1209`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1201)):

```cpp
// runtime/trace.cc
the_trace_->stop_tracing_ = true;
// ...
if (sampling_pthread != 0U) {
  CHECK_PTHREAD_CALL(pthread_join, (sampling_pthread, nullptr), "sampling thread shutdown");
}
// ...
if (!WriteToFileLocked(summary.c_str(), summary.length()) ||
    !WriteToFileLocked(buf_.get(), final_offset)) {
```

The sampling thread never reaches the top of its loop again,
so it never observes `stop_tracing_`,
the join never returns,
and the file stays at 0 bytes.
The app cannot answer input because the sampling thread holds the mutator lock exclusively
and waits forever on the thread list lock it already owns.

### Why 500 microseconds hit it and 1000 did not on this input

The source-level trigger is a full per-thread buffer,
not the interval itself:
the deadlock needs `LogMethodTraceEvent` to reach `PrepareBufferForNewEntries` while the sampling
thread is inside `RunSamplingThread`'s `ForEach`.
The buffer holds `512 * 1024` entries per traced thread,
and every stack change between two samples emits an entry or an exit record.
At 500 microseconds Search built its rows with many stack changes in the main thread,
so one thread's buffer filled during the recording.
At 1000 and 2000 microseconds the same input gave fewer samples and fewer emitted events,
so the one recording at each interval did not fill a per-thread buffer before it was stopped;
the traces written at stop were 3,065,235 bytes at 1000 microseconds and 2,133,842 bytes at 2000 microseconds.
At 500 microseconds the start recording and the two list recordings were short or changed fewer frames,
and their traces were written whole in two of two runs.

This is an inference from the interval and the code,
not a measurement of the per-thread entry count:
the ANR and logcat do not record which thread's buffer filled.
A guess is that it was the main thread,
which was inside `RenderNode.create` while Search built rows.
The source settles that any non-streaming sampling recording deadlocks
when any traced thread's per-thread buffer fills,
whatever the interval.

The exact ART commit on the tablet is not settled by the report.
The ANR header's `Build:` line carries the stock Android 10 fingerprint
`samsung/gts4lwifixx/gts4lwifi:10/QP1A.190711.020/T830XXU5CVG2`,
while the same logcat's Play Store request names Android 17 build `CP2A.260605.016`
(`platformVersionRelease=17,model=SM-T830,buildId=CP2A.260605.016`),
and the music player's Android README also names Android 17.
The stack's `TraceWriter` symbols and `SuspendAllInternal(Thread*, SuspendReason)` signature match `android17-release`;
the `android10-release` branch has neither `TraceWriter` nor that signature.
The build ID is not an AOSP commit,
so `android17-release` at the commit named under "Root cause" is the nearest source read here.

## Verification

The version under test was `dev.monochromatic.musicplayer` 20106 (`0.2.1-alpha.6`)
on the Samsung Galaxy Tab S4 (Snapdragon 835),
Android 17 build `CP2A.260605.016`.
The recording command came from our baseline-profile recorder
[`package/music-player/android-app/bin/record-baseline-profile.ts:138`](package/music-player/android-app/bin/record-baseline-profile.ts#L138),
which passes the interval to:

```sh
# the command the recorder sends to the tablet, with the interval under test
adb shell am profile start --sampling 500 dev.monochromatic.musicplayer /data/local/tmp/musicplayer-profile-search.hrf
adb shell am profile stop dev.monochromatic.musicplayer
```

The input was the same in every recording:
open the app with an indexed library,
open Search,
type one letter so Search built its rows,
and drive the Search list,
then stop the recording.
The measurements on 2027-01-02 were:

### Patterns that work

- `1000` microseconds,
  Search rows:
  one recording,
  no stop,
  trace written whole at 3,065,235 bytes.
- `2000` microseconds,
  Search rows:
  one recording,
  no stop,
  trace written whole at 2,133,842 bytes.
- No recorder:
  no stop in four runs,
  two with the old app and two with the new app.
- `500` microseconds,
  a start and scrolling the folder list and the song list:
  traces written whole in two of two runs.

Only one recording was made at 1000 and one at 2000 microseconds,
so those two results show the measured input only,
not that any recording at those intervals always finishes.

### Patterns that fail

- `500` microseconds,
  Search rows:
  the app stopped answering in four of four recordings,
  and the trace file stayed at 0 bytes.

### Checks for this page

The source links in "Root cause" were opened in `agent-browser` and each landed on the quoted lines
at the commit pinned in the URL.
Every repository path named on this page exists in the worktree.
`monochromatic-lint` reports no finding for this page.
No device or emulator was used for this page;
the tablet measurements are the 2027-01-02 review.

## Verified workarounds

Use 1000 microseconds in the recorder,
as [`package/music-player/android-app/bin/record-baseline-profile.ts:138`](package/music-player/android-app/bin/record-baseline-profile.ts#L138)
does (`SAMPLING_MICROSECONDS = 1000`),
and keep the recorder's wait for the trace to be written,
which raises after its 60-second deadline when no trace appears
([`package/music-player/android-app/bin/record-baseline-profile.ts:153`](package/music-player/android-app/bin/record-baseline-profile.ts#L153)).
On the measured Search input the trace was written whole at 1000 microseconds.

Tradeoffs:
1000 microseconds samples half as often as 500,
so methods shorter than the sampling interval or stack changes between samples are missed;
one recording of each interval is evidence for this input only;
and the deadlock is not removed.
Any non-streaming recording at 1000 microseconds whose per-thread buffer fills still hangs in
`PrepareBufferForNewEntries` to `FlushAllThreadBuffers`,
so keep each recording short and stop it promptly.
The 60-second deadline can report the hang but cannot recover the frozen app.

### Source-only option, not verified on the tablet

Passing `--streaming` to `am profile start` makes `streamingOutput` true,
so `VMDebug_startMethodTracingFd` chooses `TraceOutputMode::kStreaming`.
In that mode `PrepareBufferForNewEntries` calls `FlushBuffer` on the thread's own buffer
and does not call `FlushAllThreadBuffers`
([`runtime/trace.cc:1462-1467`](https://android.googlesource.com/platform/art/+/b753cf97923c3695338d21466fa14c57b480a59a/runtime/trace.cc#1462)),
so this deadlock path is not reached.
This was read from source only and was not measured on the tablet;
the tradeoff is that streaming writes the trace while recording and changes how the output is produced,
and our recorder does not use it.

## What does not work

- Waiting for the Search trace to appear after `am profile stop`:
  in non-streaming format V1 the file is written only by `FinishTracing`,
  after `StopTracing` joins the sampling thread,
  and that join never returns.
  The recorder's old comment that the Search trace was still empty three seconds after its recording
  had stopped was wrong;
  commit `86a2a7c77fe` already changed it to say the wait belongs to a recorder
  that hangs.
  The recording had not stopped;
  the app was in the deadlock.
- Treating 1000 microseconds as a general fix:
  the source deadlocks on a full per-thread buffer,
  not on a 500-microsecond interval,
  so 1000 only avoids filling the buffer on the measured input.

## Upstream filing decision

Nothing was filed.
The project's owner decides whether anything is filed.
A filing would put the poster's account in front of AOSP's issue tracker and its moderation,
and that risk is the poster's.

`.out-of-scope/` has no entry for AOSP or ART;
its files are listed and none names this area.
One web search on 2027-01-02 for
`AOSP ART sampling profiler deadlock FlushAllThreadBuffers SuspendAll thread_list_lock_ am profile start --sampling`
found no matching report.
A full AOSP tracker duplicate search,
its contribution policy and work-in-progress check were not run,
because nothing is filed.
No readiness check and no ART prototype were made.

The six-constraint check reads:

1.  Upstream's fault:
    yes,
    the deadlock is in AOSP ART's `runtime/trace.cc` and `runtime/thread_list.cc`,
    with `runtime/base/mutex.cc` confirming the non-recursive wait.
2.  Can upstream fix it:
    yes,
    the code can avoid taking a second suspension or re-locking `thread_list_lock_` while the
    sampling thread already holds it;
    no fix was prototyped here.
3.  Supporting this use case:
    yes,
    `am profile start --sampling` is a documented shell command,
    and the logs show it was used on a foreground app.
4.  Would upstream welcome a contribution:
    not checked;
    no contribution policy or issue-template read was made.
5.  Will upstream likely fix it:
    not checked;
    `main` at commit `6484611fd45e` still has the same lock order,
    but no tracker history or maintainer signal was read.
6.  Minimal fix prototyped:
    no;
    the brief scopes this run to one page,
    nothing is filed,
    and no ART prototype was built or run.

Because constraint 6 is not met and the owner decides filing,
this page makes no filing recommendation.
