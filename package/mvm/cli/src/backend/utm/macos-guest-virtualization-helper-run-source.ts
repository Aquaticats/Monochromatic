/**
 Swift source of the macOS guest helper's `run` function, split from the rest
 of the helper source so each source file stays within the package line limit.

 @module
 */

//region Helper run source

/**
 Swift source of the helper's `run` function: starts a bundle without a
 visible window, answers screenshot requests with an off-screen borderless
 picture window that closes after capture, runs without AppKit when no console
 session is signed in, and stops on SIGTERM or at a deadline.

 It is placed inside `MACOS_GUEST_HELPER_SWIFT_SOURCE`.
 */
export const MACOS_GUEST_HELPER_RUN_SWIFT_SOURCE: string = `func runBundle(bundle: URL, deadlineEpoch: Double?) {
    do {
        let config = try configurationForBundle(bundle)
        let vm = VZVirtualMachine(configuration: config)
        let folder = bundle.deletingLastPathComponent()
        let sessionPresent = hasConsoleSession()
        if sessionPresent {
            let app = NSApplication.shared
            app.setActivationPolicy(.accessory)
        }
        var pictureWindow: NSWindow? = nil
        var pictureView: VZVirtualMachineView? = nil
        let screenTimer = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { timer in
            let request = folder.appendingPathComponent("screenshot.request")
            if !FileManager.default.fileExists(atPath: request.path) { return }
            try? FileManager.default.removeItem(at: request)
            if !sessionPresent {
                let message = "NOSESSION\\nno one was signed in at the Mac's screen when this macOS machine started, so it cannot be pictured; one made after someone signs in there can be\\n"
                try? message.write(to: folder.appendingPathComponent("screenshot.failed"), atomically: true, encoding: .utf8)
                print("SCREENSHOT_NOSESSION")
                fflush(stdout)
                return
            }
            if pictureView != nil { return }
            let screenFrame = NSScreen.main?.frame ?? NSRect(x: 0, y: 0, width: 1920, height: 1200)
            let window = PictureWindow(
                contentRect: NSRect(x: -(screenFrame.width + 4096), y: -(screenFrame.height + 4096), width: 960, height: 600),
                styleMask: [.borderless],
                backing: .buffered,
                defer: false
            )
            window.title = ""
            window.isReleasedWhenClosed = false
            window.hasShadow = false
            window.ignoresMouseEvents = true
            window.isOpaque = false
            window.backgroundColor = .clear
            window.isExcludedFromWindowsMenu = true
            window.collectionBehavior = [.ignoresCycle, .stationary]
            window.isMovable = false
            let view = VZVirtualMachineView(frame: NSRect(x: 0, y: 0, width: 960, height: 600))
            view.virtualMachine = vm
            view.automaticallyReconfiguresDisplay = false
            window.contentView = view
            window.orderFrontRegardless()
            pictureWindow = window
            pictureView = view
            let captureTimer = Timer.scheduledTimer(withTimeInterval: 0.5, repeats: false) { _ in
                let view = pictureView
                var data: Data? = nil
                if let view = view {
                    data = captureCache(view)
                    if data == nil {
                        data = captureLayer(view)
                    }
                }
                if let data = data {
                    do {
                        try data.write(to: folder.appendingPathComponent("screen.png"), options: [.atomic])
                        let summary = String(data.count)
                        try? summary.write(to: folder.appendingPathComponent("screenshot.done"), atomically: true, encoding: .utf8)
                        print("SCREENSHOT_SAVED " + summary)
                    } catch {
                        let message = "writing the picture failed: " + String(describing: error) + "\\n"
                        try? message.write(to: folder.appendingPathComponent("screenshot.failed"), atomically: true, encoding: .utf8)
                        print("SCREENSHOT_FAILED " + String(describing: error))
                    }
                } else {
                    let message = "capturing the virtual machine view failed\\n"
                    try? message.write(to: folder.appendingPathComponent("screenshot.failed"), atomically: true, encoding: .utf8)
                    print("SCREENSHOT_FAILED view")
                }
                pictureWindow?.orderOut(nil)
                pictureWindow?.contentView = nil
                pictureWindow?.close()
                pictureWindow = nil
                pictureView = nil
                fflush(stdout)
            }
            RunLoop.main.add(captureTimer, forMode: .common)
        }
        RunLoop.main.add(screenTimer, forMode: .common)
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

`;

//endregion Helper run source
