// Exercise U.S. dead keys locally or Japanese input on a disposable runner.
import AppKit
import ApplicationServices
import Carbon

struct InputFailure: Error {
    let message: String
    init(_ message: String) { self.message = message }
}

func marker(_ expected: String, _ pipe: Pipe) throws {
    let fd = pipe.fileHandleForReading.fileDescriptor
    var bytes = [UInt8]()
    var descriptor = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
    for _ in 0...expected.utf8.count {
        var byte: UInt8 = 0
        guard poll(&descriptor, 1, 5000) == 1, read(fd, &byte, 1) == 1 else {
            throw InputFailure("No confirmation of \(expected)")
        }
        bytes.append(byte)
    }
    guard bytes == Array((expected + "\n").utf8) else {
        throw InputFailure("Unexpected input state while awaiting \(expected)")
    }
}

func identifier(_ source: TISInputSource) -> String {
    guard let pointer = TISGetInputSourceProperty(source, kTISPropertyInputSourceID) else { return "" }
    return Unmanaged<CFString>.fromOpaque(pointer).takeUnretainedValue() as String
}

// Enabling a new source and selecting its identifier can both succeed while
// AppKit is still passing Latin keys through. Check an independent NSTextView
// for marked Hiragana before launching the tested process. Never retry keys
// in the Métis fixture or use this reference as evidence for its behavior.
func requireMarkedHiragana(_ source: TISInputSource) throws {
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    app.finishLaunching()
    let frame = NSRect(x: 0, y: 0, width: 360, height: 100)
    let window = NSWindow(contentRect: frame, styleMask: [.titled], backing: .buffered, defer: false)
    window.isReleasedWhenClosed = false
    let field = NSTextView(frame: frame)
    window.contentView = field
    window.makeKeyAndOrderFront(nil)
    defer { window.close() }
    guard window.makeFirstResponder(field) else { throw InputFailure("Cannot focus the AppKit reference") }
    // The previous foreground process has already exited. A cooperative
    // activation request can leave this command-line client inactive.
    app.activate(ignoringOtherApps: true)
    func pump(_ seconds: Double) {
        let until = Date().addingTimeInterval(seconds)
        while Date() < until, let event = app.nextEvent(matching: .any, until: until, inMode: .default, dequeue: true) {
            app.sendEvent(event)
        }
    }
    let end = ProcessInfo.processInfo.systemUptime + 12
    var requests = 0
    while ProcessInfo.processInfo.systemUptime < end {
        pump(0.1)
        guard app.isActive, window.isKeyWindow else { continue }
        if field.hasMarkedText(), field.string == "あ" {
            print("AppKit reference observed marked Hiragana after", requests, "requests")
            field.inputContext?.discardMarkedText()
            return
        }
        if field.hasMarkedText() { continue }
        guard field.string.isEmpty || field.string == "a" else {
            throw InputFailure("Unexpected text from the AppKit reference")
        }
        field.string = ""
        guard TISSelectInputSource(source) == noErr else { throw InputFailure("Cannot select Japanese mode") }
        pump(0.25)
        guard field.inputContext?.selectedKeyboardInputSource == identifier(source) else { continue }
        for down in [true, false] {
            guard app.isActive, window.isKeyWindow,
                  let key = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(kVK_ANSI_A), keyDown: down)
            else { throw InputFailure("Cannot type in the AppKit reference") }
            key.post(tap: .cghidEventTap)
        }
        requests += 1
        pump(0.3)
    }
    throw InputFailure("No AppKit marked Hiragana after \(requests) requests (active \(app.isActive), key \(window.isKeyWindow), source \(field.inputContext?.selectedKeyboardInputSource ?? "unknown"))")
}

func withJapaneseInput(_ run: (String) throws -> Void) throws {
    guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted" else { exit(2) }
    let sources = TISCreateInputSourceList(nil, true).takeRetainedValue() as! [TISInputSource]
    let japanese = sources.filter { identifier($0).hasSuffix(".Japanese") && identifier($0).contains("Kotoeri") }
    print("Japanese modes", japanese.map(identifier))
    // The enabled flag of a mode can be true while its input method is
    // disabled. KanaTyping also maps the physical A key differently.
    let methodID = "com.apple.inputmethod.Kotoeri.RomajiTyping"
    let modeID = methodID + ".Japanese"
    guard CGPreflightPostEventAccess(),
          let method = sources.first(where: { identifier($0) == methodID }),
          let mode = japanese.first(where: { identifier($0) == modeID }) else {
        throw NSError(domain: "Japanese keyboard input source unavailable", code: 1)
    }
    let original = TISCopyCurrentKeyboardInputSource().takeRetainedValue()
    let active = TISCreateInputSourceList(nil, false).takeRetainedValue() as! [TISInputSource]
    let parent = TISEnableInputSource(method)
    defer {
        precondition(TISSelectInputSource(original) == noErr)
        if !active.contains(where: { identifier($0) == methodID }) {
            precondition(TISDisableInputSource(method) == noErr)
        }
    }
    let enabled = TISEnableInputSource(mode)
    let deadline = ProcessInfo.processInfo.systemUptime + 8
    repeat {
        RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        let enabledSources = TISCreateInputSourceList(nil, false).takeRetainedValue() as! [TISInputSource]
        if enabledSources.contains(where: { identifier($0) == modeID }) && parent == noErr && enabled == noErr {
            break
        }
        guard ProcessInfo.processInfo.systemUptime < deadline else {
            throw InputFailure("Kotoeri registration failed (method \(parent), mode \(enabled))")
        }
    } while true
    try requireMarkedHiragana(mode)
    try run(modeID)
}

func verify() throws {
    let japanese = Array(CommandLine.arguments.dropFirst(2)) == ["--japanese"]
    guard (CommandLine.arguments.count == 2 || japanese), CGPreflightPostEventAccess() else {
        throw InputFailure("Requires permission to post to the test app and a native_ime executable")
    }
    if japanese {
        try withJapaneseInput { try exercise(source: $0, japanese: true) }
    } else {
        let active = identifier(TISCopyCurrentKeyboardInputSource().takeRetainedValue())
        try exercise(source: active, japanese: false)
    }
}

func exercise(source: String, japanese: Bool) throws {
    let child = Process()
    var env = ProcessInfo.processInfo.environment
    env["METIS_PROBE_INPUT_SOURCE"] = source
    child.environment = env
    child.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
    child.arguments = japanese ? ["3042", "--cancel"] : ["00E9"]
    let pipe = Pipe()
    child.standardOutput = pipe
    try child.run()
    defer {
        if child.isRunning { child.terminate() }
        child.waitUntilExit()
    }
    try marker("ready", pipe)
    // Read this window's NSTextInputContext, not just the source reported
    // to the Swift process. Do not send even one letter until they agree.
    try marker("source", pipe)
    print("AppKit confirmed input context", source)
    func typeKeys(_ source: String?) throws {
        // Option-E begins preedit. E commits one composed scalar, two UTF-8 bytes.
        // Delete the single marked Japanese syllable. Escape may first
        // dismiss conversion candidates while the syllable remains marked.
        let steps: [(CGKeyCode, CGEventFlags, String)] = japanese
            ? [(0, [], "preview"), (36, [], "commit"), (0, [], "preview"), (51, [], "cancel")]
            : [(14, .maskAlternate, "preview"), (14, [], "commit")]
        for (code, flags, phase) in steps {
            if let source {
                // Let the input manager finish the previous key-up and marked
                // range update before delivering another physical key.
                RunLoop.current.run(until: Date().addingTimeInterval(0.2))
                guard identifier(TISCopyCurrentKeyboardInputSource().takeRetainedValue()) == source,
                      NSWorkspace.shared.frontmostApplication?.processIdentifier == child.processIdentifier
                else { throw InputFailure("Lost Japanese input or keyboard focus before " + phase) }
            }
            for down in [true, false] {
                guard child.isRunning,
                      let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
                else { throw InputFailure("Cannot send a key to the test window") }
                event.flags = flags
                if source != nil {
                    event.post(tap: .cghidEventTap)
                } else {
                    event.postToPid(child.processIdentifier)
                }
            }
            try marker(phase, pipe)
            print("AppKit confirmed", phase)
        }
    }
    try typeKeys(japanese ? source : nil)
    child.waitUntilExit()
    guard child.terminationStatus == 0 else { throw InputFailure("AppKit input failed") }
    print(japanese ? "AppKit observed あ commit and cancellation" : "AppKit observed é commit and the UTF-8 caret")
}

do { try verify() }
catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
