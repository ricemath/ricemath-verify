package com.ricemath.verify;

import java.nio.file.*;
import java.util.*;

/** Compare the histogram functions with the generated reference table, in f64 and f32 form. */
public final class HistogramTest {
    private HistogramTest() {}
    private static Verify.HistCase[] cases(String text) {
        if (text.equals("-")) return new Verify.HistCase[0];
        String[] items = text.split(",");
        Verify.HistCase[] out = new Verify.HistCase[items.length];
        for (int i = 0; i < items.length; i++) {
            int at = items[i].indexOf(':');
            String x = items[i].substring(0, at), d = items[i].substring(at + 1);
            out[i] = new Verify.HistCase(x.equals("nan") ? Double.NaN : Double.parseDouble(x), d.equals("none") ? OptionalLong.empty() : OptionalLong.of(Long.parseUnsignedLong(d)));
        }
        return out;
    }
    private static String joined(long[] counts) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < counts.length; i++) out.append(i == 0 ? "" : ",").append(Long.toUnsignedString(counts[i]));
        return out.toString();
    }
    private static String tier(Verify.Tier t) { return t.present() ? Long.toUnsignedString(t.value()) : "none"; }
    private static void same(String got, String want, String line) {
        if (!got.equals(want)) throw new AssertionError(got + " != " + want + " for " + line);
    }
    /** Run the checks.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        int rows = 0, errors = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/histogram_merge.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] f = line.split("\t", -1);
            int bar = f[2].indexOf('|');
            String a = bar < 0 ? f[2] : f[2].substring(0, bar), b = bar < 0 ? "" : f[2].substring(bar + 1);
            Verify.Axis axis = new Verify.Axis(0, 0.0, 4.0);
            Verify.Axis from = new Verify.Axis(0, 0.0, f[3].equals("-") ? 4.0 : 8.0);
            for (boolean narrow : new boolean[] {false, true}) {
                try {
                    String got;
                    switch (f[0]) {
                        case "merge_histograms" -> got = joined(narrow ? Verify.mergeHistogramsF32(axis, cases(a), from, cases(b)) : Verify.mergeHistograms(axis, cases(a), from, cases(b)));
                        case "histogram_total" -> got = Long.toUnsignedString(narrow ? Verify.histogramTotalF32(axis, cases(a)) : Verify.histogramTotal(axis, cases(a)));
                        case "error_quantile" -> {
                            int slash = b.indexOf('/');
                            long num = Long.parseUnsignedLong(b.substring(0, slash)), den = Long.parseUnsignedLong(b.substring(slash + 1));
                            got = tier(narrow ? Verify.errorQuantileF32(axis, cases(a), num, den) : Verify.errorQuantile(axis, cases(a), num, den));
                        }
                        default -> throw new AssertionError("unknown function " + f[0]);
                    }
                    if (!f[3].equals("-")) throw new AssertionError("expected failure " + f[3] + " for " + line);
                    same(got, f[4], line);
                } catch (VerifyException e) {
                    if (f[3].equals("-")) throw new AssertionError(line, e);
                    String[] want = f[3].split(":", 2);
                    String kind = e.kind() == VerifyException.Kind.INVALID_INPUT ? "InvalidInput" : e.kind().toString();
                    same(kind + (want.length > 1 ? ":" + e.field() : ""), f[3], line);
                    if (!narrow) errors++;
                }
            }
            rows++;
        }
        if (rows != 38 || errors != 4) throw new AssertionError("rows " + rows + " errors " + errors);
        System.out.println("Java histogram replay: " + rows + " rows passed");
    }
}
