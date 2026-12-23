// Local --ax-only posts keys to the fixture without starting a reader.
// On an isolated runner also verify actual VoiceOver output using Apple's
// "Copy last spoken phrase" command, without logging arbitrary desktop text.
import AppKit
import Carbon
import IOKit.hidsystem

let workspace = NSWorkspace.shared
let pasteboard = NSPasteboard.general
func pause(_ seconds: Double) {
    RunLoop.current.run(until: Date().addingTimeInterval(seconds))
}
func key(_ code: Int, _ flags: CGEventFlags = []) {
    // VoiceOver tracks the modifier transitions independently of the
    // flags on a subsequent key press.
    // Preserve both the logical and device-specific bits emitted by the
    // left modifiers. Keep the intrinsic Fn bit on function key events.
    let keys: [(Int, CGEventFlags, Int)] = [
        (kVK_Command, .maskCommand, Int(NX_DEVICELCMDKEYMASK)),
        (kVK_Control, .maskControl, Int(NX_DEVICELCTLKEYMASK)),
        (kVK_Option, .maskAlternate, Int(NX_DEVICELALTKEYMASK)),
        (kVK_Shift, .maskShift, Int(NX_DEVICELSHIFTKEYMASK))]
    var held: CGEventFlags = []
    let source = CGEventSource(stateID: .privateState)!
    func post(_ code: Int, _ down: Bool) {
        let event = CGEvent(keyboardEventSource: source, virtualKey: CGKeyCode(code), keyDown: down)!
        event.flags.formUnion(held)
        event.post(tap: .cghidEventTap)
        pause(0.06)
    }
    for (modifier, flag, side) in keys where flags.contains(flag) {
        held.formUnion([flag, CGEventFlags(rawValue: UInt64(side))])
        post(modifier, true)
    }
    post(code, true)
    post(code, false)
    for (modifier, flag, side) in keys.reversed() where flags.contains(flag) {
        held.subtract([flag, CGEventFlags(rawValue: UInt64(side))])
        post(modifier, false)
    }
}
func wait(_ seconds: Double, _ condition: () -> Bool) -> Bool {
    let deadline = ProcessInfo.processInfo.systemUptime + seconds
    while !condition() {
        if ProcessInfo.processInfo.systemUptime > deadline { return false }
        pause(0.1)
    }
    return true
}
func verify() throws {
    if CommandLine.arguments.count == 3, CommandLine.arguments[2] == "--ax-only" {
        guard AXIsProcessTrusted(), CGPreflightPostEventAccess() else { exit(2) }
        try traverse(reader: false)
        return
    }
    guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted",
          CommandLine.arguments.count == 2, AXIsProcessTrusted(),
          CGPreflightPostEventAccess(), !workspace.isVoiceOverEnabled else { exit(2) }
    func reader() -> NSRunningApplication? {
        NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.VoiceOver").first
    }
    guard reader() == nil else { throw NSError(domain: "Existing VoiceOver session", code: 1) }
    // On a clean runner the training process can replace the starter
    // before the reader is ready. Suppress only its first-run splash, and
    // do not modify VoiceOver scripting or accessibility permissions.
    let domain = "com.apple.VoiceOverTraining"
    let option = "doNotShowSplashScreen"
    guard let training = UserDefaults(suiteName: domain) else {
        throw NSError(domain: "Cannot access the training preferences", code: 1)
    }
    let original = training.persistentDomain(forName: domain)?[option]
    defer {
        pasteboard.clearContents()
        if workspace.isVoiceOverEnabled { key(kVK_F5, .maskCommand) }
        else { reader()?.terminate() }
        training.set(original, forKey: option)
        training.synchronize()
    }
    training.set(true, forKey: option)
    guard training.synchronize() else { throw NSError(domain: "Cannot prepare VoiceOver training", code: 1) }
    let bundle = "/System/Library/CoreServices/VoiceOver.app"
    let starter = bundle + "/Contents/MacOS/VoiceOverStarter"
    let launch = Process()
    if FileManager.default.isExecutableFile(atPath: starter) {
        launch.executableURL = URL(fileURLWithPath: starter)
    } else {
        launch.executableURL = URL(fileURLWithPath: "/usr/bin/open")
        launch.arguments = ["-a", bundle]
    }
    try launch.run()
    // The launcher is short-lived. Wait for the reader's notification
    // instead of using the launcher's process status as evidence.
    if !wait(15, { workspace.isVoiceOverEnabled }), reader() == nil {
        key(kVK_F5, .maskCommand)
        _ = wait(15) { workspace.isVoiceOverEnabled }
    }
    // The enabled notification can precede the agent and its keyboard
    // listener. Wait for both before putting the fixture in the foreground.
    guard wait(12, { workspace.isVoiceOverEnabled && reader()?.isFinishedLaunching == true }) else {
        throw NSError(domain: "VoiceOver unavailable after launch", code: 1)
    }
    try traverse(reader: true)
}

func traverse(reader: Bool) throws {
    let child = Process()
    child.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
    try child.run()
    defer {
        if child.isRunning { child.terminate() }
        child.waitUntilExit()
    }
    let app = AXUIElementCreateApplication(child.processIdentifier)
    func front() -> Bool { workspace.frontmostApplication?.processIdentifier == child.processIdentifier }
    guard wait(6, front) else { throw NSError(domain: "Native form has no focus", code: 1) }
    pause(1)
    for (code, label) in [(kVK_Tab, "Workspace"), (kVK_RightArrow, "Notifications"),
                          (kVK_Tab, "Enable notifications"), (kVK_Space, ""), (kVK_Tab, "Restore defaults")] {
        guard front() else { throw NSError(domain: "Focus left native form", code: 1) }
        if reader {
            key(code)
        } else {
            // The local AX check sends keyboard input only to the fixture.
            for down in [true, false] {
                let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(code), keyDown: down)!
                event.flags = []
                event.postToPid(child.processIdentifier)
            }
        }
        let control = label.isEmpty ? "Enable notifications" : label
        let matched = wait(4) {
            // AX updates focus and the value on separate notifications.
            var focused: CFTypeRef?
            guard AXUIElementCopyAttributeValue(app, kAXFocusedUIElementAttribute as CFString, &focused) == .success,
                  [kAXTitleAttribute, kAXDescriptionAttribute].contains(where: { name in
                      var value: CFTypeRef?
                      return AXUIElementCopyAttributeValue(focused as! AXUIElement, name as CFString, &value) == .success
                          && value as? String == control
                  }) else { return false }
            var value: CFTypeRef?
            guard AXUIElementCopyAttributeValue(focused as! AXUIElement, kAXFocusedAttribute as CFString, &value) == .success,
                  value as? Bool == true else { return false }
            if control == "Enable notifications" {
                return AXUIElementCopyAttributeValue(focused as! AXUIElement, kAXValueAttribute as CFString, &value) == .success
                    && value as? Int == (code == kVK_Space ? 0 : 1)
            }
            return true
        }
        guard matched else { throw NSError(domain: "Missing AX focus or state on " + control, code: 1) }
        print("AX confirmed", control, "after", code)
        if label.isEmpty || !reader { continue }
        func copiedPhrase() -> Bool {
            guard front() else { return false }
            let before = pasteboard.clearContents()
            key(kVK_ANSI_C, [.maskControl, .maskAlternate, .maskShift])
            guard wait(4, { pasteboard.changeCount != before && pasteboard.string(forType: .string) != nil }),
                  let phrase = pasteboard.string(forType: .string) else {
                print("No phrase copied, reader active", workspace.isVoiceOverEnabled,
                      "clipboard changed", pasteboard.changeCount != before)
                return false
            }
            // A longer control name can contain the entire preceding tab name.
            let known = ["Workspace name", "Enable notifications", "Restore defaults", "Workspace", "Notifications"]
            let spoken = known.first { phrase.localizedCaseInsensitiveContains($0) }
            print("VoiceOver phrase label", spoken ?? "unrecognized")
            return front() && spoken == label
        }
        // On a cold desktop the AX event can precede the spoken phrase.
        // Sample the reader without repeating the control's input event.
        if wait(4, copiedPhrase) {
            print("VoiceOver and AX confirmed automatic announcement", label)
        } else {
            // A hint may have replaced the focus announcement. Request the
            // keyboard focus description and distinguish it in the evidence.
            guard front() else { throw NSError(domain: "Lost native form", code: 1) }
            key(kVK_F4, [.maskControl, .maskAlternate])
            guard wait(4, copiedPhrase) else { throw NSError(domain: "Missing VoiceOver phrase for " + label, code: 1) }
            print("VoiceOver and AX confirmed requested description", label)
        }
    }
}
do { try verify() }
catch {
    FileHandle.standardError.write(Data("VoiceOver test failed: \(error)\n".utf8))
    exit(1)
}
