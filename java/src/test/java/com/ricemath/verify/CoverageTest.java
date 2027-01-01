package com.ricemath.verify;

import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import java.util.regex.*;

/** Check every header declaration against the typed Java API and its user page. */
public final class CoverageTest {
    private CoverageTest() {}
    private static String camel(String s) {
        StringBuilder out = new StringBuilder(); boolean upper = false;
        for (char c : s.toCharArray()) { if (c == '_') upper = true; else { out.append(upper ? Character.toUpperCase(c) : c); upper = false; } }
        return out.toString();
    }
    /** Run header and page coverage.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_verify.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Set<String> gaps = new HashSet<>();
        Path gapFile = Path.of("tools/language_gaps/java.txt");
        if (Files.exists(gapFile)) {
            Files.readAllLines(gapFile).stream().map(String::strip)
                .filter(line -> !line.isEmpty() && !line.startsWith("#")).forEach(gaps::add);
        }
        Matcher functions = Pattern.compile("\\b(rm_verify_[a-z0-9_]+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (functions.find()) {
            String c = functions.group(1), base = c.substring("rm_verify_".length());
            boolean narrow = base.endsWith("_f32");
            String name = camel(base);
            if (base.equals("class") || base.equals("class_f32")) name = "classify";
            else if (narrow && !base.equals("parse_f32") && !base.equals("write_repr_f32")) {
                String without = camel(base.substring(0, base.length() - 4));
                if (functions.group(2).contains("float ") || functions.group(2).contains("const float *") || functions.group(2).contains("Tolerance_f32") || functions.group(2).contains("Score_f32")) name = without;
            }
            final String expected = name;
            List<Method> candidates = Arrays.stream(Verify.class.getDeclaredMethods()).filter(m -> Modifier.isPublic(m.getModifiers()) && m.getName().equals(expected)).toList();
            if (gaps.remove(base)) {
                if (!candidates.isEmpty()) throw new AssertionError(c + " has a stale Java gap");
                if (!page.contains("Pending: `" + c + "` —")) throw new AssertionError(c + " has no pending-call reason");
                count++;
                continue;
            }
            if (candidates.isEmpty() && !page.contains("Unsupported: `" + c + "` —")) throw new AssertionError(c + " has no Java method or reason");
            if (!page.contains("`" + c + "`")) throw new AssertionError(c + " missing from page");
            String declaration = functions.group(2);
            List<Class<?>> required = new ArrayList<>();
            if (Pattern.compile("\\bfloat [a-zA-Z_][a-zA-Z0-9_]*\\b").matcher(declaration).find()) required.add(float.class);
            if (Pattern.compile("\\bdouble [a-zA-Z_][a-zA-Z0-9_]*\\b").matcher(declaration).find()) required.add(double.class);
            if (declaration.contains("const float *")) required.add(float[].class);
            if (declaration.contains("const double *")) required.add(double[].class);
            if (declaration.contains("const RmVerifyScore_f32 *")) required.add(Verify.ScoreF32.class);
            else if (declaration.contains("const RmVerifyScore *")) required.add(Verify.Score.class);
            if (!required.isEmpty() && candidates.stream().noneMatch(m -> Arrays.asList(m.getParameterTypes()).containsAll(required))) throw new AssertionError(c + " has no matching typed method " + required);

            count++;
        }
        if (!gaps.isEmpty()) throw new AssertionError("Java gaps absent from header: " + gaps);
        if (count < 65) throw new AssertionError("header not parsed " + count);
        for (String text : List.of("```java", "```text", "catch (VerifyException", "## Release notes", "<!-- user-page -->", "https://github.com/ricemath/ricemath-verify/tree/main/java"))
            if (!page.contains(text)) throw new AssertionError("page missing " + text);
        System.out.println("Java header/page coverage: " + count + " exports passed");
    }
}
