package com.ricemath.sections;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java tests for the C header binding. */
public final class BindingTest {
    private BindingTest() {}
    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    private static String camel(String text) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char c : text.toCharArray()) {
            if (c == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return out.toString();
    }
    private static double number(String hex) {
        return Double.longBitsToDouble(Long.parseUnsignedLong(hex, 16));
    }
    private static float[] floats(double[] input) {
        float[] out = new float[input.length];
        for (int i = 0; i < input.length; i++) out[i] = (float) input[i];
        return out;
    }
    private static Object array(double[] input, boolean f32) {
        return f32 ? floats(input) : input;
    }
    private static Object scalar(double input, boolean f32) {
        if (f32) return Float.valueOf((float) input);
        return Double.valueOf(input);
    }
    private static Object invoke(String item, double[] input, boolean f32) throws Exception {
        List<Object> args = new ArrayList<>();
        switch (item) {
            case "polygon", "polygon_plastic", "torsion_thin_wall_open_approx" -> args.add(array(input, f32));
            case "torsion_thin_wall_closed" -> {
                args.add(scalar(input[0], f32));
                args.add(array(Arrays.copyOfRange(input, 1, input.length), f32));
            }
            case "composite" -> {
                require(input.length % 11 == 0, "part framing");
                if (f32) {
                    Sections.PartF32[] parts = new Sections.PartF32[input.length / 11];
                    for (int i = 0; i < parts.length; i++) {
                        int j = i * 11;
                        parts[i] = new Sections.PartF32((int) input[j], floats(Arrays.copyOfRange(input, j+1, j+7)),
                                (float) input[j+7], (float) input[j+8], (float) input[j+9], (float) input[j+10]);
                    }
                    args.add(parts);
                } else {
                    Sections.Part[] parts = new Sections.Part[input.length / 11];
                    for (int i = 0; i < parts.length; i++) {
                        int j = i * 11;
                        parts[i] = new Sections.Part((int) input[j], Arrays.copyOfRange(input, j+1, j+7),
                                input[j+7], input[j+8], input[j+9], input[j+10]);
                    }
                    args.add(parts);
                }
            }
            default -> {
                for (int i = 0; i < input.length; i++) {
                    if (item.equals("regular_polygon") && i == 0) args.add(Integer.valueOf((int) input[i]));
                    else args.add(scalar(input[i], f32));
                }
            }
        }
        Class<?>[] types = args.stream().map(a -> a instanceof Float ? float.class
                : a instanceof Double ? double.class : a instanceof Integer ? int.class : a.getClass()).toArray(Class<?>[]::new);
        try {
            return Sections.class.getMethod(camel(item), types).invoke(null, args.toArray());
        } catch (InvocationTargetException failure) {
            if (failure.getCause() instanceof SectionsException error) throw error;
            throw failure;
        }
    }

    // Given each C declaration, when reflected, then a matching overload and return type exist.
    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_sections.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var declarations = Pattern.compile("(?:int32_t|const char \\*)\\s*rm_sections_(\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (declarations.find()) {
            count++;
            String name = declarations.group(1);
            // The number forms of this language come with their own task.
            if (name.matches(".*_(ratio|i64)$") && header.contains("rm_sections_" + name.replaceFirst("_(ratio|i64)$", "") + "(")) continue;
            boolean f32 = name.endsWith("_f32");
            String base = name.replaceFirst("_f32$", "");
            List<Class<?>> types = new ArrayList<>();
            for (String arg : declarations.group(2).split(",")) {
                arg = arg.trim();
                if (arg.equals("void") || arg.contains("*out") || arg.contains("*detail") || arg.startsWith("size_t ")) continue;
                types.add(arg.contains("rm_sections_part") ? (f32 ? Sections.PartF32[].class : Sections.Part[].class)
                        : arg.contains("size_t *") ? long[].class
                        : arg.contains("*") ? (f32 ? float[].class : double[].class)
                        : arg.startsWith("int32_t") || arg.startsWith("uint32_t") ? int.class
                        : f32 ? float.class : double.class);
            }
            Method method = Sections.class.getMethod(camel(base), types.toArray(Class<?>[]::new));
            require(method.getReturnType() != int.class, "numeric status leaked: " + name);
            require(page.contains("`rm_sections_" + name + "`"), "missing user documentation: " + name);
        }
        require(count >= 80, "coverage did not parse the header: " + count);
        System.out.println("coverage: " + count + " C functions");
    }

    // Given repository native fixture results, when replayed, then every bit and error agrees.
    private static void replay(Path path) throws Exception {
        int rows = 0;
        boolean ended = false;
        Set<String> precisions = new HashSet<>();
        for (String line : Files.readAllLines(path)) {
            require(!ended, "data after END");
            if (line.startsWith("END ")) {
                require(rows == Integer.parseInt(line.substring(4)), "END count");
                ended = true;
                continue;
            }
            String[] row = line.split("\t", -1);
            require(row.length == 8 && row[0].equals("R"), "invalid record");
            boolean f32 = row[1].equals("f32");
            require(f32 || row[1].equals("f64"), "invalid precision");
            precisions.add(row[1] + ":" + row[2]);
            double[] args = row[4].equals("-") ? new double[0]
                    : Arrays.stream(row[4].split(",")).mapToDouble(BindingTest::number).toArray();
            int status = Integer.parseInt(row[5]);
            try {
                Object result = invoke(row[2], args, f32);
                require(status == 0, "expected error " + line);
                List<Double> values = new ArrayList<>();
                if (result instanceof Number scalar) values.add(scalar.doubleValue());
                else for (RecordComponent field : result.getClass().getRecordComponents()) {
                    values.add(((Number) field.getAccessor().invoke(result)).doubleValue());
                }
                String[] bits = row[6].split(",");
                require(values.size() == bits.length, "result width: " + line);
                for (int i = 0; i < bits.length; i++) {
                    double actual = values.get(i), expected = number(bits[i]);
                    require((Double.isNaN(actual) && Double.isNaN(expected))
                            || Double.doubleToLongBits(actual) == Double.doubleToLongBits(expected),
                            row[1] + " " + row[2] + " " + row[3] + " field " + i + ": " + actual + " != " + expected);
                }
            } catch (SectionsException error) {
                require(status != 0 && error.kind.ordinal() == status, "wrong error " + line + " " + error);
                if (status == 1 || status == 4) require(error.field.equals(row[7]), "wrong field " + line);
                require(row[6].equals("-"), "error on success row " + line);
            }
            rows++;
        }
        require(ended && rows == 1338 && precisions.size() == 58, "replay coverage: " + rows + ", " + precisions.size());
        System.out.println("replay: " + rows + " rows, identical native bits");
    }

    // Given rejected dimensions, when called, then all detail fields remain readable after the arena closes.
    private static void errors() {
        try {
            Sections.rectangle(-1.0, 2.0);
            throw new AssertionError("invalid input accepted");
        } catch (SectionsException error) {
            require(error.kind == SectionsException.Kind.INVALID_INPUT && error.field.equals("width"), "kind/field");
            require(error.reason.equals("must be finite and greater than 0") && error.argumentPosition() == 0, "reason/position");
            require(error.getMessage().contains("INVALID_INPUT") && error.getMessage().contains("width"), "message");
            require(error.code != 0 && error.set == 0 && error.expected == 0 && error.found == 0
                    && error.index == 0 && error.expectedValue == 0 && error.foundValue == 0, "unused details");
        }
        try {
            Sections.polygon(new double[0]);
            throw new AssertionError("empty polygon accepted");
        } catch (SectionsException error) {
            require(error.kind == SectionsException.Kind.TOO_FEW_VERTICES && (error.set & 2) != 0 && error.found == 0, "count detail");
        }
        try {
            Sections.polygon(new float[] {0, 0, 1, 1});
            throw new AssertionError("two vertices accepted");
        } catch (SectionsException error) {
            require(error.kind == SectionsException.Kind.TOO_FEW_VERTICES && error.set == 2 && error.found == 2, "nonzero count detail");
        }
        try { Sections.polygon(new float[] {0, 1, 2}); throw new AssertionError("odd slice accepted"); }
        catch (IllegalArgumentException expected) { require(expected.getMessage().contains("groups"), "slice message"); }
        require(Sections.rectangle(2.0, 3.0).area() == 6.0, "process must continue");
        require(Sections.errorKind(257) == SectionsException.Kind.INVALID_INPUT, "error decoder");
        require(Sections.errorKindName(257).equals("invalid_input") && Sections.statusName(0).equals("ok"), "status names");
        require(!Sections.version().isBlank(), "version");
        System.out.println("errors: copied diagnostics and recovery");
    }

    // Given four threads, when calculations overlap, then successes and errors remain independent.
    private static void threads() throws Exception {
        CyclicBarrier barrier = new CyclicBarrier(4);
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Void>> jobs = new ArrayList<>();
            for (int worker = 0; worker < 4; worker++) {
                final int id = worker;
                jobs.add(() -> {
                    barrier.await();
                    for (int i = 0; i < 100; i++) {
                        double width = id + 1;
                        require(Sections.rectangle(width, 2.0).area() == width * 2, "parallel area");
                        require(Sections.circle((float) width).area() > 0, "parallel f32");
                        try { Sections.rectangle(-width, 2.0); throw new AssertionError("parallel error missing"); }
                        catch (SectionsException error) { require(error.field.equals("width"), "parallel field"); }
                    }
                    return null;
                });
            }
            for (var result : pool.invokeAll(jobs)) result.get();
        }
        System.out.println("threads: four simultaneous callers");
    }

    /** Run all binding checks.
     * @param args path of native fixture results
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        coverage();
        replay(Path.of(args[0]));
        errors();
        threads();
    }
}
