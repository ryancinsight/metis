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
    guard CGPreflightPostEventAccess(), let mode = japanese.first else {
        print("::warning::This runner cannot drive a Japanese input source")
        return
    }
    let original = TISCopyCurrentKeyboardInputSource().takeRetainedValue()
    defer { precondition(TISSelectInputSource(original) == noErr) }
    let enabled = TISEnableInputSource(mode)
    let selected = TISSelectInputSource(mode)
    guard selected == noErr, identifier(TISCopyCurrentKeyboardInputSource().takeRetainedValue()) == identifier(mode) else {
        print("::warning::Japanese source unavailable", enabled, selected)
        return
    }
    let probe = Process()
    probe.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
    probe.arguments = [CommandLine.arguments[2], "--japanese"]
    try probe.run()
    probe.waitUntilExit()
    guard probe.terminationStatus == 0 else { exit(1) }
}
try probe()
