/**
 C source part of the Windows guest starter that reads and rewrites a copied bundle property list with the machine identity.

 @module
 */

//region Starter source

/**
 C source part of the Windows guest starter that reads and rewrites a copied bundle property list with the machine identity.
 */
export const WINDOWS_GUEST_QEMU_STARTER_IDENTITY_C_SOURCE: string = String.raw`#include <CoreFoundation/CoreFoundation.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <time.h>
#include <unistd.h>

#define UTM_QEMU_FRAMEWORK "/Applications/UTM.app/Contents/Frameworks/qemu-aarch64-softmmu.framework/qemu-aarch64-softmmu"
#define UTM_QEMU_RESOURCES "/Applications/UTM.app/Contents/Resources/qemu"

static atomic_int main_returned = 0;
static atomic_int stop_sent = 0;
static atomic_int remove_folder_after_stop = 0;
static char monitor_socket_path[4096];
static char bundle_parent_folder[4096];

static void fail(const char *message) {
    fprintf(stderr, "%s\n", message);
    exit(1);
}

static CFPropertyListRef readPlist(const char *bundle) {
    char path[4096];
    snprintf(path, sizeof(path), "%s/config.plist", bundle);
    CFURLRef url = CFURLCreateFromFileSystemRepresentation(kCFAllocatorDefault, (const UInt8 *)path, (CFIndex)strlen(path), false);
    if (url == NULL) fail("config.plist path invalid");
    CFReadStreamRef stream = CFReadStreamCreateWithFile(kCFAllocatorDefault, url);
    CFRelease(url);
    if (stream == NULL) fail("config.plist stream failed");
    if (!CFReadStreamOpen(stream)) {
        CFRelease(stream);
        fail("config.plist cannot be opened");
    }
    CFErrorRef error = NULL;
    CFPropertyListRef plist = CFPropertyListCreateWithStream(kCFAllocatorDefault, stream, 0, kCFPropertyListImmutable, NULL, &error);
    CFReadStreamClose(stream);
    CFRelease(stream);
    if (plist == NULL) fail("config.plist is not a property list");
    return plist;
}

static void writePlist(const char *bundle, CFPropertyListRef plist) {
    char path[4096];
    char temp[4096];
    snprintf(path, sizeof(path), "%s/config.plist", bundle);
    snprintf(temp, sizeof(temp), "%s/config.plist.tmp.%d", bundle, (int)getpid());
    CFURLRef url = CFURLCreateFromFileSystemRepresentation(kCFAllocatorDefault, (const UInt8 *)temp, (CFIndex)strlen(temp), false);
    if (url == NULL) fail("config.plist temp path invalid");
    CFWriteStreamRef stream = CFWriteStreamCreateWithFile(kCFAllocatorDefault, url);
    CFRelease(url);
    if (stream == NULL || !CFWriteStreamOpen(stream)) fail("config.plist temp cannot be written");
    if (!CFPropertyListWrite(plist, stream, kCFPropertyListXMLFormat_v1_0, 0, NULL)) fail("config.plist write failed");
    CFWriteStreamClose(stream);
    CFRelease(stream);
    if (rename(temp, path) != 0) fail("config.plist rename failed");
}

static CFMutableDictionaryRef dictOf(CFDictionaryRef parent, CFStringRef key) {
    CFTypeRef value = CFDictionaryGetValue(parent, key);
    if (value == NULL || CFGetTypeID(value) != CFDictionaryGetTypeID()) fail("config.plist is missing a dictionary");
    return (CFMutableDictionaryRef)value;
}

static CFMutableArrayRef arrayOf(CFDictionaryRef parent, CFStringRef key) {
    CFTypeRef value = CFDictionaryGetValue(parent, key);
    if (value == NULL || CFGetTypeID(value) != CFArrayGetTypeID()) fail("config.plist is missing an array");
    return (CFMutableArrayRef)value;
}

static CFStringRef stringOf(CFDictionaryRef parent, CFStringRef key) {
    CFTypeRef value = CFDictionaryGetValue(parent, key);
    if (value == NULL || CFGetTypeID(value) != CFStringGetTypeID()) fail("config.plist is missing a string");
    return (CFStringRef)value;
}

static int intOf(CFDictionaryRef parent, CFStringRef key) {
    CFTypeRef value = CFDictionaryGetValue(parent, key);
    if (value == NULL || CFGetTypeID(value) != CFNumberGetTypeID()) fail("config.plist is missing a number");
    int number = 0;
    if (!CFNumberGetValue((CFNumberRef)value, kCFNumberIntType, &number)) fail("config.plist number invalid");
    return number;
}

static void copyCString(CFStringRef text, char *buffer, size_t size) {
    if (!CFStringGetCString(text, buffer, (CFIndex)size, kCFStringEncodingUTF8)) fail("config.plist string is not UTF-8");
}

static void giveIdentity(const char *bundle, const char *uuid, const char *name, const char *mac, int cpus, int memMiB, const char *diskSerial) {
    CFPropertyListRef readOnly = readPlist(bundle);
    CFMutableDictionaryRef plist = CFPropertyListCreateDeepCopy(kCFAllocatorDefault, readOnly, kCFPropertyListMutableContainersAndLeaves);
    CFRelease(readOnly);
    if (plist == NULL) fail("config.plist cannot be copied");
    CFMutableDictionaryRef information = dictOf(plist, CFSTR("Information"));
    CFMutableDictionaryRef system = dictOf(plist, CFSTR("System"));
    CFMutableArrayRef networks = arrayOf(plist, CFSTR("Network"));
    CFMutableArrayRef drives = arrayOf(plist, CFSTR("Drive"));
    if (CFArrayGetCount(networks) < 1 || CFArrayGetCount(drives) < 1) fail("config.plist has no network or drive");
    CFMutableDictionaryRef network = (CFMutableDictionaryRef)CFArrayGetValueAtIndex(networks, 0);
    CFMutableDictionaryRef drive = (CFMutableDictionaryRef)CFArrayGetValueAtIndex(drives, 0);
    CFStringRef uuidText = CFStringCreateWithCString(kCFAllocatorDefault, uuid, kCFStringEncodingUTF8);
    CFStringRef nameText = CFStringCreateWithCString(kCFAllocatorDefault, name, kCFStringEncodingUTF8);
    CFStringRef macText = CFStringCreateWithCString(kCFAllocatorDefault, mac, kCFStringEncodingUTF8);
    CFStringRef serialText = CFStringCreateWithCString(kCFAllocatorDefault, diskSerial, kCFStringEncodingUTF8);
    CFNumberRef cpusNumber = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &cpus);
    CFNumberRef memoryNumber = CFNumberCreate(kCFAllocatorDefault, kCFNumberIntType, &memMiB);
    if (!uuidText || !nameText || !macText || !serialText || !cpusNumber || !memoryNumber) fail("identity text invalid");
    CFDictionarySetValue(information, CFSTR("UUID"), uuidText);
    CFDictionarySetValue(information, CFSTR("Name"), nameText);
    CFDictionarySetValue(network, CFSTR("MacAddress"), macText);
    CFDictionarySetValue(system, CFSTR("CPUCount"), cpusNumber);
    CFDictionarySetValue(system, CFSTR("MemorySize"), memoryNumber);
    CFDictionarySetValue(drive, CFSTR("Identifier"), serialText);
    writePlist(bundle, plist);
    printf("UUID %s\nMAC %s\n", uuid, mac);
    CFRelease(plist);
    CFRelease(uuidText);
    CFRelease(nameText);
    CFRelease(macText);
    CFRelease(serialText);
    CFRelease(cpusNumber);
    CFRelease(memoryNumber);
}

`;

//endregion Starter source
