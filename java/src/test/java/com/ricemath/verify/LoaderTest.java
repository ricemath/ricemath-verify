package com.ricemath.verify;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.jar.*;

/** Exercise loading in fresh JVMs, including extraction from a jar. */
public final class LoaderTest {
    private LoaderTest() {}
    /** Print the native version in a fresh JVM. */
    public static final class Probe {
        private Probe() {}
        /** Call the version function.
         * @param args unused
         */
        public static void main(String[] args) { System.out.println(Verify.version()); }
    }
    private static void run(String classpath, String property, String environment, String search, boolean success) throws Exception {
        List<String> command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(), "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + search));
        if (property != null) command.add("-Dricemath.verify.lib=" + property);
        command.addAll(List.of("-cp", classpath, Probe.class.getName()));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        if (environment == null) builder.environment().remove("RICEMATH_VERIFY_LIB");
        else builder.environment().put("RICEMATH_VERIFY_LIB", environment);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("loader timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (success) {
            if (process.exitValue() != 0 || !output.contains(Verify.version())) throw new AssertionError(output);
        } else if (process.exitValue() == 0 || !output.contains("ricemath.verify.lib") || !output.contains(System.mapLibraryName("ricemath_verify_capi"))) throw new AssertionError(output);
    }
    private static void runMissing(String classpath, String search) throws Exception {
        List<String> command = List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(), "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + search, "-cp", classpath, Probe.class.getName());
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_VERIFY_LIB");
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("loader timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (process.exitValue() == 0 || !output.contains("platform " + Native.platform()) || !output.contains("ricemath.verify.lib")) throw new AssertionError(output);
    }
    private static void entry(JarOutputStream jar, String name, Path path) throws IOException {
        jar.putNextEntry(new JarEntry(name)); Files.copy(path, jar); jar.closeEntry();
    }
    /** Run isolated loader tests.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        Path library = Path.of(System.getProperty("ricemath.verify.lib")).toAbsolutePath();
        String classes = Path.of("target/java").toAbsolutePath().toString();
        String missing = Path.of("target/java/no-such-library").toAbsolutePath().toString();
        run(classes, library.toString(), missing, missing, true);
        run(classes, missing, library.toString(), missing, true);
        run(classes, null, null, library.getParent().toString(), true);
        run(classes, missing, missing, missing, false);
        Path packed = Files.createTempFile(Path.of("target/java"), "loader-", ".jar");
        try {
            try (JarOutputStream jar = new JarOutputStream(Files.newOutputStream(packed)); var files = Files.walk(Path.of(classes, "com"))) {
                for (Path file : files.filter(p -> p.toString().endsWith(".class")).toList()) entry(jar, Path.of(classes).relativize(file).toString().replace(File.separatorChar, '/'), file);
                entry(jar, "native/" + Native.platform() + "/" + library.getFileName(), library);
            }
            run(packed.toAbsolutePath().toString(), null, null, missing, true);
        } finally { Files.delete(packed); }
        // Given a jar with no library for this platform, when the loader runs, then the error names it.
        Path empty = Files.createTempFile(Path.of("target/java"), "loader-empty-", ".jar");
        try {
            try (JarOutputStream jar = new JarOutputStream(Files.newOutputStream(empty)); var files = Files.walk(Path.of(classes, "com"))) {
                for (Path file : files.filter(p -> p.toString().endsWith(".class")).toList()) entry(jar, Path.of(classes).relativize(file).toString().replace(File.separatorChar, '/'), file);
            }
            runMissing(empty.toAbsolutePath().toString(), missing);
        } finally { Files.delete(empty); }
        System.out.println("Java property, environment, jar, system path and missing-library tests passed");
    }
}
