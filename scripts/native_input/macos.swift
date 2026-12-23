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
        let labels = role == "AXStaticText" ? ["AXValue"] : ["AXTitle", "AXDescription"]
        if kind == role && labels.contains(where: {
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

func verifyDemo() throws {
  guard AXIsProcessTrusted() else {
    throw Failure("Requires an AX-authorized terminal and the metis-app executable")
  }
  let child = Process()
  child.executableURL = URL(fileURLWithPath: CommandLine.arguments[2])
  child.arguments = ["--metis-native-window", "60", "2", "0.2"]
  let log = Pipe()
  child.standardError = log
  let descriptor = log.fileHandleForReading.fileDescriptor
  let previous = fcntl(descriptor, F_GETFL)
  guard previous >= 0, fcntl(descriptor, F_SETFL, previous | O_NONBLOCK) == 0 else {
    throw Failure("log access")
  }
  try child.run()
  defer {
    if child.isRunning { child.terminate() }
    child.waitUntilExit()
  }
  var message = ""
  let pid: pid_t = try wait("frontend process id") {
    var data = [UInt8](repeating: 0, count: 4096)
    let size = read(descriptor, &data, data.count)
    if size > 0 { message += String(decoding: data.prefix(size), as: UTF8.self) }
    guard let start = message.range(of: "native_frontend_pid=")?.upperBound,
      let end = message[start...].firstIndex(of: " ")
    else { return nil }
    return pid_t(message[start..<end])
  }
  let app = AXUIElementCreateApplication(pid)
  // Close through the child's own title bar. Sending Escape to a
  // background window can be ignored if another client holds focus.
  let frontend = NSRunningApplication(processIdentifier: pid)
  defer { if child.isRunning { frontend?.terminate() } }
  func closeForm() throws {
    guard let window = (attribute(app, "AXWindows") as? [AXUIElement])?.first,
          let close = attribute(window, "AXCloseButton"),
          AXUIElementPerformAction(close as! AXUIElement, kAXPressAction as CFString) == .success
    else { throw Failure("AX close failed") }
  }
  func check(_ name: String, _ role: String, _ value: String) throws {
    try wait(name + " = " + value) { () -> Void? in
      guard let node = find(app, name, role) else { return nil }
      return attribute(node, "AXValue") as? String == value ? () : nil
    }
  }
  func press(_ name: String, _ role: String = "AXButton") throws {
    let button = try wait(name) { find(app, name, role) }
    guard AXUIElementPerformAction(button, kAXPressAction as CFString) == .success else {
      throw Failure("press " + name)
    }
  }
  for (label, value) in [
    ("Weight (kg)", "74"), ("Concentration (mg/mL)", "2.5"), ("Target dose (mcg/kg/min)", "0.5"),
  ] {
    let field = try wait(label) { find(app, label, "AXTextField") }
    guard AXUIElementSetAttributeValue(field, "AXValue" as CFString, value as CFString) == .success
    else { throw Failure("edit " + label) }
    try check(label, "AXTextField", value)
  }
  try press("Increase weight")
  try check("Weight (kg)", "AXTextField", "75")
  try check("Theme", "AXPopUpButton", "system")
  for (label, value) in [
    ("High contrast", "high-contrast"), ("Light", "light"), ("Dark", "dark"),
    ("System preference", "system"),
  ] {
    try press("Theme", "AXPopUpButton")
    try press(label, "AXMenuItem")
    try check("Theme", "AXPopUpButton", value)
  }
  try press("Submit calculation")
  let rate = "Rate: 0.900 mL/hr (2.25 mg/hr)"
  _ = try wait("rate") { find(app, rate, "AXStaticText") }
  try closeForm()
  try wait("supervised shutdown") { child.isRunning ? nil : () }
  guard child.terminationStatus == 0 else { throw Failure("Native form did not close cleanly") }
  print("AppKit AX verified mutable numbers, increment, four themes and rate")
}

do {
    if CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "--demo" {
        try verifyDemo()
    } else {
        try verify()
    }
}
catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
