package com.ricemath.verify;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.util.*;
import static java.lang.foreign.ValueLayout.*;

/** Accuracy scoring functions. Each call owns a confined arena; no native pointer escapes. */
public final class Verify {
    private Verify() {}
    /** Copied Tolerance data. Tags and units follow the C header.
     * @param kind the kind field
     * @param abs the abs field
     * @param rel the rel field
     * @param ulps the ulps field
     */
    public record Tolerance(int kind, double abs, double rel, long ulps) {}
    /** Copied ToleranceF32 data. Tags and units follow the C header.
     * @param kind the kind field
     * @param abs the abs field
     * @param rel the rel field
     * @param ulps the ulps field
     */
    public record ToleranceF32(int kind, float abs, float rel, long ulps) {}
    /** Copied Axis data. Tags and units follow the C header.
     * @param kind the kind field
     * @param lo the lo field
     * @param hi the hi field
     */
    public record Axis(int kind, double lo, double hi) {}
    /** Copied XBin data. Tags and units follow the C header.
     * @param kind the kind field
     * @param index the index field
     */
    public record XBin(int kind, long index) {}
    /** Copied UlpMaximum data. Tags and units follow the C header.
     * @param value the value field
     * @param index the index field
     */
    public record UlpMaximum(double value, long index) {}
    /** Copied AbsMaximum data. Tags and units follow the C header.
     * @param value the value field
     * @param index the index field
     */
    public record AbsMaximum(double value, long index) {}
    /** Copied AbsMaximumF32 data. Tags and units follow the C header.
     * @param value the value field
     * @param index the index field
     */
    public record AbsMaximumF32(float value, long index) {}
    /** Copied DistanceMaximum data. Tags and units follow the C header.
     * @param value the value field
     * @param index the index field
     */
    public record DistanceMaximum(long value, long index) {}
    /** Copied Growth data. Tags and units follow the C header.
     * @param exponent the exponent field
     * @param intercept the intercept field
     */
    public record Growth(double exponent, double intercept) {}
    /** Copied GrowthF32 data. Tags and units follow the C header.
     * @param exponent the exponent field
     * @param intercept the intercept field
     */
    public record GrowthF32(float exponent, float intercept) {}
    /** Copied Tier data. Tags and units follow the C header.
     * @param value the value field
     * @param present the present field
     */
    public record Tier(long value, boolean present) {}
    /** One histogram case: the input x and its ULP distance, empty for no distance.
     * @param x the input
     * @param ulps the distance or empty
     */
    public record HistCase(double x, OptionalLong ulps) {}
    /** Copied Table data. Tags and units follow the C header.
     * @param columns the columns field
     * @param header the header field
     * @param records the records field
     */
    public record Table(long columns, long header, long records) {}
    /** Copied Expect data. Tags and units follow the C header.
     * @param kind the kind field
     * @param name the name field
     * @param line the line field
     */
    public record Expect(int kind, String name, long line) {}
    /** Copied Case data. Tags and units follow the C header.
     * @param index the index field
     * @param input the input field
     * @param expected the expected field
     * @param got the got field
     */
    public record Case(long index, double input, double expected, double got) {}
    /** Copied CaseF32 data. Tags and units follow the C header.
     * @param index the index field
     * @param input the input field
     * @param expected the expected field
     * @param got the got field
     */
    public record CaseF32(long index, double input, float expected, float got) {}
    /** Copied Score data. Tags and units follow the C header.
     * @param tiers the tiers field
     * @param axis the axis field
     * @param lo the lo field
     * @param hi the hi field
     * @param cases the cases field
     */
    public record Score(List<Tolerance> tiers, int axis, double lo, double hi, List<Case> cases) {
    /** Copy the lists to keep the input immutable.
     * @param tiers the tiers field
     * @param axis the axis field
     * @param lo the lo field
     * @param hi the hi field
     * @param cases the cases field
     */
        public Score { tiers = List.copyOf(tiers); cases = List.copyOf(cases); }
    }
    /** Copied ScoreF32 data. Tags and units follow the C header.
     * @param tiers the tiers field
     * @param axis the axis field
     * @param lo the lo field
     * @param hi the hi field
     * @param cases the cases field
     */
    public record ScoreF32(List<ToleranceF32> tiers, int axis, double lo, double hi, List<CaseF32> cases) {
    /** Copy the lists to keep the input immutable.
     * @param tiers the tiers field
     * @param axis the axis field
     * @param lo the lo field
     * @param hi the hi field
     * @param cases the cases field
     */
        public ScoreF32 { tiers = List.copyOf(tiers); cases = List.copyOf(cases); }
    }
    /** Receives a copy of one UTF-8 chunk. Throwing stops the native writer.
     */
    @FunctionalInterface
    public interface Writer {
    /** Consume bytes from the C writer.
     * @param bytes the copied UTF-8 bytes
     */
        void write(byte[] bytes);
    }
    private static final MemoryLayout TOL = Native.struct(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_LONG);
    private static final MemoryLayout TOL32 = Native.struct(JAVA_INT, JAVA_FLOAT, JAVA_FLOAT, JAVA_LONG);
    private static final MemoryLayout AXIS = Native.struct(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE);
    private static final MemoryLayout PAIR = Native.struct(JAVA_DOUBLE, JAVA_LONG);
    private static final MemoryLayout PAIR32 = Native.struct(JAVA_FLOAT, JAVA_LONG);
    private static final MemoryLayout DIST = Native.struct(JAVA_LONG, JAVA_LONG);
    private static final MemoryLayout GROW = Native.struct(JAVA_DOUBLE, JAVA_DOUBLE);
    private static final MemoryLayout GROW32 = Native.struct(JAVA_FLOAT, JAVA_FLOAT);
    private static final MemoryLayout TIER = Native.struct(JAVA_LONG, JAVA_INT);
    private static final MemoryLayout TABLE = Native.struct(JAVA_LONG, JAVA_LONG, JAVA_LONG);
    private static final MemoryLayout EXPECT = Native.struct(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG);
    private static final MemoryLayout HCASE = Native.struct(JAVA_DOUBLE, JAVA_LONG, JAVA_INT);
    private static final MemoryLayout COUNTS = MemoryLayout.sequenceLayout(35, JAVA_LONG);
    private static final MemoryLayout XBIN = Native.struct(JAVA_INT, JAVA_LONG);
    private static final MemoryLayout CASE = Native.struct(JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE);
    private static final MemoryLayout CASE32 = Native.struct(JAVA_LONG, JAVA_DOUBLE, JAVA_FLOAT, JAVA_FLOAT);
    private static final MemoryLayout SCORE = Native.struct(MemoryLayout.sequenceLayout(3, TOL), JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, JAVA_LONG);
    private static final MemoryLayout SCORE32 = Native.struct(MemoryLayout.sequenceLayout(3, TOL32), JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, JAVA_LONG);
    /** Call classify in the C scoring library.
     * @param x the x input
     * @return the copied result
     */
    public static int classify(double x) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "class", JAVA_INT, x).get(JAVA_INT, 0);
        }
    }
    /** Call classMatch in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static boolean classMatch(double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "class_match", JAVA_INT, expected, got).get(JAVA_INT, 0) != 0;
        }
    }
    /** Call absError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double absError(double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "abs_error", JAVA_DOUBLE, expected, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call relError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double relError(double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_error", JAVA_DOUBLE, expected, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call ulpSize in the C scoring library.
     * @param x the x input
     * @return the copied result
     */
    public static double ulpSize(double x) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "ulp_size", JAVA_DOUBLE, x).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call ulpError in the C scoring library.
     * @param oracle the oracle input
     * @param got the got input
     * @return the copied result
     */
    public static double ulpError(double oracle, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "ulp_error", JAVA_DOUBLE, oracle, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call signedUlpError in the C scoring library.
     * @param oracle the oracle input
     * @param got the got input
     * @return the copied result
     */
    public static double signedUlpError(double oracle, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "signed_ulp_error", JAVA_DOUBLE, oracle, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call minAbs in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double minAbs(double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "min_abs", JAVA_DOUBLE, expected, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call minRel in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double minRel(double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "min_rel", JAVA_DOUBLE, expected, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call ulpDistance in the C scoring library.
     * @param left the left input
     * @param right the right input
     * @return the copied result
     */
    public static OptionalLong ulpDistance(double left, double right) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment present = a.allocate(JAVA_INT);
            MemorySegment out = distance(a, "ulp_distance", left, right, present);
            return present.get(JAVA_INT, 0) == 0 ? OptionalLong.empty() : OptionalLong.of(out.get(JAVA_LONG, 0));
        }
    }
    /** Call l2Norm in the C scoring library.
     * @param values the values input
     * @return the copied result
     */
    public static double l2Norm(double[] values) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "l2_norm", JAVA_DOUBLE, Native.array(a, values), (long) values.length).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call l1Norm in the C scoring library.
     * @param values the values input
     * @return the copied result
     */
    public static double l1Norm(double[] values) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "l1_norm", JAVA_DOUBLE, Native.array(a, values), (long) values.length).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call relL2Error in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double relL2Error(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_l2_error", JAVA_DOUBLE, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call relL1Error in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double relL1Error(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_l1_error", JAVA_DOUBLE, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call relMaxError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static double relMaxError(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_max_error", JAVA_DOUBLE, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call growthFit in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static Growth growthFit(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "growth_fit", GROW, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new Growth(out.get(JAVA_DOUBLE, 0), out.get(JAVA_DOUBLE, 8));
        }
    }
    /** Call maxAbsError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static AbsMaximum maxAbsError(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_abs_error", PAIR, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new AbsMaximum(out.get(JAVA_DOUBLE, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call maxUlpDistance in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static DistanceMaximum maxUlpDistance(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_ulp_distance", DIST, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new DistanceMaximum(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call maxUlpError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static UlpMaximum maxUlpError(double[] expected, double[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_ulp_error", PAIR, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new UlpMaximum(out.get(JAVA_DOUBLE, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call parseF64 in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static double parseF64(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            return Native.call(a, "parse_f64", JAVA_DOUBLE, text, text.byteSize()).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call parseExpect in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static Expect parseExpect(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            MemorySegment out = Native.call(a, "parse_expect", EXPECT, text, text.byteSize());
            return new Expect(out.get(JAVA_INT, 0), Native.string(out.get(ADDRESS, 8), out.get(JAVA_LONG, 16)), out.get(JAVA_LONG, 24));
        }
    }
    /** Call parseTable in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static Table parseTable(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            MemorySegment out = Native.call(a, "parse_table", TABLE, text, text.byteSize());
            return new Table(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_LONG, 16));
        }
    }
    /** Call check in the C scoring library.
     * @param tolerance the tolerance input
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static boolean check(Tolerance tolerance, double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "check", JAVA_INT, tolerance(a, tolerance), expected, got).get(JAVA_INT, 0) != 0;
        }
    }
    /** Call firstPassing in the C scoring library.
     * @param tiers the tiers input
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static Tier firstPassing(Tolerance[] tiers, double expected, double got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment data = a.allocate(Math.max(1, tiers.length) * TOL.byteSize(), TOL.byteAlignment());
            for (int i = 0; i < tiers.length; i++) MemorySegment.copy(tolerance(a, tiers[i]), 0, data, i * TOL.byteSize(), TOL.byteSize());
            MemorySegment out = Native.call(a, "first_passing", TIER, data, (long) tiers.length, expected, got);
            return new Tier(out.get(JAVA_LONG, 0), out.get(JAVA_INT, 8) != 0);
        }
    }
    private static MemorySegment tolerance(Arena a, Tolerance t) {
        MemorySegment out = a.allocate(TOL);
        out.set(JAVA_INT, 0, t.kind());
        out.set(JAVA_DOUBLE, 8, t.abs());
        out.set(JAVA_DOUBLE, 16, t.rel());
        out.set(JAVA_LONG, 24, t.ulps());
        return out;
    }
    /** Call classify in the C scoring library.
     * @param x the x input
     * @return the copied result
     */
    public static int classify(float x) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "class_f32", JAVA_INT, x).get(JAVA_INT, 0);
        }
    }
    /** Call classMatch in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static boolean classMatch(float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "class_match_f32", JAVA_INT, expected, got).get(JAVA_INT, 0) != 0;
        }
    }
    /** Call absError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float absError(float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "abs_error_f32", JAVA_FLOAT, expected, got).get(JAVA_FLOAT, 0);
        }
    }
    /** Call relError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float relError(float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_error_f32", JAVA_FLOAT, expected, got).get(JAVA_FLOAT, 0);
        }
    }
    /** Call ulpSize in the C scoring library.
     * @param x the x input
     * @return the copied result
     */
    public static float ulpSize(float x) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "ulp_size_f32", JAVA_FLOAT, x).get(JAVA_FLOAT, 0);
        }
    }
    /** Call ulpError in the C scoring library.
     * @param oracle the oracle input
     * @param got the got input
     * @return the copied result
     */
    public static double ulpError(double oracle, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "ulp_error_f32", JAVA_DOUBLE, oracle, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call signedUlpError in the C scoring library.
     * @param oracle the oracle input
     * @param got the got input
     * @return the copied result
     */
    public static double signedUlpError(double oracle, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "signed_ulp_error_f32", JAVA_DOUBLE, oracle, got).get(JAVA_DOUBLE, 0);
        }
    }
    /** Call minAbs in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float minAbs(float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "min_abs_f32", JAVA_FLOAT, expected, got).get(JAVA_FLOAT, 0);
        }
    }
    /** Call minRel in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float minRel(float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "min_rel_f32", JAVA_FLOAT, expected, got).get(JAVA_FLOAT, 0);
        }
    }
    /** Call ulpDistance in the C scoring library.
     * @param left the left input
     * @param right the right input
     * @return the copied result
     */
    public static OptionalLong ulpDistance(float left, float right) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment present = a.allocate(JAVA_INT);
            MemorySegment out = distance(a, "ulp_distance_f32", left, right, present);
            return present.get(JAVA_INT, 0) == 0 ? OptionalLong.empty() : OptionalLong.of(out.get(JAVA_LONG, 0));
        }
    }
    /** Call l2Norm in the C scoring library.
     * @param values the values input
     * @return the copied result
     */
    public static float l2Norm(float[] values) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "l2_norm_f32", JAVA_FLOAT, Native.array(a, values), (long) values.length).get(JAVA_FLOAT, 0);
        }
    }
    /** Call l1Norm in the C scoring library.
     * @param values the values input
     * @return the copied result
     */
    public static float l1Norm(float[] values) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "l1_norm_f32", JAVA_FLOAT, Native.array(a, values), (long) values.length).get(JAVA_FLOAT, 0);
        }
    }
    /** Call relL2Error in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float relL2Error(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_l2_error_f32", JAVA_FLOAT, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_FLOAT, 0);
        }
    }
    /** Call relL1Error in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float relL1Error(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_l1_error_f32", JAVA_FLOAT, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_FLOAT, 0);
        }
    }
    /** Call relMaxError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static float relMaxError(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "rel_max_error_f32", JAVA_FLOAT, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length).get(JAVA_FLOAT, 0);
        }
    }
    /** Call growthFit in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static GrowthF32 growthFit(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "growth_fit_f32", GROW32, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new GrowthF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_FLOAT, 4));
        }
    }
    /** Call maxAbsError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static AbsMaximumF32 maxAbsError(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_abs_error_f32", PAIR32, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new AbsMaximumF32(out.get(JAVA_FLOAT, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call maxUlpDistance in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static DistanceMaximum maxUlpDistance(float[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_ulp_distance_f32", DIST, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new DistanceMaximum(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call maxUlpError in the C scoring library.
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static UlpMaximum maxUlpError(double[] expected, float[] got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, "max_ulp_error_f32", PAIR, Native.array(a, expected), (long) expected.length, Native.array(a, got), (long) got.length);
            return new UlpMaximum(out.get(JAVA_DOUBLE, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call parseF32 in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static float parseF32(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            return Native.call(a, "parse_f32", JAVA_FLOAT, text, text.byteSize()).get(JAVA_FLOAT, 0);
        }
    }
    /** Call parseExpectF32 in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static Expect parseExpectF32(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            MemorySegment out = Native.call(a, "parse_expect_f32", EXPECT, text, text.byteSize());
            return new Expect(out.get(JAVA_INT, 0), Native.string(out.get(ADDRESS, 8), out.get(JAVA_LONG, 16)), out.get(JAVA_LONG, 24));
        }
    }
    /** Call parseTableF32 in the C scoring library.
     * @param value the value input
     * @return the copied result
     */
    public static Table parseTableF32(String value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            MemorySegment out = Native.call(a, "parse_table_f32", TABLE, text, text.byteSize());
            return new Table(out.get(JAVA_LONG, 0), out.get(JAVA_LONG, 8), out.get(JAVA_LONG, 16));
        }
    }
    /** Call check in the C scoring library.
     * @param tolerance the tolerance input
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static boolean check(ToleranceF32 tolerance, float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "check_f32", JAVA_INT, tolerance(a, tolerance), expected, got).get(JAVA_INT, 0) != 0;
        }
    }
    /** Call firstPassing in the C scoring library.
     * @param tiers the tiers input
     * @param expected the expected input
     * @param got the got input
     * @return the copied result
     */
    public static Tier firstPassing(ToleranceF32[] tiers, float expected, float got) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment data = a.allocate(Math.max(1, tiers.length) * TOL32.byteSize(), TOL32.byteAlignment());
            for (int i = 0; i < tiers.length; i++) MemorySegment.copy(tolerance(a, tiers[i]), 0, data, i * TOL32.byteSize(), TOL32.byteSize());
            MemorySegment out = Native.call(a, "first_passing_f32", TIER, data, (long) tiers.length, expected, got);
            return new Tier(out.get(JAVA_LONG, 0), out.get(JAVA_INT, 8) != 0);
        }
    }
    private static MemorySegment tolerance(Arena a, ToleranceF32 t) {
        MemorySegment out = a.allocate(TOL32);
        out.set(JAVA_INT, 0, t.kind());
        out.set(JAVA_FLOAT, 4, t.abs());
        out.set(JAVA_FLOAT, 8, t.rel());
        out.set(JAVA_LONG, 16, t.ulps());
        return out;
    }
    private static MemorySegment distance(Arena a, String name, Object left, Object right, MemorySegment present) {
        MemorySegment out = a.allocate(JAVA_LONG);
        MemorySegment detail = a.allocate(Native.DETAIL);
        int code = (int) Native.invoke("rm_verify_" + name, JAVA_INT, left, right, out, present, detail);
        if (code != 0) throw new VerifyException(detail);
        return out;
    }
    /** Call xBin in the C scoring library.
     * @param axis the axis input
     * @param bins the bins input
     * @param x the x input
     * @return the copied result
     */
    public static XBin xBin(Axis axis, long bins, double x) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment data = a.allocate(AXIS);
            data.set(JAVA_INT, 0, axis.kind()); data.set(JAVA_DOUBLE, 8, axis.lo()); data.set(JAVA_DOUBLE, 16, axis.hi());
            MemorySegment out = Native.call(a, "x_bin", XBIN, data, bins, x);
            return new XBin(out.get(JAVA_INT, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call errorBin in the C scoring library.
     * @param bins the bins input
     * @param ulps the ulps input
     * @return the copied result
     */
    public static long errorBin(long bins, OptionalLong ulps) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "error_bin", JAVA_LONG, bins, ulps.orElse(0), ulps.isPresent() ? 1 : 0).get(JAVA_LONG, 0);
        }
    }
    /** Call list in the C scoring library.
     * @param value the value input
     * @param separator the separator input
     * @return the copied result
     */
    public static List<String> list(String value, int separator) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            long capacity = value.length() + 1L;
            MemorySegment buffer = a.allocate(capacity * 16, 8);
            long count = Native.call(a, "list", JAVA_LONG, text, text.byteSize(), separator, buffer, capacity).get(JAVA_LONG, 0);
            List<String> result = new ArrayList<>();
            for (long i = 0; i < count; i++) result.add(Native.string(buffer.get(ADDRESS, i * 16), buffer.get(JAVA_LONG, i * 16 + 8)));
            return List.copyOf(result);
        }
    }
    /** Call readFile in the C scoring library.
     * @param path the path input
     * @return the copied result
     */
    public static String readFile(String path) {
        try (Arena a = Arena.ofConfined()) {
            return read(a, "read_file", path);
        }
    }
    private static MemorySegment score(Arena a, Score score) {
        if (score.tiers().size() != 3) throw new IllegalArgumentException("score requires exactly three tiers");
        MemorySegment out = a.allocate(SCORE);
        for (int i = 0; i < 3; i++) MemorySegment.copy(tolerance(a, score.tiers().get(i)), 0, out, i * TOL.byteSize(), TOL.byteSize());
        long axisOffset = 3 * TOL.byteSize();
        out.set(JAVA_INT, axisOffset, score.axis());
        long loOffset = (axisOffset + 11) / 8 * 8;
        out.set(JAVA_DOUBLE, loOffset, score.lo()); out.set(JAVA_DOUBLE, loOffset + 8, score.hi());
        MemorySegment cases = a.allocate(Math.max(1, score.cases().size()) * CASE.byteSize(), 8);
        for (int i = 0; i < score.cases().size(); i++) {
            var c = score.cases().get(i);
            long offset = i * CASE.byteSize();
            cases.set(JAVA_LONG, offset, c.index()); cases.set(JAVA_DOUBLE, offset + 8, c.input());
            cases.set(JAVA_DOUBLE, offset + 16, c.expected()); cases.set(JAVA_DOUBLE, offset + 24, c.got());
        }
        out.set(ADDRESS, loOffset + 16, cases); out.set(JAVA_LONG, loOffset + 24, (long) score.cases().size());
        return out;
    }
    /** Call writeReprF64 in the C scoring library.
     * @param writer the writer input
     * @param value the value input
     * @return the copied result
     */
    public static long writeReprF64(Writer writer, double value) {
        try (Arena a = Arena.ofConfined()) { return stream(a, "write_repr_f64", writer, value); }
    }
    /** Call writeSummary in the C scoring library.
     * @param writer the writer input
     * @param value the value input
     * @return the copied result
     */
    public static long writeSummary(Writer writer, Score value) {
        try (Arena a = Arena.ofConfined()) {
            return stream(a, "write_summary", writer, score(a, value));
        }
    }
    /** Call writeMarkdown in the C scoring library.
     * @param writer the writer input
     * @param title the title input
     * @param value the value input
     * @return the copied result
     */
    public static long writeMarkdown(Writer writer, String title, Score value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, title);
            return stream(a, "write_markdown", writer, text, text.byteSize(), score(a, value));
        }
    }
    /** Call xBinF32 in the C scoring library.
     * @param axis the axis input
     * @param bins the bins input
     * @param x the x input
     * @return the copied result
     */
    public static XBin xBinF32(Axis axis, long bins, double x) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment data = a.allocate(AXIS);
            data.set(JAVA_INT, 0, axis.kind()); data.set(JAVA_DOUBLE, 8, axis.lo()); data.set(JAVA_DOUBLE, 16, axis.hi());
            MemorySegment out = Native.call(a, "x_bin_f32", XBIN, data, bins, x);
            return new XBin(out.get(JAVA_INT, 0), out.get(JAVA_LONG, 8));
        }
    }
    /** Call errorBinF32 in the C scoring library.
     * @param bins the bins input
     * @param ulps the ulps input
     * @return the copied result
     */
    public static long errorBinF32(long bins, OptionalLong ulps) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, "error_bin_f32", JAVA_LONG, bins, ulps.orElse(0), ulps.isPresent() ? 1 : 0).get(JAVA_LONG, 0);
        }
    }
    private static MemorySegment histCases(Arena a, HistCase[] cases) {
        MemorySegment data = a.allocate(Math.max(1, cases.length) * HCASE.byteSize(), HCASE.byteAlignment());
        for (int i = 0; i < cases.length; i++) {
            long at = i * HCASE.byteSize();
            data.set(JAVA_DOUBLE, at, cases[i].x());
            data.set(JAVA_LONG, at + 8, cases[i].ulps().orElse(0));
            data.set(JAVA_INT, at + 16, cases[i].ulps().isPresent() ? 1 : 0);
        }
        return data;
    }
    private static MemorySegment histAxis(Arena a, Axis axis) {
        MemorySegment data = a.allocate(AXIS);
        data.set(JAVA_INT, 0, axis.kind()); data.set(JAVA_DOUBLE, 8, axis.lo()); data.set(JAVA_DOUBLE, 16, axis.hi());
        return data;
    }
    private static long[] mergeHistogramsCall(String name, Axis axis, HistCase[] cases, Axis from, HistCase[] fromCases) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, name, COUNTS, histAxis(a, axis), histCases(a, cases), (long) cases.length, histAxis(a, from), histCases(a, fromCases), (long) fromCases.length);
            long[] counts = new long[35];
            for (int i = 0; i < 35; i++) counts[i] = out.get(JAVA_LONG, i * 8L);
            return counts;
        }
    }
    private static long histogramTotalCall(String name, Axis axis, HistCase[] cases) {
        try (Arena a = Arena.ofConfined()) {
            return Native.call(a, name, JAVA_LONG, histAxis(a, axis), histCases(a, cases), (long) cases.length).get(JAVA_LONG, 0);
        }
    }
    private static Tier errorQuantileCall(String name, Axis axis, HistCase[] cases, long num, long den) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment out = Native.call(a, name, TIER, histAxis(a, axis), histCases(a, cases), (long) cases.length, num, den);
            return new Tier(out.get(JAVA_LONG, 0), out.get(JAVA_INT, 8) != 0);
        }
    }
    /** Call mergeHistograms in the C scoring library: 32 cells row by row, then under, over, NaN.
     * @param axis the axis of the first histogram
     * @param cases the cases of the first histogram
     * @param from the axis of the second histogram
     * @param fromCases the cases of the second histogram
     * @return the 35 merged counts
     */
    public static long[] mergeHistograms(Axis axis, HistCase[] cases, Axis from, HistCase[] fromCases) {
        return mergeHistogramsCall("merge_histograms", axis, cases, from, fromCases);
    }
    /** Call histogramTotal in the C scoring library.
     * @param axis the axis
     * @param cases the cases
     * @return the saturating total of all counts
     */
    public static long histogramTotal(Axis axis, HistCase[] cases) {
        return histogramTotalCall("histogram_total", axis, cases);
    }
    /** Call errorQuantile in the C scoring library.
     * @param axis the axis
     * @param cases the cases
     * @param num the numerator of the quantile
     * @param den the denominator of the quantile
     * @return the first error bin at the rank, or a tier that is not present
     */
    public static Tier errorQuantile(Axis axis, HistCase[] cases, long num, long den) {
        return errorQuantileCall("error_quantile", axis, cases, num, den);
    }
    /** Call mergeHistogramsF32 in the C scoring library: 32 cells row by row, then under, over, NaN.
     * @param axis the axis of the first histogram
     * @param cases the cases of the first histogram
     * @param from the axis of the second histogram
     * @param fromCases the cases of the second histogram
     * @return the 35 merged counts
     */
    public static long[] mergeHistogramsF32(Axis axis, HistCase[] cases, Axis from, HistCase[] fromCases) {
        return mergeHistogramsCall("merge_histograms_f32", axis, cases, from, fromCases);
    }
    /** Call histogramTotalF32 in the C scoring library.
     * @param axis the axis
     * @param cases the cases
     * @return the saturating total of all counts
     */
    public static long histogramTotalF32(Axis axis, HistCase[] cases) {
        return histogramTotalCall("histogram_total_f32", axis, cases);
    }
    /** Call errorQuantileF32 in the C scoring library.
     * @param axis the axis
     * @param cases the cases
     * @param num the numerator of the quantile
     * @param den the denominator of the quantile
     * @return the first error bin at the rank, or a tier that is not present
     */
    public static Tier errorQuantileF32(Axis axis, HistCase[] cases, long num, long den) {
        return errorQuantileCall("error_quantile_f32", axis, cases, num, den);
    }
    /** Call listF32 in the C scoring library.
     * @param value the value input
     * @param separator the separator input
     * @return the copied result
     */
    public static List<String> listF32(String value, int separator) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, value);
            long capacity = value.length() + 1L;
            MemorySegment buffer = a.allocate(capacity * 16, 8);
            long count = Native.call(a, "list_f32", JAVA_LONG, text, text.byteSize(), separator, buffer, capacity).get(JAVA_LONG, 0);
            List<String> result = new ArrayList<>();
            for (long i = 0; i < count; i++) result.add(Native.string(buffer.get(ADDRESS, i * 16), buffer.get(JAVA_LONG, i * 16 + 8)));
            return List.copyOf(result);
        }
    }
    /** Call readFileF32 in the C scoring library.
     * @param path the path input
     * @return the copied result
     */
    public static String readFileF32(String path) {
        try (Arena a = Arena.ofConfined()) {
            return read(a, "read_file_f32", path);
        }
    }
    private static MemorySegment score(Arena a, ScoreF32 score) {
        if (score.tiers().size() != 3) throw new IllegalArgumentException("score requires exactly three tiers");
        MemorySegment out = a.allocate(SCORE32);
        for (int i = 0; i < 3; i++) MemorySegment.copy(tolerance(a, score.tiers().get(i)), 0, out, i * TOL32.byteSize(), TOL32.byteSize());
        long axisOffset = 3 * TOL32.byteSize();
        out.set(JAVA_INT, axisOffset, score.axis());
        long loOffset = (axisOffset + 11) / 8 * 8;
        out.set(JAVA_DOUBLE, loOffset, score.lo()); out.set(JAVA_DOUBLE, loOffset + 8, score.hi());
        MemorySegment cases = a.allocate(Math.max(1, score.cases().size()) * CASE32.byteSize(), 8);
        for (int i = 0; i < score.cases().size(); i++) {
            var c = score.cases().get(i);
            long offset = i * CASE32.byteSize();
            cases.set(JAVA_LONG, offset, c.index()); cases.set(JAVA_DOUBLE, offset + 8, c.input());
            cases.set(JAVA_FLOAT, offset + 16, c.expected()); cases.set(JAVA_FLOAT, offset + 20, c.got());
        }
        out.set(ADDRESS, loOffset + 16, cases); out.set(JAVA_LONG, loOffset + 24, (long) score.cases().size());
        return out;
    }
    /** Call writeReprF32 in the C scoring library.
     * @param writer the writer input
     * @param value the value input
     * @return the copied result
     */
    public static long writeReprF32(Writer writer, float value) {
        try (Arena a = Arena.ofConfined()) { return stream(a, "write_repr_f32", writer, value); }
    }
    /** Call writeSummary in the C scoring library.
     * @param writer the writer input
     * @param value the value input
     * @return the copied result
     */
    public static long writeSummary(Writer writer, ScoreF32 value) {
        try (Arena a = Arena.ofConfined()) {
            return stream(a, "write_summary_f32", writer, score(a, value));
        }
    }
    /** Call writeMarkdown in the C scoring library.
     * @param writer the writer input
     * @param title the title input
     * @param value the value input
     * @return the copied result
     */
    public static long writeMarkdown(Writer writer, String title, ScoreF32 value) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment text = Native.text(a, title);
            return stream(a, "write_markdown_f32", writer, text, text.byteSize(), score(a, value));
        }
    }
    private static String read(Arena a, String name, String path) {
        MemorySegment text = Native.text(a, path);
        long capacity = 4096;
        while (true) {
            try (Arena attempt = Arena.ofConfined()) {
                MemorySegment buffer = attempt.allocate(capacity);
                try {
                    long count = Native.call(attempt, name, JAVA_LONG, text, text.byteSize(), buffer, capacity).get(JAVA_LONG, 0);
                    return Native.string(buffer, count);
                } catch (VerifyException e) {
                    if (!e.field().equals("capacity") || !e.reason().equals("buffer is too small")) throw e;
                    capacity = Math.multiplyExact(capacity, 2);
                }
            }
        }
    }
    private static final FunctionDescriptor WRITER = FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG);
    private static final MethodHandle ACCEPT;
    static {
        try { ACCEPT = MethodHandles.lookup().findVirtual(Sink.class, "accept",
            MethodType.methodType(int.class, MemorySegment.class, MemorySegment.class, long.class)); }
        catch (ReflectiveOperationException e) { throw new ExceptionInInitializerError(e); }
    }
    private static final class Sink {
        private final Writer writer;
        private Throwable failure;
        Sink(Writer writer) { this.writer = Objects.requireNonNull(writer); }
        // The C writer supplies a valid slice for this callback only.
        @SuppressWarnings("restricted")
        int accept(MemorySegment context, MemorySegment data, long length) {
            if (failure != null) return 1;
            try { writer.write(data.reinterpret(length).toArray(JAVA_BYTE)); return 0; }
            catch (Throwable e) { failure = e; return 1; }
        }
        void rethrow() {
            if (failure instanceof RuntimeException e) throw e;
            if (failure instanceof Error e) throw e;
            if (failure != null) throw new IllegalStateException(failure);
        }
    }
    // The upcall stub is confined to the enclosing native call.
    @SuppressWarnings("restricted")
    private static long stream(Arena a, String name, Writer writer, Object... args) {
        Sink sink = new Sink(writer);
        MemorySegment callback = Native.LINKER.upcallStub(ACCEPT.bindTo(sink), WRITER, a);
        Object[] all = new Object[args.length + 2];
        all[0] = callback; all[1] = MemorySegment.NULL;
        System.arraycopy(args, 0, all, 2, args.length);
        try {
            long count = Native.call(a, name, JAVA_LONG, all).get(JAVA_LONG, 0);
            sink.rethrow();
            return count;
        } catch (VerifyException e) { sink.rethrow(); throw e; }
    }
    /** Call version in the C scoring library.
     * @return the copied result
     */
    public static String version() {
        return Native.terminated((MemorySegment) Native.invoke("rm_verify_version", ADDRESS));
    }
    /** Call errorKind in the C scoring library.
     * @param code the code input
     * @return the copied result
     */
    public static VerifyException.Kind errorKind(int code) {
        return VerifyException.Kind.values()[Math.min((int) Native.invoke("rm_verify_error_kind", JAVA_INT, code), 7)];
    }
    /** Call errorKindName in the C scoring library.
     * @param code the code input
     * @return the copied result
     */
    public static String errorKindName(int code) {
        return Native.terminated((MemorySegment) Native.invoke("rm_verify_error_kind_name", ADDRESS, code));
    }
}
