/**
 Source of the small Swift program that drives Apple's Virtualization framework
 for a macOS guest bundle on the Mac: it gives a copied bundle an identity of its
 own and runs a bundle until stopped, with the stop sequence the trial of
 2026-12-25 showed.

 @module
 */

import { MACOS_GUEST_HELPER_RUN_SWIFT_SOURCE, } from './macos-guest-virtualization-helper-run-source.ts';

//region Helper source

/**
 Swift source of the macOS guest helper: `reid` rewrites a copied bundle with a
 fresh UTM UUID, name, hardware address and macOS machine identifier, and `run`
 starts the bundle without any visible window, creates an off-screen borderless
 picture window only when a screenshot is requested and closes it afterwards,
 answers a screenshot request by capturing its own virtual machine view to a
 PNG without host screen recording permission, runs without AppKit when no
 console session is signed in (MVM_MACOS_HELPER_NO_SESSION=1 plays that for
 tests), requests a stop on SIGTERM, and forces the stop after thirty seconds
 without a stop.

 It is built and signed ad hoc with the virtualization entitlement on the Mac.
 */
export const MACOS_GUEST_HELPER_SWIFT_SOURCE: string = `import AppKit
import CoreGraphics
import Foundation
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

func hasConsoleSession() -> Bool {
    if ProcessInfo.processInfo.environment["MVM_MACOS_HELPER_NO_SESSION"] == "1" {
        return false
    }
    guard let session = CGSessionCopyCurrentDictionary() as? [String: Any] else { return false }
    if let onConsole = session["kCGSSessionOnConsoleKey"] as? Bool {
        return onConsole
    }
    return true
}

final class PictureWindow: NSWindow {
    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

func pngData(from image: CGImage) -> Data? {
    let rep = NSBitmapImageRep(cgImage: image)
    return rep.representation(using: .png, properties: [:])
}

func captureLayer(_ view: NSView) -> Data? {
    guard let layer = view.layer else { return nil }
    let scale = view.window?.backingScaleFactor ?? 1.0
    let width = Int((view.bounds.width * scale).rounded())
    let height = Int((view.bounds.height * scale).rounded())
    guard width > 0 && height > 0 else { return nil }
    guard let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
    ctx.scaleBy(x: scale, y: scale)
    layer.render(in: ctx)
    guard let image = ctx.makeImage() else { return nil }
    return pngData(from: image)
}

func captureCache(_ view: NSView) -> Data? {
    view.layoutSubtreeIfNeeded()
    view.displayIfNeeded()
    guard let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return nil }
    view.cacheDisplay(in: view.bounds, to: rep)
    return rep.representation(using: .png, properties: [:])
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

${MACOS_GUEST_HELPER_RUN_SWIFT_SOURCE}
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
