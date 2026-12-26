#import <Foundation/Foundation.h>
#import <CoreAudio/CoreAudio.h>

static CFStringRef copyString(AudioObjectID object, AudioObjectPropertySelector selector) {
    AudioObjectPropertyAddress address = { selector, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    CFStringRef value = NULL;
    UInt32 size = sizeof(value);
    if (AudioObjectGetPropertyData(object, &address, 0, NULL, &size, &value) != noErr) return NULL;
    return value;
}

static NSString *stringOf(AudioObjectID object, AudioObjectPropertySelector selector) {
    CFStringRef value = copyString(object, selector);
    if (value == NULL) return @"<none>";
    NSString *text = [(__bridge NSString *)value copy];
    CFRelease(value);
    return text;
}

static AudioDeviceID deviceForUID(NSString *wanted) {
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &address, 0, NULL, &size) != noErr) return 0;
    UInt32 count = size / sizeof(AudioDeviceID);
    AudioDeviceID *devices = malloc(size ? size : 1);
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, &size, devices) != noErr) { free(devices); return 0; }
    AudioDeviceID found = 0;
    for (UInt32 i = 0; i < count; i++) {
        if ([stringOf(devices[i], kAudioDevicePropertyDeviceUID) isEqualToString:wanted]) { found = devices[i]; break; }
    }
    free(devices);
    return found;
}

static UInt32 outputChannels(AudioDeviceID device) {
    AudioObjectPropertyAddress address = { kAudioDevicePropertyStreamConfiguration, kAudioObjectPropertyScopeOutput, kAudioObjectPropertyElementMain };
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(device, &address, 0, NULL, &size) != noErr || size == 0) return 0;
    AudioBufferList *list = malloc(size);
    UInt32 channels = 0;
    if (AudioObjectGetPropertyData(device, &address, 0, NULL, &size, list) == noErr) {
        for (UInt32 i = 0; i < list->mNumberBuffers; i++) channels += list->mBuffers[i].mNumberChannels;
    }
    free(list);
    return channels;
}

static AudioDeviceID defaultOutput(void) {
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    AudioDeviceID device = 0;
    UInt32 size = sizeof(device);
    OSStatus status = AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, &size, &device);
    if (status != noErr) return 0;
    return device;
}

static void listDevices(void) {
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    UInt32 size = 0;
    OSStatus status = AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &address, 0, NULL, &size);
    printf("LIST status=%d count=%u\n", (int)status, size / (UInt32)sizeof(AudioDeviceID));
    if (status != noErr) return;
    UInt32 count = size / sizeof(AudioDeviceID);
    AudioDeviceID *devices = malloc(size ? size : 1);
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, &size, devices) != noErr) { free(devices); return; }
    AudioDeviceID def = defaultOutput();
    for (UInt32 i = 0; i < count; i++) {
        AudioDeviceID d = devices[i];
        AudioObjectPropertyAddress aliveAddress = { kAudioDevicePropertyDeviceIsAlive, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
        UInt32 alive = 99, aliveSize = sizeof(alive);
        OSStatus aliveStatus = AudioObjectGetPropertyData(d, &aliveAddress, 0, NULL, &aliveSize, &alive);
        AudioObjectPropertyAddress rateAddress = { kAudioDevicePropertyNominalSampleRate, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
        Float64 rate = 0; UInt32 rateSize = sizeof(rate);
        AudioObjectGetPropertyData(d, &rateAddress, 0, NULL, &rateSize, &rate);
        AudioObjectPropertyAddress transportAddress = { kAudioDevicePropertyTransportType, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
        UInt32 transport = 0; UInt32 transportSize = sizeof(transport);
        AudioObjectGetPropertyData(d, &transportAddress, 0, NULL, &transportSize, &transport);
        printf("DEVICE id=%u default=%d alive_status=%d alive=%u outch=%u rate=%.0f transport=0x%08x name='%s' uid='%s'\n",
               d, d == def ? 1 : 0, (int)aliveStatus, alive, outputChannels(d), rate, transport,
               [stringOf(d, kAudioObjectPropertyName) UTF8String], [stringOf(d, kAudioDevicePropertyDeviceUID) UTF8String]);
    }
    free(devices);
}

static NSString *audioKey(const char *name) { return [NSString stringWithUTF8String:name]; }

static int createAggregate(NSString *name, NSString *uid, NSString *subuid) {
    NSMutableDictionary *subDevice = [NSMutableDictionary dictionary];
    subDevice[audioKey(kAudioSubDeviceUIDKey)] = subuid;
    subDevice[audioKey(kAudioSubDeviceDriftCompensationKey)] = @NO;
    NSArray *subDevices = @[ subDevice ];
    NSMutableDictionary *description = [NSMutableDictionary dictionary];
    description[audioKey(kAudioAggregateDeviceNameKey)] = name;
    description[audioKey(kAudioAggregateDeviceUIDKey)] = uid;
    description[audioKey(kAudioAggregateDeviceIsPrivateKey)] = @NO;
    description[audioKey(kAudioAggregateDeviceIsStackedKey)] = @NO;
    description[audioKey(kAudioAggregateDeviceSubDeviceListKey)] = subDevices;
    description[audioKey(kAudioAggregateDeviceMainSubDeviceKey)] = subuid;
    description[audioKey(kAudioAggregateDeviceClockDeviceKey)] = subuid;
    AudioDeviceID created = 0;
    OSStatus status = AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)description, &created);
    printf("CREATE status=%d id=%u name='%s' uid='%s' sub='%s'\n", (int)status, created, name.UTF8String, uid.UTF8String, subuid.UTF8String);
    return status == noErr ? 0 : 1;
}

static int destroyAggregate(NSString *uid) {
    AudioDeviceID d = deviceForUID(uid);
    if (d == 0) { printf("DESTROY device not found uid='%s'\n", uid.UTF8String); return 1; }
    OSStatus status = AudioHardwareDestroyAggregateDevice(d);
    printf("DESTROY status=%d id=%u uid='%s'\n", (int)status, d, uid.UTF8String);
    return status == noErr ? 0 : 1;
}

static int setDefault(NSString *uid) {
    AudioDeviceID d = deviceForUID(uid);
    if (d == 0) { printf("SET_DEFAULT device not found uid='%s'\n", uid.UTF8String); return 1; }
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    OSStatus status = AudioObjectSetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, sizeof(d), &d);
    printf("SET_DEFAULT status=%d id=%u uid='%s'\n", (int)status, d, uid.UTF8String);
    return status == noErr ? 0 : 1;
}

static int uidForName(NSString *name) {
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDevices, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    UInt32 size = 0;
    if (AudioObjectGetPropertyDataSize(kAudioObjectSystemObject, &address, 0, NULL, &size) != noErr) return 1;
    UInt32 count = size / sizeof(AudioDeviceID);
    AudioDeviceID *devices = malloc(size ? size : 1);
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, &size, devices) != noErr) { free(devices); return 1; }
    for (UInt32 i = 0; i < count; i++) {
        if ([stringOf(devices[i], kAudioObjectPropertyName) isEqualToString:name] && outputChannels(devices[i]) > 0) {
            printf("%s\n", [stringOf(devices[i], kAudioDevicePropertyDeviceUID) UTF8String]);
            free(devices);
            return 0;
        }
    }
    free(devices);
    return 1;
}

static int defaultUid(void) {
    AudioDeviceID d = defaultOutput();
    if (d == 0) return 1;
    printf("%s\n", [stringOf(d, kAudioDevicePropertyDeviceUID) UTF8String]);
    return 0;
}

static int setDefaultNone(void) {
    AudioDeviceID d = kAudioObjectUnknown;
    AudioObjectPropertyAddress address = { kAudioHardwarePropertyDefaultOutputDevice, kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyElementMain };
    OSStatus status = AudioObjectSetPropertyData(kAudioObjectSystemObject, &address, 0, NULL, sizeof(d), &d);
    printf("SET_DEFAULT_NONE status=%d\n", (int)status);
    return status == noErr ? 0 : 1;
}

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc < 2) { printf("usage: audio_probe list|create|destroy|set-default|default|uid-for-name|default-uid|set-default-none\n"); return 2; }
        NSString *command = @(argv[1]);
        if ([command isEqualToString:@"list"]) { listDevices(); return 0; }
        if ([command isEqualToString:@"create"] && argc >= 5) return createAggregate(@(argv[2]), @(argv[3]), @(argv[4]));
        if ([command isEqualToString:@"destroy"] && argc >= 3) return destroyAggregate(@(argv[2]));
        if ([command isEqualToString:@"set-default"] && argc >= 3) return setDefault(@(argv[2]));
        if ([command isEqualToString:@"default"]) { AudioDeviceID d = defaultOutput(); printf("DEFAULT id=%u name='%s' uid='%s'\n", d, [stringOf(d, kAudioObjectPropertyName) UTF8String], [stringOf(d, kAudioDevicePropertyDeviceUID) UTF8String]); return 0; }
        if ([command isEqualToString:@"uid-for-name"] && argc >= 3) return uidForName(@(argv[2]));
        if ([command isEqualToString:@"default-uid"]) return defaultUid();
        if ([command isEqualToString:@"set-default-none"]) return setDefaultNone();
        printf("unknown command\n");
        return 2;
    }
}
