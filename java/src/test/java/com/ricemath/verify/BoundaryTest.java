package com.ricemath.verify;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;

/** Exercise copied results, callbacks, error detail and concurrent callers. */
public final class BoundaryTest {
    private BoundaryTest() {}
    private static void require(boolean condition) { if (!condition) throw new AssertionError(); }
    private static void errors() {
        try { Verify.parseTable("a\tb\nonly-one\n"); throw new AssertionError(); }
        catch (VerifyException e) { require(e.kind() == VerifyException.Kind.FORMAT && e.index() == 2 && (e.set() & 4) != 0 && !e.reason().isEmpty()); }
        try { Verify.absError(Double.MAX_VALUE, -Double.MAX_VALUE); throw new AssertionError(); }
        catch (VerifyException e) { require(e.kind() == VerifyException.Kind.NO_VALUE); }
        try { Verify.readFile("java/no-such-file-for-test"); throw new AssertionError(); }
        catch (VerifyException e) { require(e.kind() == VerifyException.Kind.IO); }
        try { Verify.relError(Double.NaN, Double.NaN); throw new AssertionError(); }
        catch (VerifyException e) {
            require(e.kind() == VerifyException.Kind.INVALID_INPUT && e.code() >>> 8 == 1);
            require(e.field().equals("expected") && !e.reason().isEmpty());
            require(e.getMessage().contains("INVALID_INPUT") && e.getMessage().contains("expected"));
            require(e.set() == 0 && e.expected() == 0 && e.found() == 0 && e.index() == 0 && e.expectedValue() == 0 && e.foundValue() == 0);
        }
        require(Verify.absError(1.0, 1.5) == 0.5);
    }
    private static void callbacks() {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        long n = Verify.writeReprF64(bytes::writeBytes, 1.25);
        require(n == bytes.size() && bytes.toString(StandardCharsets.UTF_8).equals("1.25"));
        RuntimeException failure = new IllegalStateException("writer failed");
        try { Verify.writeReprF64(b -> { throw failure; }, 2.0); throw new AssertionError(); }
        catch (RuntimeException e) { require(e == failure); }
        AssertionError error = new AssertionError("writer failed");
        try { Verify.writeReprF32(b -> { throw error; }, 2.0f); throw new AssertionError(); }
        catch (AssertionError e) { require(e == error); }
        Verify.Score score = new Verify.Score(List.of(new Verify.Tolerance(1, 0, 0, 0), new Verify.Tolerance(1, 0, 0, 1), new Verify.Tolerance(1, 0, 0, 2)), 0, 0, 1, List.of(new Verify.Case(7, 0.5, 1, 1)));
        bytes.reset();
        n = Verify.writeMarkdown(bytes::writeBytes, "é 🌞", score);
        require(n == bytes.size() && bytes.toString(StandardCharsets.UTF_8).contains("é 🌞"));
        try { Verify.writeSummary(b -> { throw failure; }, score); throw new AssertionError(); }
        catch (RuntimeException e) { require(e == failure); }
    }
    private static void aliasesAndCopies() throws Exception {
        Verify.Expect e = Verify.parseExpect("InvalidInput:expected");
        require(e.name().equals("expected") && e.equals(Verify.parseExpectF32("InvalidInput:expected")));
        require(Verify.list("é;🌞", ';').equals(List.of("é", "🌞")));
        require(Verify.listF32("a,b", ',').equals(Verify.list("a,b", ',')));
        require(Verify.list("-", ',').isEmpty());
        require(Verify.parseTableF32("a\n1\n").equals(Verify.parseTable("a\n1\n")));
        Verify.Axis axis = new Verify.Axis(0, 0, 1);
        require(Verify.xBinF32(axis, 4, 0.5).equals(Verify.xBin(axis, 4, 0.5)));
        require(Verify.errorBinF32(8, OptionalLong.of(-1)) == Verify.errorBin(8, OptionalLong.of(-1)));
        Path file = Files.createTempFile(Path.of("target/java"), "utf8-", ".txt");
        try {
            String contents = "é🌞".repeat(4000);
            Files.writeString(file, contents);
            require(Verify.readFile(file.toString()).equals(contents));
            require(Verify.readFileF32(file.toString()).equals(contents));
        } finally { Files.delete(file); }
        require(Verify.errorKind(257) == VerifyException.Kind.INVALID_INPUT);
        require(Verify.errorKindName(257).equals("invalid_input"));
        require(!Verify.version().isBlank());
    }
    // A separately compiled C caller supplies results without using the Java binding.
    private static void cResults() throws Exception {
        Process process = new ProcessBuilder("target/java/c-reference").redirectErrorStream(true).start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("C reference timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        require(process.exitValue() == 0);
        int count = 0;
        for (String line : output.lines().toList()) {
            String[] row = line.split("\\t");
            boolean narrow = row[1].equals("f32");
            Object first = narrow ? new float[]{1, 2, 4} : new double[]{1, 2, 4};
            Object second = narrow ? new float[]{2, 4, 8} : new double[]{2, 4, 8};
            Object one = narrow ? (Object) Float.valueOf(1) : Double.valueOf(1);
            Object two = narrow ? (Object) Float.valueOf(2) : Double.valueOf(2);
            Object[] args = switch (row[0]) {
                case "l1Norm" -> new Object[]{first};
                case "relL1Error", "growthFit", "maxUlpDistance" -> new Object[]{first, second};
                case "maxUlpError" -> new Object[]{new double[]{1, 2, 4}, second};
                case "signedUlpError" -> new Object[]{Double.valueOf(1), two};
                default -> new Object[]{one, two};
            };
            Object value = ReplayTest.call(row[0], args);
            if (value instanceof Number n) require(n.doubleValue() == Double.parseDouble(row[2]));
            else if (value instanceof Verify.UlpMaximum m) require(m.value() == Double.parseDouble(row[2]) && m.index() == Long.parseLong(row[3]));
            else if (value instanceof Verify.DistanceMaximum m) require(m.value() == Long.parseUnsignedLong(row[2]) && m.index() == Long.parseLong(row[3]));
            else if (value instanceof Verify.Growth g) require(g.exponent() == Double.parseDouble(row[2]) && g.intercept() == Double.parseDouble(row[3]));
            else { Verify.GrowthF32 g = (Verify.GrowthF32) value; require(g.exponent() == Double.parseDouble(row[2]) && g.intercept() == Double.parseDouble(row[3])); }
            count++;
        }
        require(count == 16);
    }
    private static void threads() throws Exception {
        try (ExecutorService pool = Executors.newFixedThreadPool(4)) {
            CountDownLatch start = new CountDownLatch(1);
            List<Future<?>> results = new ArrayList<>();
            for (int worker = 0; worker < 4; worker++) results.add(pool.submit(() -> {
                try { start.await(); } catch (InterruptedException e) { Thread.currentThread().interrupt(); throw new AssertionError(e); }
                for (int i = 0; i < 200; i++) {
                    require(Verify.ulpDistance(1.0, Math.nextUp(1.0)).orElseThrow() == 1);
                    require(Verify.l2Norm(new float[]{3, 4}) == 5);
                    ByteArrayOutputStream out = new ByteArrayOutputStream();
                    Verify.writeReprF64(out::writeBytes, 1.25);
                    require(out.toString(StandardCharsets.UTF_8).equals("1.25"));
                    errors();
                }
            }));
            start.countDown();
            for (Future<?> result : results) result.get(20, TimeUnit.SECONDS);
        }
    }
    /** Run the boundary tests.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        errors(); callbacks(); aliasesAndCopies(); cResults(); threads();
        System.out.println("Java errors, C results, callbacks, copied text and 4 threads passed");
    }
}
