import XCTest
import RiceMathVerify

private let classes = ["nan", "-inf", "-normal", "-subnormal", "-zero", "+zero", "+subnormal", "+normal", "+inf"]

private struct ReplayFault: Error, CustomStringConvertible {
    let message: String
    var description: String { message }
}

private enum Got {
    case text(String)
    case double(Double)
    case float(Float)
    case absMax(Double, Int)
    case absMaxF(Float, Int)
    case table(Int, Int, Int)
}

private enum ScoreValue {
    case wide(Score)
    case narrow(ScoreF32)
}

private func splitKeep(_ text: String, _ separator: Character) -> [String] {
    var out: [String] = []
    var current = ""
    for char in text {
        if char == separator {
            out.append(current)
            current = ""
        } else {
            current.append(char)
        }
    }
    out.append(current)
    return out
}

private func unescape(_ text: String) -> String {
    var out = ""
    var index = text.startIndex
    while index < text.endIndex {
        let char = text[index]
        if char == "\\" {
            index = text.index(after: index)
            let next = text[index]
            switch next {
            case "n": out.append("\n")
            case "t": out.append("\t")
            case "r": out.append("\r")
            default: out.append(next)
            }
        } else {
            out.append(char)
        }
        index = text.index(after: index)
    }
    return out
}

private func real(_ text: String) -> Double {
    let bits = UInt64(text.dropFirst(2), radix: 16) ?? 0
    if text.count == 10 {
        return Double(Float(bitPattern: UInt32(truncatingIfNeeded: bits)))
    }
    return Double(bitPattern: bits)
}

private func f32(_ text: String) -> Float { Float(real(text)) }

private func doubles(_ text: String) -> [Double] {
    if text == "-" { return [] }
    return splitKeep(text, ",").map(real)
}

private func floats(_ text: String) -> [Float] {
    if text == "-" { return [] }
    return splitKeep(text, ",").map(f32)
}

private func tol(_ text: String) -> Tolerance {
    let parts = splitKeep(text, ":")
    if parts[0] == "ulps" {
        return Tolerance(kind: 1, abs: 0, rel: 0, ulps: UInt64(parts[1]) ?? 0)
    }
    return Tolerance(kind: 0, abs: real(parts[1]), rel: real(parts[2]), ulps: 0)
}

private func tol32(_ text: String) -> ToleranceF32 {
    let parts = splitKeep(text, ":")
    if parts[0] == "ulps" {
        return ToleranceF32(kind: 1, abs: 0, rel: 0, ulps: UInt64(parts[1]) ?? 0)
    }
    return ToleranceF32(kind: 0, abs: f32(parts[1]), rel: f32(parts[2]), ulps: 0)
}

private func axisOf(_ parts: [String]) -> Axis {
    Axis(kind: parts[0] == "linear" ? 0 : 1, lo: real(parts[1]), hi: real(parts[2]))
}

private func score(_ data: String, narrow: Bool) -> ScoreValue {
    let parts = splitKeep(data, "|")
    let tiers = splitKeep(parts[0], ",")
    let axis = splitKeep(parts[1], ",")
    let kind: Int32 = axis[0] == "linear" ? 0 : 1
    let raw: [[String]] = parts[2] == "-" ? [] : splitKeep(parts[2], ",").map { splitKeep($0, ":") }
    if narrow {
        return .narrow(ScoreF32(
            tiers: tiers.map(tol32),
            axis: kind,
            lo: real(axis[1]),
            hi: real(axis[2]),
            cases: raw.map { CaseF32(index: Int($0[0]) ?? 0, input: real($0[1]), expected: f32($0[2]), got: f32($0[3])) }
        ))
    }
    return .wide(Score(
        tiers: tiers.map(tol),
        axis: kind,
        lo: real(axis[1]),
        hi: real(axis[2]),
        cases: raw.map { Case(index: Int($0[0]) ?? 0, input: real($0[1]), expected: real($0[2]), got: real($0[3])) }
    ))
}

private func capture(_ body: (@escaping ([UInt8]) -> Int32) throws -> Void) throws -> String {
    final class Box {
        var data: [UInt8] = []
    }
    let box = Box()
    try body { bytes in
        box.data.append(contentsOf: bytes)
        return 0
    }
    return String(decoding: box.data, as: UTF8.self)
}

private func replay(_ row: [String]) throws -> Got {
    let name = row[0]
    let arg = unescape(row[2])
    let narrow = row[1] == "f32"
    let args = splitKeep(arg, ",")
    switch name {
    case "class":
        let tag = try narrow ? RiceMathVerify.classify(f32(arg)) : RiceMathVerify.classify(real(arg))
        return .text(classes[Int(tag)])
    case "ulp_distance":
        let distance = try narrow
            ? RiceMathVerify.ulpDistance(f32(args[0]), f32(args[1]))
            : RiceMathVerify.ulpDistance(real(args[0]), real(args[1]))
        return .text(distance.map { String($0) } ?? "none")
    case "ulp_size":
        if narrow { return .float(try RiceMathVerify.ulpSize(f32(args[0]))) }
        return .double(try RiceMathVerify.ulpSize(real(args[0])))
    case "abs_error":
        if narrow { return .float(try RiceMathVerify.absError(expected: f32(args[0]), got: f32(args[1]))) }
        return .double(try RiceMathVerify.absError(expected: real(args[0]), got: real(args[1])))
    case "rel_error":
        if narrow { return .float(try RiceMathVerify.relError(expected: f32(args[0]), got: f32(args[1]))) }
        return .double(try RiceMathVerify.relError(expected: real(args[0]), got: real(args[1])))
    case "ulp_error":
        if narrow { return .double(try RiceMathVerify.ulpError(oracle: real(args[0]), got: f32(args[1]))) }
        return .double(try RiceMathVerify.ulpError(oracle: real(args[0]), got: real(args[1])))
    case "class_match":
        let match = try narrow
            ? RiceMathVerify.classMatch(expected: f32(args[0]), got: f32(args[1]))
            : RiceMathVerify.classMatch(expected: real(args[0]), got: real(args[1]))
        return .text(match ? "true" : "false")
    case "check":
        let pass = try narrow
            ? RiceMathVerify.check(tol32(args[0]), expected: f32(args[1]), got: f32(args[2]))
            : RiceMathVerify.check(tol(args[0]), expected: real(args[1]), got: real(args[2]))
        return .text(pass ? "true" : "false")
    case "first_passing":
        let count = args.count - 2
        let tier = try narrow
            ? RiceMathVerify.firstPassing(Array(args.prefix(count).map(tol32)), expected: f32(args[count]), got: f32(args[count + 1]))
            : RiceMathVerify.firstPassing(Array(args.prefix(count).map(tol)), expected: real(args[count]), got: real(args[count + 1]))
        return .text(tier.present ? String(tier.value) : "none")
    case "x_bin":
        let bin = try RiceMathVerify.xBin(axisOf(args), bins: Int(args[3]) ?? 0, x: real(args[4]))
        switch bin.kind {
        case 0: return .text("bin:\(bin.index)")
        case 1: return .text("under")
        case 2: return .text("over")
        default: return .text("nan")
        }
    case "error_bin":
        let ulps: UInt64? = args[1] == "none" ? nil : UInt64(args[1])
        return .text(String(try RiceMathVerify.errorBin(bins: Int(args[0]) ?? 0, ulps: ulps)))
    case "parse_f64":
        return .double(try RiceMathVerify.parseF64(arg))
    case "parse_f32":
        return .float(try RiceMathVerify.parseF32(arg))
    case "parse_expect":
        let expect = try RiceMathVerify.parseExpect(arg)
        switch expect.kind {
        case 0: return .text("value")
        case 1: return .text("NoValue")
        case 2: return .text("InvalidInput:\(expect.name)")
        case 3: return .text("Format:\(expect.line)")
        default: return .text("Io")
        }
    case "list":
        let separator = arg.unicodeScalars.first?.value ?? 44
        let items = try RiceMathVerify.list(String(arg.dropFirst(2)), separator: separator)
        return .text("\(items.count):\(items.joined(separator: "|"))")
    case "parse_table":
        let table = try RiceMathVerify.parseTable(arg)
        return .table(table.columns, table.header, table.records)
    case "read_file":
        let text = try RiceMathVerify.readFile(arg)
        let bytes = text.utf8.count
        let lines = text.reduce(0) { $1 == "\n" ? $0 + 1 : $0 }
        return .text("bytes=\(bytes);lines=\(lines)")
    case "write_repr_f64":
        let text = try capture { writer in
            _ = try RiceMathVerify.writeRepr(real(arg), writer: writer)
        }
        return .text(text)
    case "l2_norm":
        if narrow { return .float(try RiceMathVerify.l2Norm(floats(arg))) }
        return .double(try RiceMathVerify.l2Norm(doubles(arg)))
    case "rel_l2_error", "rel_max_error", "max_abs_error":
        let parts = splitKeep(arg, "|")
        if narrow {
            switch name {
            case "rel_l2_error":
                return .float(try RiceMathVerify.relL2Error(expected: floats(parts[0]), got: floats(parts[1])))
            case "rel_max_error":
                return .float(try RiceMathVerify.relMaxError(expected: floats(parts[0]), got: floats(parts[1])))
            default:
                let found = try RiceMathVerify.maxAbsError(expected: floats(parts[0]), got: floats(parts[1]))
                return .absMaxF(found.value, found.index)
            }
        }
        switch name {
        case "rel_l2_error":
            return .double(try RiceMathVerify.relL2Error(expected: doubles(parts[0]), got: doubles(parts[1])))
        case "rel_max_error":
            return .double(try RiceMathVerify.relMaxError(expected: doubles(parts[0]), got: doubles(parts[1])))
        default:
            let found = try RiceMathVerify.maxAbsError(expected: doubles(parts[0]), got: doubles(parts[1]))
            return .absMax(found.value, found.index)
        }
    case "write_summary":
        let text = try capture { writer in
            switch score(arg, narrow: narrow) {
            case .wide(let value):
                _ = try RiceMathVerify.writeSummary(value, writer: writer)
            case .narrow(let value):
                _ = try RiceMathVerify.writeSummary(value, writer: writer)
            }
        }
        return .text(text)
    case "write_markdown":
        let at = arg.firstIndex(of: "|") ?? arg.endIndex
        let title = String(arg[..<at])
        let rest = at == arg.endIndex ? "" : String(arg[arg.index(after: at)...])
        let text = try capture { writer in
            switch score(rest, narrow: narrow) {
            case .wide(let value):
                _ = try RiceMathVerify.writeMarkdown(title: title, score: value, writer: writer)
            case .narrow(let value):
                _ = try RiceMathVerify.writeMarkdown(title: title, score: value, writer: writer)
            }
        }
        return .text(text)
    default:
        throw ReplayFault(message: "unhandled fixture function \(name)")
    }
}

private func bitsMatch(_ value: Double, _ expected: String) -> Bool {
    if expected == "nan" && value.isNaN { return true }
    guard let bits = UInt64(expected.dropFirst(2), radix: 16) else { return false }
    return value.bitPattern == bits
}

private func bitsMatch(_ value: Float, _ expected: String) -> Bool {
    if expected == "nan" && value.isNaN { return true }
    guard let bits = UInt64(expected.dropFirst(2), radix: 16) else { return false }
    return value.bitPattern == UInt32(truncatingIfNeeded: bits)
}

private func agree(_ got: Got, _ expected: String) throws {
    switch got {
    case .table(let columns, let header, let records):
        let prefix = "columns=\(columns);header=\(header);records=\(records)"
        if !expected.hasPrefix(prefix) { throw ReplayFault(message: "\(got) != \(expected)") }
    case .absMax(let value, let index):
        let parts = splitKeep(expected, "@")
        if !bitsMatch(value, parts[0]) || index != Int(parts[1]) {
            throw ReplayFault(message: "\(value)@\(index) != \(expected)")
        }
    case .absMaxF(let value, let index):
        let parts = splitKeep(expected, "@")
        if !bitsMatch(value, parts[0]) || index != Int(parts[1]) {
            throw ReplayFault(message: "\(value)@\(index) != \(expected)")
        }
    case .float(let value):
        if !bitsMatch(value, expected) { throw ReplayFault(message: "\(value) != \(expected)") }
    case .double(let value):
        if !bitsMatch(value, expected) { throw ReplayFault(message: "\(value) != \(expected)") }
    case .text(let value):
        if value != expected { throw ReplayFault(message: "\(value) != \(expected)") }
    }
}

private func errorText(_ error: VerifyError) -> String {
    switch error.kind {
    case .invalidInput: "InvalidInput:\(error.field)"
    case .noValue: "NoValue"
    case .format: "Format:\(error.index)"
    case .io: "Io"
    default: error.kind.name
    }
}

final class ReplayTests: XCTestCase {
    func testReplayAgreesWithJavaTolerances() throws {
        let root = repoRoot()
        if !FileManager.default.changeCurrentDirectoryPath(root) {
            XCTFail("cannot use the repository root")
            return
        }
        let fixtureDir: String
        if let env = ProcessInfo.processInfo.environment["RICEMATH_FIXTURES"], !env.isEmpty {
            fixtureDir = env
        } else {
            fixtureDir = root + "/tests/fixtures"
        }
        var count = 0
        var seen = Set<String>()
        for file in ["exact.tsv", "values.tsv"] {
            let text = try readText(fixtureDir + "/" + file)
            var lines = text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
            if lines.last == "" { lines.removeLast() }
            var lineNumber = 0
            for line in lines {
                lineNumber += 1
                if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
                let row = splitKeep(line, "\t")
                do {
                    let got: Got
                    do {
                        got = try replay(row)
                    } catch let error as VerifyError {
                        let actual = errorText(error)
                        if actual != row[3] { throw ReplayFault(message: "\(actual) != \(row[3])") }
                        count += 1
                        seen.insert(row[0])
                        continue
                    }
                    if row[3] != "-" { throw ReplayFault(message: "expected failure \(row[3])") }
                    if file == "exact.tsv" {
                        try agree(got, unescape(row[4]))
                    } else {
                        let y: Double
                        switch got {
                        case .double(let value): y = value
                        case .float(let value): y = Double(value)
                        default: throw ReplayFault(message: "not a number")
                        }
                        guard let oracle = Double(row[4]), let factor = Double(row[5]) else {
                            throw ReplayFault(message: "bad oracle")
                        }
                        let narrow = row[1] == "f32" && row[0] != "ulp_error"
                        let eps = narrow ? exp2(-23.0) : exp2(-52.0)
                        let tiny = narrow ? Double(Float.leastNormalMagnitude) : Double.leastNormalMagnitude
                        let bound = factor * (eps * abs(oracle) + tiny)
                        if !(abs(y - oracle) <= bound) {
                            throw ReplayFault(message: "\(y) != \(oracle) bound \(bound)")
                        }
                        if row[6] != "-" {
                            guard let other = Double(row[6]) else { throw ReplayFault(message: "bad column x") }
                            if !(abs(y - other) <= bound + abs(other - oracle)) {
                                throw ReplayFault(message: "column x")
                            }
                        }
                    }
                    count += 1
                    seen.insert(row[0])
                } catch {
                    XCTFail("\(file):\(lineNumber) \(row[0]): \(error)")
                    return
                }
            }
        }
        if count < 7000 {
            XCTFail("missing fixture rows \(count)")
            return
        }
        let header = try readText(root + "/capi/include/ricemath_verify.h")
        let noData = headerFunctionNames(header).map { String($0.dropFirst("rm_verify_".count)) }.filter { name in
            !seen.contains { name == $0 || name == $0 + "_f32" }
        }
        print("Swift oracle replay: \(count) rows passed")
        print("No replay data for: \(noData.joined(separator: ", ")) (reason: the replay data has no row for these functions; not a failure)")
    }
}
