import Foundation

func repoRoot() -> String {
    if let root = ProcessInfo.processInfo.environment["RICEMATH_ROOT"], !root.isEmpty {
        return root
    }
    var dir = FileManager.default.currentDirectoryPath
    for _ in 0..<8 {
        if FileManager.default.fileExists(atPath: dir + "/capi/include/ricemath_verify.h") {
            return dir
        }
        let parent = (dir as NSString).deletingLastPathComponent
        if parent == dir { break }
        dir = parent
    }
    return FileManager.default.currentDirectoryPath
}

func readText(_ path: String) throws -> String {
    try String(contentsOfFile: path, encoding: .utf8)
}

func headerFunctionNames(_ header: String) -> [String] {
    var names: [String] = []
    var seen = Set<String>()
    let pattern = #"rm_verify_[a-z0-9_]+"#
    guard let regex = try? NSRegularExpression(pattern: pattern + #"\("#) else { return [] }
    let range = NSRange(header.startIndex..<header.endIndex, in: header)
    for match in regex.matches(in: header, range: range) {
        guard let hit = Range(match.range, in: header) else { continue }
        let token = String(header[hit])
        let name = String(token.dropLast())
        if seen.insert(name).inserted { names.append(name) }
    }
    return names
}
