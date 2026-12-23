// An external AX client for the real preferences example. No global keystrokes.
import AppKit
import ApplicationServices

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ reason: String) { description = reason }
}

func attribute(_ node: AXUIElement, _ name: String) -> CFTypeRef? {
    var result: CFTypeRef?
    let status = AXUIElementCopyAttributeValue(node, name as CFString, &result)
    return status == .success ? result : nil
}

func find(_ app: AXUIElement, _ name: String, _ role: String) -> AXUIElement? {
    var pending = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    var visited = Set<CFHashCode>()
    while let node = pending.popLast(), visited.count < 128 {
        guard visited.insert(CFHash(node)).inserted else { continue }
        guard let kind = attribute(node,"AXRole") as? String, kind != "AXApplication" else { continue }
        if kind == role && ["AXTitle","AXDescription"].contains(where: {
            attribute(node, $0) as? String == name
        }) { return node }
        pending += attribute(node, "AXChildren") as? [AXUIElement] ?? []
    }
    return nil
}

func wait<T>(_ what: String, _ read: () -> T?) throws -> T {
    let deadline = ProcessInfo.processInfo.systemUptime + 5
    repeat {
        if let result = read() { return result }
        RunLoop.current.run(until: Date().addingTimeInterval(0.03))
    } while ProcessInfo.processInfo.systemUptime < deadline
    throw Failure("Timed out checking " + what)
}

func verify() throws {
    guard CommandLine.arguments.count == 2, AXIsProcessTrusted() else {
        throw Failure("Requires an AX-authorized terminal and the native_form executable")
    }
    let child = Process()
    child.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
    try child.run()
    defer {
        if child.isRunning { child.terminate() }
        child.waitUntilExit()
    }
    let app = AXUIElementCreateApplication(child.processIdentifier)
    let field = try wait("workspace text field") { find(app, "Workspace name", "AXTextField") }
    func value(_ expected: String) throws {
        try wait("committed text " + expected) {
            attribute(field, "AXValue") as? String == expected ? () : nil
        }
    }
    func press(_ label: String, _ role: String = "AXButton") throws {
        let button = try wait(label) { find(app, label, role) }
        guard AXUIElementPerformAction(button, kAXPressAction as CFString) == .success else {
            throw Failure("AXPress failed on " + label)
        }
    }
    try value("Field notes")
    guard AXUIElementSetAttributeValue(field, "AXFocused" as CFString, kCFBooleanTrue) == .success,
          AXUIElementSetAttributeValue(field, "AXValue" as CFString, "Québec 東京" as CFString) == .success
    else { throw Failure("AX focus or value action failed") }
    try value("Québec 東京")
    let radio = try wait("unselected radio") { find(app, "Open the last project", "AXRadioButton") }
    guard attribute(radio, "AXValue") as? Int == 0 else { throw Failure("unexpected radio state") }
    try press("Open the last project", "AXRadioButton")
    try wait("radio activation") { attribute(radio,"AXValue") as? Int == 1 ? () : nil }
    let dropdown = try wait("region popup") { find(app, "Region", "AXPopUpButton") }
    guard attribute(dropdown,"AXValue") as? String == "Americas" else { throw Failure("unexpected region") }
    try press("Region", "AXPopUpButton")
    try press("Europe", "AXMenuItem")
    try wait("confirmed dropdown") { attribute(dropdown,"AXValue") as? String == "Europe" ? () : nil }
    try press("Restore defaults")
    try value("Field notes")
    try press("Notifications", "AXRadioButton")
    try wait("page traversal") {
        find(app,"Enable notifications","AXCheckBox") != nil &&
        find(app,"Workspace name","AXTextField") == nil ? () : nil
    }
    try press("Workspace", "AXRadioButton")
    try wait("restored tab") { find(app, "Workspace name", "AXTextField") != nil ? () : nil }
    print("AppKit AX passed: discovery, focus, Unicode value, radio selection, dropdown, reset and page traversal")
}

do { try verify() }
catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
