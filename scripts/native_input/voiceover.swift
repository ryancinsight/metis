// On an isolated runner only. Verify actual VoiceOver output using Apple's
// "Copy last spoken phrase" command, without collecting arbitrary desktop text.
import AppKit
import Carbon

let workspace = NSWorkspace.shared
let pasteboard = NSPasteboard.general
func pause(_ seconds: Double) {
    RunLoop.current.run(until: Date().addingTimeInterval(seconds))
}
func key(_ code: Int, _ flags: CGEventFlags = []) {
    // VoiceOver tracks the modifier transitions independently of the
    // flags on a subsequent key press.
    let keys: [(Int, CGEventFlags)] = [(kVK_Command, .maskCommand),
        (kVK_Control, .maskControl), (kVK_Option, .maskAlternate), (kVK_Shift, .maskShift)]
    var held: CGEventFlags = []
    func post(_ code: Int, _ down: Bool) {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(code), keyDown: down)!
        event.flags = held
        event.post(tap: .cghidEventTap)
        pause(0.06)
    }
    for (modifier, flag) in keys where flags.contains(flag) {
        held.insert(flag)
        post(modifier, true)
    }
    post(code, true)
    post(code, false)
    for (modifier, flag) in keys.reversed() where flags.contains(flag) {
        held.remove(flag)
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
    print("VoiceOver enabled notification", workspace.isVoiceOverEnabled, "agent", reader() != nil)
    guard workspace.isVoiceOverEnabled || reader() != nil else {
        throw NSError(domain: "VoiceOver unavailable after launch", code: 1)
    }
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
        key(code)
        pause(0.8)
        let control = label.isEmpty ? "Enable notifications" : label
        var focused: CFTypeRef?
        guard AXUIElementCopyAttributeValue(app, kAXFocusedUIElementAttribute as CFString, &focused) == .success,
              [kAXTitleAttribute, kAXDescriptionAttribute].contains(where: { name in
                  var value: CFTypeRef?
                  return AXUIElementCopyAttributeValue(focused as! AXUIElement, name as CFString, &value) == .success
                      && value as? String == control
              }) else { throw NSError(domain: "Missing AX focus on " + control, code: 1) }
        if control == "Enable notifications" {
            var value: CFTypeRef?
            guard AXUIElementCopyAttributeValue(focused as! AXUIElement, kAXValueAttribute as CFString, &value) == .success,
                  value as? Int == (code == kVK_Space ? 0 : 1)
            else { throw NSError(domain: "Unexpected AX checkbox state", code: 1) }
        }
        if label.isEmpty { continue }
        let before = pasteboard.clearContents()
        key(kVK_ANSI_C, [.maskControl, .maskAlternate, .maskShift])
        guard wait(4, {
            guard pasteboard.changeCount != before, let phrase = pasteboard.string(forType: .string)
            else { return false }
            if label == "Workspace" && phrase.localizedCaseInsensitiveContains("Workspace name") { return false }
            return phrase.localizedCaseInsensitiveContains(label)
        }) else {
            print("VoiceOver produced clipboard update", pasteboard.changeCount != before)
            throw NSError(domain: "Missing VoiceOver phrase for " + label, code: 1)
        }
        print("VoiceOver and AX confirmed", label)
    }
}
do { try verify() }
catch {
    FileHandle.standardError.write(Data("VoiceOver test failed: \(error)\n".utf8))
    exit(1)
}
