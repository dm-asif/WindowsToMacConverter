import Foundation
let j = cv1_create()!
defer { cv1_drop(j) }
let request = try JSONSerialization.data(withJSONObject: ["op":"analyze","input":CommandLine.arguments[1]])
let answer = request.withUnsafeBytes { (bytes: UnsafeRawBufferPointer) in
    cv1_request(j, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)!
}
defer { cv1_free(answer) }
let payload = Data(bytes: answer, count: strlen(answer))
let object = try JSONSerialization.jsonObject(with: payload) as! [String:Any]
let report = object["data"] as! [String:Any]
precondition(report["architecture"] as? String == "x86_64")
precondition(report["subsystem"] as? String == "GUI")
print("Swift → Rust static analysis passed")
