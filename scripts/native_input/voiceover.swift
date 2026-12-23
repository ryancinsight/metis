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
    key(kVK_F5, .maskCommand)
    if !wait(6, { reader() != nil }) {
        let launch = Process()
        launch.executableURL = URL(fileURLWithPath: "/usr/bin/open")
        launch.arguments = ["/System/Library/CoreServices/VoiceOver.app"]
        try launch.run()
        launch.waitUntilExit()
        guard launch.terminationStatus == 0 else { throw NSError(domain: "VoiceOver launch", code: 1) }
    }
    guard wait(10, { reader() != nil }), let running = reader() else {
        throw NSError(domain: "No VoiceOver process", code: 1)
    }
    defer {
        pasteboard.clearContents()
        if workspace.isVoiceOverEnabled { key(kVK_F5, .maskCommand) }
        else if !running.isTerminated { running.terminate() }
    }
    // VoiceOver is an agent. Its welcome panel can own keyboard input
    // without the process ever becoming the workspace's frontmost app.
    let agent = AXUIElementCreateApplication(running.processIdentifier)
    var panels: CFTypeRef?
    _ = wait(5) {
        if workspace.isVoiceOverEnabled { return true }
        return AXUIElementCopyAttributeValue(agent, kAXWindowsAttribute as CFString, &panels) == .success
            && (panels as? [AXUIElement])?.isEmpty == false
    }
    if !workspace.isVoiceOverEnabled {
        var pressed = false
        for panel in (panels as? [AXUIElement]) ?? [] {
            var button: CFTypeRef?
            if AXUIElementCopyAttributeValue(panel, kAXDefaultButtonAttribute as CFString, &button) == .success,
               AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString) == .success {
                pressed = true
                break
            }
        }
        if !pressed {
            // Address Return only to the reader, never to a foreground app.
            for down in [true, false] {
                let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(kVK_Return), keyDown: down)!
                event.postToPid(running.processIdentifier)
            }
        }
        print("VoiceOver welcome default button", pressed)
        _ = wait(12) { workspace.isVoiceOverEnabled }
    }
    // The workspace flag can lag behind the process. Only actual freshly
    // copied speech and matching AX focus can make the test pass.
    print("VoiceOver enabled notification", workspace.isVoiceOverEnabled)
    guard !running.isTerminated else { throw NSError(domain: "VoiceOver exited", code: 1) }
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
        guard wait(4, { pasteboard.changeCount != before &&
            pasteboard.string(forType: .string)?.localizedCaseInsensitiveContains(label) == true
        }) else { throw NSError(domain: "Missing VoiceOver phrase for " + label, code: 1) }
        print("VoiceOver and AX confirmed", label)
    }
}
do { try verify() }
catch {
    FileHandle.standardError.write(Data("VoiceOver test failed: \(error)\n".utf8))
    exit(1)
}
