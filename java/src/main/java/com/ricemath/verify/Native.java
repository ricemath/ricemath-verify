package com.ricemath.verify;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.*;
import java.io.*;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

final class Native {
    private Native() {}
    static final Linker LINKER = Linker.nativeLinker();
    private static final Arena LIBRARY = Arena.ofShared();
    private static final SymbolLookup SYMBOLS = load();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    static final MemoryLayout DETAIL = struct(JAVA_INT, JAVA_INT, JAVA_LONG, JAVA_LONG,
        JAVA_LONG, JAVA_DOUBLE, JAVA_DOUBLE, MemoryLayout.sequenceLayout(32, JAVA_BYTE),
        MemoryLayout.sequenceLayout(128, JAVA_BYTE));
    static MemoryLayout struct(MemoryLayout... fields) {
        List<MemoryLayout> padded = new ArrayList<>();
        long size = 0, align = 1;
        for (MemoryLayout field : fields) {
            long gap = (field.byteAlignment() - size % field.byteAlignment()) % field.byteAlignment();
            if (gap != 0) padded.add(MemoryLayout.paddingLayout(gap));
            padded.add(field);
            size += gap + field.byteSize();
            align = Math.max(align, field.byteAlignment());
        }
        long gap = (align - size % align) % align;
        if (gap != 0) padded.add(MemoryLayout.paddingLayout(gap));
        return MemoryLayout.structLayout(padded.toArray(MemoryLayout[]::new));
    }
    /** Platform name used in the jar: linux, macos or windows, then x86_64 or aarch64. */
    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64")) arch = "x86_64";
        else if (arch.equals("arm64") || arch.equals("aarch64")) arch = "aarch64";
        return os + "-" + arch;
    }
    // FFM calls use layouts and lifetimes fixed by the C header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        if (ADDRESS.byteSize() != 8) throw new UnsatisfiedLinkError("Java binding requires a 64-bit C ABI");
        String file = System.mapLibraryName("ricemath_verify_capi");
        String property = System.getProperty("ricemath.verify.lib");
        String environment = System.getenv("RICEMATH_VERIFY_LIB");
        List<Throwable> failures = new ArrayList<>();
        for (String path : new String[]{property, environment}) {
            if (path != null && !path.isBlank()) {
                try { return SymbolLookup.libraryLookup(Path.of(path).toAbsolutePath(), LIBRARY); }
                catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
            }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + file;
        try (InputStream input = Native.class.getResourceAsStream(resource)) {
            if (input != null) {
                Path folder = Files.createTempDirectory("ricemath-verify-");
                Path extracted = folder.resolve(file);
                // Registered first, so the exit hook removes the file before its folder.
                folder.toFile().deleteOnExit();
                extracted.toFile().deleteOnExit();
                Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, LIBRARY);
            }
            failures.add(new IOException("jar holds no " + resource));
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try { return SymbolLookup.libraryLookup(Path.of(directory, file).toAbsolutePath(), LIBRARY); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        try { return SymbolLookup.libraryLookup(file, LIBRARY); }
        catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file + " for platform " + platform
            + "; set -Dricemath.verify.lib=/path/to/" + file + " or RICEMATH_VERIFY_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }
    // FFM calls use layouts and lifetimes fixed by the C header.
    @SuppressWarnings("restricted")
    static Object invoke(String name, MemoryLayout result, Object... args) {
        MemoryLayout[] layouts = Arrays.stream(args).map(a -> {
            if (a instanceof MemorySegment) return ADDRESS;
            if (a instanceof Double) return JAVA_DOUBLE;
            if (a instanceof Float) return JAVA_FLOAT;
            if (a instanceof Long) return JAVA_LONG;
            if (a instanceof Integer) return JAVA_INT;
            throw new IllegalArgumentException("unsupported native argument");
        }).toArray(MemoryLayout[]::new);
        MethodHandle handle = HANDLES.computeIfAbsent(name, n -> LINKER.downcallHandle(
            SYMBOLS.find(n).orElseThrow(() -> new UnsatisfiedLinkError(n)),
            FunctionDescriptor.of(result, layouts)));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("native invocation " + name, e); }
    }
    static MemorySegment call(Arena arena, String name, MemoryLayout result, Object... args) {
        MemorySegment out = arena.allocate(result);
        MemorySegment detail = arena.allocate(DETAIL);
        Object[] all = Arrays.copyOf(args, args.length + 2);
        all[args.length] = out;
        all[args.length + 1] = detail;
        int code = (int) invoke("rm_verify_" + name, JAVA_INT, all);
        if (code != 0) throw new VerifyException(detail);
        return out;
    }
    static MemorySegment text(Arena arena, String text) {
        byte[] bytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
        MemorySegment out = arena.allocate(Math.max(1, bytes.length));
        MemorySegment.copy(bytes, 0, out, JAVA_BYTE, 0, bytes.length);
        return out.asSlice(0, bytes.length);
    }
    // FFM calls use layouts and lifetimes fixed by the C header.
    @SuppressWarnings("restricted")
    static String string(MemorySegment pointer, long length) {
        return new String(pointer.reinterpret(length).toArray(JAVA_BYTE), java.nio.charset.StandardCharsets.UTF_8);
    }
    // FFM calls use layouts and lifetimes fixed by the C header.
    @SuppressWarnings("restricted")
    static String terminated(MemorySegment pointer) { return pointer.reinterpret(Long.MAX_VALUE).getString(0); }
    static MemorySegment array(Arena arena, double[] values) {
        MemorySegment out = arena.allocate(Math.max(8L, values.length * 8L), 8);
        MemorySegment.copy(values, 0, out, JAVA_DOUBLE, 0, values.length);
        return out;
    }
    static MemorySegment array(Arena arena, float[] values) {
        MemorySegment out = arena.allocate(Math.max(4L, values.length * 4L), 4);
        MemorySegment.copy(values, 0, out, JAVA_FLOAT, 0, values.length);
        return out;
    }
}
