import AppKit

private struct ResultRecord: Decodable {
    struct Failure: Decodable { let message, recovery, log: String }
    struct Completed: Decodable { let status, log: String }
    let data: Completed?
    let error: Failure?
}

private final class LaunchJob: @unchecked Sendable {
    let pointer = cv1_create()!
    deinit { cv1_drop(pointer) }

    func start(bundle: String, support: String) -> Data {
        bundle.withCString { path in
            support.withCString { directory in
                guard let text = cv1_launch_confirmed(pointer, path, directory) else { return Data() }
                defer { cv1_free(text) }
                return Data(bytes: text, count: strlen(text))
            }
        }
    }
}

@main
@MainActor
struct Launcher {
    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.activate(ignoringOtherApps: true)
        let title = Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Windows application"
        let confirm = NSAlert()
        confirm.alertStyle = .warning
        confirm.messageText = "Run \(title) with Wine?"
        confirm.informativeText = """
        Only continue if you trust this application and its files. Wine can access your data with your permissions. A separate prefix is not a security sandbox. Linked apps may change their original files. Local logs may include personal information.
        """
        confirm.addButton(withTitle: "Cancel")
        confirm.addButton(withTitle: "Run with Wine")
        guard confirm.runModal() == .alertSecondButtonReturn else { return }

        let panel = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 420, height: 92),
                             styleMask: [.titled, .miniaturizable], backing: .buffered, defer: false)
        panel.title = title
        let message = NSTextField(labelWithString: "Checking files and running Wine…")
        message.frame = NSRect(x: 60, y: 35, width: 350, height: 24)
        let spinner = NSProgressIndicator(frame: NSRect(x: 21, y: 34, width: 24, height: 24))
        spinner.style = .spinning
        spinner.startAnimation(nil)
        panel.contentView?.addSubview(message)
        panel.contentView?.addSubview(spinner)
        panel.center()
        panel.makeKeyAndOrderFront(nil)
        let bundle = Bundle.main.bundlePath
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].path
        let job = LaunchJob()
        Task { @MainActor in
            let data = await Task.detached(priority: .userInitiated) {
                job.start(bundle: bundle, support: support)
            }.value
            panel.orderOut(nil)
            let result = try? JSONDecoder().decode(ResultRecord.self, from: data)
            let alert = NSAlert()
            alert.messageText = result?.data?.status ?? "Could not run \(title)"
            alert.informativeText = "Check the log to review the Windows program’s output."
            if let failure = result?.error {
                alert.alertStyle = .warning
                alert.informativeText = "\(failure.message)\n\n\(failure.recovery)\n\n\(failure.log)"
            }
            alert.addButton(withTitle: "Close")
            alert.addButton(withTitle: "Show Logs")
            if alert.runModal() == .alertSecondButtonReturn {
                let directory = URL(fileURLWithPath: support).appendingPathComponent("Converter/Runs")
                if let log = result?.data?.log {
                    NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: log)])
                } else if !NSWorkspace.shared.open(directory) {
                    NSWorkspace.shared.open(URL(fileURLWithPath: support))
                }
            }
            app.terminate(nil)
        }
        app.run()
    }
}
