package com.ricemath.sections;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.regex.Pattern;

/** Exercise documentation and loader choices in fresh Java processes. */
public final class IntegrationTest {
    private IntegrationTest() {}
    private record Output(int code, String text) {}
    private static Output run(ProcessBuilder builder) throws Exception {
        builder.redirectErrorStream(true);
        Process child = builder.start();
        // These subprocesses print only small diagnostics or the short README example.
        if (!child.waitFor(15, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("child exceeded 15 seconds");
        }
        return new Output(child.exitValue(), new String(child.getInputStream().readAllBytes(), StandardCharsets.UTF_8));
    }
    private static String tool(String name) {
        return Path.of(System.getProperty("java.home"), "bin", name).toString();
    }
    private static ProcessBuilder probe(String classpath, String property, String environment) {
        List<String> command = new ArrayList<>(List.of(tool("java"), "--enable-native-access=ALL-UNNAMED"));
        if (property != null) command.add("-Dricemath.sections.lib=" + property);
        command.addAll(List.of("-cp", classpath, IntegrationTest.class.getName(), "probe"));
        ProcessBuilder builder = new ProcessBuilder(command);
        builder.environment().remove("RICEMATH_SECTIONS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_SECTIONS_LIB", environment);
        return builder;
    }
    private static void success(Output out) {
        if (out.code != 0 || !out.text.startsWith("loaded: ")) throw new AssertionError(out.text);
    }
    private static void failure(Output out, String filename) {
        if (out.code == 0 || !out.text.contains("ricemath.sections.lib") || !out.text.contains(filename)) {
            throw new AssertionError("loader diagnostic: " + out);
        }
    }
    // Given loader alternatives, when selected in fresh processes, then precedence and diagnostics hold.
    private static void loader(Path library) throws Exception {
        String classes = Path.of("target/java").toAbsolutePath().toString();
        String filename = System.mapLibraryName("ricemath_sections_capi");
        String[][] platforms = {
            {"Linux", "amd64", "linux-x86_64"}, {"Linux", "aarch64", "linux-aarch64"},
            {"Mac OS X", "x86_64", "macos-x86_64"}, {"Darwin", "arm64", "macos-aarch64"},
            {"Windows 11", "AMD64", "windows-x86_64"}, {"Windows", "ARM64", "windows-aarch64"}
        };
        for (String[] row : platforms) {
            if (!Native.platform(row[0], row[1]).equals(row[2])) throw new AssertionError("platform " + row[2]);
        }
        String missing = library.resolveSibling("missing-" + filename).toString();
        success(run(probe(classes, library.toString(), missing)));
        success(run(probe(classes, null, library.toString())));
        failure(run(probe(classes, missing, library.toString())), filename);
        failure(run(probe(classes, null, missing)), filename);

        Path packed = Path.of("target/java-loader-test.jar");
        try (var output = new JarOutputStream(Files.newOutputStream(packed))) {
            output.putNextEntry(new JarEntry("native/" + Native.platform() + "/" + filename));
            Files.copy(library, output);
            output.closeEntry();
        }
        String packedClasses = classes + System.getProperty("path.separator") + packed.toAbsolutePath();
        Path temporary = Files.createTempDirectory("java-loader-private-");
        try {
            ProcessBuilder bundled = probe(packedClasses, null, null);
            bundled.command().add(1, "-Djava.io.tmpdir=" + temporary.toAbsolutePath());
            success(run(bundled));
            try (var remaining = Files.list(temporary)) {
                if (remaining.findAny().isPresent()) throw new AssertionError("native extraction survived process exit");
            }
        } finally { Files.delete(temporary); }
        ProcessBuilder unsupported = probe(packedClasses, null, null);
        unsupported.command().add(1, "-Dos.arch=unsupported-cpu");
        failure(run(unsupported), "unsupported-cpu");
        ProcessBuilder unsupportedOs = probe(packedClasses, null, null);
        unsupportedOs.command().add(1, "-Dos.name=UnsupportedOS");
        failure(run(unsupportedOs), "unsupportedos");
        // Explicit selection also precedes a valid packed library.
        failure(run(probe(packedClasses, missing, null)), filename);
        ProcessBuilder absent = probe(classes, null, null);
        absent.environment().remove("LD_LIBRARY_PATH");
        absent.environment().remove("DYLD_LIBRARY_PATH");
        failure(run(absent), filename);
        System.out.println("loader: property, environment, platform jar, shutdown cleanup and diagnostics");
    }
    // Given the complete user example, when compiled and run, then its printed output matches the page.
    private static void readme(Path library) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var code = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        var expected = Pattern.compile("```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!code.find() || !expected.find()) throw new AssertionError("README example missing");
        Path directory = Path.of("target/java-example");
        Files.createDirectories(directory);
        Path source = directory.resolve("Example.java");
        Files.writeString(source, code.group(1));
        Output compiled = run(new ProcessBuilder(tool("javac"), "--release", "22", "-Xlint:all", "-Werror",
                "-cp", "target/java", "-d", directory.toString(), source.toString()));
        if (compiled.code != 0) throw new AssertionError(compiled.text);
        Output actual = run(new ProcessBuilder(tool("java"), "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.sections.lib=" + library, "-cp",
                "target/java" + System.getProperty("path.separator") + directory, "Example"));
        if (actual.code != 0 || !actual.text.replace("\r\n", "\n").equals(expected.group(1))) {
            throw new AssertionError("README output: " + actual);
        }
        System.out.println("README: complete example and error output match");
    }
    /** Run integration checks or the isolated loader probe.
     * @param args native library path, or probe
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("bundled")) {
            if (System.getProperty("ricemath.sections.lib") != null
                    || System.getenv("RICEMATH_SECTIONS_LIB") != null
                    || !System.getProperty("java.library.path").isEmpty()) {
                throw new AssertionError("bundled check requires no native overrides or library path");
            }
            String origin = Sections.class.getProtectionDomain().getCodeSource().getLocation().getPath();
            if (!origin.endsWith(".jar")) throw new AssertionError("Sections must come from jar: " + origin);
            System.out.println("bundled jar loaded: " + Sections.version());
            return;
        }
        if (args[0].equals("platform")) {
            System.out.println(Native.platform());
            return;
        }
        if (args[0].equals("probe")) {
            try { System.out.println("loaded: " + Sections.version()); }
            catch (LinkageError error) { throw new IOException("loader failed", error); }
            return;
        }
        Path library = Path.of(args[0]).toAbsolutePath();
        readme(library);
        loader(library);
    }
}
