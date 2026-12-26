/**
 Source of the small C program that drives UTM's own QEMU for a Windows for
 Arm bundle on the Mac: `reid` rewrites a copied bundle's UTM identity, name,
 hardware address, size and disk serial, and `run` starts QEMU from the
 bundle's own disk and firmware variable store, holds the attempt folder with
 a lock, watches its deadline and stops the guest when it is reached.

 @module
 */

//region Starter source

/**
 C source of the Windows guest starter. It loads UTM's `qemu-aarch64-softmmu`
 framework and calls `qemu_init`, `qemu_main_loop` and `qemu_cleanup`. It is
 built and ad hoc signed with the hypervisor entitlement on the Mac.

 Every copy gets its own UTM UUID, display name, hardware address, disk serial,
 port, key and firmware variable store (`Data/efi_vars.fd` inside its copied
 bundle), and any TPM state a base carries would live inside that copied bundle
 too, so no two copies share a writable identity file. The kept base carries
 `QEMU.TPMDevice` false and no TPM state; the starter refuses a base that turns
 it on until it can start swtpm per copy. The Windows host name, SID, machine
 GUID and SSH host keys stay as in the base because renaming Windows costs a
 restart; that is enough for throwaway machines because the host runs one
 machine at a time and each copy is destroyed after use.
 */
export const WINDOWS_GUEST_QEMU_STARTER_C_SOURCE: string = String.raw`#include <CoreFoundation/CoreFoundation.h>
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

static void monitorCommand(const char *path, const char *command) {
    int fd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (fd < 0) return;
    struct sockaddr_un address;
    memset(&address, 0, sizeof(address));
    address.sun_family = AF_UNIX;
    if (strlen(path) >= sizeof(address.sun_path)) {
        close(fd);
        return;
    }
    strcpy(address.sun_path, path);
    if (connect(fd, (struct sockaddr *)&address, sizeof(address)) == 0) {
        size_t length = strlen(command);
        ssize_t written = write(fd, command, length);
        (void)written;
    }
    close(fd);
}

static void requestStop(int removeFolder) {
    int expected = 0;
    if (!atomic_compare_exchange_strong(&stop_sent, &expected, 1)) return;
    if (removeFolder) atomic_store(&remove_folder_after_stop, 1);
    printf("STOPPING\n");
    fflush(stdout);
    monitorCommand(monitor_socket_path, "system_powerdown\n");
    for (int tick = 0; tick < 300; tick += 1) {
        if (atomic_load(&main_returned)) return;
        struct timespec pause = { 0, 100000000 };
        nanosleep(&pause, NULL);
    }
    if (atomic_load(&main_returned)) return;
    printf("FORCED_STOP\n");
    fflush(stdout);
    monitorCommand(monitor_socket_path, "quit\n");
}

static void *deadlineThread(void *argument) {
    double deadline = *(double *)argument;
    free(argument);
    for (;;) {
        if (atomic_load(&main_returned)) return NULL;
        struct timespec now = { 0, 0 };
        clock_gettime(CLOCK_REALTIME, &now);
        double seconds = (double)now.tv_sec + ((double)now.tv_nsec / 1000000000.0);
        if (seconds >= deadline) break;
        double left = deadline - seconds;
        if (left > 0.2) left = 0.2;
        struct timespec pause = { (time_t)left, (long)((left - (double)(time_t)left) * 1000000000.0) };
        nanosleep(&pause, NULL);
    }
    printf("DEADLINE\n");
    fflush(stdout);
    requestStop(1);
    return NULL;
}

static void *signalThread(void *argument) {
    (void)argument;
    sigset_t set;
    sigemptyset(&set);
    sigaddset(&set, SIGTERM);
    sigaddset(&set, SIGINT);
    int signalNumber = 0;
    for (;;) {
        if (sigwait(&set, &signalNumber) != 0) continue;
        requestStop(0);
        if (atomic_load(&main_returned)) return NULL;
    }
}

static void removeFolder(const char *folder) {
    char command[8192];
    if (strlen(folder) > sizeof(command) - 32) return;
    snprintf(command, sizeof(command), "rm -rf -- '%s'", folder);
    int ignored = system(command);
    (void)ignored;
}

static void runBundle(const char *bundle, int port, double *deadline) {
    CFPropertyListRef readOnly = readPlist(bundle);
    CFMutableDictionaryRef plist = (CFMutableDictionaryRef)readOnly;
    CFMutableDictionaryRef information = dictOf(plist, CFSTR("Information"));
    CFMutableDictionaryRef system = dictOf(plist, CFSTR("System"));
    CFMutableDictionaryRef qemu = dictOf(plist, CFSTR("QEMU"));
    CFMutableArrayRef networks = arrayOf(plist, CFSTR("Network"));
    CFMutableArrayRef drives = arrayOf(plist, CFSTR("Drive"));
    if (CFArrayGetCount(networks) < 1 || CFArrayGetCount(drives) < 1) fail("config.plist has no network or drive");
    CFDictionaryRef network = (CFDictionaryRef)CFArrayGetValueAtIndex(networks, 0);
    CFDictionaryRef drive = (CFDictionaryRef)CFArrayGetValueAtIndex(drives, 0);
    char uuid[256];
    char name[1024];
    char mac[256];
    char imageName[1024];
    char diskSerial[256];
    copyCString(stringOf(information, CFSTR("UUID")), uuid, sizeof(uuid));
    copyCString(stringOf(information, CFSTR("Name")), name, sizeof(name));
    copyCString(stringOf(network, CFSTR("MacAddress")), mac, sizeof(mac));
    copyCString(stringOf(drive, CFSTR("ImageName")), imageName, sizeof(imageName));
    copyCString(stringOf(drive, CFSTR("Identifier")), diskSerial, sizeof(diskSerial));
    int cpus = intOf(system, CFSTR("CPUCount"));
    int memMiB = intOf(system, CFSTR("MemorySize"));
    int tpmDevice = 0;
    CFTypeRef tpmValue = CFDictionaryGetValue(qemu, CFSTR("TPMDevice"));
    if (tpmValue != NULL && CFGetTypeID(tpmValue) == CFBooleanGetTypeID()) tpmDevice = CFBooleanGetValue((CFBooleanRef)tpmValue);
    CFRelease(plist);

    char folder[4096];
    strncpy(folder, bundle, sizeof(folder) - 1);
    folder[sizeof(folder) - 1] = '\0';
    char *slash = strrchr(folder, '/');
    if (slash == NULL) fail("bundle path has no folder");
    *slash = '\0';
    strncpy(bundle_parent_folder, folder, sizeof(bundle_parent_folder) - 1);

    char lockPath[4096];
    snprintf(lockPath, sizeof(lockPath), "%s/.starter.lock", folder);
    int lockFd = open(lockPath, O_CREAT | O_RDWR, 0600);
    if (lockFd < 0) fail("could not open the starter lock");
    if (flock(lockFd, LOCK_EX | LOCK_NB) != 0) fail("another starter holds this machine's folder");
    snprintf(monitor_socket_path, sizeof(monitor_socket_path), "%s/monitor.sock", folder);

    char diskPath[4096];
    char efiVarsPath[4096];
    char firmwarePath[4096];
    snprintf(diskPath, sizeof(diskPath), "%s/Data/%s", bundle, imageName);
    snprintf(efiVarsPath, sizeof(efiVarsPath), "%s/Data/efi_vars.fd", bundle);
    snprintf(firmwarePath, sizeof(firmwarePath), "%s/edk2-aarch64-code.fd", bundle_parent_folder);

    char smp[128];
    snprintf(smp, sizeof(smp), "cpus=%d,sockets=1,cores=%d,threads=1", cpus, cpus);
    char memory[64];
    snprintf(memory, sizeof(memory), "%d", memMiB);
    char machine[256];
    snprintf(machine, sizeof(machine), "virt,gic-version=3");
    char netdev[256];
    snprintf(netdev, sizeof(netdev), "user,id=net0,hostfwd=tcp:127.0.0.1:%d-:22", port);
    char netDevice[512];
    snprintf(netDevice, sizeof(netDevice), "virtio-net-pci,mac=%s,netdev=net0", mac);
    char nvmeDevice[512];
    snprintf(nvmeDevice, sizeof(nvmeDevice), "nvme,drive=driveDisk,serial=%s,bootindex=1", diskSerial);
    char diskDrive[4096];
    snprintf(diskDrive, sizeof(diskDrive), "if=none,media=disk,id=driveDisk,file.filename=%s,discard=unmap,detect-zeroes=unmap", diskPath);
    char firmwareDrive[4096];
    snprintf(firmwareDrive, sizeof(firmwareDrive), "if=pflash,format=raw,unit=0,file.filename=%s,file.locking=off,readonly=on", firmwarePath);
    char varsDrive[4096];
    snprintf(varsDrive, sizeof(varsDrive), "if=pflash,unit=1,file.filename=%s,file.locking=off", efiVarsPath);
    char monitorArg[4096];
    snprintf(monitorArg, sizeof(monitorArg), "unix:%s,server=on,wait=off", monitor_socket_path);

    const char *arguments[128];
    int count = 0;
    arguments[count++] = "qemu-system-aarch64";
    arguments[count++] = "-L";
    arguments[count++] = UTM_QEMU_RESOURCES;
    arguments[count++] = "-name";
    arguments[count++] = name;
    arguments[count++] = "-uuid";
    arguments[count++] = uuid;
    arguments[count++] = "-machine";
    arguments[count++] = machine;
    arguments[count++] = "-accel";
    arguments[count++] = "hvf";
    arguments[count++] = "-cpu";
    arguments[count++] = "host";
    arguments[count++] = "-smp";
    arguments[count++] = smp;
    arguments[count++] = "-m";
    arguments[count++] = memory;
    arguments[count++] = "-nodefaults";
    arguments[count++] = "-display";
    arguments[count++] = "none";
    arguments[count++] = "-device";
    arguments[count++] = "virtio-ramfb";
    arguments[count++] = "-rtc";
    arguments[count++] = "base=localtime";
    arguments[count++] = "-device";
    arguments[count++] = "virtio-rng-pci";
    arguments[count++] = "-device";
    arguments[count++] = "virtio-balloon-pci";
    arguments[count++] = "-device";
    arguments[count++] = "nec-usb-xhci,id=usb-bus";
    arguments[count++] = "-device";
    arguments[count++] = "usb-tablet,bus=usb-bus.0";
    arguments[count++] = "-device";
    arguments[count++] = "usb-mouse,bus=usb-bus.0";
    arguments[count++] = "-device";
    arguments[count++] = "usb-kbd,bus=usb-bus.0";
    arguments[count++] = "-device";
    arguments[count++] = nvmeDevice;
    arguments[count++] = "-drive";
    arguments[count++] = diskDrive;
    arguments[count++] = "-device";
    arguments[count++] = netDevice;
    arguments[count++] = "-netdev";
    arguments[count++] = netdev;
    arguments[count++] = "-drive";
    arguments[count++] = firmwareDrive;
    arguments[count++] = "-drive";
    arguments[count++] = varsDrive;
    arguments[count++] = "-serial";
    arguments[count++] = "none";
    arguments[count++] = "-monitor";
    arguments[count++] = monitorArg;
    if (tpmDevice) {
        fprintf(stderr, "the Windows base asks for a TPM, which this starter does not open yet\n");
        exit(1);
    }
    arguments[count] = NULL;

    void *library = dlopen(UTM_QEMU_FRAMEWORK, RTLD_LOCAL | RTLD_LAZY | RTLD_FIRST);
    if (library == NULL) {
        fprintf(stderr, "Error loading %s: %s\n", UTM_QEMU_FRAMEWORK, dlerror());
        exit(1);
    }
    int (*qemu_init)(int, const char *[], const char *[]) = dlsym(library, "qemu_init");
    void (*qemu_main_loop)(void) = dlsym(library, "qemu_main_loop");
    void (*qemu_cleanup)(void) = dlsym(library, "qemu_cleanup");
    if (qemu_init == NULL || qemu_main_loop == NULL || qemu_cleanup == NULL) {
        fail("UTM's QEMU framework is missing qemu_init, qemu_main_loop or qemu_cleanup");
    }

    sigset_t blocked;
    sigemptyset(&blocked);
    sigaddset(&blocked, SIGTERM);
    sigaddset(&blocked, SIGINT);
    pthread_sigmask(SIG_BLOCK, &blocked, NULL);
    pthread_t signalWatcher;
    pthread_create(&signalWatcher, NULL, signalThread, NULL);
    pthread_detach(signalWatcher);
    pthread_t deadlineWatcher;
    if (deadline != NULL) {
        double *copy = malloc(sizeof(double));
        if (copy == NULL) fail("no memory for deadline");
        *copy = *deadline;
        pthread_create(&deadlineWatcher, NULL, deadlineThread, copy);
        pthread_detach(deadlineWatcher);
    }
    extern char **environ;
    int status = qemu_init(count, arguments, (const char **)environ);
    if (status != 0) {
        printf("START_FAILED\n");
        fflush(stdout);
        exit(1);
    }
    printf("STARTED\n");
    fflush(stdout);
    qemu_main_loop();
    atomic_store(&main_returned, 1);
    qemu_cleanup();
    printf("STOPPED\n");
    fflush(stdout);
    if (atomic_load(&remove_folder_after_stop)) {
        removeFolder(bundle_parent_folder);
        printf("REMOVED\n");
        fflush(stdout);
    }
    close(lockFd);
}

int main(int argc, char *argv[]) {
    if (argc < 2) fail("usage: windows-guest-starter reid|run ...");
    if (strcmp(argv[1], "reid") == 0) {
        if (argc != 9) fail("usage: windows-guest-starter reid <bundle.utm> <uuid> <name> <mac> <cpus> <memMiB> <diskSerial>");
        int cpus = atoi(argv[6]);
        int memMiB = atoi(argv[7]);
        if (cpus <= 0 || memMiB <= 0) fail("bad numbers");
        giveIdentity(argv[2], argv[3], argv[4], argv[5], cpus, memMiB, argv[8]);
        return 0;
    }
    if (strcmp(argv[1], "run") == 0) {
        if (argc != 4 && argc != 5) fail("usage: windows-guest-starter run <bundle.utm> <port> [deadlineEpochSeconds]");
        int port = atoi(argv[3]);
        if (port <= 0 || port > 65535) fail("bad port");
        double *deadline = NULL;
        if (argc == 5) {
            deadline = malloc(sizeof(double));
            if (deadline == NULL) fail("no memory for deadline");
            char *end = NULL;
            *deadline = strtod(argv[4], &end);
            if (end == argv[4] || *end != '\0') fail("bad deadline");
        }
        runBundle(argv[2], port, deadline);
        free(deadline);
        return 0;
    }
    fail("unknown subcommand");
    return 1;
}
`;

/**
 Entitlement the ad-hoc signature of the Windows guest starter carries:
 hypervisor access for UTM's QEMU with Apple's hvf acceleration.
 */
export const WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS: string = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.hypervisor</key><true/>
</dict>
</plist>
`;

//endregion Starter source
