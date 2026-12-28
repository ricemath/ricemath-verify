package com.ricemath.verify.kotlin

import com.ricemath.verify.Verify as J
import java.util.OptionalLong

/** A tolerance for `double` values. Use [absRel] or [ulps] to make one. */
typealias Tolerance = J.Tolerance
/** A tolerance for `float` values. Use [absRelF32] or [ulpsF32] to make one. */
typealias ToleranceF32 = J.ToleranceF32
/** An axis of the score histogram: `kind` 0 is linear, 1 is log10, from `lo` to `hi`. */
typealias Axis = J.Axis
/** A position on an axis: `kind` 0 bin, 1 under, 2 over, 3 NaN, and the bin `index`. */
typealias XBin = J.XBin
/** A largest error in ULPs with its `value` and zero-based `index`. */
typealias UlpMaximum = J.UlpMaximum
/** A largest absolute error of `double` values with its `value` and `index`. */
typealias AbsMaximum = J.AbsMaximum
/** A largest absolute error of `float` values with its `value` and `index`. */
typealias AbsMaximumF32 = J.AbsMaximumF32
/** A largest distance in whole ULPs with its `value` and `index`. */
typealias DistanceMaximum = J.DistanceMaximum
/** The `exponent` and `intercept` of a log2 fit of `double` errors. */
typealias Growth = J.Growth
/** The `exponent` and `intercept` of a log2 fit of `float` errors. */
typealias GrowthF32 = J.GrowthF32
/** A case of a histogram: the coordinate `x` and the ULP error `ulps` (empty when absent). */
typealias HistCase = J.HistCase
/** The counts `columns`, `header` and `records` of a table. */
typealias Table = J.Table
/** The kind of an expected-value text: `kind`, argument `name` and `line`. */
typealias Expect = J.Expect
/** A score case of `double` values. */
typealias Case = J.Case
/** A score case of `float` values. */
typealias CaseF32 = J.CaseF32
/** A score of `double` values: three tiers, an axis and cases. */
typealias Score = J.Score
/** A score of `float` values: three tiers, an axis and cases. */
typealias ScoreF32 = J.ScoreF32
/** The error of the library. `kind`, `field` and `reason` say what is wrong. */
typealias VerifyException = com.ricemath.verify.VerifyException
/** The kind of a [VerifyException]. */
typealias Kind = com.ricemath.verify.VerifyException.Kind

/** Kotlin layer over the Java package. It has no calculation and no native call of its own. */
object RiceMathVerify {
    /** Make an absolute-plus-relative tolerance. @param abs absolute bound, in input units. @param rel relative bound, no unit. */
    fun absRel(abs: Double = 0.0, rel: Double = 0.0): Tolerance = Tolerance(0, abs, rel, 0L)
    /** Make a ULP tolerance. @param ulps the number of ULPs that may differ. */
    fun ulps(ulps: Long): Tolerance = Tolerance(1, 0.0, 0.0, ulps)
    /** Make an absolute-plus-relative tolerance for `float`. @param abs absolute bound. @param rel relative bound. */
    fun absRelF32(abs: Float = 0f, rel: Float = 0f): ToleranceF32 = ToleranceF32(0, abs, rel, 0L)
    /** Make a ULP tolerance for `float`. @param ulps the number of ULPs that may differ. */
    fun ulpsF32(ulps: Long): ToleranceF32 = ToleranceF32(1, 0f, 0f, ulps)
    /** Make a linear axis. @param lo first end. @param hi last end. */
    fun linearAxis(lo: Double, hi: Double): Axis = Axis(0, lo, hi)
    /** Make a log10 axis. @param lo first end. @param hi last end. */
    fun log10Axis(lo: Double, hi: Double): Axis = Axis(1, lo, hi)

    /** Class of a number: 0 NaN, 1 -inf, 2 -normal, 3 -subnormal, 4 -zero, 5 +zero, 6 +subnormal, 7 +normal, 8 +inf. @param x the number. */
    fun classify(x: Double): Int = J.classify(x)
    /** Same as [classify] for `float`. @param x the number. */
    fun classify(x: Float): Int = J.classify(x)
    /** True when both numbers are of the same class. @param expected the right value. @param got the value to test. */
    fun classMatch(expected: Double, got: Double): Boolean = J.classMatch(expected, got)
    /** `float` form of [classMatch]. @param expected the right value. @param got the value to test. */
    fun classMatch(expected: Float, got: Float): Boolean = J.classMatch(expected, got)
    /** Absolute error `|got - expected|`, in input units. @param expected the right value. @param got the value to test. */
    fun absError(expected: Double, got: Double): Double = J.absError(expected, got)
    /** `float` form of [absError]. @param expected the right value. @param got the value to test. */
    fun absError(expected: Float, got: Float): Float = J.absError(expected, got)
    /** Relative error, no unit. @param expected the right value. @param got the value to test. */
    fun relError(expected: Double, got: Double): Double = J.relError(expected, got)
    /** `float` form of [relError]. @param expected the right value. @param got the value to test. */
    fun relError(expected: Float, got: Float): Float = J.relError(expected, got)
    /** Size of one ULP at `x`, in input units. @param x the number. */
    fun ulpSize(x: Double): Double = J.ulpSize(x)
    /** `float` form of [ulpSize]. @param x the number. */
    fun ulpSize(x: Float): Float = J.ulpSize(x)
    /** Error in fractional ULPs. @param oracle the exact value. @param got the value to test. */
    fun ulpError(oracle: Double, got: Double): Double = J.ulpError(oracle, got)
    /** Error of a `float` result in fractional ULPs. @param oracle the exact value. @param got the value to test. */
    fun ulpError(oracle: Double, got: Float): Double = J.ulpError(oracle, got)
    /** Signed error in fractional ULPs. @param oracle the exact value. @param got the value to test. */
    fun signedUlpError(oracle: Double, got: Double): Double = J.signedUlpError(oracle, got)
    /** Signed error of a `float` result in fractional ULPs. @param oracle the exact value. @param got the value to test. */
    fun signedUlpError(oracle: Double, got: Float): Double = J.signedUlpError(oracle, got)
    /** Least absolute bound that passes, in input units. @param expected the right value. @param got the value to test. */
    fun minAbs(expected: Double, got: Double): Double = J.minAbs(expected, got)
    /** `float` form of [minAbs]. @param expected the right value. @param got the value to test. */
    fun minAbs(expected: Float, got: Float): Float = J.minAbs(expected, got)
    /** Least relative bound that passes, no unit. @param expected the right value. @param got the value to test. */
    fun minRel(expected: Double, got: Double): Double = J.minRel(expected, got)
    /** `float` form of [minRel]. @param expected the right value. @param got the value to test. */
    fun minRel(expected: Float, got: Float): Float = J.minRel(expected, got)
    /** Distance in whole ULPs, or null when there is none. @param left first number. @param right second number. */
    fun ulpDistance(left: Double, right: Double): Long? = J.ulpDistance(left, right).orNull()
    /** `float` form of [ulpDistance]. @param left first number. @param right second number. */
    fun ulpDistance(left: Float, right: Float): Long? = J.ulpDistance(left, right).orNull()

    /** Euclidean norm, in input units. @param values the numbers. */
    fun l2Norm(values: DoubleArray): Double = J.l2Norm(values)
    /** `float` form of [l2Norm]. @param values the numbers. */
    fun l2Norm(values: FloatArray): Float = J.l2Norm(values)
    /** Sum of magnitudes, in input units. @param values the numbers. */
    fun l1Norm(values: DoubleArray): Double = J.l1Norm(values)
    /** `float` form of [l1Norm]. @param values the numbers. */
    fun l1Norm(values: FloatArray): Float = J.l1Norm(values)
    /** Relative L2 error, no unit. @param expected right values. @param got values to test. */
    fun relL2Error(expected: DoubleArray, got: DoubleArray): Double = J.relL2Error(expected, got)
    /** `float` form of [relL2Error]. @param expected right values. @param got values to test. */
    fun relL2Error(expected: FloatArray, got: FloatArray): Float = J.relL2Error(expected, got)
    /** Relative L1 error, no unit. @param expected right values. @param got values to test. */
    fun relL1Error(expected: DoubleArray, got: DoubleArray): Double = J.relL1Error(expected, got)
    /** `float` form of [relL1Error]. @param expected right values. @param got values to test. */
    fun relL1Error(expected: FloatArray, got: FloatArray): Float = J.relL1Error(expected, got)
    /** Largest relative error, no unit. @param expected right values. @param got values to test. */
    fun relMaxError(expected: DoubleArray, got: DoubleArray): Double = J.relMaxError(expected, got)
    /** `float` form of [relMaxError]. @param expected right values. @param got values to test. */
    fun relMaxError(expected: FloatArray, got: FloatArray): Float = J.relMaxError(expected, got)
    /** Largest absolute error with its index. @param expected right values. @param got values to test. */
    fun maxAbsError(expected: DoubleArray, got: DoubleArray): AbsMaximum = J.maxAbsError(expected, got)
    /** `float` form of [maxAbsError]. @param expected right values. @param got values to test. */
    fun maxAbsError(expected: FloatArray, got: FloatArray): AbsMaximumF32 = J.maxAbsError(expected, got)
    /** Largest distance in whole ULPs with its index. @param expected right values. @param got values to test. */
    fun maxUlpDistance(expected: DoubleArray, got: DoubleArray): DistanceMaximum = J.maxUlpDistance(expected, got)
    /** `float` form of [maxUlpDistance]. @param expected right values. @param got values to test. */
    fun maxUlpDistance(expected: FloatArray, got: FloatArray): DistanceMaximum = J.maxUlpDistance(expected, got)
    /** Largest error in fractional ULPs with its index. @param oracle exact values. @param got values to test. */
    fun maxUlpError(oracle: DoubleArray, got: DoubleArray): UlpMaximum = J.maxUlpError(oracle, got)
    /** Largest error of `float` results in fractional ULPs. @param oracle exact values. @param got values to test. */
    fun maxUlpError(oracle: DoubleArray, got: FloatArray): UlpMaximum = J.maxUlpError(oracle, got)
    /** Exponent and intercept of the log2 fit. @param sizes the sizes. @param errors the errors. */
    fun growthFit(sizes: DoubleArray, errors: DoubleArray): Growth = J.growthFit(sizes, errors)
    /** `float` form of [growthFit]. @param sizes the sizes. @param errors the errors. */
    fun growthFit(sizes: FloatArray, errors: FloatArray): GrowthF32 = J.growthFit(sizes, errors)

    /** Read a number from text. @param value the text. */
    fun parseF64(value: String): Double = J.parseF64(value)
    /** Read a `float` from text. @param value the text. */
    fun parseF32(value: String): Float = J.parseF32(value)
    /** Read an expected-value text. @param value the text. */
    fun parseExpect(value: String): Expect = J.parseExpect(value)
    /** `float` form of [parseExpect]. @param value the text. */
    fun parseExpectF32(value: String): Expect = J.parseExpectF32(value)
    /** Count the parts of a table text. @param value the text. */
    fun parseTable(value: String): Table = J.parseTable(value)
    /** `float` form of [parseTable]. @param value the text. */
    fun parseTableF32(value: String): Table = J.parseTableF32(value)
    /** Split a text into items. @param value the text. @param separator the code point of the separator. */
    fun list(value: String, separator: Int = ','.code): List<String> = J.list(value, separator)
    /** `float` form of [list]. @param value the text. @param separator the code point of the separator. */
    fun listF32(value: String, separator: Int = ','.code): List<String> = J.listF32(value, separator)
    /** Read a text file. @param path the path. */
    fun readFile(path: String): String = J.readFile(path)
    /** `float` form of [readFile]. @param path the path. */
    fun readFileF32(path: String): String = J.readFileF32(path)

    /** True when the case passes the tolerance. @param tolerance the tolerance. @param expected right value. @param got value to test. */
    fun check(tolerance: Tolerance, expected: Double, got: Double): Boolean = J.check(tolerance, expected, got)
    /** `float` form of [check]. @param tolerance the tolerance. @param expected right value. @param got value to test. */
    fun check(tolerance: ToleranceF32, expected: Float, got: Float): Boolean = J.check(tolerance, expected, got)
    /** Index of the first tier that passes, or null. @param tiers the tiers. @param expected right value. @param got value to test. */
    fun firstPassing(tiers: List<Tolerance>, expected: Double, got: Double): Long? = J.firstPassing(tiers.toTypedArray(), expected, got).orNull()
    /** `float` form of [firstPassing]. @param tiers the tiers. @param expected right value. @param got value to test. */
    fun firstPassingF32(tiers: List<ToleranceF32>, expected: Float, got: Float): Long? = J.firstPassing(tiers.toTypedArray(), expected, got).orNull()

    /** Place `x` on an axis. @param axis the axis. @param bins number of bins. @param x the coordinate. */
    fun xBin(axis: Axis, bins: Long, x: Double): XBin = J.xBin(axis, bins, x)
    /** `float` form of [xBin]. @param axis the axis. @param bins number of bins. @param x the coordinate. */
    fun xBinF32(axis: Axis, bins: Long, x: Double): XBin = J.xBinF32(axis, bins, x)
    /** Error bin of a ULP count (null for none). @param bins number of bins. @param ulps the ULP count or null. */
    fun errorBin(bins: Long, ulps: Long? = null): Long = J.errorBin(bins, ulps.toOptional())
    /** `float` form of [errorBin]. @param bins number of bins. @param ulps the ULP count or null. */
    fun errorBinF32(bins: Long, ulps: Long? = null): Long = J.errorBinF32(bins, ulps.toOptional())
    /** Merge two histograms. @param axis first axis. @param cases first cases. @param from second axis. @param fromCases second cases. */
    fun mergeHistograms(axis: Axis, cases: Array<HistCase>, from: Axis, fromCases: Array<HistCase>): LongArray = J.mergeHistograms(axis, cases, from, fromCases)
    /** `float` form of [mergeHistograms]. @param axis first axis. @param cases first cases. @param from second axis. @param fromCases second cases. */
    fun mergeHistogramsF32(axis: Axis, cases: Array<HistCase>, from: Axis, fromCases: Array<HistCase>): LongArray = J.mergeHistogramsF32(axis, cases, from, fromCases)
    /** Count the cases of a histogram. @param axis the axis. @param cases the cases. */
    fun histogramTotal(axis: Axis, cases: Array<HistCase>): Long = J.histogramTotal(axis, cases)
    /** `float` form of [histogramTotal]. @param axis the axis. @param cases the cases. */
    fun histogramTotalF32(axis: Axis, cases: Array<HistCase>): Long = J.histogramTotalF32(axis, cases)
    /** Error bin at a quantile `num/den`, or null. @param axis the axis. @param cases the cases. @param num numerator. @param den denominator. */
    fun errorQuantile(axis: Axis, cases: Array<HistCase>, num: Long, den: Long): Long? = J.errorQuantile(axis, cases, num, den).orNull()
    /** `float` form of [errorQuantile]. @param axis the axis. @param cases the cases. @param num numerator. @param den denominator. */
    fun errorQuantileF32(axis: Axis, cases: Array<HistCase>, num: Long, den: Long): Long? = J.errorQuantileF32(axis, cases, num, den).orNull()

    /** Write the repr of a number in chunks. @param value the number. @param writer receives each UTF-8 chunk. */
    fun writeReprF64(value: Double, writer: (ByteArray) -> Unit): Long = J.writeReprF64(J.Writer { writer(it) }, value)
    /** Write the repr of a `float` in chunks. @param value the number. @param writer receives each UTF-8 chunk. */
    fun writeReprF32(value: Float, writer: (ByteArray) -> Unit): Long = J.writeReprF32(J.Writer { writer(it) }, value)
    /** Write a score summary. @param value the score. @param writer receives each UTF-8 chunk. */
    fun writeSummary(value: Score, writer: (ByteArray) -> Unit): Long = J.writeSummary(J.Writer { writer(it) }, value)
    /** `float` form of [writeSummary]. @param value the score. @param writer receives each UTF-8 chunk. */
    fun writeSummary(value: ScoreF32, writer: (ByteArray) -> Unit): Long = J.writeSummary(J.Writer { writer(it) }, value)
    /** Write a score as markdown. @param title the title. @param value the score. @param writer receives each UTF-8 chunk. */
    fun writeMarkdown(title: String, value: Score, writer: (ByteArray) -> Unit): Long = J.writeMarkdown(J.Writer { writer(it) }, title, value)
    /** `float` form of [writeMarkdown]. @param title the title. @param value the score. @param writer receives each UTF-8 chunk. */
    fun writeMarkdown(title: String, value: ScoreF32, writer: (ByteArray) -> Unit): Long = J.writeMarkdown(J.Writer { writer(it) }, title, value)

    /** Version text of the core library. */
    fun version(): String = J.version()
    /** Error kind of a C code. @param code the code. */
    fun errorKind(code: Int): Kind = J.errorKind(code)
    /** C name of an error code. @param code the code. */
    fun errorKindName(code: Int): String = J.errorKindName(code)

    private fun OptionalLong.orNull(): Long? = if (isPresent) asLong else null
    private fun J.Tier.orNull(): Long? = if (present()) value() else null
    private fun Long?.toOptional(): OptionalLong = if (this == null) OptionalLong.empty() else OptionalLong.of(this)
}
