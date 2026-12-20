import AppKit
import UniformTypeIdentifiers

private struct Reply: Decodable {
    struct Failure: Decodable { let message, recovery, log: String }
    struct Step: Decodable {
        let kind: String
        let path, sha256, drive: String?
        let candidates: [String]?
    }
    let data: Step?
    let error: Failure?
}

private final class LaunchJob: @unchecked Sendable {
    private let pointer = cv1_create()!
    deinit { cv1_drop(pointer) }

    func submit(bundle: String, support: String, request: Data) -> Data {
        bundle.withCString { path in
            support.withCString { directory in
                request.withUnsafeBytes { (bytes: UnsafeRawBufferPointer) -> Data in
                    guard let text = cv2_launch_action(pointer, path, directory,
                        bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count) else { return Data() }
                    defer { cv1_free(text) }
                    return Data(bytes: text, count: strlen(text))
                }
            }
        }
    }
}

@main
@MainActor
struct Launcher {
    private static let title = Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Windows application"
    private static let warning = "Only run software you trust. Wine can access your files with your permissions. A Wine prefix is not a sandbox. Linked files can change. Logs may contain private information."

    private static func confirm(_ heading: String, _ detail: String, _ button: String, change: Bool = false) -> NSApplication.ModalResponse {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = heading
        alert.informativeText = detail + "\n\n" + warning
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: button)
        if change { alert.addButton(withTitle: "Change EXE…") }
        return alert.runModal()
    }

    private static func choose(_ step: Reply.Step, allowRetry: Bool) -> [String: String]? {
        guard let drive = step.drive else { return nil }
        let root = URL(fileURLWithPath: drive)
        let choices = step.candidates ?? []
        let panel = NSAlert()
        panel.messageText = "Choose the installed program"
        panel.informativeText = """
        Finish setup first. Select the main EXE inside this app’s C: drive, such as VideoLAN/VLC/vlc.exe. It will be saved for future launches. Choose Later if installation is still in progress.
        """
        let menu = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 460, height: 28), pullsDown: false)
        if !choices.isEmpty {
            menu.addItems(withTitles: choices)
            menu.selectItem(at: 0)
            panel.accessoryView = menu
        }
        panel.addButton(withTitle: "Later")
        if !choices.isEmpty { panel.addButton(withTitle: "Save EXE") }
        panel.addButton(withTitle: "Browse…")
        if allowRetry { panel.addButton(withTitle: "Retry Setup…") }
        let button = panel.runModal().rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
        if button == 0 { return nil }
        if !choices.isEmpty && button == 1 {
            guard choices.indices.contains(menu.indexOfSelectedItem) else { return nil }
            return ["action": "select", "path": root.appendingPathComponent(choices[menu.indexOfSelectedItem]).path]
        }
        if button == (choices.isEmpty ? 1 : 2) {
            let files = NSOpenPanel()
            files.directoryURL = root
            files.prompt = "Save EXE"
            files.message = "Choose the main EXE inside this Wine drive."
            if let exe = UTType(filenameExtension: "exe") { files.allowedContentTypes = [exe] }
            guard files.runModal() == .OK, let path = files.url?.path else { return nil }
            return ["action": "select", "path": path]
        }
        if allowRetry && button == (choices.isEmpty ? 2 : 3) &&
            confirm("Run setup again?", "Use this only if installation did not finish. Setup may change existing files in this Wine drive.", "Retry Setup") == .alertSecondButtonReturn {
            return ["action": "retry"]
        }
        return nil
    }

    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.activate(ignoringOtherApps: true)
        let panel = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 430, height: 92),
                             styleMask: [.titled, .miniaturizable], backing: .buffered, defer: false)
        panel.title = title
        let message = NSTextField(labelWithString: "Checking application…")
        message.frame = NSRect(x: 60, y: 35, width: 360, height: 24)
        let spinner = NSProgressIndicator(frame: NSRect(x: 21, y: 34, width: 24, height: 24))
        spinner.style = .spinning
        spinner.startAnimation(nil)
        panel.contentView?.addSubview(message)
        panel.contentView?.addSubview(spinner)
        panel.center()
        let bundle = Bundle.main.bundlePath
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].path
        let job = LaunchJob()
        Task { @MainActor in
            defer { app.terminate(nil) }
            var command = ["action": "plan"]
            while let request = try? JSONEncoder().encode(command) {
                let action = command["action"]
                switch action {
                case "setup", "retry": message.stringValue = "Waiting for setup to finish…"
                case "run", "portable": message.stringValue = "Running with Wine…"
                case "select": message.stringValue = "Checking and saving your EXE…"
                default: message.stringValue = "Checking application…"
                }
                panel.makeKeyAndOrderFront(nil)
                let data = await Task.detached(priority: .userInitiated) {
                    job.submit(bundle: bundle, support: support, request: request)
                }.value
                panel.orderOut(nil)
                let reply = try? JSONDecoder().decode(Reply.self, from: data)
                guard let step = reply?.data else {
                    app.activate(ignoringOtherApps: true)
                    let alert = NSAlert()
                    alert.messageText = "Could not open \(title)"
                    alert.informativeText = "The launcher received an invalid response."
                    if let failure = reply?.error {
                        alert.informativeText = "\(failure.message)\n\n\(failure.recovery)\n\n\(failure.log)"
                    }
                    alert.addButton(withTitle: "Close")
                    alert.addButton(withTitle: "Show Logs")
                    if action == "select" { alert.addButton(withTitle: "Choose Again…") }
                    let response = alert.runModal()
                    if response == .alertThirdButtonReturn {
                        command = ["action": "choose"]
                        continue
                    }
                    if response == .alertSecondButtonReturn {
                        let directory = URL(fileURLWithPath: support).appendingPathComponent("Converter/Runs")
                        NSWorkspace.shared.open(directory)
                    }
                    return
                }
                switch step.kind {
                case "setup":
                    let detail = "Run \(step.path ?? "setup") once. Finish the installer, then save the installed EXE. If setup offers to launch the app, uncheck that option."
                    guard confirm("Install \(title) with Wine?", detail, "Run Installer") == .alertSecondButtonReturn else { return }
                    command = ["action": "setup"]
                case "choose":
                    app.activate(ignoringOtherApps: true)
                    guard let choice = choose(step, allowRetry: action == "plan") else { return }
                    command = choice
                case "saved":
                    command = ["action": "plan"]
                case "run", "portable":
                    guard let path = step.path else { return }
                    let saved = step.kind == "run"
                    let response = confirm("Run \(title) with Wine?", (saved ? "Saved program\n" : "Portable program\n") + path,
                                           "Run with Wine", change: saved)
                    if response == .alertThirdButtonReturn {
                        command = ["action": "choose"]
                    } else if response == .alertSecondButtonReturn {
                        command = saved ? ["action": "run", "path": path, "sha256": step.sha256 ?? ""] : ["action": "portable"]
                    } else { return }
                default: return
                }
            }
        }
        app.run()
    }
}
