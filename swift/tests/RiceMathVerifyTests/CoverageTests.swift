import XCTest

final class CoverageTests: XCTestCase {
    func testHeaderCoverageNamesAMissingFunction() throws {
        let root = repoRoot()
        let header = try readText(root + "/capi/include/ricemath_verify.h")
        let functions = headerFunctionNames(header)
        if functions.isEmpty {
            XCTFail("no function found in the C headers")
            return
        }
        let sourceURL = URL(fileURLWithPath: root + "/swift/Sources/RiceMathVerify")
        let files = try FileManager.default.contentsOfDirectory(at: sourceURL, includingPropertiesForKeys: nil)
        var source = ""
        for file in files where file.pathExtension == "swift" {
            source += try readText(file.path)
            source += "\n"
        }
        let excused = try reasons(root)
        let missing = uncovered(functions, source, excused)
        if !missing.isEmpty {
            XCTFail("no Swift call and no reason for: \(missing.joined(separator: ", "))")
            return
        }
        let probe = uncovered(functions + ["rm_verify_probe_none"], source, excused)
        XCTAssertEqual(probe, ["rm_verify_probe_none"], "coverage check does not name a missing function: \(probe)")
        let page = try readText(root + "/swift/README.md")
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
        for name in functions where !page.contains("`\(name)`") {
            XCTFail("\(name) missing from the page")
            return
        }
        print("Swift header coverage: \(functions.count) functions, \(excused.count) with a reason")
    }

    /// A C function is covered when the wrapper calls it or the TSV gives a reason.
    private func uncovered(_ functions: [String], _ source: String, _ excused: Set<String>) -> [String] {
        functions.filter { name in
            !excused.contains(name) && !source.contains(name + "(")
        }
    }

    private func reasons(_ root: String) throws -> Set<String> {
        let path = root + "/swift/not-in-this-package.tsv"
        if !FileManager.default.fileExists(atPath: path) { return [] }
        var out = Set<String>()
        for line in try readText(path).split(separator: "\n", omittingEmptySubsequences: false) {
            let raw = String(line)
            if raw.isEmpty || raw.hasPrefix("#") { continue }
            let parts = raw.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if parts.count != 2 || parts[1].trimmingCharacters(in: .whitespaces).isEmpty {
                XCTFail("bad line in not-in-this-package.tsv: \(raw)")
                continue
            }
            out.insert(parts[0])
        }
        return out
    }
}
