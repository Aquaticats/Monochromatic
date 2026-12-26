/**
 Source of the small Swift program that drives Apple's Virtualization framework
 for a macOS guest bundle on the Mac: it gives a copied bundle an identity of its
 own and runs a bundle until stopped, with the stop sequence the trial of
 2026-12-25 showed.

 @module
 */

//region Helper source

/**
 Swift source of the macOS guest helper: `reid` rewrites a copied bundle with a
 fresh UTM UUID, name, hardware address and macOS machine identifier, and `run`
 starts the bundle, requests a stop on SIGTERM, and forces the stop after thirty
 seconds without a stop.

 It is built and signed ad hoc with the virtualization entitlement on the Mac.
 */
export const MACOS_GUEST_HELPER_SWIFT_SOURCE = `import Foundation
import Virtualization

func fail(_ message: String) -> Never {
    FileHandle.standardError.write((message + "\\n").data(using: .utf8)!)
    exit(1)
}

func readConfig(_ bundle: URL) throws -> [String: Any] {
    let data = try Data(contentsOf: bundle.appendingPathComponent("config.plist"))
    guard let plist = try PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any]
    else { fail("config.plist is not a dictionary") }
    return plist
}

func writeConfig(_ bundle: URL, _ plist: [String: Any]) throws {
    let data = try PropertyListSerialization.data(fromPropertyList: plist, format: .xml, options: 0)
    try data.write(to: bundle.appendingPathComponent("config.plist"))
}

func configurationForBundle(_ bundle: URL) throws -> VZVirtualMachineConfiguration {
    let plist = try readConfig(bundle)
    guard let system = plist["System"] as? [String: Any],
          let platformDict = system["MacPlatform"] as? [String: Any],
          let hwData = platformDict["HardwareModel"] as? Data,
          let idData = platformDict["MachineIdentifier"] as? Data,
          let cpus = system["CPUCount"] as? Int,
          let memMiB = system["MemorySize"] as? Int,
          let drives = plist["Drive"] as? [[String: Any]],
          let firstDrive = drives.first,
          let imageName = firstDrive["ImageName"] as? String,
          let networks = plist["Network"] as? [[String: Any]],
          let firstNet = networks.first,
          let macString = firstNet["MacAddress"] as? String
    else { fail("config.plist is missing fields") }

    guard let hardwareModel = VZMacHardwareModel(dataRepresentation: hwData),
          let machineIdentifier = VZMacMachineIdentifier(dataRepresentation: idData),
          let macAddress = VZMACAddress(string: macString)
    else { fail("platform data invalid") }

    let dataDir = bundle.appendingPathComponent("Data")
    let auxiliaryName = platformDict["AuxiliaryStoragePath"] as? String ?? "AuxiliaryStorage"
    let auxURL = dataDir.appendingPathComponent(auxiliaryName)
    let diskURL = dataDir.appendingPathComponent(imageName)

    let config = VZVirtualMachineConfiguration()
    let platform = VZMacPlatformConfiguration()
    platform.hardwareModel = hardwareModel
    platform.machineIdentifier = machineIdentifier
    platform.auxiliaryStorage = VZMacAuxiliaryStorage(url: auxURL)
    config.platform = platform
    config.bootLoader = VZMacOSBootLoader()
    config.cpuCount = cpus
    config.memorySize = UInt64(memMiB) * 1024 * 1024
    let attachment = try VZDiskImageStorageDeviceAttachment(url: diskURL, readOnly: false)
    config.storageDevices = [VZVirtioBlockDeviceConfiguration(attachment: attachment)]
    let net = VZVirtioNetworkDeviceConfiguration()
    net.attachment = VZNATNetworkDeviceAttachment()
    net.macAddress = macAddress
    config.networkDevices = [net]
    let graphics = VZMacGraphicsDeviceConfiguration()
    graphics.displays = [VZMacGraphicsDisplayConfiguration(widthInPixels: 1920, heightInPixels: 1200, pixelsPerInch: 80)]
    config.graphicsDevices = [graphics]
    config.keyboards = [VZMacKeyboardConfiguration()]
    config.pointingDevices = [VZMacTrackpadConfiguration()]
    config.entropyDevices = [VZVirtioEntropyDeviceConfiguration()]
    config.memoryBalloonDevices = [VZVirtioTraditionalMemoryBalloonDeviceConfiguration()]
    try config.validate()
    return config
}

func giveIdentity(bundle: URL, uuid: String, name: String, mac: String, cpus: Int, memMiB: Int) throws {
    var plist = try readConfig(bundle)
    guard var information = plist["Information"] as? [String: Any],
          var system = plist["System"] as? [String: Any],
          var platformDict = system["MacPlatform"] as? [String: Any],
          var networks = plist["Network"] as? [[String: Any]],
          !networks.isEmpty
    else { fail("config.plist is missing fields") }
    let identifier = VZMacMachineIdentifier()
    information["UUID"] = uuid
    information["Name"] = name
    platformDict["MachineIdentifier"] = identifier.dataRepresentation
    networks[0]["MacAddress"] = mac
    system["CPUCount"] = cpus
    system["MemorySize"] = memMiB
    system["MacPlatform"] = platformDict
    plist["Information"] = information
    plist["System"] = system
    plist["Network"] = networks
    try writeConfig(bundle, plist)
    print("UUID \\(uuid)")
    print("MAC \\(mac)")
}

func runBundle(bundle: URL, deadlineEpoch: Double?) {
    do {
        let config = try configurationForBundle(bundle)
        let vm = VZVirtualMachine(configuration: config)
        var stopping = false
        let stateWatcher = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { timer in
            if stopping { return }
            if vm.state == .stopped {
                timer.invalidate()
                print("STOPPED")
                fflush(stdout)
                exit(0)
            }
        }
        RunLoop.main.add(stateWatcher, forMode: .common)
        func requestStop() {
            if stopping { return }
            stopping = true
            print("STOPPING")
            fflush(stdout)
            do {
                try vm.requestStop()
            } catch {
                print("REQUEST_STOP_FAILED \\(error)")
                fflush(stdout)
            }
            var ticks = 0
            let timer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { timer in
                ticks += 1
                if vm.state == .stopped {
                    timer.invalidate()
                    print("STOPPED")
                    fflush(stdout)
                    if deadlineEpoch != nil {
                        try? FileManager.default.removeItem(at: bundle.deletingLastPathComponent())
                        print("REMOVED")
                        fflush(stdout)
                    }
                    exit(0)
                }
                if ticks >= 30 {
                    timer.invalidate()
                    print("FORCED_STOP")
                    fflush(stdout)
                    vm.stop { _ in
                        if deadlineEpoch != nil {
                            try? FileManager.default.removeItem(at: bundle.deletingLastPathComponent())
                            print("REMOVED")
                            fflush(stdout)
                        }
                        exit(0)
                    }
                }
            }
            RunLoop.main.add(timer, forMode: .common)
        }
        signal(SIGTERM, SIG_IGN)
        signal(SIGINT, SIG_IGN)
        let stopSource = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .main)
        stopSource.setEventHandler {
            requestStop()
        }
        stopSource.resume()
        if let deadline = deadlineEpoch {
            let deadlineTimer = Timer.scheduledTimer(withTimeInterval: 1.0, repeats: true) { timer in
                if Date().timeIntervalSince1970 >= deadline {
                    timer.invalidate()
                    print("DEADLINE")
                    fflush(stdout)
                    requestStop()
                }
            }
            RunLoop.main.add(deadlineTimer, forMode: .common)
        }
        vm.start { result in
            switch result {
            case .success:
                print("STARTED")
                fflush(stdout)
            case .failure(let error):
                print("START_FAILED \\(error)")
                fflush(stdout)
                exit(1)
            }
        }
        RunLoop.main.run()
    } catch {
        fail("run failed: \\(error)")
    }
}

let args = CommandLine.arguments
guard args.count >= 2 else { fail("usage: macos-guest-helper reid|run ...") }

switch args[1] {
case "reid":
    guard args.count == 8 else { fail("usage: macos-guest-helper reid <bundle.utm> <uuid> <name> <mac> <cpus> <memMiB>") }
    guard let cpus = Int(args[6]), let memMiB = Int(args[7]) else { fail("bad numbers") }
    do {
        try giveIdentity(bundle: URL(fileURLWithPath: args[2]), uuid: args[3], name: args[4], mac: args[5], cpus: cpus, memMiB: memMiB)
    } catch {
        fail("reid failed: \\(error)")
    }

case "run":
    guard args.count == 3 || args.count == 4 else { fail("usage: macos-guest-helper run <bundle.utm> [deadlineEpochSeconds]") }
    var deadline: Double? = nil
    if args.count == 4 {
        guard let parsed = Double(args[3]) else { fail("bad deadline") }
        deadline = parsed
    }
    runBundle(bundle: URL(fileURLWithPath: args[2]), deadlineEpoch: deadline)

default:
    fail("unknown subcommand \\(args[1])")
}
`;

/**
 Entitlement the ad-hoc signature of the macOS guest helper carries, as the
 trial signed it.
 */
export const MACOS_GUEST_HELPER_ENTITLEMENTS = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.virtualization</key><true/>
</dict>
</plist>
`;

//endregion Helper source
