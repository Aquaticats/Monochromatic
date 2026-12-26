#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayer.h>

static const char *state_name(MPNowPlayingPlaybackState state) {
    switch (state) {
        case MPNowPlayingPlaybackStatePlaying: return "playing";
        case MPNowPlayingPlaybackStatePaused: return "paused";
        case MPNowPlayingPlaybackStateStopped: return "stopped";
        default: return "unknown";
    }
}

__attribute__((constructor)) static void begin(void) {
    unsetenv("DYLD_INSERT_LIBRARIES");
    [NSThread detachNewThreadWithBlock:^{
        MPNowPlayingPlaybackState last_state = (MPNowPlayingPlaybackState)99;
        NSString *last_title = nil;
        double last_position = -99;
        for (int i = 0; i < 7200; i++) {
            @autoreleasepool {
                MPNowPlayingInfoCenter *center = MPNowPlayingInfoCenter.defaultCenter;
                NSDictionary *info = center.nowPlayingInfo;
                MPNowPlayingPlaybackState state = center.playbackState;
                NSString *title = info ? [info[MPMediaItemPropertyTitle] description] : nil;
                double position = info ? [info[MPNowPlayingInfoPropertyElapsedPlaybackTime] doubleValue] : -1;
                int moved = (position - last_position >= 0.5) || (last_position - position >= 0.5);
                if (state != last_state || ![title isEqual:last_title] || (state == MPNowPlayingPlaybackStatePlaying && moved)) {
                    fprintf(stderr, "NOW_PLAYING state=%s rate=%.1f position=%.2f title='%s'\n",
                            state_name(state),
                            info ? [info[MPNowPlayingInfoPropertyPlaybackRate] doubleValue] : 0.0,
                            position, title ? title.UTF8String : "none");
                    fflush(stderr);
                    last_state = state;
                    last_title = [title copy];
                    last_position = position;
                }
            }
            usleep(100000);
        }
    }];
}
