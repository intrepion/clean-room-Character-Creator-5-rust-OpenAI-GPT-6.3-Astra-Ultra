import Foundation

let original = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let loaded = try ProjectInfo(original)
precondition(loaded.name == "Rowan")
precondition(
  loaded.fingerprint == "500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e")
let changed = try Bridge.apply(original, ["op": "edit", "id": "jaw", "value": 47])
let revised = try ProjectInfo(changed)
precondition(revised.values["jaw"] == 47)
precondition(revised.canUndo)
let exported = try Bridge.call(changed, ["op": "export"])
precondition(exported.prefix(4) == Data("glTF".utf8))
do {
  _ = try ProjectInfo(Data([0]))
  fatalError("Invalid document loaded")
} catch {}
if CommandLine.arguments.contains("--render") {
  let start = Date()
  let rgba = try Bridge.call(changed, ["op": "render", "width": 512, "height": 512])
  precondition(rgba.count == 512 * 512 * 4)
  print(
    "Swift received \(rgba.count) bytes in \(Date().timeIntervalSince(start)) s including device setup"
  )
}
print("Swift replay, edit, validation and GLB verified")

let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
defer { try? FileManager.default.removeItem(at: folder) }
let path = folder.appendingPathComponent("current.sitterlight")
var draft = Draft(url: path)
try draft.install(original)
try draft.save()
var stale = Draft(url: path)
try stale.resume()
try draft.install(changed)
try draft.save()
do {
  try stale.save()
  fatalError("A stale session overwrote the original")
} catch {}
try stale.resume()
precondition(stale.info?.values["jaw"] == 47)
do {
  try stale.install(Data([0]))
  fatalError("Invalid project replaced current character")
} catch {}
precondition(stale.info?.values["jaw"] == 47)
try stale.recover()
precondition(stale.info?.values["jaw"] == -16)
print("Swift draft conflict, reopen, rejection and backup verified")

try Data([0]).write(to: path)
var recovered = Draft(url: path)
do {
  try recovered.resume()
} catch {
  print("Private draft could not recover an intact predecessor")
  exit(1)
}
precondition(recovered.dirty)
precondition(recovered.info?.values["jaw"] == -16)
do {
  try recovered.save()
  fatalError("Recovery replaced the unreadable file")
} catch {}
let intact = try Data(contentsOf: path)
precondition(intact == Data([0]))
print("Swift recovered a damaged private draft without replacing it")
