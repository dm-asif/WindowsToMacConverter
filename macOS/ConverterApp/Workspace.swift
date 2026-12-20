import AppKit
import SwiftUI
import UniformTypeIdentifiers

struct APIImport: Decodable {
    let dll: String
    let delayed: Bool
    let functions: [String]
    let resolution: String
}

struct Analysis: Decodable {
    let name, entry, sha256, architecture, format, subsystem, status, recommendation: String
    let installer_hint, icon_available: Bool
    let input_bytes, entries: Int64
    let imports: [APIImport]
    let indicators, warnings, blockers, unresolved, resources, exports: [String]
}

struct Estimate: Decodable {
    let app_bytes, runtime_bytes, dmg_budget, staging_bytes, working_copy_bytes, peak_additional, available: Int64
    let sufficient: Bool
    let notes: String
}

struct Product: Codable, Identifiable {
    let id, path, mode: String
    var date: Date?
    var hash: String?
    var originalIcon: Bool?
    var url: URL { URL(fileURLWithPath: path) }
}

struct Problem: Decodable {
    let code, message, recovery, log: String
}

private struct Envelope<T: Decodable>: Decodable {
    let data: T?
    let error: Problem?
}

private struct OldWrapper: Decodable {
    let input: String
    let runtime: String?
}

private struct RuntimeCheck: Decodable {
    let integrity: String
    let bytes: Int64
}

// The job owns its Rust pointer until the last task and progress read finish.
final class EngineJob: @unchecked Sendable {
    private let pointer = cv1_create()!
    deinit { cv1_drop(pointer) }
    func cancel() { cv1_cancel(pointer) }
    var bytes: Int64 { Int64(clamping: cv1_bytes(pointer)) }
    var files: UInt64 { cv1_files(pointer) }

    func submit(_ request: Data) -> Data {
        request.withUnsafeBytes { (buffer: UnsafeRawBufferPointer) -> Data in
            guard let value = cv1_request(pointer, buffer.bindMemory(to: UInt8.self).baseAddress, buffer.count)
            else { return Data() }
            defer { cv1_free(value) }
            return Data(bytes: value, count: strlen(value))
        }
    }
}

func disk(_ n: Int64) -> String {
    ByteCountFormatter.string(fromByteCount: n, countStyle: .file)
}

enum SectionID: String, CaseIterable, Identifiable {
    case convert = "New Conversion", apps = "My Applications", runtime = "Wine Runtime"
    case storage = "Storage", history = "History"
    var id: Self { self }
    var symbol: String {
        switch self {
        case .convert: return "square.and.arrow.down"
        case .apps: return "square.grid.2x2"
        case .runtime: return "shippingbox"
        case .storage: return "externaldrive"
        case .history: return "clock"
        }
    }
}

enum ExportMode: String, CaseIterable, Identifiable {
    case shared, personal, linked
    var id: Self { self }
    var title: String {
        switch self {
        case .shared: return "Shared Wine"
        case .personal: return "Private copy"
        case .linked: return "Linked files"
        }
    }
    var detail: String {
        switch self {
        case .shared: return "Copies your Windows files. Wine must remain installed at the selected path."
        case .personal: return "Includes a private copy of Wine and the selected files. Requires Rosetta. Portability is untested. Do not distribute."
        case .linked: return "Uses the originals and shared Wine in place. Running this app can change your original files. Keep both paths available."
        }
    }
}

@MainActor
final class Workspace: ObservableObject {
    @Published var selection: SectionID? = .convert
    @Published var input: URL?
    @Published var name = ""
    @Published var report: Analysis?
    @Published var estimate: Estimate?
    @Published var mode: ExportMode = .shared
    @Published var dmg = false
    @Published var installer = false
    @Published var previousApp: URL?
    @Published var iconEXE: URL?
    @Published var permission = false
    @Published var problem: Problem?
    @Published var running: EngineJob?
    @Published var operation = ""
    @Published var started = Date()
    @Published var runtimeState = "Unchecked"
    @Published var runtimePath = UserDefaults.standard.string(forKey: "wine") ?? "/Applications/Wine Devel.app"
    @Published var output = UserDefaults.standard.string(forKey: "destination") ??
        FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask)[0].path
    @Published var products = (try? JSONDecoder().decode([Product].self,
        from: UserDefaults.standard.data(forKey: "apps") ?? Data())) ?? []
    @Published var events = UserDefaults.standard.stringArray(forKey: "events") ?? []
    @Published var diagnostic = ""
    var busy: Bool { running != nil }
    var ready: Bool {
        report?.blockers.isEmpty == true && !name.isEmpty && estimate?.sufficient == true &&
        (mode != .personal || permission) && !busy
    }

    func record(_ label: String) {
        events.insert("\(Date().formatted())   \(label)", at: 0)
        events = Array(events.prefix(100))
        UserDefaults.standard.set(events, forKey: "events")
    }

    private func run<T: Decodable>(_ title: String, _ fields: [String: Any],
                                   _ completion: @escaping (T) -> Void) {
        guard !busy, let request = try? JSONSerialization.data(withJSONObject: fields) else { return }
        let job = EngineJob()
        running = job
        started = Date()
        problem = nil
        operation = title
        Task {
            let reply = await Task.detached(priority: .userInitiated) {
                job.submit(request)
            }.value
            running = nil
            do {
                let result = try JSONDecoder().decode(Envelope<T>.self, from: reply)
                if let data = result.data {
                    record("\(title) · Completed")
                    completion(data)
                } else if let error = result.error {
                    record("\(title) · \(error.code)")
                    problem = error
                }
            } catch {
                problem = Problem(code: "response", message: "The engine returned an unreadable response.",
                                  recovery: "Check the app version and retry.", log: "History")
            }
        }
    }

    func chooseInput() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = true
        panel.prompt = "Analyze"
        panel.message = "Choose an EXE installer, a portable program or a folder containing one EXE."
        if panel.runModal() == .OK, let url = panel.url { analyze(url) }
    }

    func upgrade(_ source: URL? = nil) {
        let selected: URL
        if let source {
            selected = source
        } else {
            let panel = NSOpenPanel()
            panel.allowedContentTypes = [.applicationBundle]
            panel.prompt = "Inspect App"
            panel.message = "Choose the old .app that keeps starting setup. Quit it first. The new app will reuse its Wine folder on this Mac."
            guard panel.runModal() == .OK, let url = panel.url else { return }
            selected = url
        }
        run("Inspect previous app", ["op": "inspect-wrapper", "input": selected.path]) { (wrapper: OldWrapper) in
            if let path = wrapper.runtime { self.runtimePath = path }
            self.mode = .shared
            self.dmg = false
            self.analyze(URL(fileURLWithPath: wrapper.input), upgrading: selected)
        }
    }

    func analyze(_ url: URL, upgrading: URL? = nil) {
        guard !busy, url.isFileURL else { return }
        selection = .convert
        previousApp = upgrading
        iconEXE = nil
        input = url
        report = nil
        estimate = nil
        permission = false
        run("Static analysis", ["op": "analyze", "input": url.path]) { (value: Analysis) in
            self.report = value
            self.installer = upgrading != nil || value.installer_hint
            self.name = upgrading.map { $0.deletingPathExtension().lastPathComponent + " Updated" } ?? value.name
            self.refresh()
        }
    }

    func refresh() {
        estimate = nil
        guard let input, report != nil else { return }
        run("Storage estimate", ["op": "estimate-storage", "input": input.path, "mode": mode.rawValue,
                                 "dmg": dmg, "output": output]) { (value: Estimate) in
            self.estimate = value
        }
    }

    func chooseDestination() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.canCreateDirectories = true
        panel.prompt = "Choose Output"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        output = url.path
        UserDefaults.standard.set(output, forKey: "destination")
        refresh()
    }

    func chooseIconEXE() {
        let panel = NSOpenPanel()
        panel.message = "Choose a Windows EXE to use its icon. The file is read without running it."
        panel.prompt = "Use Icon"
        if let type = UTType(filenameExtension: "exe") { panel.allowedContentTypes = [type] }
        if panel.runModal() == .OK, let url = panel.url { iconEXE = url }
    }

    func chooseWine() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.applicationBundle]
        panel.prompt = "Check Wine"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        runtimePath = url.path
        UserDefaults.standard.set(runtimePath, forKey: "wine")
        inspect()
    }

    func inspect() {
        runtimeState = "Unchecked"
        run("Runtime integrity", ["op": "inspect-runtime", "runtime": runtimePath]) { (check: RuntimeCheck) in
            self.runtimeState = "Checksum \(check.integrity) · \(disk(check.bytes))"
        }
    }

    func build() {
        guard ready, let input, let report, let resources = Bundle.main.resourceURL else { return }
        var request: [String: Any] = [
            "installer": installer,
            "op": dmg ? "export-dmg" : "build-wrapper", "input": input.path,
            "output": output, "mode": mode.rawValue, "name": name,
            "runtime": runtimePath, "expected": report.sha256, "personal_rights": permission,
            "launcher": resources.appendingPathComponent("LauncherTemplate").path,
            "icon": resources.appendingPathComponent("AppIcon.icns").path
        ]
        if let iconEXE { request["icon_exe"] = iconEXE.path }
        if let previousApp { request["previous_app"] = previousApp.path }
        run(dmg ? "Disk image export" : "Application export", request) { (item: Product) in
            var saved = item
            saved.date = Date()
            saved.hash = report.sha256
            self.products.insert(saved, at: 0)
            self.save()
            self.selection = .apps
        }
    }

    func save() {
        if let data = try? JSONEncoder().encode(products) {
            UserDefaults.standard.set(data, forKey: "apps")
        }
    }

    // When a disk image has been copied into Applications, reopen that exact
    // wrapper instead of repeatedly mounting the disk image.
    func preferredURL(for product: Product) -> URL {
        let name = product.url.deletingPathExtension().lastPathComponent + ".app"
        for folder in [URL(fileURLWithPath: "/Applications"), FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Applications")] {
            let app = folder.appendingPathComponent(name)
            if Bundle(url: app)?.bundleIdentifier == "local.converter.app.a" + product.id {
                return app
            }
        }
        return product.url
    }

    func open(_ product: Product) {
        let url = preferredURL(for: product)
        guard NSWorkspace.shared.open(url) else {
            problem = Problem(code: "open", message: "Finder could not open this item.",
                              recovery: "Reconnect the volume or check the saved path.", log: "History")
            return
        }
        record("Requested open · \(url.lastPathComponent)")
    }

    func exportReport() {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "Converter-diagnostics.txt"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        let summary = ["Converter · arm64", ProcessInfo.processInfo.operatingSystemVersionString,
                       "Wine Devel 11.23 · \(runtimeState)", "No inputs or paths included"] +
            events.filter { !$0.contains("Requested open") }
        do { try summary.joined(separator: "\n").write(to: url, atomically: true, encoding: .utf8) }
        catch { diagnostic = error.localizedDescription }
    }
}
