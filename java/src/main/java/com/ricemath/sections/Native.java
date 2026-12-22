package com.ricemath.sections;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

// The FFM boundary needs restricted downcalls; callers explicitly enable native access.
@SuppressWarnings("restricted")
final class Native {
    private static final SymbolLookup LIBRARY = load();
    private static final Linker LINKER = Linker.nativeLinker();
    static final MemoryLayout SIZE = LINKER.canonicalLayouts().get("size_t");
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private Native() {}

    static String platform() {
        return platform(System.getProperty("os.name"), System.getProperty("os.arch"));
    }

    static String platform(String osName, String architecture) {
        String os = osName.toLowerCase(Locale.ROOT);
        String arch = architecture.toLowerCase(Locale.ROOT);
        os = os.startsWith("linux") ? "linux" : os.startsWith("mac") || os.startsWith("darwin")
                ? "macos" : os.startsWith("windows") ? "windows" : os.replaceAll("[^a-z0-9_-]", "_");
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9_-]", "_");
        };
        return os + "-" + arch;
    }

    private static SymbolLookup packed(InputStream input, String filename) throws IOException {
        Path directory = Files.createTempDirectory("ricemath-sections-");
        Path extracted = directory.resolve(filename);
        Arena arena = Arena.ofShared();
        try {
            Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
            SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, arena);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                // Unload before deleting: Windows keeps a loaded DLL locked.
                arena.close();
                try {
                    Files.deleteIfExists(extracted);
                    Files.deleteIfExists(directory);
                } catch (IOException failure) {
                    directory.toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                }
            }, "ricemath-sections-cleanup"));
            return lookup;
        } catch (IOException | RuntimeException | Error failure) {
            arena.close();
            try {
                Files.deleteIfExists(extracted);
                Files.deleteIfExists(directory);
            } catch (IOException cleanup) { failure.addSuppressed(cleanup); }
            throw failure;
        }
    }

    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_sections_capi");
        String property = System.getProperty("ricemath.sections.lib");
        String environment = System.getenv("RICEMATH_SECTIONS_LIB");
        String explicit = property != null ? property : environment;
        try {
            if (explicit != null) return SymbolLookup.libraryLookup(Path.of(explicit), Arena.global());
            try (InputStream resource = Native.class.getResourceAsStream(
                    "/native/" + platform() + "/" + filename)) {
                if (resource != null) return packed(resource, filename);
            }
            throw new UnsatisfiedLinkError("Jar has no native library for " + platform());
        } catch (IOException | RuntimeException | UnsatisfiedLinkError failure) {
            UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + filename + " for platform " + platform()
                    + "; set -Dricemath.sections.lib=/path/to/" + filename
                    + " or RICEMATH_SECTIONS_LIB" + (explicit == null ? "" : " (selected " + explicit + ")"));
            error.initCause(failure);
            throw error;
        }
    }

    private static Object invoke(String name, MemoryLayout result, MemoryLayout[] types, Object[] args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                LIBRARY.find("rm_sections_" + key).orElseThrow(() -> new UnsatisfiedLinkError(key)),
                FunctionDescriptor.of(result, types)));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error failure) {
            throw failure;
        } catch (Throwable failure) {
            throw new AssertionError("native invocation " + name, failure);
        }
    }

    static void calculate(String name, Arena arena, MemorySegment out, MemoryLayout[] types, Object[] args) {
        MemorySegment detail = arena.allocate(208, 8);
        MemoryLayout[] allTypes = Arrays.copyOf(types, types.length + 2);
        allTypes[types.length] = ValueLayout.ADDRESS;
        allTypes[types.length + 1] = ValueLayout.ADDRESS;
        Object[] allArgs = Arrays.copyOf(args, args.length + 2);
        allArgs[args.length] = out;
        allArgs[args.length + 1] = detail;
        int code = (int) invoke(name, ValueLayout.JAVA_INT, allTypes, allArgs);
        if (code != 0) throw new SectionsException(detail);
    }

    static int integer(String name, int value) {
        return (int) invoke(name, ValueLayout.JAVA_INT,
                new MemoryLayout[] {ValueLayout.JAVA_INT}, new Object[] {value});
    }

    static String string(String name, Object... args) {
        MemoryLayout[] types = new MemoryLayout[args.length];
        Arrays.fill(types, ValueLayout.JAVA_INT);
        MemorySegment pointer = (MemorySegment) invoke(name, ValueLayout.ADDRESS, types, args);
        return pointer.reinterpret(256).getString(0);
    }

    static Object size(int value) {
        if (SIZE.byteSize() == 4) return Integer.valueOf(value);
        return Long.valueOf(value);
    }

    static void multiple(int length, int width, String name) {
        if (length % width != 0) throw new IllegalArgumentException(name + " requires groups of " + width);
    }

    static MemorySegment copy(Arena arena, double[] values) {
        MemorySegment memory = arena.allocate(Math.max(1L, (long) values.length * 8), 8);
        MemorySegment.copy(values, 0, memory, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return memory;
    }

    static MemorySegment copy(Arena arena, float[] values) {
        MemorySegment memory = arena.allocate(Math.max(1L, (long) values.length * 4), 4);
        MemorySegment.copy(values, 0, memory, ValueLayout.JAVA_FLOAT, 0, values.length);
        return memory;
    }

    static MemorySegment copy(Arena arena, long[] values) {
        MemorySegment memory = arena.allocate(Math.max(1L, (long) values.length * SIZE.byteSize()), SIZE.byteAlignment());
        for (int i = 0; i < values.length; i++) {
            if (values[i] < 0 || (SIZE.byteSize() == 4 && values[i] > 0xffff_ffffL)) {
                throw new IllegalArgumentException("triangle index does not fit size_t");
            }
            if (SIZE.byteSize() == 8) memory.set(ValueLayout.JAVA_LONG, (long) i * 8, values[i]);
            else memory.set(ValueLayout.JAVA_INT, (long) i * 4, (int) values[i]);
        }
        return memory;
    }
}
