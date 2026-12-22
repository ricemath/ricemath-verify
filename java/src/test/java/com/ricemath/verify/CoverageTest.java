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
            if (candidates.isEmpty() && !page.contains("Unsupported: `" + c + "` —")) throw new AssertionError(c + " has no Java method or reason");
            if (!page.contains("`" + c + "`")) throw new AssertionError(c + " missing from page");
            if (narrow && Pattern.compile("\\bfloat [a-zA-Z_][a-zA-Z0-9_]*\\b").matcher(functions.group(2)).find() && candidates.stream().noneMatch(m -> Arrays.asList(m.getParameterTypes()).contains(float.class))) throw new AssertionError(c + " has no float overload");
            count++;
        }
        if (count < 65) throw new AssertionError("header not parsed " + count);
        for (String text : List.of("```java", "```text", "catch (VerifyException", "## Release notes", "<!-- user-page -->", "https://github.com/ricemath/ricemath-verify/tree/main/java"))
            if (!page.contains(text)) throw new AssertionError("page missing " + text);
        System.out.println("Java header/page coverage: " + count + " exports passed");
    }
}
