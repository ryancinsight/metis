// Only on disposable hosted macOS sessions. Never opt a user's Mac into a source.
import AppKit
import Carbon

func identifier(_ source: TISInputSource) -> String {
    guard let pointer = TISGetInputSourceProperty(source, kTISPropertyInputSourceID) else { return "" }
    return Unmanaged<CFString>.fromOpaque(pointer).takeUnretainedValue() as String
}
func probe() throws {
    guard ProcessInfo.processInfo.environment["RUNNER_ENVIRONMENT"] == "github-hosted" else { exit(2) }
    print("AppKit AX trusted", AXIsProcessTrusted(), "event access", CGPreflightPostEventAccess(),
          "VoiceOver active", NSWorkspace.shared.isVoiceOverEnabled)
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
        print("::warning::This runner cannot drive a Japanese input source")
        return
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
    RunLoop.current.run(until: Date().addingTimeInterval(0.5))
    guard selected == noErr, identifier(TISCopyCurrentKeyboardInputSource().takeRetainedValue()) == modeID else {
        throw NSError(domain: "Kotoeri (method \(parent), mode \(enabled), selection \(selected))", code: Int(selected))
    }
    let probe = Process()
    probe.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
    probe.arguments = [CommandLine.arguments[2], "--japanese"]
    try probe.run()
    probe.waitUntilExit()
    guard probe.terminationStatus == 0 else { throw NSError(domain: "Japanese IME", code: 1) }
}
do { try probe() }
catch {
    FileHandle.standardError.write(Data("Japanese input verification failed: \(error)\n".utf8))
    exit(1)
}
