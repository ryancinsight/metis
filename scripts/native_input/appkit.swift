// Qualify an installed native window. No permissions are requested, no input
// goes to the desktop and only this supervisor's one child window is captured.
import AppKit
import ApplicationServices
import ScreenCaptureKit

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

func wait<T>(_ label: String, _ read: () throws -> T?) throws -> T {
    let deadline = ProcessInfo.processInfo.systemUptime + 10
    repeat {
        if let value = try read() { return value }
        RunLoop.current.run(until: Date().addingTimeInterval(0.08))
    } while ProcessInfo.processInfo.systemUptime < deadline
    throw Failure("Timed out checking " + label)
}

func attribute(_ node: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    let result = AXUIElementCopyAttributeValue(node, name as CFString, &value)
    return result == .success ? value : nil
}

func owns(_ process: Process, _ child: pid_t, _ executable: URL) -> Bool {
    var record = proc_bsdinfo()
    let bytes = Int32(MemoryLayout<proc_bsdinfo>.size)
    var path = [CChar](repeating: 0, count: Int(MAXPATHLEN))
    return process.isRunning && child > 0
        && proc_pidinfo(child, PROC_PIDTBSDINFO, 0, &record, bytes) == bytes
        && record.pbi_ppid == process.processIdentifier
        && proc_pidpath(child, &path, UInt32(path.count)) > 0
        && URL(fileURLWithPath: String(cString: path)).resolvingSymlinksInPath() == executable
}

// Use the same ordered session contract as Win32 and Linux before taking
// ownership and after the window has completed its audited shutdown.
func transcript(_ file: URL, _ supervisor: pid_t, _ scale: Int? = nil) throws -> pid_t {
    let checker = Process()
    let output = Pipe()
    checker.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    checker.currentDirectoryURL = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    checker.standardOutput = output
    checker.arguments = ["python3", "-B", "-S", "-c", """
        import pathlib, submissions, sys
        log = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
        if len(sys.argv) == 3:
            print(submissions.frontend(log, int(sys.argv[2])))
        else:
            scale = int(sys.argv[3])
            print(submissions.verify(log, (900 * scale, 700 * scale)))
        """, file.path, String(supervisor)] + (scale.map { [String($0)] } ?? [])
    try checker.run()
    defer { if checker.isRunning { checker.terminate() } }
    try wait("submission checker") { checker.isRunning ? nil : () }
    let bytes = output.fileHandleForReading.readDataToEndOfFile()
    guard checker.terminationStatus == 0,
          let child = pid_t(String(decoding: bytes, as: UTF8.self).trimmingCharacters(in: .newlines))
    else { throw Failure("Native transcript rejected") }
    return child
}

@available(macOS 14.0, *)
func screenshot<T>(_ request: (@escaping (T?, Error?) -> Void) -> Void) throws -> T {
    let ready = DispatchSemaphore(value: 0)
    var result: Result<T, Error>?
    request { value, error in
        if let value { result = .success(value) }
        else { result = .failure(error ?? Failure("Missing ScreenCaptureKit result")) }
        ready.signal()
    }
    guard ready.wait(timeout: .now() + 5) == .success, let result else {
        throw Failure("ScreenCaptureKit did not respond")
    }
    return try result.get()
}

@available(macOS 14.0, *)
func visibleWindow(_ child: pid_t) throws -> SCWindow? {
    let content: SCShareableContent = try screenshot {
        SCShareableContent.getExcludingDesktopWindows(true, onScreenWindowsOnly: true, completionHandler: $0)
    }
    let windows = content.windows.filter {
        $0.owningApplication?.processID == child && $0.title == "Metis native form" && $0.isOnScreen
    }
    guard windows.count <= 1 else { throw Failure("Ambiguous native window") }
    return windows.first
}

@available(macOS 14.0, *)
func outputPixels(_ window: SCWindow, _ scale: Int, _ width: Int, _ height: Int) throws -> Data? {
    let filter = SCContentFilter(desktopIndependentWindow: window)
    guard filter.pointPixelScale == Float(scale) else { throw Failure("Backing scale changed") }
    let config = SCStreamConfiguration()
    config.width = width * scale
    config.height = Int(window.frame.height) * scale
    config.showsCursor = false
    config.ignoreShadowsSingleWindow = true
    let image: CGImage = try screenshot {
        SCScreenshotManager.captureImage(contentFilter: filter, configuration: config, completionHandler: $0)
    }
    guard image.width == config.width, image.height == config.height,
          let color = CGColorSpace(name: CGColorSpace.sRGB),
          let context = CGContext(data: nil, width: image.width, height: image.height,
                                  bitsPerComponent: 8, bytesPerRow: image.width * 4, space: color,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
          let raw = context.data else { throw Failure("Cannot inspect AppKit frame") }
    context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
    let pixels = raw.assumingMemoryBound(to: UInt8.self)
    func offset(_ x: Int, _ y: Int) -> Int {
        ((image.height - (height - y) * scale) * image.width + x * scale) * 4
    }
    // At y=403 the form paints a centered 360-point blue button. Check
    // inside and beyond each edge to distinguish old and resized layouts.
    for x in [width / 2 - 150, width / 2 + 150] {
        let p = offset(x, 403)
        guard pixels[p] < pixels[p+1], pixels[p+1] < pixels[p+2] else { return nil }
    }
    for x in [width / 2 - 200, width / 2 + 200] {
        let p = offset(x, 403)
        guard pixels[p] == 255, pixels[p+1] == 255, pixels[p+2] == 255 else { return nil }
    }
    // Only the backend output card is evidence of a refreshed result. The
    // title bar, input, pointer, menu and button focus are outside this band.
    let start = offset(0, 475)
    return Data(bytes: pixels.advanced(by: start), count: offset(0, min(height, 610)) - start)
}

@available(macOS 14.0, *)
func exercise() throws {
    // A command-line Swift interpreter has no WindowServer connection yet.
    _ = NSApplication.shared
    guard CommandLine.arguments.count == 2, AXIsProcessTrusted(),
          CGPreflightPostEventAccess(), CGPreflightScreenCaptureAccess() else {
        throw Failure("Requires an installed executable and existing AX, event and screen access")
    }
    let executable = URL(fileURLWithPath: CommandLine.arguments[1]).resolvingSymlinksInPath()
    let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false,
                                            attributes: [.posixPermissions: 0o700])
    defer { try? FileManager.default.removeItem(at: root) }
    let work = root.appendingPathComponent("work")
    try FileManager.default.createDirectory(at: work, withIntermediateDirectories: false)
    let file = root.appendingPathComponent("session.log")
    guard FileManager.default.createFile(atPath: file.path, contents: nil, attributes: [.posixPermissions: 0o600])
    else { throw Failure("Cannot create session transcript") }
    defer {
        if let bytes = try? Data(contentsOf: file) { FileHandle.standardError.write(bytes) }
    }
    let process = Process()
    process.executableURL = executable
    process.currentDirectoryURL = work
    process.arguments = ["--metis-native-window", "60", "2", "0.2"]
    process.standardError = try FileHandle(forWritingTo: file)
    process.standardInput = FileHandle.nullDevice
    try process.run()
    var child: pid_t = 0
    defer {
        if owns(process, child, executable) { kill(child, SIGTERM) }
        if process.isRunning { process.terminate() }
    }
    func marker(_ text: String) throws {
        try wait(text) {
            guard process.isRunning else { throw Failure("Supervisor exited before " + text) }
            return try String(contentsOf: file, encoding: .utf8).contains(text) ? () : nil
        }
    }
    try marker(" window=800x600\n")
    child = try transcript(file, process.processIdentifier)
    guard owns(process, child, executable) else { throw Failure("Unverified native frontend") }
    let app = AXUIElementCreateApplication(child)
    AXUIElementSetMessagingTimeout(app, 1)
    let window: AXUIElement = try wait("AX form") {
        (attribute(app, "AXWindows") as? [AXUIElement])?.first {
            attribute($0, "AXTitle") as? String == "Metis native form"
        }
    }
    let initial: SCWindow = try wait("visible form") {
        guard let current = try visibleWindow(child), current.frame.width == 800 else { return nil }
        return current
    }
    let header = initial.frame.height - 600
    guard (0...100).contains(header) else {
        throw Failure("Unexpected initial form bounds " + String(describing: initial.frame))
    }
    let scale = Int(SCContentFilter(desktopIndependentWindow: initial).pointPixelScale)
    guard (1...2).contains(scale) else { throw Failure("Unsupported display scale") }
    _ = try wait("original 800x600 form pixels") { try outputPixels(initial, scale, 800, 600) }
    var size = CGSize(width: 900, height: 700 + header)
    guard let value = AXValueCreate(.cgSize, &size),
          AXUIElementSetAttributeValue(window, "AXSize" as CFString, value) == .success
    else { throw Failure("AX form resize failed") }
    let resized: SCWindow = try wait("resized form") {
        guard let current = try visibleWindow(child), current.windowID == initial.windowID,
              current.frame.size == size else { return nil }
        return current
    }
    func check() throws {
        guard owns(process, child, executable), attribute(window, "AXFocused") as? Bool == true,
              NSWorkspace.shared.frontmostApplication?.processIdentifier == child,
              let current = try visibleWindow(child), current.windowID == initial.windowID,
              current.frame == resized.frame else { throw Failure("Window identity, focus or bounds changed") }
    }
    func frame(_ phase: String, after previous: Data? = nil) throws -> Data {
        var candidate: Data?
        return try wait(phase + " result pixels") {
            try check()
            let pixels = try outputPixels(resized, scale, 900, 700)
            defer { candidate = pixels }
            return pixels == candidate && pixels != previous ? pixels : nil
        }
    }
    let before = try frame("initial")
    try check()
    let source = CGEventSource(stateID: .combinedSessionState)
    func click(_ x: CGFloat, _ y: CGFloat) throws {
        // AppKit resolves window-local points only for its own NSWindows.
        // Construct the event in an unshown window at the observed screen
        // origin. postToPid then needs both that point and the real window
        // number; the two public window-under-pointer fields alone carry
        // neither. Quartz field 51 is not a named SDK constant. Reject the
        // host before posting if it does not hold our source window number
        // or if the target number cannot be written back and verified.
        guard let primary = NSScreen.screens.first, let number = CGEventField(rawValue: 51)
        else { throw Failure("Unsupported AppKit coordinate space or Quartz window field 51") }
        var bounds = resized.frame
        bounds.origin.y = primary.frame.maxY - bounds.maxY
        let coordinates = NSWindow(contentRect: bounds, styleMask: .borderless,
                                   backing: .buffered, defer: false)
        coordinates.isReleasedWhenClosed = false
        defer { coordinates.close() }
        let target = CGPoint(x: x, y: 700 - y)
        for type in [NSEvent.EventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
            guard let event = NSEvent.mouseEvent(with: type, location: target,
                modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: coordinates.windowNumber, context: nil,
                eventNumber: 1, clickCount: 1, pressure: 1)?.cgEvent,
                !coordinates.isVisible, coordinates.windowNumber > 0,
                event.getIntegerValueField(number) == Int64(coordinates.windowNumber),
                event.location == CGPoint(x: resized.frame.minX + x, y: resized.frame.maxY - 700 + y)
            else { throw Failure("Unsupported Quartz window field 51 or pointer geometry") }
            event.setIntegerValueField(number, value: Int64(resized.windowID))
            event.setIntegerValueField(.eventTargetUnixProcessID, value: Int64(child))
            event.setIntegerValueField(.mouseEventWindowUnderMousePointer, value: Int64(resized.windowID))
            event.setIntegerValueField(.mouseEventWindowUnderMousePointerThatCanHandleThisEvent,
                                       value: Int64(resized.windowID))
            guard event.getIntegerValueField(number) == Int64(resized.windowID),
                  owns(process, child, executable) else { throw Failure("Pointer target changed") }
            event.postToPid(child)
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
    }
    for down in [true, false] {
        guard owns(process, child, executable),
              let event = CGEvent(keyboardEventSource: source, virtualKey: 36, keyDown: down)
        else { throw Failure("Cannot construct Return") }
        event.flags = []
        event.postToPid(child)
        RunLoop.current.run(until: Date().addingTimeInterval(0.05))
    }
    try marker(" audit_sequence=2 frame=")
    let result = try frame("keyboard", after: before)
    try check()
    try click(450, 403)
    try marker(" audit_sequence=3 frame=")
    _ = try frame("pointer", after: result)
    try check()
    guard let button = attribute(window, "AXCloseButton"),
          CFGetTypeID(button) == AXUIElementGetTypeID(),
          AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString) == .success
    else { throw Failure("Window close request failed") }
    try wait("supervised shutdown") { process.isRunning ? nil : () }
    guard process.terminationStatus == 0,
          try transcript(file, process.processIdentifier, scale) == child
    else { throw Failure("Unverified AppKit shutdown") }
    print("Verified AppKit form at \(scale)x scale, resize, Return, click, four output frames and close")
}

do {
    if #available(macOS 14.0, *) { try exercise() }
    else { throw Failure("Single-window readback requires macOS 14 or newer") }
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
