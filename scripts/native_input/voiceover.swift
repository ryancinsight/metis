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
    for down in [true, false] {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(code), keyDown: down)!
        event.flags = flags
        event.post(tap: .cghidEventTap)
        pause(0.06)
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
    key(kVK_F5, .maskCommand)
    if !wait(6, { workspace.isVoiceOverEnabled }) {
        let launch = Process()
        launch.executableURL = URL(fileURLWithPath: "/usr/bin/open")
        launch.arguments = ["-a", "VoiceOver"]
        try launch.run()
        launch.waitUntilExit()
    }
    guard wait(8, { workspace.isVoiceOverEnabled }) else {
        print("::warning::VoiceOver could not start in the hosted session. No phrases verified.")
        return
    }
    defer {
        pasteboard.clearContents()
        if workspace.isVoiceOverEnabled { key(kVK_F5, .maskCommand) }
    }
    // Accept the first-run welcome panel only when it belongs to VoiceOver.
    pause(1)
    if workspace.frontmostApplication?.bundleIdentifier?.lowercased().contains("voiceover") == true {
        key(kVK_Return)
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
        if label.isEmpty { continue }
        var focused: CFTypeRef?
        guard AXUIElementCopyAttributeValue(app, kAXFocusedUIElementAttribute as CFString, &focused) == .success,
              [kAXTitleAttribute, kAXDescriptionAttribute].contains(where: { name in
                  var value: CFTypeRef?
                  return AXUIElementCopyAttributeValue(focused as! AXUIElement, name as CFString, &value) == .success
                      && value as? String == label
              }) else { throw NSError(domain: "Missing AX focus on " + label, code: 1) }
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
