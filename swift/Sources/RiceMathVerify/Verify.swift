import CRiceMathVerify

/// Kind of a C error code. The raw value is the low byte of the code.
public enum Kind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case noValue = 2
    case format = 3
    case io = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7

    /// Short name of this kind, for example `INVALID_INPUT`.
    public var name: String {
        switch self {
        case .ok: "OK"
        case .invalidInput: "INVALID_INPUT"
        case .noValue: "NO_VALUE"
        case .format: "FORMAT"
        case .io: "IO"
        case .nullPointer: "NULL_POINTER"
        case .panic: "PANIC"
        case .unknownError: "UNKNOWN_ERROR"
        }
    }
}

/// A failed call. The fields are a copy of the C error detail.
public struct VerifyError: Error, Sendable, CustomStringConvertible {
    public let kind: Kind
    public let code: Int32
    public let setBits: UInt32
    public let expectedCount: UInt64
    public let foundCount: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double
    public let field: String
    public let reason: String

    public var description: String { "\(kind.name): \(field): \(reason)" }

    init(_ detail: RmVerifyErrorDetail) {
        code = detail.code
        let raw = min(detail.code & 255, 7)
        kind = Kind(rawValue: raw) ?? .unknownError
        setBits = detail.set
        expectedCount = detail.expected
        foundCount = detail.found
        index = detail.index
        expectedValue = detail.expected_value
        foundValue = detail.found_value
        field = cString(detail.field)
        reason = cString(detail.reason)
    }

    static func make(field: String, reason: String) -> VerifyError {
        var detail = RmVerifyErrorDetail()
        detail.code = Kind.invalidInput.rawValue
        detail.field.0 = 0
        storeCString(field, into: &detail.field)
        storeCString(reason, into: &detail.reason)
        return VerifyError(detail)
    }
}

/// Absolute and relative limits, or a limit in whole ULPs. `kind` 0 is absolute and relative. `kind` 1 is ULPs.
public struct Tolerance: Sendable {
    public var kind: Int32
    public var abs: Double
    public var rel: Double
    public var ulps: UInt64
    public init(kind: Int32, abs: Double, rel: Double, ulps: UInt64) {
        self.kind = kind
        self.abs = abs
        self.rel = rel
        self.ulps = ulps
    }
}

/// `Float` form of `Tolerance`.
public struct ToleranceF32: Sendable {
    public var kind: Int32
    public var abs: Float
    public var rel: Float
    public var ulps: UInt64
    public init(kind: Int32, abs: Float, rel: Float, ulps: UInt64) {
        self.kind = kind
        self.abs = abs
        self.rel = rel
        self.ulps = ulps
    }
}

/// Input axis. `kind` 0 is linear. `kind` 1 is log10. The ends are `Double` values.
public struct Axis: Sendable {
    public var kind: Int32
    public var lo: Double
    public var hi: Double
    public init(kind: Int32, lo: Double, hi: Double) {
        self.kind = kind
        self.lo = lo
        self.hi = hi
    }
}

/// Place of one input. `kind` 0 is a bin, 1 is under, 2 is over, 3 is NaN.
public struct XBin: Sendable {
    public var kind: Int32
    public var index: Int
    public init(kind: Int32, index: Int) {
        self.kind = kind
        self.index = index
    }
}

/// Largest fractional ULP error and its first index. The value is always `Double`.
public struct UlpMaximum: Sendable {
    public var value: Double
    public var index: Int
    public init(value: Double, index: Int) {
        self.value = value
        self.index = index
    }
}

/// Largest absolute error, in input units, and its first index.
public struct AbsMaximum: Sendable {
    public var value: Double
    public var index: Int
    public init(value: Double, index: Int) {
        self.value = value
        self.index = index
    }
}

/// `Float` form of `AbsMaximum`.
public struct AbsMaximumF32: Sendable {
    public var value: Float
    public var index: Int
    public init(value: Float, index: Int) {
        self.value = value
        self.index = index
    }
}

/// Largest whole-ULP distance and its first index.
public struct DistanceMaximum: Sendable {
    public var value: UInt64
    public var index: Int
    public init(value: UInt64, index: Int) {
        self.value = value
        self.index = index
    }
}

/// Log2 growth fit: exponent and intercept.
public struct Growth: Sendable {
    public var exponent: Double
    public var intercept: Double
    public init(exponent: Double, intercept: Double) {
        self.exponent = exponent
        self.intercept = intercept
    }
}

/// `Float` form of `Growth`.
public struct GrowthF32: Sendable {
    public var exponent: Float
    public var intercept: Float
    public init(exponent: Float, intercept: Float) {
        self.exponent = exponent
        self.intercept = intercept
    }
}

/// Optional index. `present` is false when the C result is absent.
public struct Tier: Sendable {
    public var value: Int
    public var present: Bool
    public init(value: Int, present: Bool) {
        self.value = value
        self.present = present
    }
}

/// One histogram case. `ulps` is nil when the distance is absent.
public struct HistCase: Sendable {
    public var x: Double
    public var ulps: UInt64?
    public init(x: Double, ulps: UInt64?) {
        self.x = x
        self.ulps = ulps
    }
}

/// Counts from a parsed table. The text stays with the caller.
public struct Table: Sendable {
    public var columns: Int
    public var header: Int
    public var records: Int
    public init(columns: Int, header: Int, records: Int) {
        self.columns = columns
        self.header = header
        self.records = records
    }
}

/// A parsed expectation word.
public struct Expect: Sendable {
    public var kind: Int32
    public var name: String
    public var line: Int
    public init(kind: Int32, name: String, line: Int) {
        self.kind = kind
        self.name = name
        self.line = line
    }
}

/// One score case. `input` is the coordinate. `expected` and `got` are `Double`.
public struct Case: Sendable {
    public var index: Int
    public var input: Double
    public var expected: Double
    public var got: Double
    public init(index: Int, input: Double, expected: Double, got: Double) {
        self.index = index
        self.input = input
        self.expected = expected
        self.got = got
    }
}

/// `Float` form of `Case`. The coordinate stays `Double`.
public struct CaseF32: Sendable {
    public var index: Int
    public var input: Double
    public var expected: Float
    public var got: Float
    public init(index: Int, input: Double, expected: Float, got: Float) {
        self.index = index
        self.input = input
        self.expected = expected
        self.got = got
    }
}

/// Score input: exactly three tiers, an axis, and the cases.
public struct Score: Sendable {
    public var tiers: [Tolerance]
    public var axis: Int32
    public var lo: Double
    public var hi: Double
    public var cases: [Case]
    public init(tiers: [Tolerance], axis: Int32, lo: Double, hi: Double, cases: [Case]) {
        self.tiers = tiers
        self.axis = axis
        self.lo = lo
        self.hi = hi
        self.cases = cases
    }
}

/// `Float` form of `Score`.
public struct ScoreF32: Sendable {
    public var tiers: [ToleranceF32]
    public var axis: Int32
    public var lo: Double
    public var hi: Double
    public var cases: [CaseF32]
    public init(tiers: [ToleranceF32], axis: Int32, lo: Double, hi: Double, cases: [CaseF32]) {
        self.tiers = tiers
        self.axis = axis
        self.lo = lo
        self.hi = hi
        self.cases = cases
    }
}

private func cString<T>(_ value: T) -> String {
    withUnsafeBytes(of: value) { raw in
        guard let base = raw.baseAddress else { return "" }
        return String(cString: base.assumingMemoryBound(to: CChar.self))
    }
}

private func storeCString<T>(_ text: String, into field: inout T) {
    withUnsafeMutableBytes(of: &field) { raw in
        let cap = raw.count
        raw.initializeMemory(as: UInt8.self, repeating: 0)
        let bytes = Array(text.utf8).prefix(max(0, cap - 1))
        for (i, byte) in bytes.enumerated() {
            raw[i] = byte
        }
    }
}

private func finish(_ code: Int32, _ detail: RmVerifyErrorDetail) throws {
    if code != 0 { throw VerifyError(detail) }
}

private func withOut<T>(_ initial: T, _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<RmVerifyErrorDetail>) -> Int32) throws -> T {
    let out = UnsafeMutablePointer<T>.allocate(capacity: 1)
    let detail = UnsafeMutablePointer<RmVerifyErrorDetail>.allocate(capacity: 1)
    out.initialize(to: initial)
    detail.initialize(to: RmVerifyErrorDetail())
    defer {
        out.deinitialize(count: 1)
        out.deallocate()
        detail.deinitialize(count: 1)
        detail.deallocate()
    }
    let code = body(out, detail)
    try finish(code, detail.pointee)
    return out.pointee
}

private func withBytes<R>(_ text: String, _ body: (UnsafePointer<UInt8>, Int) throws -> R) rethrows -> R {
    var bytes = Array(text.utf8)
    if bytes.isEmpty { bytes = [0] }
    return try bytes.withUnsafeBufferPointer { buf in
        try body(buf.baseAddress!, text.utf8.count)
    }
}

private func withDoubles<R>(_ values: [Double], _ body: (UnsafePointer<Double>, Int) throws -> R) rethrows -> R {
    if values.isEmpty {
        var dummy = 0.0
        return try withUnsafePointer(to: &dummy) { try body($0, 0) }
    }
    return try values.withUnsafeBufferPointer { try body($0.baseAddress!, values.count) }
}

private func withFloats<R>(_ values: [Float], _ body: (UnsafePointer<Float>, Int) throws -> R) rethrows -> R {
    if values.isEmpty {
        var dummy: Float = 0
        return try withUnsafePointer(to: &dummy) { try body($0, 0) }
    }
    return try values.withUnsafeBufferPointer { try body($0.baseAddress!, values.count) }
}

private func copyText(_ text: RmVerifyText) -> String {
    guard let data = text.data, text.len > 0 else { return "" }
    return String(decoding: UnsafeBufferPointer(start: data, count: text.len), as: UTF8.self)
}

private func nativeAxis(_ axis: Axis) -> RmVerifyAxis {
    RmVerifyAxis(kind: axis.kind, lo: axis.lo, hi: axis.hi)
}

private func nativeTolerance(_ value: Tolerance) -> RmVerifyTolerance {
    RmVerifyTolerance(kind: value.kind, abs: value.abs, rel: value.rel, ulps: value.ulps)
}

private func nativeTolerance32(_ value: ToleranceF32) -> RmVerifyTolerance_f32 {
    RmVerifyTolerance_f32(kind: value.kind, abs: value.abs, rel: value.rel, ulps: value.ulps)
}

private func nativeCases(_ cases: [Case]) -> [RmVerifyCase] {
    let rows = cases.map { RmVerifyCase(index: $0.index, input: $0.input, expected: $0.expected, got: $0.got) }
    return rows.isEmpty ? [RmVerifyCase(index: 0, input: 0, expected: 0, got: 0)] : rows
}

private func nativeCases32(_ cases: [CaseF32]) -> [RmVerifyCase_f32] {
    let rows = cases.map { RmVerifyCase_f32(index: $0.index, input: $0.input, expected: $0.expected, got: $0.got) }
    return rows.isEmpty ? [RmVerifyCase_f32(index: 0, input: 0, expected: 0, got: 0)] : rows
}

private func nativeHist(_ cases: [HistCase]) -> [RmVerifyHistCase] {
    let rows = cases.map { RmVerifyHistCase(x: $0.x, ulps: $0.ulps ?? 0, present: $0.ulps == nil ? 0 : 1) }
    return rows.isEmpty ? [RmVerifyHistCase(x: 0, ulps: 0, present: 0)] : rows
}

private final class SinkBox {
    let write: ([UInt8]) -> Int32
    init(_ write: @escaping ([UInt8]) -> Int32) { self.write = write }
}

private func writerEntry(_ ctx: UnsafeMutableRawPointer?, _ data: UnsafePointer<UInt8>?, _ len: Int) -> Int32 {
    guard let ctx else { return 1 }
    let box = Unmanaged<SinkBox>.fromOpaque(ctx).takeUnretainedValue()
    if len <= 0 { return box.write([]) }
    guard let data else { return 1 }
    return box.write(Array(UnsafeBufferPointer(start: data, count: len)))
}

private func streamed(_ writer: @escaping ([UInt8]) -> Int32, _ body: (RmVerifyWriter, UnsafeMutableRawPointer?, UnsafeMutablePointer<Int>, UnsafeMutablePointer<RmVerifyErrorDetail>) -> Int32) throws -> Int {
    let box = SinkBox(writer)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    return try withOut(0) { out, detail in
        body(writerEntry, ctx, out, detail)
    }
}

/// Calls of the C library `ricemath_verify_capi`. A failed call throws `VerifyError`.
public enum RiceMathVerify {
    /// Tolerance from an absolute limit and a relative limit. Limits use the input unit and a ratio.
    public static func absRel(abs: Double = 0, rel: Double = 0) -> Tolerance {
        Tolerance(kind: 0, abs: abs, rel: rel, ulps: 0)
    }

    /// Tolerance from a number of ULPs.
    public static func ulps(_ ulps: UInt64) -> Tolerance {
        Tolerance(kind: 1, abs: 0, rel: 0, ulps: ulps)
    }

    /// `Float` tolerance from an absolute limit and a relative limit.
    public static func absRelF32(abs: Float = 0, rel: Float = 0) -> ToleranceF32 {
        ToleranceF32(kind: 0, abs: abs, rel: rel, ulps: 0)
    }

    /// `Float` tolerance from a number of ULPs.
    public static func ulpsF32(_ ulps: UInt64) -> ToleranceF32 {
        ToleranceF32(kind: 1, abs: 0, rel: 0, ulps: ulps)
    }

    /// Linear axis from `lo` to `hi`, in input units.
    public static func linearAxis(lo: Double, hi: Double) -> Axis {
        Axis(kind: 0, lo: lo, hi: hi)
    }

    /// Log10 axis from `lo` to `hi`. `lo` and `hi` are positive input units.
    public static func log10Axis(lo: Double, hi: Double) -> Axis {
        Axis(kind: 1, lo: lo, hi: hi)
    }

    /// Class of `x`. The result is a tag from 0 to 8.
    public static func classify(_ x: Double) throws -> Int32 {
        try withOut(Int32(0)) { out, detail in rm_verify_class(x, out, detail) }
    }

    /// Class of `x` for `Float`.
    public static func classify(_ x: Float) throws -> Int32 {
        try withOut(Int32(0)) { out, detail in rm_verify_class_f32(x, out, detail) }
    }

    /// `true` when `got` has the same class as `expected`.
    public static func classMatch(expected: Double, got: Double) throws -> Bool {
        try withOut(Int32(0)) { out, detail in rm_verify_class_match(expected, got, out, detail) } != 0
    }

    /// `Float` form of `classMatch`.
    public static func classMatch(expected: Float, got: Float) throws -> Bool {
        try withOut(Int32(0)) { out, detail in rm_verify_class_match_f32(expected, got, out, detail) } != 0
    }

    /// Absolute error `|got - expected|`, in the input unit.
    public static func absError(expected: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_abs_error(expected, got, out, detail) }
    }

    /// `Float` form of `absError`.
    public static func absError(expected: Float, got: Float) throws -> Float {
        try withOut(Float(0)) { out, detail in rm_verify_abs_error_f32(expected, got, out, detail) }
    }

    /// Relative error `|got - expected| / |expected|`. The result has no unit.
    public static func relError(expected: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_rel_error(expected, got, out, detail) }
    }

    /// `Float` form of `relError`.
    public static func relError(expected: Float, got: Float) throws -> Float {
        try withOut(Float(0)) { out, detail in rm_verify_rel_error_f32(expected, got, out, detail) }
    }

    /// Whole ULP steps between two values, or nil when the distance is absent.
    public static func ulpDistance(_ a: Double, _ b: Double) throws -> UInt64? {
        try optionalCount { out, present, detail in rm_verify_ulp_distance(a, b, out, present, detail) }
    }

    /// `Float` form of `ulpDistance`.
    public static func ulpDistance(_ a: Float, _ b: Float) throws -> UInt64? {
        try optionalCount { out, present, detail in rm_verify_ulp_distance_f32(a, b, out, present, detail) }
    }

    /// Size of one ULP at `x`, in the input unit.
    public static func ulpSize(_ x: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_ulp_size(x, out, detail) }
    }

    /// `Float` form of `ulpSize`.
    public static func ulpSize(_ x: Float) throws -> Float {
        try withOut(Float(0)) { out, detail in rm_verify_ulp_size_f32(x, out, detail) }
    }

    /// Fractional ULP error. `oracle` and the result are `Double`.
    public static func ulpError(oracle: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_ulp_error(oracle, got, out, detail) }
    }

    /// Fractional ULP error of a `Float` result. The result is `Double`.
    public static func ulpError(oracle: Double, got: Float) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_ulp_error_f32(oracle, got, out, detail) }
    }

    /// Signed fractional ULP error. The result is `Double`.
    public static func signedUlpError(oracle: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_signed_ulp_error(oracle, got, out, detail) }
    }

    /// Signed fractional ULP error of a `Float` result.
    public static func signedUlpError(oracle: Double, got: Float) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_signed_ulp_error_f32(oracle, got, out, detail) }
    }

    /// Smallest absolute limit that passes, in the input unit.
    public static func minAbs(expected: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_min_abs(expected, got, out, detail) }
    }

    /// `Float` form of `minAbs`.
    public static func minAbs(expected: Float, got: Float) throws -> Float {
        try withOut(Float(0)) { out, detail in rm_verify_min_abs_f32(expected, got, out, detail) }
    }

    /// Smallest relative limit that passes. The result has no unit.
    public static func minRel(expected: Double, got: Double) throws -> Double {
        try withOut(0.0) { out, detail in rm_verify_min_rel(expected, got, out, detail) }
    }

    /// `Float` form of `minRel`.
    public static func minRel(expected: Float, got: Float) throws -> Float {
        try withOut(Float(0)) { out, detail in rm_verify_min_rel_f32(expected, got, out, detail) }
    }

    /// L2 norm of `values`, in the input unit.
    public static func l2Norm(_ values: [Double]) throws -> Double {
        try withOut(0.0) { out, detail in
            withDoubles(values) { ptr, len in rm_verify_l2_norm(ptr, len, out, detail) }
        }
    }

    /// `Float` form of `l2Norm`.
    public static func l2Norm(_ values: [Float]) throws -> Float {
        try withOut(Float(0)) { out, detail in
            withFloats(values) { ptr, len in rm_verify_l2_norm_f32(ptr, len, out, detail) }
        }
    }

    /// L1 norm of `values`, in the input unit.
    public static func l1Norm(_ values: [Double]) throws -> Double {
        try withOut(0.0) { out, detail in
            withDoubles(values) { ptr, len in rm_verify_l1_norm(ptr, len, out, detail) }
        }
    }

    /// `Float` form of `l1Norm`.
    public static func l1Norm(_ values: [Float]) throws -> Float {
        try withOut(Float(0)) { out, detail in
            withFloats(values) { ptr, len in rm_verify_l1_norm_f32(ptr, len, out, detail) }
        }
    }

    /// Relative L2 error. The result has no unit.
    public static func relL2Error(expected: [Double], got: [Double]) throws -> Double {
        try pair(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_l2_error(e, en, g, gn, out, detail) }
    }

    /// `Float` form of `relL2Error`.
    public static func relL2Error(expected: [Float], got: [Float]) throws -> Float {
        try pair32(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_l2_error_f32(e, en, g, gn, out, detail) }
    }

    /// Relative L1 error. The result has no unit.
    public static func relL1Error(expected: [Double], got: [Double]) throws -> Double {
        try pair(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_l1_error(e, en, g, gn, out, detail) }
    }

    /// `Float` form of `relL1Error`.
    public static func relL1Error(expected: [Float], got: [Float]) throws -> Float {
        try pair32(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_l1_error_f32(e, en, g, gn, out, detail) }
    }

    /// Largest relative error in a list. The result has no unit.
    public static func relMaxError(expected: [Double], got: [Double]) throws -> Double {
        try pair(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_max_error(e, en, g, gn, out, detail) }
    }

    /// `Float` form of `relMaxError`.
    public static func relMaxError(expected: [Float], got: [Float]) throws -> Float {
        try pair32(expected, got) { e, en, g, gn, out, detail in rm_verify_rel_max_error_f32(e, en, g, gn, out, detail) }
    }

    /// Largest absolute error in a list, and its first index.
    public static func maxAbsError(expected: [Double], got: [Double]) throws -> AbsMaximum {
        let raw = try withOut(RmVerifyAbsMaximum()) { out, detail in
            withDoubles(expected) { e, en in
                withDoubles(got) { g, gn in rm_verify_max_abs_error(e, en, g, gn, out, detail) }
            }
        }
        return AbsMaximum(value: raw.value, index: raw.index)
    }

    /// `Float` form of `maxAbsError`.
    public static func maxAbsError(expected: [Float], got: [Float]) throws -> AbsMaximumF32 {
        let raw = try withOut(RmVerifyAbsMaximum_f32()) { out, detail in
            withFloats(expected) { e, en in
                withFloats(got) { g, gn in rm_verify_max_abs_error_f32(e, en, g, gn, out, detail) }
            }
        }
        return AbsMaximumF32(value: raw.value, index: raw.index)
    }

    /// Largest whole-ULP distance in a list, and its first index.
    public static func maxUlpDistance(expected: [Double], got: [Double]) throws -> DistanceMaximum {
        let raw = try withOut(RmVerifyDistanceMaximum()) { out, detail in
            withDoubles(expected) { e, en in
                withDoubles(got) { g, gn in rm_verify_max_ulp_distance(e, en, g, gn, out, detail) }
            }
        }
        return DistanceMaximum(value: raw.value, index: raw.index)
    }

    /// `Float` form of `maxUlpDistance`.
    public static func maxUlpDistance(expected: [Float], got: [Float]) throws -> DistanceMaximum {
        let raw = try withOut(RmVerifyDistanceMaximum()) { out, detail in
            withFloats(expected) { e, en in
                withFloats(got) { g, gn in rm_verify_max_ulp_distance_f32(e, en, g, gn, out, detail) }
            }
        }
        return DistanceMaximum(value: raw.value, index: raw.index)
    }

    /// Largest fractional ULP error in a list. `oracle` is `Double`.
    public static func maxUlpError(oracle: [Double], got: [Double]) throws -> UlpMaximum {
        let raw = try withOut(RmVerifyUlpMaximum()) { out, detail in
            withDoubles(oracle) { e, en in
                withDoubles(got) { g, gn in rm_verify_max_ulp_error(e, en, g, gn, out, detail) }
            }
        }
        return UlpMaximum(value: raw.value, index: raw.index)
    }

    /// Largest fractional ULP error of `Float` results.
    public static func maxUlpError(oracle: [Double], got: [Float]) throws -> UlpMaximum {
        let raw = try withOut(RmVerifyUlpMaximum()) { out, detail in
            withDoubles(oracle) { e, en in
                withFloats(got) { g, gn in rm_verify_max_ulp_error_f32(e, en, g, gn, out, detail) }
            }
        }
        return UlpMaximum(value: raw.value, index: raw.index)
    }

    /// Fit of log2 errors against log2 sizes.
    public static func growthFit(sizes: [Double], errors: [Double]) throws -> Growth {
        let raw = try withOut(RmVerifyGrowth()) { out, detail in
            withDoubles(sizes) { s, sn in
                withDoubles(errors) { e, en in rm_verify_growth_fit(s, sn, e, en, out, detail) }
            }
        }
        return Growth(exponent: raw.exponent, intercept: raw.intercept)
    }

    /// `Float` form of `growthFit`.
    public static func growthFit(sizes: [Float], errors: [Float]) throws -> GrowthF32 {
        let raw = try withOut(RmVerifyGrowth_f32()) { out, detail in
            withFloats(sizes) { s, sn in
                withFloats(errors) { e, en in rm_verify_growth_fit_f32(s, sn, e, en, out, detail) }
            }
        }
        return GrowthF32(exponent: raw.exponent, intercept: raw.intercept)
    }

    /// Read a `Double` from text.
    public static func parseF64(_ text: String) throws -> Double {
        try withBytes(text) { ptr, len in
            try withOut(0.0) { out, detail in rm_verify_parse_f64(ptr, len, out, detail) }
        }
    }

    /// Read a `Float` from text.
    public static func parseF32(_ text: String) throws -> Float {
        try withBytes(text) { ptr, len in
            try withOut(Float(0)) { out, detail in rm_verify_parse_f32(ptr, len, out, detail) }
        }
    }

    /// Read an expectation word.
    public static func parseExpect(_ text: String) throws -> Expect {
        try expect(text) { ptr, len, out, detail in rm_verify_parse_expect(ptr, len, out, detail) }
    }

    /// `Float` entry of `parseExpect`. The text rules are the same.
    public static func parseExpectF32(_ text: String) throws -> Expect {
        try expect(text) { ptr, len, out, detail in rm_verify_parse_expect_f32(ptr, len, out, detail) }
    }

    /// Split a list. `separator` is a Unicode scalar. The default is a comma.
    public static func list(_ text: String, separator: UInt32 = 44) throws -> [String] {
        try items(text, separator) { ptr, len, sep, slots, capacity, out, detail in
            rm_verify_list(ptr, len, sep, slots, capacity, out, detail)
        }
    }

    /// `Float` entry of `list`.
    public static func listF32(_ text: String, separator: UInt32 = 44) throws -> [String] {
        try items(text, separator) { ptr, len, sep, slots, capacity, out, detail in
            rm_verify_list_f32(ptr, len, sep, slots, capacity, out, detail)
        }
    }

    /// Read a UTF-8 file.
    public static func readFile(_ path: String) throws -> String {
        try readPath(path) { ptr, len, buffer, capacity, out, detail in
            rm_verify_read_file(ptr, len, buffer, capacity, out, detail)
        }
    }

    /// `Float` entry of `readFile`.
    public static func readFileF32(_ path: String) throws -> String {
        try readPath(path) { ptr, len, buffer, capacity, out, detail in
            rm_verify_read_file_f32(ptr, len, buffer, capacity, out, detail)
        }
    }

    /// Column, header and record counts of a table.
    public static func parseTable(_ text: String) throws -> Table {
        try table(text) { ptr, len, out, detail in rm_verify_parse_table(ptr, len, out, detail) }
    }

    /// `Float` entry of `parseTable`.
    public static func parseTableF32(_ text: String) throws -> Table {
        try table(text) { ptr, len, out, detail in rm_verify_parse_table_f32(ptr, len, out, detail) }
    }

    /// `true` when `got` passes `tolerance`.
    public static func check(_ tolerance: Tolerance, expected: Double, got: Double) throws -> Bool {
        var native = nativeTolerance(tolerance)
        return try withUnsafePointer(to: &native) { ptr in
            try withOut(Int32(0)) { out, detail in rm_verify_check(ptr, expected, got, out, detail) } != 0
        }
    }

    /// `Float` form of `check`.
    public static func check(_ tolerance: ToleranceF32, expected: Float, got: Float) throws -> Bool {
        var native = nativeTolerance32(tolerance)
        return try withUnsafePointer(to: &native) { ptr in
            try withOut(Int32(0)) { out, detail in rm_verify_check_f32(ptr, expected, got, out, detail) } != 0
        }
    }

    /// Index of the first tolerance that passes, or a tier that is not present.
    public static func firstPassing(_ tiers: [Tolerance], expected: Double, got: Double) throws -> Tier {
        var native = tiers.map(nativeTolerance)
        let count = tiers.count
        if native.isEmpty { native = [nativeTolerance(absRel())] }
        let raw = try native.withUnsafeBufferPointer { buf in
            try withOut(RmVerifyTier()) { out, detail in
                rm_verify_first_passing(buf.baseAddress, count, expected, got, out, detail)
            }
        }
        return Tier(value: raw.value, present: raw.present != 0)
    }

    /// `Float` form of `firstPassing`.
    public static func firstPassing(_ tiers: [ToleranceF32], expected: Float, got: Float) throws -> Tier {
        var native = tiers.map(nativeTolerance32)
        let count = tiers.count
        if native.isEmpty { native = [nativeTolerance32(absRelF32())] }
        let raw = try native.withUnsafeBufferPointer { buf in
            try withOut(RmVerifyTier()) { out, detail in
                rm_verify_first_passing_f32(buf.baseAddress, count, expected, got, out, detail)
            }
        }
        return Tier(value: raw.value, present: raw.present != 0)
    }

    /// Bin of an input on an axis.
    public static func xBin(_ axis: Axis, bins: Int, x: Double) throws -> XBin {
        var native = nativeAxis(axis)
        let raw = try withUnsafePointer(to: &native) { ptr in
            try withOut(RmVerifyXBin()) { out, detail in rm_verify_x_bin(ptr, bins, x, out, detail) }
        }
        return XBin(kind: raw.kind, index: raw.index)
    }

    /// `Float` entry of `xBin`. The axis and the coordinate stay `Double`.
    public static func xBinF32(_ axis: Axis, bins: Int, x: Double) throws -> XBin {
        var native = nativeAxis(axis)
        let raw = try withUnsafePointer(to: &native) { ptr in
            try withOut(RmVerifyXBin()) { out, detail in rm_verify_x_bin_f32(ptr, bins, x, out, detail) }
        }
        return XBin(kind: raw.kind, index: raw.index)
    }

    /// Bin of an error size. `ulps` nil means no distance.
    public static func errorBin(bins: Int, ulps: UInt64?) throws -> Int {
        try withOut(0) { out, detail in
            rm_verify_error_bin(bins, ulps ?? 0, ulps == nil ? 0 : 1, out, detail)
        }
    }

    /// `Float` entry of `errorBin`.
    public static func errorBinF32(bins: Int, ulps: UInt64?) throws -> Int {
        try withOut(0) { out, detail in
            rm_verify_error_bin_f32(bins, ulps ?? 0, ulps == nil ? 0 : 1, out, detail)
        }
    }

    /// Add the counts of one histogram to another. The result has 35 counts.
    public static func mergeHistograms(axis: Axis, cases: [HistCase], from: Axis, fromCases: [HistCase]) throws -> [UInt64] {
        try merge(axis, cases, from, fromCases) { a, ac, an, b, bc, bn, out, detail in
            rm_verify_merge_histograms(a, ac, an, b, bc, bn, out, detail)
        }
    }

    /// `Float` entry of `mergeHistograms`.
    public static func mergeHistogramsF32(axis: Axis, cases: [HistCase], from: Axis, fromCases: [HistCase]) throws -> [UInt64] {
        try merge(axis, cases, from, fromCases) { a, ac, an, b, bc, bn, out, detail in
            rm_verify_merge_histograms_f32(a, ac, an, b, bc, bn, out, detail)
        }
    }

    /// Total of every histogram count.
    public static func histogramTotal(axis: Axis, cases: [HistCase]) throws -> UInt64 {
        try total(axis, cases) { axis, rows, count, out, detail in
            rm_verify_histogram_total(axis, rows, count, out, detail)
        }
    }

    /// `Float` entry of `histogramTotal`.
    public static func histogramTotalF32(axis: Axis, cases: [HistCase]) throws -> UInt64 {
        try total(axis, cases) { axis, rows, count, out, detail in
            rm_verify_histogram_total_f32(axis, rows, count, out, detail)
        }
    }

    /// First error bin at the share `num`/`den`, or a tier that is not present.
    public static func errorQuantile(axis: Axis, cases: [HistCase], num: UInt64, den: UInt64) throws -> Tier {
        try quantile(axis, cases, num, den) { axis, rows, count, num, den, out, detail in
            rm_verify_error_quantile(axis, rows, count, num, den, out, detail)
        }
    }

    /// `Float` entry of `errorQuantile`.
    public static func errorQuantileF32(axis: Axis, cases: [HistCase], num: UInt64, den: UInt64) throws -> Tier {
        try quantile(axis, cases, num, den) { axis, rows, count, num, den, out, detail in
            rm_verify_error_quantile_f32(axis, rows, count, num, den, out, detail)
        }
    }

    /// Write the shortest text that reads back as the same `Double`. Return the number of bytes.
    public static func writeRepr(_ value: Double, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try streamed(writer) { w, ctx, out, detail in rm_verify_write_repr_f64(w, ctx, value, out, detail) }
    }

    /// `Float` form of `writeRepr`.
    public static func writeRepr(_ value: Float, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try streamed(writer) { w, ctx, out, detail in rm_verify_write_repr_f32(w, ctx, value, out, detail) }
    }

    /// Write a score as one line. Return the number of bytes.
    public static func writeSummary(_ score: Score, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try writeScore(score, writer) { w, ctx, ptr, out, detail in
            rm_verify_write_summary(w, ctx, ptr, out, detail)
        }
    }

    /// `Float` form of `writeSummary`.
    public static func writeSummary(_ score: ScoreF32, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try writeScore32(score, writer) { w, ctx, ptr, out, detail in
            rm_verify_write_summary_f32(w, ctx, ptr, out, detail)
        }
    }

    /// Write a score as a Markdown table. Return the number of bytes.
    public static func writeMarkdown(title: String, score: Score, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try withBytes(title) { ptr, len in
            try writeScore(score, writer) { w, ctx, scorePtr, out, detail in
                rm_verify_write_markdown(w, ctx, ptr, len, scorePtr, out, detail)
            }
        }
    }

    /// `Float` form of `writeMarkdown`.
    public static func writeMarkdown(title: String, score: ScoreF32, writer: @escaping ([UInt8]) -> Int32) throws -> Int {
        try withBytes(title) { ptr, len in
            try writeScore32(score, writer) { w, ctx, scorePtr, out, detail in
                rm_verify_write_markdown_f32(w, ctx, ptr, len, scorePtr, out, detail)
            }
        }
    }

    /// Text of the library version.
    public static func version() -> String {
        guard let text = rm_verify_version() else { return "" }
        return String(cString: text)
    }

    /// Kind stored in the low byte of a C code.
    public static func errorKind(_ code: Int32) -> Kind {
        Kind(rawValue: min(rm_verify_error_kind(code), 7)) ?? .unknownError
    }

    /// Name of the kind stored in a C code.
    public static func errorKindName(_ code: Int32) -> String {
        guard let text = rm_verify_error_kind_name(code) else { return "" }
        return String(cString: text)
    }
}

private func optionalCount(_ body: (UnsafeMutablePointer<UInt64>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<RmVerifyErrorDetail>) -> Int32) throws -> UInt64? {
    let present = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    present.initialize(to: 0)
    defer {
        present.deinitialize(count: 1)
        present.deallocate()
    }
    let value = try withOut(UInt64(0)) { out, detail in body(out, present, detail) }
    return present.pointee == 0 ? nil : value
}

private func pair(
    _ expected: [Double],
    _ got: [Double],
    _ call: (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Double {
    try withOut(0.0) { out, detail in
        withDoubles(expected) { e, en in
            withDoubles(got) { g, gn in call(e, en, g, gn, out, detail) }
        }
    }
}

private func pair32(
    _ expected: [Float],
    _ got: [Float],
    _ call: (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Float {
    try withOut(Float(0)) { out, detail in
        withFloats(expected) { e, en in
            withFloats(got) { g, gn in call(e, en, g, gn, out, detail) }
        }
    }
}

private func expect(
    _ text: String,
    _ call: (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<RmVerifyExpect>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Expect {
    try withBytes(text) { ptr, len in
        let raw = try withOut(RmVerifyExpect()) { out, detail in call(ptr, len, out, detail) }
        return Expect(kind: raw.kind, name: copyText(raw.name), line: raw.line)
    }
}

private func items(
    _ text: String,
    _ separator: UInt32,
    _ call: (UnsafePointer<UInt8>?, Int, UInt32, UnsafeMutablePointer<RmVerifyText>?, Int, UnsafeMutablePointer<Int>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> [String] {
    try withBytes(text) { ptr, len in
        let capacity = max(text.utf8.count + 1, 1)
        let slots = UnsafeMutablePointer<RmVerifyText>.allocate(capacity: capacity)
        defer { slots.deallocate() }
        for i in 0..<capacity { slots[i] = RmVerifyText(data: nil, len: 0) }
        let count = try withOut(0) { out, detail in
            call(ptr, len, separator, slots, capacity, out, detail)
        }
        var result: [String] = []
        result.reserveCapacity(count)
        for i in 0..<count { result.append(copyText(slots[i])) }
        return result
    }
}

private func readPath(
    _ path: String,
    _ call: (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<UInt8>?, Int, UnsafeMutablePointer<Int>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> String {
    try withBytes(path) { ptr, len in
        var capacity = 4096
        while true {
            let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: capacity)
            defer { buffer.deallocate() }
            do {
                let count = try withOut(0) { out, detail in
                    call(ptr, len, buffer, capacity, out, detail)
                }
                return String(decoding: UnsafeBufferPointer(start: buffer, count: count), as: UTF8.self)
            } catch let error as VerifyError {
                if error.field == "capacity" && error.reason == "buffer is too small" {
                    capacity *= 2
                    continue
                }
                throw error
            }
        }
    }
}

private func table(
    _ text: String,
    _ call: (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<RmVerifyTable>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Table {
    try withBytes(text) { ptr, len in
        let raw = try withOut(RmVerifyTable()) { out, detail in call(ptr, len, out, detail) }
        return Table(columns: raw.columns, header: raw.header, records: raw.records)
    }
}

private func merge(
    _ axis: Axis,
    _ cases: [HistCase],
    _ from: Axis,
    _ fromCases: [HistCase],
    _ call: (UnsafePointer<RmVerifyAxis>?, UnsafePointer<RmVerifyHistCase>?, Int, UnsafePointer<RmVerifyAxis>?, UnsafePointer<RmVerifyHistCase>?, Int, UnsafeMutablePointer<UInt64>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> [UInt64] {
    var left = nativeAxis(axis)
    var right = nativeAxis(from)
    let leftCases = nativeHist(cases)
    let rightCases = nativeHist(fromCases)
    let out = UnsafeMutablePointer<UInt64>.allocate(capacity: 35)
    out.initialize(repeating: 0, count: 35)
    defer {
        out.deinitialize(count: 35)
        out.deallocate()
    }
    let detail = UnsafeMutablePointer<RmVerifyErrorDetail>.allocate(capacity: 1)
    detail.initialize(to: RmVerifyErrorDetail())
    defer {
        detail.deinitialize(count: 1)
        detail.deallocate()
    }
    let code = leftCases.withUnsafeBufferPointer { lbuf in
        rightCases.withUnsafeBufferPointer { rbuf in
            withUnsafePointer(to: &left) { lp in
                withUnsafePointer(to: &right) { rp in
                    call(lp, lbuf.baseAddress, cases.count, rp, rbuf.baseAddress, fromCases.count, out, detail)
                }
            }
        }
    }
    try finish(code, detail.pointee)
    return Array(UnsafeBufferPointer(start: out, count: 35))
}

private func total(
    _ axis: Axis,
    _ cases: [HistCase],
    _ call: (UnsafePointer<RmVerifyAxis>?, UnsafePointer<RmVerifyHistCase>?, Int, UnsafeMutablePointer<UInt64>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> UInt64 {
    var native = nativeAxis(axis)
    let rows = nativeHist(cases)
    return try withUnsafePointer(to: &native) { axisPtr in
        try rows.withUnsafeBufferPointer { buf in
            try withOut(UInt64(0)) { out, detail in
                call(axisPtr, buf.baseAddress, cases.count, out, detail)
            }
        }
    }
}

private func quantile(
    _ axis: Axis,
    _ cases: [HistCase],
    _ num: UInt64,
    _ den: UInt64,
    _ call: (UnsafePointer<RmVerifyAxis>?, UnsafePointer<RmVerifyHistCase>?, Int, UInt64, UInt64, UnsafeMutablePointer<RmVerifyTier>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Tier {
    var native = nativeAxis(axis)
    let rows = nativeHist(cases)
    let raw = try withUnsafePointer(to: &native) { axisPtr in
        try rows.withUnsafeBufferPointer { buf in
            try withOut(RmVerifyTier()) { out, detail in
                call(axisPtr, buf.baseAddress, cases.count, num, den, out, detail)
            }
        }
    }
    return Tier(value: raw.value, present: raw.present != 0)
}

private func writeScore(
    _ score: Score,
    _ writer: @escaping ([UInt8]) -> Int32,
    _ call: (RmVerifyWriter, UnsafeMutableRawPointer?, UnsafePointer<RmVerifyScore>?, UnsafeMutablePointer<Int>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Int {
    guard score.tiers.count == 3 else { throw VerifyError.make(field: "tiers", reason: "a score needs three tiers") }
    let rows = nativeCases(score.cases)
    return try rows.withUnsafeBufferPointer { buf in
        var native = RmVerifyScore()
        native.tiers = (nativeTolerance(score.tiers[0]), nativeTolerance(score.tiers[1]), nativeTolerance(score.tiers[2]))
        native.axis = score.axis
        native.lo = score.lo
        native.hi = score.hi
        native.cases = buf.baseAddress
        native.len = score.cases.count
        return try withUnsafePointer(to: &native) { ptr in
            try streamed(writer) { w, ctx, out, detail in call(w, ctx, ptr, out, detail) }
        }
    }
}

private func writeScore32(
    _ score: ScoreF32,
    _ writer: @escaping ([UInt8]) -> Int32,
    _ call: (RmVerifyWriter, UnsafeMutableRawPointer?, UnsafePointer<RmVerifyScore_f32>?, UnsafeMutablePointer<Int>?, UnsafeMutablePointer<RmVerifyErrorDetail>?) -> Int32
) throws -> Int {
    guard score.tiers.count == 3 else { throw VerifyError.make(field: "tiers", reason: "a score needs three tiers") }
    let rows = nativeCases32(score.cases)
    return try rows.withUnsafeBufferPointer { buf in
        var native = RmVerifyScore_f32()
        native.tiers = (nativeTolerance32(score.tiers[0]), nativeTolerance32(score.tiers[1]), nativeTolerance32(score.tiers[2]))
        native.axis = score.axis
        native.lo = score.lo
        native.hi = score.hi
        native.cases = buf.baseAddress
        native.len = score.cases.count
        return try withUnsafePointer(to: &native) { ptr in
            try streamed(writer) { w, ctx, out, detail in call(w, ctx, ptr, out, detail) }
        }
    }
}
