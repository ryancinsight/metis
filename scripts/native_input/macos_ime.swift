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

func romajiRunning() throws -> Bool {
    // The input method may run as an extension, outside the list of
    // foreground applications. Do not log process lists or command lines.
    let query = Process()
    query.executableURL = URL(fileURLWithPath: "/usr/bin/pgrep")
    query.arguments = ["-f", "/JapaneseIM-RomajiTyping(\\.app/|$| )"]
    query.standardOutput = FileHandle.nullDevice
    try query.run()
    query.waitUntilExit()
    guard query.terminationStatus <= 1 else { throw InputFailure("Cannot inspect the input method") }
    return query.terminationStatus == 0
}

func withJapaneseInput(_ child: Process, _ run: (String) throws -> Void) throws {
    guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted" else { exit(2) }
    // macOS can restore a different input source when the key window changes.
    let deadline = ProcessInfo.processInfo.systemUptime + 8
    while NSWorkspace.shared.frontmostApplication?.processIdentifier != child.processIdentifier {
        guard child.isRunning, ProcessInfo.processInfo.systemUptime < deadline else {
            throw InputFailure("The native IME window never became active")
        }
        RunLoop.current.run(until: Date().addingTimeInterval(0.05))
    }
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
    RunLoop.current.run(until: Date().addingTimeInterval(0.5))
    let selected = TISSelectInputSource(mode)
    guard selected == noErr else {
        throw NSError(domain: "Kotoeri (method \(parent), mode \(enabled), selection \(selected))", code: Int(selected))
    }
    // Selecting a source can precede startup of the actual input service.
    // The nonprinting JIS Kana key requests Hiragana in the focused client.
    for down in [true, false] {
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == child.processIdentifier,
              let event = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(kVK_JIS_Kana), keyDown: down)
        else { throw InputFailure("Cannot select Hiragana on the active form") }
        event.post(tap: .cghidEventTap)
    }
    let ready = ProcessInfo.processInfo.systemUptime + 10
    repeat {
        RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        guard child.isRunning, ProcessInfo.processInfo.systemUptime < ready else {
            throw InputFailure("Japanese input service did not start")
        }
        if identifier(TISCopyCurrentKeyboardInputSource().takeRetainedValue()) == modeID,
           try romajiRunning() { break }
    } while true
    try run(modeID)
}

func verify() throws {
    let japanese = Array(CommandLine.arguments.dropFirst(2)) == ["--japanese"]
    guard (CommandLine.arguments.count == 2 || japanese), CGPreflightPostEventAccess() else {
        throw InputFailure("Requires permission to post to the test app and a native_ime executable")
    }
    let child = Process()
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
    func exercise(_ source: String?) throws {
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
    if japanese {
        try withJapaneseInput(child) { try exercise($0) }
    } else {
        try exercise(nil)
    }
    child.waitUntilExit()
    guard child.terminationStatus == 0 else { throw InputFailure("AppKit input failed") }
    print(japanese ? "AppKit observed あ commit and cancellation" : "AppKit observed é commit and the UTF-8 caret")
}

do { try verify() }
catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
