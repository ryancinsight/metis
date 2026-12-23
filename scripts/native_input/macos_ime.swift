// Exercise AppKit's U.S. dead-key input source on a dedicated process.
import AppKit
import ApplicationServices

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
    // Option-E begins preedit. E commits one composed scalar, two UTF-8 bytes.
    // Delete the single marked Japanese syllable. Escape may first
    // dismiss conversion candidates while the syllable remains marked.
    let steps: [(CGKeyCode, CGEventFlags, String)] = japanese
        ? [(0, [], "preview"), (36, [], "commit"), (0, [], "preview"), (51, [], "cancel")]
        : [(14, .maskAlternate, "preview"), (14, [], "commit")]
    for (code, flags, phase) in steps {
        for down in [true, false] {
            guard child.isRunning,
                  let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
            else { throw InputFailure("Cannot send a key to the test window") }
            event.flags = flags
            event.postToPid(child.processIdentifier)
        }
        try marker(phase, pipe)
        print("AppKit confirmed", phase)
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
