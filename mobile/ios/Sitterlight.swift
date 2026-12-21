import Metal
import SwiftUI
import UIKit
import UniformTypeIdentifiers

private let copper = Color(red: 0.96, green: 0.71, blue: 0.52)

@main
struct Sitterlight: App {
  var body: some Scene {
    WindowGroup { Studio().preferredColorScheme(.dark).tint(copper) }
  }
}

private struct Output: FileDocument {
  static let readableContentTypes = [UTType.data]
  var data: Data
  init(_ data: Data) { self.data = data }
  init(configuration: ReadConfiguration) throws {
    guard let bytes = configuration.file.regularFileContents else {
      throw BridgeError("Cannot open this file.")
    }
    data = bytes
  }
  func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
    FileWrapper(regularFileWithContents: data)
  }
}

private struct Camera: Equatable {
  var yaw = 0.0
  var body = false
  var clay = false
  var light = 0
  var zoom = 1.0
  var preview = 0
  var dragId: String?
  var dragValue = 0
}

private struct Look: Equatable {
  let fingerprint: String?
  let camera: Camera
}

private func stage(_ message: String) {
  #if targetEnvironment(simulator)
    if ProcessInfo.processInfo.environment["SITTERLIGHT_PROBE"] == "1" {
      try? (message + "\n").write(
        to: URL.documentsDirectory.appendingPathComponent("stage.txt"),
        atomically: true, encoding: .utf8)
    }
  #endif
}

private actor Renderer {
  static let shared = Renderer()
  static let size = 512

  func draw(_ document: Data, camera: Camera) throws -> Data {
    try Task.checkCancellation()
    stage("Checking the Metal device")
    guard let device = MTLCreateSystemDefaultDevice() else {
      throw BridgeError("No Metal device. Use a host or device with Metal support.")
    }
    stage("Starting wgpu with \(device.name)")
    let start = Date()
    var request: [String: Any] = [
      "op": "render", "width": Self.size, "height": Self.size, "body": camera.body,
      "preview": camera.preview, "yaw": camera.yaw, "clay": camera.clay, "light": camera.light,
      "zoom": camera.zoom,
    ]
    if let id = camera.dragId {
      request["drag"] = ["id": id, "value": camera.dragValue]
    }
    let result = try Bridge.call(document, request)
    stage("Received \(result.count) RGBA bytes")
    print("RGBA bytes \(result.count), render and transfer \(Date().timeIntervalSince(start)) s")
    return result
  }
}

private struct Portrait: View {
  let document: Data
  let fingerprint: String?
  @Binding var camera: Camera
  @State private var image: UIImage?
  @State private var error: String?
  @State private var drawing = false
  @State private var dragStart: Double?

  private func report(_ message: String) {
    #if targetEnvironment(simulator)
      if ProcessInfo.processInfo.environment["SITTERLIGHT_PROBE"] == "1" {
        try? (message + "\n").write(
          to: URL.documentsDirectory.appendingPathComponent("preview.txt"),
          atomically: true, encoding: .utf8)
      }
    #endif
  }

  var body: some View {
    ZStack {
      if let image {
        Image(uiImage: image).resizable().scaledToFit()
          .clipShape(RoundedRectangle(cornerRadius: 16))
      }
      if drawing { ProgressView().padding().background(.ultraThinMaterial, in: Circle()) }
      if let error {
        Text(error).font(.callout).padding().background(.thickMaterial)
      }
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
    .contentShape(Rectangle())
    .gesture(
      DragGesture().onChanged { drag in
        if dragStart == nil { dragStart = camera.yaw }
        camera.yaw = (dragStart ?? 0) + Double(drag.translation.width) / 95
      }.onEnded { _ in dragStart = nil }
    )
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(error ?? "Character preview. Swipe to turn.")
    .accessibilityValue("\(Int(camera.yaw * 180 / .pi)) degrees")
    .accessibilityAdjustableAction { direction in
      camera.yaw += direction == .increment ? 0.25 : -0.25
    }
    .task(id: Look(fingerprint: fingerprint, camera: camera)) {
      guard !document.isEmpty else { return }
      drawing = true
      error = nil
      do {
        try await Task.sleep(nanoseconds: 85_000_000)
        let rgba = try await Renderer.shared.draw(document, camera: camera)
        try Task.checkCancellation()
        let size = Renderer.size
        guard rgba.count == size * size * 4,
          let provider = CGDataProvider(data: rgba as CFData),
          let frame = CGImage(
            width: size, height: size, bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: size * 4, space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue),
            provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
        else { throw BridgeError("Invalid pixel transfer.") }
        image = UIImage(cgImage: frame)
        report("Rendered \(rgba.count) bytes")
      } catch {
        guard !Task.isCancelled else { return }
        report("Unavailable \(error.localizedDescription)")
        self.error =
          "Preview unavailable. Editing and export still work. \(error.localizedDescription)"
      }
      drawing = false
    }
  }
}

private struct Adjustment: View {
  let control: Parameter
  let value: Int
  let options: [String]?
  let preview: (Int?) -> Void
  let change: (Int) -> Void
  @State private var proposed: Int?
  @State private var entry = ""
  @State private var entering = false

  var body: some View {
    if let options {
      Picker(control.label, selection: Binding(get: { value }, set: change)) {
        ForEach(options.indices, id: \.self) { Text(options[$0]).tag($0) }
      }.pickerStyle(.menu)
    } else {
      VStack {
        HStack {
          Text(control.label)
          Spacer()
          Button("\(proposed ?? value)") {
            entry = String(value)
            entering = true
          }
          .monospacedDigit()
          .accessibilityLabel("Enter \(control.label)")
          .alert("\(control.label) · \(control.min) to \(control.max)", isPresented: $entering) {
            TextField("Value", text: $entry).keyboardType(.numbersAndPunctuation)
            Button("Cancel", role: .cancel) {}
            Button("Apply") { if let number = Int(entry) { change(number) } }
              .disabled(!(control.min...control.max).contains(Int(entry) ?? Int.min))
          }
        }
        Slider(
          value: Binding(
            get: { Double(proposed ?? value) },
            set: {
              proposed = Int($0.rounded())
              preview(proposed)
            }
          ), in: Double(control.min)...Double(control.max), step: 1
        ) {
          Text(control.label)
        } onEditingChanged: { active in
          if !active, let proposed {
            self.proposed = nil
            preview(nil)
            change(proposed)
          }
        }
        .accessibilityValue("\(proposed ?? value)")
        .accessibilityAdjustableAction { direction in
          change(min(control.max, max(control.min, value + (direction == .increment ? 1 : -1))))
        }
      }
    }
  }
}

private struct Studio: View {
  @State private var draft = Draft(
    url: URL.documentsDirectory.appendingPathComponent("current.sitterlight"))
  @State private var group = "Face"
  @State private var camera = Camera()
  @State private var importing = false
  @State private var exporting = false
  @State private var output: Output?
  @State private var filename = ""
  @State private var name = ""
  @State private var naming = false
  @State private var fork = false
  @State private var errorText = ""
  @State private var failed = false

  private func attempt(_ operation: () throws -> Void) {
    do { try operation() } catch {
      errorText = error.localizedDescription
      if draft.dirty { errorText += " Changes remain in memory. Save a copy before closing." }
      failed = true
    }
  }

  private func edit(_ command: [String: Any]) {
    attempt {
      try draft.install(Bridge.apply(draft.project, command))
      if draft.dirty && !draft.recovered { try draft.save() }
    }
  }

  private func writeCopy(model: Bool, rigged: Bool = false) {
    attempt {
      output = Output(
        model ? try Bridge.call(draft.project, ["op": "export", "rigged": rigged]) : draft.project)
      filename = model ? (rigged ? "Rigged.glb" : "Character.glb") : "Study.sitterlight"
      exporting = true
    }
  }

  private func prompt(_ duplicate: Bool) {
    fork = duplicate
    name = duplicate ? "" : (draft.info?.name ?? "")
    naming = true
  }

  private var fileMenu: some View {
    Menu {
      Button("Save locally") { attempt { try draft.save() } }
      Button("Save a copy…") { writeCopy(model: false) }
      Button("Export rigged GLB…") { writeCopy(model: true, rigged: true) }
      Button("Export GLB…") { writeCopy(model: true) }
      Divider()
      Button("Open project…") { importing = true }.disabled(draft.dirty)
      Button("New study") {
        attempt {
          try draft.install(Bridge.fresh())
          try draft.save()
          camera = Camera()
        }
      }.disabled(draft.dirty)
      Button("Restore previous save") {
        attempt {
          try draft.recover()
          try draft.save()
        }
      }.disabled(draft.dirty)
      Button("Retry local save") { attempt { try draft.save() } }.disabled(!draft.dirty)
    } label: {
      Label("Files", systemImage: "folder")
    }
  }

  private var viewTools: some View {
    ScrollView(.horizontal, showsIndicators: false) {
      HStack {
        Button(camera.body ? "Portrait" : "Full body") {
          camera.body.toggle()
          camera.zoom = 1
        }
        if let info = draft.info {
          Menu(info.previews[camera.preview].label) {
            ForEach(info.previews.indices, id: \.self) { index in
              Button(info.previews[index].label) {
                camera.preview = index
                camera.body = info.previews[index].body
                camera.zoom = 1
              }
            }
          }.accessibilityLabel("Pose preview")
        }
        Button(camera.clay ? "Materials" : "Clay") { camera.clay.toggle() }
        Picker("Light", selection: $camera.light) {
          Text("Studio").tag(0)
          Text("Side").tag(1)
          Text("Daylight").tag(2)
        }
        Button("Turn left", systemImage: "arrow.turn.up.left") { camera.yaw -= 0.25 }
          .labelStyle(.iconOnly)
        Button("Turn right", systemImage: "arrow.turn.up.right") { camera.yaw += 0.25 }
          .labelStyle(.iconOnly)
        Button("Zoom in", systemImage: "plus.magnifyingglass") {
          camera.zoom = min(camera.zoom * 1.15, 3)
        }
        .labelStyle(.iconOnly)
        Button("Zoom out", systemImage: "minus.magnifyingglass") {
          camera.zoom = max(camera.zoom / 1.15, 0.4)
        }
        .labelStyle(.iconOnly)
        Button("Profile") { camera.yaw = .pi / 2 }
        Button("Recenter") { camera = Camera() }
      }.buttonStyle(.bordered)
    }
  }

  private func inspector(_ info: ProjectInfo) -> some View {
    let groups = info.controls.map(\.group).reduce(into: [String]()) {
      if !$0.contains($1) { $0.append($1) }
    }
    return VStack(spacing: 8) {
      HStack {
        Menu {
          ForEach(info.variations.indices, id: \.self) { i in
            Button(info.variations[i]) { edit(["op": "select", "index": i]) }
          }
          Divider()
          Button("Rename…") { prompt(false) }
          Button("New variation…") { prompt(true) }
        } label: {
          Label(info.name, systemImage: "person.crop.square")
        }
        .lineLimit(1)
        Spacer()
        Button("New variation", systemImage: "plus.square.on.square") { prompt(true) }
          .labelStyle(.iconOnly)
        Button("Undo", systemImage: "arrow.uturn.backward") { edit(["op": "undo"]) }
          .labelStyle(.iconOnly).disabled(!info.canUndo)
        Button("Redo", systemImage: "arrow.uturn.forward") { edit(["op": "redo"]) }
          .labelStyle(.iconOnly).disabled(!info.canRedo)
      }.buttonStyle(.bordered)
      ScrollView(.horizontal, showsIndicators: false) {
        HStack {
          ForEach(groups, id: \.self) { item in
            Button(item) {
              group = item
              camera.body = item == "Body" || item == "Clothing"
              camera.zoom = 1
            }
            .buttonStyle(.borderedProminent)
            .tint(group == item ? copper : Color(white: 0.22))
            .foregroundStyle(group == item ? .black : .white)
            .accessibilityAddTraits(group == item ? .isSelected : [])
          }
        }
      }
      ScrollView {
        VStack(spacing: 15) {
          ForEach(info.controls.filter { $0.group == group }) { control in
            Adjustment(
              control: control, value: info.values[control.id] ?? 0,
              options: info.options[control.id],
              preview: { value in
                camera.dragId = value == nil ? nil : control.id
                camera.dragValue = value ?? 0
              }
            ) {
              edit(["op": "edit", "id": control.id, "value": $0])
            }
          }
          Button("Reset \(group)") { edit(["op": "reset", "group": group]) }
            .buttonStyle(.bordered)
        }.padding(.vertical, 8)
      }.id(group)
    }
  }

  var body: some View {
    NavigationStack {
      GeometryReader { space in
        let wide = space.size.width > space.size.height
        let layout = wide ? AnyLayout(HStackLayout()) : AnyLayout(VStackLayout())
        layout {
          VStack {
            Portrait(document: draft.project, fingerprint: draft.info?.fingerprint, camera: $camera)
            viewTools
          }
          .frame(
            width: wide ? space.size.width * 0.45 : nil,
            height: wide ? nil : space.size.height * 0.46)
          if let info = draft.info { inspector(info) }
        }
      }.padding(.horizontal)
        .navigationTitle("Sitterlight")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
          ToolbarItem(placement: .topBarLeading) { fileMenu }
          ToolbarItem(placement: .topBarTrailing) {
            Text(draft.dirty ? "Unsaved" : "Local").font(.caption).foregroundStyle(.secondary)
          }
        }
    }
    .onAppear {
      guard draft.info == nil else { return }
      attempt {
        do { try draft.resume() } catch {
          try draft.install(Bridge.fresh())
          throw error
        }
        if draft.recovered {
          throw BridgeError("The working file could not be opened. Recovered the previous save.")
        }
        if draft.dirty { try draft.save() }
      }
    }
    .fileImporter(isPresented: $importing, allowedContentTypes: [.data]) { result in
      attempt {
        let url = try result.get()
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        try draft.install(Draft.read(url))
        try draft.save()
        camera = Camera()
      }
    }
    .fileExporter(
      isPresented: $exporting, document: output, contentType: .data,
      defaultFilename: filename
    ) { result in
      output = nil
      attempt { _ = try result.get() }
    }
    .alert(fork ? "New variation" : "Rename", isPresented: $naming) {
      TextField("Name", text: $name)
      Button("Cancel", role: .cancel) {}
      Button("Save") { edit(["op": fork ? "fork" : "rename", "name": name]) }
    }
    .alert("Sitterlight", isPresented: $failed) {
      Button("OK") {}
    } message: {
      Text(errorText)
    }
  }
}
