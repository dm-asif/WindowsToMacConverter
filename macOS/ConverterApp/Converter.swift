import SwiftUI

@main
struct ConverterApp: App {
    @StateObject private var workspace = Workspace()
    var body: some Scene {
        Window(Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Converter", id: "main") {
            ContentView(model: workspace).frame(minWidth: 840, minHeight: 605)
        }
        .defaultSize(width: 980, height: 730)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("Analyze EXE or Folder…") { workspace.chooseInput() }
                    .keyboardShortcut("o").disabled(workspace.busy)
            }
        }
    }
}

struct ContentView: View {
    @ObservedObject var model: Workspace
    @State private var over = false
    @State private var filter = ""
    var body: some View {
        NavigationSplitView {
            List(selection: $model.selection) {
                ForEach(SectionID.allCases) { section in
                    Label(section.rawValue, systemImage: section.symbol).tag(section)
                }
            }
            .navigationSplitViewColumnWidth(min: 178, ideal: 205)
            .safeAreaInset(edge: .bottom) {
                VStack(alignment: .leading, spacing: 5) {
                    Label("Wine Devel 11.23", systemImage: "shippingbox")
                    Text(model.runtimeState).font(.caption).foregroundStyle(.secondary)
                }.frame(maxWidth: .infinity, alignment: .leading).padding()
            }
        } detail: {
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    Text((model.selection ?? .convert).rawValue).font(.largeTitle.weight(.semibold))
                    switch model.selection ?? .convert {
                    case .convert: conversion
                    case .apps: library
                    case .runtime: runtime
                    case .storage: storage
                    case .history: history
                    }
                }
                .frame(maxWidth: 760, alignment: .leading)
                .padding(30).frame(maxWidth: .infinity)
            }
            .background(Color(nsColor: .windowBackgroundColor))
        }
        .disabled(model.busy)
        .toolbar {
            Button(action: model.chooseInput) { Label("Open", systemImage: "folder.badge.plus") }
                .disabled(model.busy).help("Analyze an EXE or folder")
        }
        .safeAreaInset(edge: .bottom) {
            if let job = model.running {
                TimelineView(.periodic(from: .now, by: 0.5)) { time in
                    HStack(spacing: 12) {
                        ProgressView().controlSize(.small)
                        VStack(alignment: .leading) {
                            Text(model.operation).font(.headline)
                            Text("\(job.files) file passes · \(disk(job.bytes)) read · \(Int(time.date.timeIntervalSince(model.started))) s")
                                .monospacedDigit().font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button("Cancel") { job.cancel() }.keyboardShortcut(.cancelAction)
                    }.padding().background(.regularMaterial)
                }
            }
        }
        .alert("Operation stopped", isPresented: Binding(get: { model.problem != nil },
                  set: { if !$0 { model.problem = nil } })) {
            Button("OK") { model.problem = nil }
        } message: {
            if let e = model.problem { Text("\(e.message)\n\n\(e.recovery)\n\n\(e.code) · \(e.log)") }
        }
    }

    @ViewBuilder private var conversion: some View {
        if let report = model.report {
            HStack {
                Image(systemName: "doc.badge.gearshape").font(.largeTitle).foregroundStyle(.tint)
                VStack(alignment: .leading, spacing: 4) {
                    Text(report.entry).font(.title3.bold()).lineLimit(2)
                    Text("\(report.format)  ·  \(report.architecture)  ·  \(report.subsystem)  ·  \(disk(report.input_bytes))")
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Button("Change…", action: model.chooseInput)
            }
            Findings(report: report)
            if report.blockers.isEmpty {
                GroupBox {
                    VStack(alignment: .leading, spacing: 14) {
                        TextField("Application name", text: $model.name)
                        HStack {
                            Text("Icon").foregroundStyle(.secondary)
                            Text(model.iconEXE?.lastPathComponent ?? (report.icon_available ? "Original EXE" : "Converter default"))
                                .lineLimit(1).truncationMode(.middle)
                            Spacer()
                            if model.iconEXE != nil { Button("Reset") { model.iconEXE = nil } }
                            Button("Choose Icon EXE…", action: model.chooseIconEXE)
                        }
                        Picker("Program", selection: $model.installer) {
                            Text("Portable EXE").tag(false)
                            Text("Install once").tag(true)
                        }.pickerStyle(.segmented)
                        .disabled(report.installer_hint || model.previousApp != nil)
                        if let previous = model.previousApp {
                            Text("Reusing the Wine folder from " + previous.lastPathComponent + ". Keep the old app closed. Select the installed EXE when the new app opens.")
                                .font(.callout)
                        } else if model.installer {
                            Text("Run setup once on this Mac. Save the installed EXE, then reopen the same app to launch it. Allow extra disk space for installation.")
                                .font(.callout)
                        }
                        Picker("Package", selection: $model.mode) {
                            ForEach(ExportMode.allCases) { Text($0.title).tag($0) }
                        }.pickerStyle(.segmented)
                        .onChange(of: model.mode) { _, _ in model.permission = false; model.refresh() }
                        Text(model.mode.detail).font(.callout).foregroundStyle(.secondary)
                        if model.mode == .personal {
                            Toggle("I have permission to make this private copy.", isOn: $model.permission)
                        }
                        Picker("Output", selection: $model.dmg) {
                            Text("Application (.app)").tag(false)
                            Text("Disk image (.dmg)").tag(true)
                        }.pickerStyle(.radioGroup).horizontalRadioGroupLayout()
                        .onChange(of: model.dmg) { _, _ in model.refresh() }
                        destination
                        HStack {
                            Text("Wine").foregroundStyle(.secondary)
                            Text(model.runtimePath).lineLimit(1).truncationMode(.middle)
                            Spacer()
                            Button("Choose…", action: model.chooseWine)
                        }
                    }.padding(10)
                }
                estimate
                HStack {
                    Text("Development export · Ad hoc signature · No notarization")
                        .font(.caption).foregroundStyle(.secondary)
                    Spacer()
                    Button(model.dmg ? "Create Disk Image" : "Create Application", action: model.build)
                        .buttonStyle(.borderedProminent).controlSize(.large).disabled(!model.ready)
                }
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "square.and.arrow.down.on.square")
                    .font(.system(size: 44, weight: .light)).foregroundStyle(.tint)
                Text("Drop a Windows app here").font(.title2.weight(.medium))
                Text("Choose a setup EXE, a portable EXE or a folder with one EXE.")
                    .foregroundStyle(.secondary).multilineTextAlignment(.center)
                Button("Choose EXE or Folder…", action: model.chooseInput)
                    .buttonStyle(.borderedProminent).controlSize(.large)
                Button("Upgrade Existing Installer App…") { model.upgrade() }
                    .help("Reuse the Wine folder from an earlier Converter app that starts setup every time")
                Text("Analysis stays on this Mac and never runs the program.").font(.caption)
            }.padding(36).frame(maxWidth: .infinity, minHeight: 280)
            .background(Color.accentColor.opacity(over ? 0.12 : 0.035), in: RoundedRectangle(cornerRadius: 18))
            .overlay(RoundedRectangle(cornerRadius: 18).strokeBorder(Color.accentColor.opacity(over ? 1 : 0.38),
                      style: StrokeStyle(lineWidth: 1.5, dash: [6,5])))
            .dropDestination(for: URL.self) { urls, _ in
                guard urls.count == 1, let url = urls.first, url.isFileURL, !model.busy else { return false }
                model.analyze(url)
                return true
            } isTargeted: { over = $0 }
            destination
            if !model.products.isEmpty {
                Text("Recent exports").font(.headline)
                ForEach(model.products.prefix(3)) { product in productRow(product) }
            } else {
                Button("Check Wine requirements") { model.selection = .runtime }
            }
        }
    }

    private var destination: some View {
        HStack {
            Label(model.output, systemImage: "folder").lineLimit(1).truncationMode(.middle)
            Spacer()
            Button("Output Folder…", action: model.chooseDestination)
        }
    }

    @ViewBuilder private var estimate: some View {
        if let e = model.estimate {
            Grid(alignment: .leading, horizontalSpacing: 28, verticalSpacing: 8) {
                GridRow { Text("Application estimate"); Text(disk(e.app_bytes)) }
                if model.dmg {
                    GridRow { Text("Image budget"); Text(disk(e.dmg_budget)) }
                    GridRow { Text("Working space"); Text(disk(e.staging_bytes)) }
                }
                GridRow { Text("Peak additional space"); Text(disk(e.peak_additional)).bold() }
                GridRow { Text("Available on output volume"); Text(disk(e.available)) }
                if e.working_copy_bytes > 0 {
                    GridRow { Text("First run · working files on Mac"); Text(disk(e.working_copy_bytes)) }
                }
            }.monospacedDigit()
            if !e.sufficient { Label("Insufficient space", systemImage: "exclamationmark.triangle").foregroundStyle(.orange) }
            Text(e.notes).font(.caption).foregroundStyle(.secondary)
        }
    }

    private var storage: some View {
        VStack(alignment: .leading, spacing: 16) {
            destination
            if model.report == nil {
                Text("Analyze a program to estimate export space on this volume.")
            } else {
                estimate
                Button("Refresh Estimate", action: model.refresh)
            }
            Divider()
            Text("Application data").font(.headline)
            Text("Each wrapper keeps a private prefix and launch log in ~/Library/Application Support/Converter/Runs. Removing a library record leaves this data intact.")
            Button("Show Application Support") {
                NSWorkspace.shared.open(FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0])
            }
        }
    }

    private var runtime: some View {
        VStack(alignment: .leading, spacing: 16) {
            Label("Wine Devel 11.23", systemImage: "shippingbox").font(.title2)
            Text("Experimental · Windows x86 and x64 · Requires Rosetta")
            Text(model.runtimePath).textSelection(.enabled).foregroundStyle(.secondary)
            HStack {
                Button("Choose Wine App…", action: model.chooseWine)
                Button("Verify Integrity", action: model.inspect)
            }
            Text(model.runtimeState).bold()
            Divider()
            Text("Use the original Wine Devel app from the pinned release. The engine checks the complete installation before packaging and launch. Integrity alone cannot confirm execution or Apple approval.")
            Link("View Wine build and licensing information",
                 destination: URL(string: "https://github.com/Gcenx/macOS_Wine_builds/releases/tag/11.23")!)
            Text("Keep macOS protections on. This app never installs Rosetta, downloads dependencies or runs Windows code during analysis.")
                .foregroundStyle(.secondary)
        }
    }

    private func productRow(_ product: Product) -> some View {
        HStack {
            let destination = model.preferredURL(for: product)
            Image(nsImage: NSWorkspace.shared.icon(forFile: destination.path))
                .resizable().frame(width: 36, height: 36)
            VStack(alignment: .leading, spacing: 4) {
                Text(destination.lastPathComponent).font(.headline)
                if product.originalIcon == false {
                    Text("Default icon · No usable EXE icon").font(.caption).foregroundStyle(.secondary)
                }
                Text("\(product.mode.capitalized) · Packaged · \(product.date?.formatted() ?? "")")
                    .font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Button(destination.pathExtension == "dmg" ? "Open DMG" : "Open App") { model.open(product) }
            Menu {
                Button("Reveal in Finder") { NSWorkspace.shared.activateFileViewerSelecting([destination]) }
                if destination.pathExtension == "app" {
                    Button("Upgrade Installer App…") { model.upgrade(destination) }
                }
                Button("Copy EXE SHA-256") {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(product.hash ?? "", forType: .string)
                }
                Button("Forget Record") {
                    model.products.removeAll { $0.id == product.id }
                    model.save()
                }
            } label: { Image(systemName: "ellipsis.circle") }
            .fixedSize().accessibilityLabel("Export options")
        }.padding(.vertical, 4)
    }

    @ViewBuilder private var library: some View {
        if model.products.isEmpty {
            ContentUnavailableView("No exports yet", systemImage: "square.grid.2x2",
                                   description: Text("Completed applications and disk images appear here."))
        } else {
            TextField("Search exports", text: $filter)
            ForEach(model.products.filter { filter.isEmpty || $0.url.lastPathComponent.localizedCaseInsensitiveContains(filter) }) { item in
                productRow(item)
                Divider()
            }
            Text("Open a wrapper to review its launch warning. Packaging does not confirm functionality.")
                .font(.caption).foregroundStyle(.secondary)
        }
    }

    @ViewBuilder private var history: some View {
        HStack {
            Button("Export Diagnostics…", action: model.exportReport)
            Button("Clear History") { model.events = []; UserDefaults.standard.removeObject(forKey: "events") }
        }
        if !model.diagnostic.isEmpty { Text(model.diagnostic) }
        ForEach(Array(model.events.enumerated()), id: \.offset) { _, event in Text(event).textSelection(.enabled) }
    }
}

struct Findings: View {
    let report: Analysis
    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(report.status).font(.headline)
            if report.blockers.isEmpty { Text(report.recommendation).foregroundStyle(.secondary) }
            ForEach(report.blockers, id: \.self) { Text($0).foregroundStyle(.red) }
            if !report.indicators.isEmpty { Text(report.indicators.joined(separator: " · ")) }
            if !report.unresolved.isEmpty {
                Text("Unresolved libraries include " + report.unresolved.prefix(12).joined(separator: ", "))
                    .foregroundStyle(.orange)
            }
            ForEach(report.warnings, id: \.self) { Text($0).font(.callout).foregroundStyle(.secondary) }
            DisclosureGroup("Inspect \(report.imports.count) imports and file details") {
                VStack(alignment: .leading, spacing: 8) {
                    Text("SHA-256  " + report.sha256).font(.caption.monospaced()).textSelection(.enabled)
                    Text("\(report.entries) entries · \(report.exports.count) named exports")
                    if !report.resources.isEmpty { Text(report.resources.joined(separator: ", ")) }
                    ForEach(Array(report.imports.enumerated()), id: \.offset) { _, item in
                        DisclosureGroup(item.dll + (item.delayed ? " · delayed" : "") + " · " + item.resolution) {
                            Text(item.functions.joined(separator: ", ")).font(.caption.monospaced()).textSelection(.enabled)
                        }
                    }
                }.padding(.top, 8)
            }
        }
    }
}
