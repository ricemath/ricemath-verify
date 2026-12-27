import com.ricemath.verify.kotlin.*
import java.io.ByteArrayOutputStream
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Path
import java.util.OptionalLong

private val CLASSES = listOf("nan", "-inf", "-normal", "-subnormal", "-zero", "+zero", "+subnormal", "+normal", "+inf")

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun camel(s: String): String {
    val out = StringBuilder()
    var upper = false
    for (c in s) { if (c == '_') upper = true else { out.append(if (upper) c.uppercaseChar() else c); upper = false } }
    return out.toString()
}

/** Return the Java method name that a C function needs in the wrapper. */
private fun wrapperName(c: String, declaration: String): String {
    val base = c.removePrefix("rm_verify_")
    if (base == "class" || base == "class_f32") return "classify"
    val narrow = base.endsWith("_f32")
    if (narrow && base != "parse_f32" && base != "write_repr_f32") {
        val without = camel(base.removeSuffix("_f32"))
        if ("float " in declaration || "const float *" in declaration || "Tolerance_f32" in declaration || "Score_f32" in declaration) return without
    }
    return camel(base)
}

/** Names of the C functions that have neither a wrapper call nor a reason. */
private fun uncovered(functions: List<Pair<String, String>>, source: String, reasons: Set<String>): List<String> =
    functions.filter { (c, decl) -> c !in reasons && !source.contains("J.${wrapperName(c, decl)}(") }.map { it.first }

private fun headerFunctions(): List<Pair<String, String>> {
    val header = Files.readString(Path.of("capi/include/ricemath_verify.h"))
    return Regex("\\b(rm_verify_[a-z0-9_]+)\\(([^;]*)\\);").findAll(header).map { it.groupValues[1] to it.groupValues[2] }.toList()
}

private fun reasons(): Set<String> {
    val file = Path.of("kotlin/not-in-this-package.tsv")
    if (!Files.exists(file)) return emptySet()
    return Files.readAllLines(file).filter { it.isNotBlank() && !it.startsWith("#") }.map {
        val parts = it.split("\t")
        if (parts.size != 2 || parts[1].isBlank()) fail("bad line in not-in-this-package.tsv: $it")
        parts[0]
    }.toSet()
}

private fun readPage(): String = Files.readString(Path.of("kotlin/README.md"))

private fun coverage() {
    val functions = headerFunctions()
    if (functions.isEmpty()) fail("no function found in the C headers")
    val source = Files.readString(Path.of("kotlin/src/main/kotlin/com/ricemath/verify/kotlin/RiceMathVerify.kt"))
    val reasons = reasons()
    val missing = uncovered(functions, source, reasons)
    if (missing.isNotEmpty()) fail("no Kotlin call and no reason for: ${missing.joinToString(", ")}")
    // The test must fail and name a function that has no call and no reason.
    val probe = uncovered(functions + ("rm_verify_probe_none" to "double x"), source, reasons)
    if (probe != listOf("rm_verify_probe_none")) fail("coverage check does not name a missing function: $probe")
    val page = readPage()
    for ((c, _) in functions) if (!page.contains("`$c`")) fail("$c missing from the page")
    println("Kotlin header coverage: ${functions.size} functions, ${reasons.size} with a reason")
}

private fun page() {
    val page = readPage()
    if ("<!-- package: in preparation -->" in page) fail("page still says in preparation")
    for (text in listOf("```kotlin", "```text", "catch (error: VerifyException", "## Release notes", "<!-- user-page -->", "## Install", "## Example", "## Errors and data", "## Functions"))
        if (text !in page) fail("page missing $text")
    for (word in listOf("Maven Central", "Packagist", "NuGet")) if (word in page) fail("page names $word")
    println("Kotlin page check passed")
}

private fun errors() {
    try { RiceMathVerify.relError(0.0, 1.0); fail("no error for relError(0, 1)") }
    catch (e: VerifyException) { if (e.kind() != VerifyException.Kind.INVALID_INPUT || e.field() != "expected") fail("wrong error $e") }
    try { RiceMathVerify.absError(Double.NaN, 1.0); fail("no error for NaN") }
    catch (e: VerifyException) { if (e.kind() != VerifyException.Kind.INVALID_INPUT || e.field() != "expected") fail("wrong error $e") }
    try { RiceMathVerify.absError(1f, Float.POSITIVE_INFINITY); fail("no error for inf") }
    catch (e: VerifyException) { if (e.field() != "got") fail("wrong field ${e.field()}") }
    if (RiceMathVerify.absError(1.0, 1.5) != 0.5) fail("absError")
    if (RiceMathVerify.ulpDistance(1.0, Math.nextUp(1.0)) != 1L) fail("ulpDistance")
    if (RiceMathVerify.ulpDistance(Double.NaN, 1.0) != null) fail("ulpDistance NaN must be null")
    if (!RiceMathVerify.check(RiceMathVerify.absRel(abs = 0.1), 1.0, 1.05)) fail("check pass")
    if (RiceMathVerify.check(RiceMathVerify.absRel(abs = 0.01), 1.0, 1.05)) fail("check fail")
    if (RiceMathVerify.firstPassing(listOf(RiceMathVerify.ulps(0), RiceMathVerify.absRel(abs = 0.1)), 1.0, 1.05) != 1L) fail("firstPassing")
    if (RiceMathVerify.version().isEmpty()) fail("version")
    println("Kotlin error and default argument checks passed")
}

// ---- replay of tests/fixtures, as the Java ReplayTest does ----

private fun unescape(s: String): String {
    val out = StringBuilder()
    var i = 0
    while (i < s.length) {
        var c = s[i]
        if (c == '\\') { i++; c = when (val d = s[i]) { 'n' -> '\n'; 't' -> '\t'; 'r' -> '\r'; else -> d } }
        out.append(c); i++
    }
    return out.toString()
}

private fun real(s: String): Double {
    val bits = java.lang.Long.parseUnsignedLong(s.substring(2), 16)
    return if (s.length == 10) java.lang.Float.intBitsToFloat(bits.toInt()).toDouble() else java.lang.Double.longBitsToDouble(bits)
}
private fun f32(s: String): Float = real(s).toFloat()
private fun doubles(s: String): DoubleArray = if (s == "-") DoubleArray(0) else s.split(",").map { real(it) }.toDoubleArray()
private fun floats(s: String): FloatArray = if (s == "-") FloatArray(0) else s.split(",").map { f32(it) }.toFloatArray()
private fun tol(s: String): Tolerance {
    val t = s.split(":")
    return if (t[0] == "ulps") Tolerance(1, 0.0, 0.0, java.lang.Long.parseUnsignedLong(t[1])) else Tolerance(0, real(t[1]), real(t[2]), 0L)
}
private fun tol32(s: String): ToleranceF32 {
    val t = s.split(":")
    return if (t[0] == "ulps") ToleranceF32(1, 0f, 0f, java.lang.Long.parseUnsignedLong(t[1])) else ToleranceF32(0, f32(t[1]), f32(t[2]), 0L)
}
private fun axisOf(a: List<String>, at: Int = 0) = Axis(if (a[at] == "linear") 0 else 1, real(a[at + 1]), real(a[at + 2]))

private fun score(data: String, narrow: Boolean): Any {
    val parts = data.split("|")
    val tiers = parts[0].split(",")
    val axis = parts[1].split(",")
    val kind = if (axis[0] == "linear") 0 else 1
    val raw = if (parts[2] == "-") emptyList() else parts[2].split(",").map { it.split(":") }
    return if (narrow) ScoreF32(tiers.map { tol32(it) }, kind, real(axis[1]), real(axis[2]), raw.map { CaseF32(it[0].toLong(), real(it[1]), f32(it[2]), f32(it[3])) })
    else Score(tiers.map { tol(it) }, kind, real(axis[1]), real(axis[2]), raw.map { Case(it[0].toLong(), real(it[1]), real(it[2]), real(it[3])) })
}

private fun capture(block: ((ByteArray) -> Unit) -> Unit): String {
    val out = ByteArrayOutputStream()
    block { out.writeBytes(it) }
    return out.toString(StandardCharsets.UTF_8)
}

private fun replay(r: List<String>): Any {
    val f = r[0]
    val arg = unescape(r[2])
    val narrow = r[1] == "f32"
    val a = arg.split(",")
    val v = RiceMathVerify
    return when (f) {
        "class" -> CLASSES[if (narrow) v.classify(f32(arg)) else v.classify(real(arg))]
        "ulp_distance" -> (if (narrow) v.ulpDistance(f32(a[0]), f32(a[1])) else v.ulpDistance(real(a[0]), real(a[1])))?.let { java.lang.Long.toUnsignedString(it) } ?: "none"
        "ulp_size" -> if (narrow) v.ulpSize(f32(a[0])) else v.ulpSize(real(a[0]))
        "abs_error" -> if (narrow) v.absError(f32(a[0]), f32(a[1])) else v.absError(real(a[0]), real(a[1]))
        "rel_error" -> if (narrow) v.relError(f32(a[0]), f32(a[1])) else v.relError(real(a[0]), real(a[1]))
        "ulp_error" -> if (narrow) v.ulpError(real(a[0]), f32(a[1])) else v.ulpError(real(a[0]), real(a[1]))
        "class_match" -> if (narrow) v.classMatch(f32(a[0]), f32(a[1])) else v.classMatch(real(a[0]), real(a[1]))
        "check" -> if (narrow) v.check(tol32(a[0]), f32(a[1]), f32(a[2])) else v.check(tol(a[0]), real(a[1]), real(a[2]))
        "first_passing" -> {
            val n = a.size - 2
            val t = if (narrow) v.firstPassingF32(a.take(n).map { tol32(it) }, f32(a[n]), f32(a[n + 1])) else v.firstPassing(a.take(n).map { tol(it) }, real(a[n]), real(a[n + 1]))
            t?.toString() ?: "none"
        }
        "x_bin" -> {
            val b = v.xBin(axisOf(a), a[3].toLong(), real(a[4]))
            when (b.kind()) { 0 -> "bin:${b.index()}"; 1 -> "under"; 2 -> "over"; else -> "nan" }
        }
        "error_bin" -> v.errorBin(a[0].toLong(), if (a[1] == "none") null else java.lang.Long.parseUnsignedLong(a[1])).toString()
        "parse_f64" -> v.parseF64(arg)
        "parse_f32" -> v.parseF32(arg)
        "parse_expect" -> {
            val e = v.parseExpect(arg)
            when (e.kind()) { 0 -> "value"; 1 -> "NoValue"; 2 -> "InvalidInput:${e.name()}"; 3 -> "Format:${e.line()}"; else -> "Io" }
        }
        "list" -> { val items = v.list(arg.substring(2), arg.codePointAt(0)); "${items.size}:${items.joinToString("|")}" }
        "parse_table" -> v.parseTable(arg)
        "read_file" -> { val text = v.readFile(arg); "bytes=${text.toByteArray(StandardCharsets.UTF_8).size};lines=${text.count { it == '\n' }}" }
        "write_repr_f64" -> capture { w -> v.writeReprF64(real(arg), w) }
        "l2_norm" -> if (narrow) v.l2Norm(floats(arg)) else v.l2Norm(doubles(arg))
        "rel_l2_error", "rel_max_error", "max_abs_error" -> {
            val p = arg.split("|")
            if (narrow) when (f) { "rel_l2_error" -> v.relL2Error(floats(p[0]), floats(p[1])); "rel_max_error" -> v.relMaxError(floats(p[0]), floats(p[1])); else -> v.maxAbsError(floats(p[0]), floats(p[1])) }
            else when (f) { "rel_l2_error" -> v.relL2Error(doubles(p[0]), doubles(p[1])); "rel_max_error" -> v.relMaxError(doubles(p[0]), doubles(p[1])); else -> v.maxAbsError(doubles(p[0]), doubles(p[1])) }
        }
        "write_summary" -> capture { w -> val s = score(arg, narrow); if (s is ScoreF32) v.writeSummary(s, w) else v.writeSummary(s as Score, w) }
        "write_markdown" -> capture { w ->
            val at = arg.indexOf('|'); val s = score(arg.substring(at + 1), narrow); val title = arg.substring(0, at)
            if (s is ScoreF32) v.writeMarkdown(title, s, w) else v.writeMarkdown(title, s as Score, w)
        }
        else -> fail("unhandled fixture function $f")
    }
}

private fun equal(got: Any, expected: String) {
    when (got) {
        is Table -> if (!expected.startsWith("columns=${got.columns()};header=${got.header()};records=${got.records()}")) fail("$got != $expected")
        is AbsMaximum -> { equal(got.value(), expected.split("@")[0]); if (got.index() != expected.split("@")[1].toLong()) fail("$got") }
        is AbsMaximumF32 -> { equal(got.value(), expected.split("@")[0]); if (got.index() != expected.split("@")[1].toLong()) fail("$got") }
        is Float -> if (!(expected == "nan" && got.isNaN()) && java.lang.Float.floatToRawIntBits(got) != java.lang.Long.parseUnsignedLong(expected.substring(2), 16).toInt()) fail("$got != $expected")
        is Double -> if (!(expected == "nan" && got.isNaN()) && java.lang.Double.doubleToRawLongBits(got) != java.lang.Long.parseUnsignedLong(expected.substring(2), 16)) fail("$got != $expected")
        else -> if (got.toString() != expected) fail("$got != $expected")
    }
}

private fun errorText(e: VerifyException): String = when (e.kind()) {
    VerifyException.Kind.INVALID_INPUT -> "InvalidInput:${e.field()}"
    VerifyException.Kind.NO_VALUE -> "NoValue"
    VerifyException.Kind.FORMAT -> "Format:${e.index()}"
    VerifyException.Kind.IO -> "Io"
    else -> e.kind().toString()
}

private fun replayAll() {
    var count = 0
    val seen = HashSet<String>()
    for (file in listOf("exact.tsv", "values.tsv")) {
        var lineNumber = 0
        for (line in Files.readAllLines(Path.of("tests/fixtures", file))) {
            lineNumber++
            if (line.startsWith("#") || line.startsWith("function\t")) continue
            val r = line.split("\t")
            try {
                val got: Any
                try { got = replay(r) } catch (e: VerifyException) {
                    val actual = errorText(e)
                    if (actual != r[3]) fail("$actual != ${r[3]}")
                    count++; seen.add(r[0]); continue
                }
                if (r[3] != "-") fail("expected failure ${r[3]}")
                if (file == "exact.tsv") equal(got, unescape(r[4]))
                else {
                    val y = (got as Number).toDouble()
                    val oracle = r[4].toDouble()
                    val narrow = r[1] == "f32" && r[0] != "ulp_error"
                    val bound = r[5].toDouble() * ((if (narrow) Math.scalb(1.0, -23) else Math.scalb(1.0, -52)) * Math.abs(oracle) + (if (narrow) java.lang.Float.MIN_NORMAL.toDouble() else java.lang.Double.MIN_NORMAL))
                    if (!(Math.abs(y - oracle) <= bound)) fail("$y != $oracle bound $bound")
                    if (r[6] != "-") { val x = r[6].toDouble(); if (!(Math.abs(y - x) <= bound + Math.abs(x - oracle))) fail("route X") }
                }
                count++; seen.add(r[0])
            } catch (e: Throwable) { throw AssertionError("$file:$lineNumber ${r[0]}", e) }
        }
    }
    if (count < 7000) fail("missing fixture rows $count")
    val noData = headerFunctions().map { it.first.removePrefix("rm_verify_") }.filter { b -> seen.none { b == it || b == "${it}_f32" } }
    println("Kotlin oracle replay: $count rows passed")
    println("No replay data for: ${noData.joinToString(", ")} (the replay data has no row for these functions; not a failure)")
}

fun main(args: Array<String>) {
    when (args.singleOrNull()) {
        "coverage" -> coverage()
        "replay" -> replayAll()
        "errors" -> errors()
        "page" -> page()
        else -> fail("usage: TestMain coverage|replay|errors|page")
    }
}
