import Foundation
import SitterlightABI

struct BridgeError: LocalizedError {
  let errorDescription: String?
  init(_ text: String) { errorDescription = text }
}

enum Bridge {
  static func call(_ project: Data, _ payload: [String: Any]) throws -> Data {
    guard sl_version() == 1 else { throw BridgeError("Please update the native library.") }
    let encoded = try JSONSerialization.data(withJSONObject: payload)
    let result = project.withUnsafeBytes { source in
      encoded.withUnsafeBytes { operation in
        sl_request_v1(
          source.bindMemory(to: UInt8.self).baseAddress, source.count,
          operation.bindMemory(to: UInt8.self).baseAddress, operation.count)
      }
    }
    defer { sl_free_v1(result) }
    guard let pointer = result.ptr else { throw BridgeError("Missing response") }
    let output = Data(bytes: pointer, count: result.len)
    guard result.status == 0 else { throw BridgeError(String(decoding: output, as: UTF8.self)) }
    return output
  }

  static func apply(_ project: Data, _ command: [String: Any]) throws -> Data {
    try call(project, ["op": "apply", "command": command])
  }

  static func fresh() throws -> Data {
    try call(Data(), ["op": "new"])
  }
}

struct Parameter: Decodable, Identifiable {
  let id, label, group: String
  let min, max: Int
}

struct Pose: Decodable {
  let label: String
  let body: Bool
}

struct ProjectInfo: Decodable {
  let previews: [Pose]
  let name, fingerprint: String
  let canUndo, canRedo: Bool
  let values: [String: Int]
  let controls: [Parameter]
  let variations: [String]
  let options: [String: [String]]
  let active: Int

  init(_ project: Data) throws {
    self = try JSONDecoder().decode(
      Self.self, from: Bridge.call(project, ["op": "view"]))
  }
}

struct Draft {
  let url: URL
  private(set) var project = Data()
  private(set) var info: ProjectInfo?
  private var expected: String?

  init(url: URL) { self.url = url }

  var dirty: Bool { info?.fingerprint != expected }

  static func read(_ url: URL) throws -> Data {
    let file = try FileHandle(forReadingFrom: url)
    defer { try? file.close() }
    let limit = 2 * 1024 * 1024
    var data = Data()
    while let next = try file.read(upToCount: limit + 1 - data.count), !next.isEmpty {
      data.append(next)
      guard data.count <= limit else { throw BridgeError("File exceeds 2 MiB.") }
    }
    return data
  }

  mutating func install(_ input: Data) throws {
    let validated = try Bridge.call(input, ["op": "normalize"])
    let next = try ProjectInfo(validated)
    project = validated
    info = next
  }

  private(set) var recovered = false

  mutating func resume() throws {
    let files = FileManager.default
    recovered = false
    if files.fileExists(atPath: url.path) {
      do {
        try install(Self.read(url))
        expected = info?.fingerprint
        return
      } catch {
        guard files.fileExists(atPath: url.appendingPathExtension("bak").path) else { throw error }
      }
    }
    if files.fileExists(atPath: url.appendingPathExtension("bak").path) {
      try recover()
      recovered = true
    } else {
      try install(Bridge.fresh())
    }
    expected = nil
  }

  mutating func recover() throws {
    try install(Self.read(url.appendingPathExtension("bak")))
  }

  mutating func save() throws {
    guard !recovered else {
      throw BridgeError("Recovered the previous save. Keep a separate copy.")
    }
    var request: [String: Any] = ["op": "store", "path": url.path]
    if let expected { request["expected"] = expected }
    expected = String(decoding: try Bridge.call(project, request), as: UTF8.self)
  }
}
