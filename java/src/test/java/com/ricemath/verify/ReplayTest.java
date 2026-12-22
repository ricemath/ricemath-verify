package com.ricemath.verify;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;

/** Replay the independent oracle tables at the same bounds as the Rust tests. */
public final class ReplayTest {
    private ReplayTest() {}
    private static final String[] CLASSES = {"nan", "-inf", "-normal", "-subnormal", "-zero", "+zero", "+subnormal", "+normal", "+inf"};
    static String unescape(String s) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c == '\\') {
                c = s.charAt(++i);
                c = switch (c) { case 'n' -> '\n'; case 't' -> '\t'; case 'r' -> '\r'; default -> c; };
            }
            out.append(c);
        }
        return out.toString();
    }
    private static double real(String s) {
        long bits = Long.parseUnsignedLong(s.substring(2), 16);
        return s.length() == 10 ? Float.intBitsToFloat((int) bits) : Double.longBitsToDouble(bits);
    }
    private static Object number(String s, boolean narrow) {
        if (narrow) return Float.valueOf((float) real(s));
        return Double.valueOf(real(s));
    }
    private static Object vector(String s, boolean narrow) {
        String[] tokens = s.equals("-") ? new String[0] : s.split(",");
        if (narrow) {
            float[] out = new float[tokens.length];
            for (int i = 0; i < out.length; i++) out[i] = (float) real(tokens[i]);
            return out;
        }
        double[] out = new double[tokens.length];
        for (int i = 0; i < out.length; i++) out[i] = real(tokens[i]);
        return out;
    }
    private static Object tolerance(String s, boolean narrow) {
        String[] t = s.split(":");
        boolean ulps = t[0].equals("ulps");
        int kind = ulps ? 1 : 0;
        double abs = ulps ? 0 : real(t[1]), rel = ulps ? 0 : real(t[2]);
        long count = ulps ? Long.parseUnsignedLong(t[1]) : 0;
        return narrow ? new Verify.ToleranceF32(kind, (float) abs, (float) rel, count) : new Verify.Tolerance(kind, abs, rel, count);
    }
    static Object call(String name, Object... args) throws Exception {
        Class<?>[] types = Arrays.stream(args).map(x -> x instanceof Float ? float.class : x instanceof Double ? double.class : x instanceof Long ? long.class : x instanceof Integer ? int.class : x instanceof Verify.Writer ? Verify.Writer.class : x.getClass()).toArray(Class<?>[]::new);
        try { return Verify.class.getMethod(name, types).invoke(null, args); }
        catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException cause) throw cause;
            if (e.getCause() instanceof Error cause) throw cause;
            throw e;
        }
    }
    private static String camel(String s) {
        StringBuilder b = new StringBuilder(); boolean upper = false;
        for (char c : s.toCharArray()) { if (c == '_') upper = true; else { b.append(upper ? Character.toUpperCase(c) : c); upper = false; } }
        return b.toString();
    }
    private static Object score(String data, boolean narrow) {
        String[] parts = data.split("\\|", -1), tiers = parts[0].split(","), axis = parts[1].split(",");
        List<Verify.Case> cases = new ArrayList<>(); List<Verify.CaseF32> cases32 = new ArrayList<>();
        if (!parts[2].equals("-")) for (String c : parts[2].split(",")) {
            String[] f = c.split(":");
            long index = Long.parseLong(f[0]); double x = real(f[1]), e = real(f[2]), g = real(f[3]);
            cases.add(new Verify.Case(index, x, e, g)); cases32.add(new Verify.CaseF32(index, x, (float) e, (float) g));
        }
        int kind = axis[0].equals("linear") ? 0 : 1;
        if (narrow) return new Verify.ScoreF32(Arrays.stream(tiers).map(t -> (Verify.ToleranceF32) tolerance(t, true)).toList(), kind, real(axis[1]), real(axis[2]), cases32);
        return new Verify.Score(Arrays.stream(tiers).map(t -> (Verify.Tolerance) tolerance(t, false)).toList(), kind, real(axis[1]), real(axis[2]), cases);
    }
    private static Object replay(String[] row) throws Exception {
        String f = row[0], arg = unescape(row[2]); boolean narrow = row[1].equals("f32");
        String[] a = arg.split(",", -1);
        switch (f) {
            case "class": return CLASSES[(int) call("classify", number(arg, narrow))];
            case "ulp_distance": {
                OptionalLong d = (OptionalLong) call("ulpDistance", number(a[0], narrow), number(a[1], narrow));
                return d.isPresent() ? Long.toUnsignedString(d.getAsLong()) : "none";
            }
            case "ulp_size", "abs_error", "rel_error", "ulp_error": {
                if (a.length == 1) return call(camel(f), number(a[0], narrow));
                return call(camel(f), number(a[0], f.equals("ulp_error") ? false : narrow), number(a[1], narrow));
            }
            case "class_match": return call("classMatch", number(a[0], narrow), number(a[1], narrow));
            case "check": return call("check", tolerance(a[0], narrow), number(a[1], narrow), number(a[2], narrow));
            case "first_passing": {
                int n = a.length - 2;
                Object tiers;
                if (narrow) { Verify.ToleranceF32[] t = new Verify.ToleranceF32[n]; for (int i = 0; i < n; i++) t[i] = (Verify.ToleranceF32) tolerance(a[i], true); tiers = t; }
                else { Verify.Tolerance[] t = new Verify.Tolerance[n]; for (int i = 0; i < n; i++) t[i] = (Verify.Tolerance) tolerance(a[i], false); tiers = t; }
                Verify.Tier t = (Verify.Tier) call("firstPassing", tiers, number(a[n], narrow), number(a[n+1], narrow));
                return t.present() ? Long.toString(t.value()) : "none";
            }
            case "x_bin": {
                Verify.XBin b = Verify.xBin(new Verify.Axis(a[0].equals("linear") ? 0 : 1, real(a[1]), real(a[2])), Long.parseLong(a[3]), real(a[4]));
                return switch (b.kind()) { case 0 -> "bin:" + b.index(); case 1 -> "under"; case 2 -> "over"; default -> "nan"; };
            }
            case "error_bin": return Long.toString(Verify.errorBin(Long.parseLong(a[0]), a[1].equals("none") ? OptionalLong.empty() : OptionalLong.of(Long.parseUnsignedLong(a[1]))));
            case "parse_f64": return Verify.parseF64(arg);
            case "parse_f32": return Verify.parseF32(arg);
            case "parse_expect": {
                Verify.Expect e = Verify.parseExpect(arg);
                return switch (e.kind()) { case 0 -> "value"; case 1 -> "NoValue"; case 2 -> "InvalidInput:" + e.name(); case 3 -> "Format:" + e.line(); default -> "Io"; };
            }
            case "list": { List<String> items = Verify.list(arg.substring(2), arg.codePointAt(0)); return items.size() + ":" + String.join("|", items); }
            case "parse_table": return Verify.parseTable(arg);
            case "read_file": { String text = Verify.readFile(arg); return "bytes=" + text.getBytes(StandardCharsets.UTF_8).length + ";lines=" + text.chars().filter(c -> c == '\n').count(); }
            case "write_repr_f64": { ByteArrayOutputStream out = new ByteArrayOutputStream(); Verify.writeReprF64(out::writeBytes, real(arg)); return out.toString(StandardCharsets.UTF_8); }
            case "l2_norm": return call("l2Norm", vector(arg, narrow));
            case "rel_l2_error", "rel_max_error", "max_abs_error": {
                String[] parts = arg.split("\\|", -1); return call(camel(f), vector(parts[0], narrow), vector(parts[1], narrow));
            }
            case "write_summary", "write_markdown": {
                ByteArrayOutputStream out = new ByteArrayOutputStream(); Verify.Writer writer = out::writeBytes;
                if (f.equals("write_summary")) call("writeSummary", writer, score(arg, narrow));
                else { int at = arg.indexOf('|'); call("writeMarkdown", writer, arg.substring(0, at), score(arg.substring(at + 1), narrow)); }
                return out.toString(StandardCharsets.UTF_8);
            }
            default: throw new AssertionError("unhandled fixture function " + f);
        }
    }
    private static void equal(Object got, String expected) {
        if (got instanceof Verify.Table t) {
            String counts = "columns=" + t.columns() + ";header=" + t.header() + ";records=" + t.records();
            if (!expected.startsWith(counts)) throw new AssertionError(got + " != " + expected);
            return;
        }
        if (got instanceof Verify.AbsMaximum m) { equal(m.value(), expected.split("@")[0]); if (m.index() != Long.parseLong(expected.split("@")[1])) throw new AssertionError(m); return; }
        if (got instanceof Verify.AbsMaximumF32 m) { equal(m.value(), expected.split("@")[0]); if (m.index() != Long.parseLong(expected.split("@")[1])) throw new AssertionError(m); return; }
        if (got instanceof Number value) {
            if (expected.equals("nan") && Double.isNaN(value.doubleValue())) return;
            if (value instanceof Float) { if (Float.floatToRawIntBits(value.floatValue()) == (int) Long.parseUnsignedLong(expected.substring(2), 16)) return; }
            else if (Double.doubleToRawLongBits(value.doubleValue()) == Long.parseUnsignedLong(expected.substring(2), 16)) return;
        } else if (got.toString().equals(expected)) return;
        throw new AssertionError(got + " != " + expected);
    }
    private static void error(VerifyException e, String expected) {
        String actual = switch (e.kind()) {
            case INVALID_INPUT -> "InvalidInput:" + e.field(); case NO_VALUE -> "NoValue";
            case FORMAT -> "Format:" + e.index(); case IO -> "Io"; default -> e.kind().toString();
        };
        if (!actual.equals(expected)) throw new AssertionError(actual + " != " + expected, e);
    }
    /** Run all fixture rows.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        int count = 0;
        for (String file : List.of("exact.tsv", "values.tsv")) {
            int lineNumber = 0;
            for (String line : Files.readAllLines(Path.of("tests/fixtures", file))) {
                lineNumber++;
                if (line.startsWith("#") || line.startsWith("function\t")) continue;
                String[] r = line.split("\t", -1);
                try {
                    Object got;
                    try { got = replay(r); }
                    catch (VerifyException e) { error(e, r[3]); count++; continue; }
                    if (!r[3].equals("-")) throw new AssertionError("expected failure " + r[3]);
                    if (file.equals("exact.tsv")) equal(got, unescape(r[4]));
                    else {
                        double y = ((Number) got).doubleValue(), oracle = Double.parseDouble(r[4]);
                        boolean narrow = r[1].equals("f32") && !r[0].equals("ulp_error");
                        double bound = Double.parseDouble(r[5]) * ((narrow ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52)) * Math.abs(oracle) + (narrow ? Float.MIN_NORMAL : Double.MIN_NORMAL));
                        if (!(Math.abs(y - oracle) <= bound)) throw new AssertionError(y + " != " + oracle + " bound " + bound);
                        if (!r[6].equals("-")) {
                            double x = Double.parseDouble(r[6]);
                            if (!(Math.abs(y - x) <= bound + Math.abs(x - oracle))) throw new AssertionError("route X");
                        }
                    }
                    count++;
                } catch (Exception | AssertionError e) { throw new AssertionError(file + ":" + lineNumber + " " + r[0], e); }
            }
        }
        if (count < 7000) throw new AssertionError("missing fixture rows " + count);
        System.out.println("Java oracle replay: " + count + " rows passed");
    }
}
