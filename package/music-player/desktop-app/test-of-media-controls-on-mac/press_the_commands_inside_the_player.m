// A test program for a Mac, loaded into the player's own process with DYLD_INSERT_LIBRARIES.
// It calls the handlers the player registered with MPRemoteCommandCenter and prints what
// MPNowPlayingInfoCenter holds after each, so nobody presses a key or looks at the screen.
// The player's window is made invisible, unfocusable and click-through, and the app never becomes active.
// The package's README says how to build and run it.
//
// It uses private selectors of MediaPlayer (invokeCommandWithEvent:completion:,
// newCommandEventWithPositionTime:), seen on macOS 27.2.1; it is a test, the player uses neither.
#import <AppKit/AppKit.h>
#import <MediaPlayer/MediaPlayer.h>
#import <mach/mach.h>
#import <objc/message.h>
#import <objc/runtime.h>
#import <pthread.h>

static double started;
static double now(void) { return CFAbsoluteTimeGetCurrent() - started; }
#define SAY(...) do { printf("%7.2f ", now()); printf(__VA_ARGS__); printf("\n"); fflush(stdout); } while (0)

// ---- The window stays off the person's screen ----

static void make_unseen(NSWindow *window) {
  window.alphaValue = 0.0;
  window.ignoresMouseEvents = YES;
  window.hasShadow = NO;
}
static void unseen_order_front(NSWindow *self, SEL _cmd, id sender) {
  make_unseen(self);
  static int said;
  if (!said++) SAY("the window is ordered in (invisible)");
  [self orderBack:sender];
}
static void unseen_order_front_regardless(NSWindow *self, SEL _cmd) { unseen_order_front(self, _cmd, nil); }
static BOOL (*real_policy)(id, SEL, NSInteger);
static BOOL accessory_policy(id self, SEL _cmd, NSInteger policy) {
  return real_policy(self, _cmd, NSApplicationActivationPolicyAccessory);
}
static void never_activate(id self, SEL _cmd, BOOL ignoring) {}
static void never_activate_plain(id self, SEL _cmd) {}

static void replace(Class of, SEL what, IMP with) {
  Method method = class_getInstanceMethod(of, what);
  if (method) method_setImplementation(method, with);
}
static void keep_off_the_screen(void) {
  replace([NSWindow class], @selector(makeKeyAndOrderFront:), (IMP)unseen_order_front);
  replace([NSWindow class], @selector(orderFront:), (IMP)unseen_order_front);
  replace([NSWindow class], @selector(orderFrontRegardless), (IMP)unseen_order_front_regardless);
  Method policy = class_getInstanceMethod([NSApplication class], @selector(setActivationPolicy:));
  real_policy = (void *)method_setImplementation(policy, (IMP)accessory_policy);
  replace([NSApplication class], @selector(activateIgnoringOtherApps:), (IMP)never_activate);
  replace([NSApplication class], @selector(activate), (IMP)never_activate_plain);
}

// ---- What the system holds ----

static void on_main(dispatch_block_t block) { dispatch_sync(dispatch_get_main_queue(), block); }
static void rest(double seconds) { [NSThread sleepForTimeInterval:seconds]; }

static const char *state_name(MPNowPlayingPlaybackState state) {
  switch (state) {
    case MPNowPlayingPlaybackStatePlaying: return "playing";
    case MPNowPlayingPlaybackStatePaused: return "paused";
    case MPNowPlayingPlaybackStateStopped: return "stopped";
    default: return "unknown";
  }
}
static void show(const char *after) {
  on_main(^{
    MPNowPlayingInfoCenter *center = MPNowPlayingInfoCenter.defaultCenter;
    NSDictionary *info = center.nowPlayingInfo;
    if (!info) {
      SAY("[%s] info=none state=%s", after, state_name(center.playbackState));
      return;
    }
    SAY("[%s] title='%s' artist='%s' length=%.1f position=%.1f rate=%.1f state=%s", after,
        [info[MPMediaItemPropertyTitle] description].UTF8String,
        [info[MPMediaItemPropertyArtist] description].UTF8String,
        [info[MPMediaItemPropertyPlaybackDuration] doubleValue],
        [info[MPNowPlayingInfoPropertyElapsedPlaybackTime] doubleValue],
        [info[MPNowPlayingInfoPropertyPlaybackRate] doubleValue], state_name(center.playbackState));
  });
}

// ---- Calling the registered handlers ----

static MPRemoteCommand *command_named(NSString *name) {
  MPRemoteCommandCenter *center = MPRemoteCommandCenter.sharedCommandCenter;
  if ([name isEqual:@"play"]) return center.playCommand;
  if ([name isEqual:@"pause"]) return center.pauseCommand;
  if ([name isEqual:@"toggle"]) return center.togglePlayPauseCommand;
  if ([name isEqual:@"next"]) return center.nextTrackCommand;
  if ([name isEqual:@"previous"]) return center.previousTrackCommand;
  if ([name isEqual:@"stop"]) return center.stopCommand;
  return center.changePlaybackPositionCommand;
}
static void invoke(MPRemoteCommand *command, id event) {
  SEL selector = NSSelectorFromString(@"invokeCommandWithEvent:completion:");
  ((void (*)(id, SEL, id, id))objc_msgSend)(command, selector, event, ^{});
}
static void press(NSString *name) {
  on_main(^{
    MPRemoteCommand *command = command_named(name);
    SEL make = NSSelectorFromString(@"initWithCommand:mediaRemoteType:options:");
    id event = ((id (*)(id, SEL, id, unsigned, id))objc_msgSend)([MPRemoteCommandEvent alloc], make, command, 0, nil);
    SAY("press %s (enabled=%d)", name.UTF8String, command.enabled);
    invoke(command, event);
  });
  rest(0.8);
  show(name.UTF8String);
}
static void seek(double seconds) {
  on_main(^{
    MPRemoteCommand *command = command_named(@"position");
    SEL make = NSSelectorFromString(@"newCommandEventWithPositionTime:");
    id event = ((id (*)(id, SEL, double))objc_msgSend)(command, make, seconds);
    SAY("seek to %g (enabled=%d)", seconds, command.enabled);
    invoke(command, event);
  });
  rest(0.8);
  show([NSString stringWithFormat:@"seek %g", seconds].UTF8String);
}

// ---- What does not happen ----

// CPU time, in microseconds, that the threads of this name have used.
static long long cpu_of_thread(const char *wanted) {
  thread_act_array_t threads;
  mach_msg_type_number_t count;
  long long used = -1;
  if (task_threads(mach_task_self(), &threads, &count) != KERN_SUCCESS) return used;
  for (mach_msg_type_number_t i = 0; i < count; i++) {
    char name[64] = {0};
    pthread_t thread = pthread_from_mach_thread_np(threads[i]);
    if (!thread || pthread_getname_np(thread, name, sizeof name) || strcmp(name, wanted)) continue;
    thread_basic_info_data_t info;
    mach_msg_type_number_t size = THREAD_BASIC_INFO_COUNT;
    if (thread_info(threads[i], THREAD_BASIC_INFO, (thread_info_t)&info, &size) == KERN_SUCCESS) {
      used = (info.user_time.seconds + info.system_time.seconds) * 1000000LL + info.user_time.microseconds +
             info.system_time.microseconds;
    }
  }
  return used;
}
// Puts a position no track has where the center holds the position, waits, and counts how often the player wrote
// there again: every telling of the player writes the position, while it keeps other keys it finds.
// With a position in control_seek, that seek is pressed after a second, so the count is shown able to see a write.
static void watch(const char *what, double seconds, double control_seek) {
  static const double mark = 7777.0;
  on_main(^{
    NSMutableDictionary *info = [MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo mutableCopy];
    info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = @(mark);
    MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo = info;
  });
  long long before = cpu_of_thread("media-controls");
  int rewrites = 0;
  for (int i = 0; i < (int)(seconds * 10); i++) {
    rest(0.1);
    if (i == 10 && control_seek > 0) {
      on_main(^{
        MPRemoteCommand *command = command_named(@"position");
        SEL make = NSSelectorFromString(@"newCommandEventWithPositionTime:");
        invoke(command, ((id (*)(id, SEL, double))objc_msgSend)(command, make, control_seek));
      });
    }
    __block BOOL gone = NO;
    on_main(^{
      NSMutableDictionary *info = [MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo mutableCopy];
      gone = info && [info[MPNowPlayingInfoPropertyElapsedPlaybackTime] doubleValue] != mark;
      if (gone) {
        info[MPNowPlayingInfoPropertyElapsedPlaybackTime] = @(mark);
        MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo = info;
      }
    });
    rewrites += gone;
  }
  SAY("watched %s for %g s: rewrites=%d, CPU of the media-controls thread %lld us -> %lld us", what, seconds,
      rewrites, before, cpu_of_thread("media-controls"));
}

static void who_am_i(void) {
  on_main(^{
    NSRunningApplication *app = NSRunningApplication.currentApplication;
    NSString *declared = NSBundle.mainBundle.infoDictionary[@"CFBundleIconFile"];
    NSString *path = declared ? [NSBundle.mainBundle pathForResource:declared.stringByDeletingPathExtension
                                                              ofType:@"icns"] : nil;
    NSImage *icon = path ? [[NSImage alloc] initWithContentsOfFile:path] : nil;
    SAY("name='%s' bundle='%s' declared icon='%s', which loads with %lu pictures", app.localizedName.UTF8String,
        app.bundleIdentifier.UTF8String, declared.UTF8String ?: "none", (unsigned long)icon.representations.count);
  });
}
static void close_the_window(void) {
  on_main(^{
    for (NSWindow *window in NSApp.windows) {
      if (window.visible) {
        SAY("closing the window");
        [window performClose:nil];
      }
    }
  });
}
static void at_exit(void) {
  NSDictionary *info = MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo;
  SAY("the process exits; info=%s", info ? "still set" : "none");
}

// ---- The script, chosen by MP_PRESS ----

static void script(void) {
  NSString *which = @(getenv("MP_PRESS"));
  // A main queue nobody runs would block here for ever.
  alarm(90);
  dispatch_async(dispatch_get_main_queue(), ^{ SAY("the main queue runs"); });
  rest(5);
  who_am_i();
  show("start");
  if ([which isEqual:@"commands"]) {
    press(@"play");
    watch("playing", 8, 0);
    watch("playing, with a seek to 30 as the control of the count", 3, 30);
    show("after watching");
    seek(12);
    press(@"pause");
    watch("paused", 8, 0);
    press(@"toggle");
    press(@"toggle");
    press(@"next");
    press(@"next");
    press(@"previous");
    press(@"play");
    press(@"stop");
    seek(7);
    seek(100000);
    press(@"play");
    press(@"pause");
  }
  if ([which isEqual:@"restored"]) {
    watch("restored and paused", 5, 0);
    rest(3);
    show("waiting");
  }
  if ([which isEqual:@"identity"]) {
    press(@"play");
    rest(5);
    show("still playing");
  }
  // The player is ended while it plays, so nothing of it takes its entry down.
  if ([which isEqual:@"killed"]) {
    press(@"play");
    rest(5);
    SAY("ending the process without a word");
    raise(SIGKILL);
  }
  if ([which isEqual:@"negative"] || [which isEqual:@"nan"] || [which isEqual:@"huge"] || [which isEqual:@"infinite"]) {
    double asked = [which isEqual:@"negative"] ? -1.0 : [which isEqual:@"nan"] ? NAN : [which isEqual:@"huge"] ? 1e300 : INFINITY;
    press(@"play");
    seek(asked);
    rest(1);
    SAY("the player is still here");
    press(@"pause");
  }
  close_the_window();
  rest(10);
  SAY("the window was closed 10 s ago and the process is still here");
}

__attribute__((constructor)) static void begin(void) {
  if (!getenv("MP_PRESS")) return;
  unsetenv("DYLD_INSERT_LIBRARIES");
  started = CFAbsoluteTimeGetCurrent();
  keep_off_the_screen();
  atexit(at_exit);
  [NSThread detachNewThreadWithBlock:^{ script(); }];
}
