package com.ricemath.sections;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Compare remaining header exports with independent C calls. */
public final class ExtraTest {
    private ExtraTest() {}
    private static void compare(Object result, String line) throws Exception {
        List<Double> actual = new ArrayList<>();
        if (result instanceof Number value) actual.add(value.doubleValue());
        else for (var field : result.getClass().getRecordComponents()) {
            actual.add(((Number) field.getAccessor().invoke(result)).doubleValue());
        }
        String[] fields = line.split(" ");
        if (actual.size() != fields.length - 1) throw new AssertionError(line);
        for (int i = 0; i < actual.size(); i++) {
            double expected = Double.parseDouble(fields[i + 1].replace("nan", "NaN"));
            if (Double.doubleToLongBits(actual.get(i)) != Double.doubleToLongBits(expected)) {
                throw new AssertionError(fields[0] + " field " + i + ": " + actual.get(i) + " != " + expected);
            }
        }
    }
    /** Generated independent references cover both precisions and invalid last arguments. */
    private static void formedReferences() throws Exception {
        int count = 0;
        for (String file : new String[] {"fillets", "tapered"}) {
            for (String line : Files.readAllLines(Path.of("tests/data/" + file + ".tsv"))) {
                if (line.isEmpty() || line.startsWith("#")) continue;
                String[] f = line.split("\\s+");
                boolean single = f[0].equals("f32");
                boolean angle = f[1].equals("angle");
                String name = file.equals("fillets") ? f[1] + "Filleted"
                    : f[1].equals("i") ? "iShapeSymmetricTapered" : "channelTapered";
                int[] indices = angle ? new int[] {4, 3, 5, 7} : new int[] {3, 4, 5, 6, 7};
                Class<?>[] types = new Class<?>[indices.length];
                Object[] args = new Object[indices.length];
                for (int i = 0; i < indices.length; i++) {
                    types[i] = single ? float.class : double.class;
                    if (single) args[i] = Float.valueOf(f[indices[i]]);
                    else args[i] = Double.valueOf(f[indices[i]]);
                }
                var method = Sections.class.getMethod(name, types);
                Object section = method.invoke(null, args);
                String[] fields = {"area", "cx", "cy", "ixx", "iyy", "ixy"};
                double[] got = new double[6];
                for (int i = 0; i < 6; i++) {
                    got[i] = ((Number) section.getClass().getMethod(fields[i]).invoke(section)).doubleValue();
                }
                double eps = Math.scalb(1.0, single ? -23 : -52);
                for (int i = 0; i < 6; i++) {
                    double expected = Double.parseDouble(f[8 + i]);
                    double scale = i == 5 ? got[3] + got[4] : Math.abs(expected);
                    if (!(Math.abs(got[i] - expected) <= 128 * eps * scale)) {
                        throw new AssertionError(name + " " + f[2] + " " + fields[i]);
                    }
                }
                if (single) args[args.length - 1] = Float.valueOf(-1);
                else args[args.length - 1] = Double.valueOf(-1);
                try {
                    method.invoke(null, args);
                    throw new AssertionError("negative radius or slope accepted");
                } catch (java.lang.reflect.InvocationTargetException expected) {
                    if (!(expected.getCause() instanceof RuntimeException)) throw expected;
                }
                count++;
            }
        }
        if (count != 70) throw new AssertionError("missing formed references");
    }
    /** Run C-result comparisons.
     * @param args C results file
     * @throws Exception if a result differs
     */
    public static void main(String[] args) throws Exception {
        formedReferences();
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        int row = 0;
        long[] triangles = {0,1,4, 0,4,3, 1,2,5, 1,5,4, 3,4,7, 3,7,6, 4,5,8, 4,8,7};
        double[] nodes = {0,0, 1,0, 2,0, 0,0.5, 1,0.5, 2,0.5, 0,1, 1,1, 2,1};
        compare(Sections.hollowRectangleRounded(5.0, 8.0, 0.3, 0.6), lines.get(row++));
        compare(Sections.iShapeSymmetricFilleted(10.0, 6.0, 0.8, 0.4, 0.2), lines.get(row++));
        compare(Sections.channelFilleted(10.0, 4.0, 1.0, 1.0, 0.25), lines.get(row++));
        compare(Sections.teeFilleted(10.0, 4.0, 1.0, 2.0, 0.25), lines.get(row++));
        compare(Sections.angleFilleted(4.0, 3.0, 1.0, 0.25), lines.get(row++));
        compare(Sections.iShapeSymmetricTapered(10.0, 6.0, 1.0, 0.5, 0.1), lines.get(row++));
        compare(Sections.channelTapered(10.0, 4.0, 1.0, 1.0, 0.1), lines.get(row++));
        compare(Sections.shift(4.0, 2.0, 0.3, 5.0, 2.0, 3.0), lines.get(row++));
        compare(Sections.rotate(4.0, 2.0, 0.3, 0.7), lines.get(row++));
        compare(Sections.principal(4.0, 2.0, 0.3), lines.get(row++));
        compare(Sections.femTorsionConstant(nodes, triangles), lines.get(row++));
        compare(Sections.femWarpingConstant(nodes, triangles), lines.get(row++));
        compare(Sections.femShearCentre(nodes, triangles), lines.get(row++));
        compare(Sections.femShearAreasPilkey(nodes, triangles, 0.3), lines.get(row++));
        compare(Sections.femShearAreasCowper(nodes, triangles, 0.3), lines.get(row++));
        float[] nodesF32 = {0,0, 1,0, 2,0, 0,0.5f, 1,0.5f, 2,0.5f, 0,1, 1,1, 2,1};
        compare(Sections.hollowRectangleRounded(5.0f, 8.0f, 0.3f, 0.6f), lines.get(row++));
        compare(Sections.iShapeSymmetricFilleted(10.0f, 6.0f, 0.8f, 0.4f, 0.2f), lines.get(row++));
        compare(Sections.channelFilleted(10.0f, 4.0f, 1.0f, 1.0f, 0.25f), lines.get(row++));
        compare(Sections.teeFilleted(10.0f, 4.0f, 1.0f, 2.0f, 0.25f), lines.get(row++));
        compare(Sections.angleFilleted(4.0f, 3.0f, 1.0f, 0.25f), lines.get(row++));
        compare(Sections.iShapeSymmetricTapered(10.0f, 6.0f, 1.0f, 0.5f, 0.1f), lines.get(row++));
        compare(Sections.channelTapered(10.0f, 4.0f, 1.0f, 1.0f, 0.1f), lines.get(row++));
        compare(Sections.shift(4.0f, 2.0f, 0.3f, 5.0f, 2.0f, 3.0f), lines.get(row++));
        compare(Sections.rotate(4.0f, 2.0f, 0.3f, 0.7f), lines.get(row++));
        compare(Sections.principal(4.0f, 2.0f, 0.3f), lines.get(row++));
        compare(Sections.femTorsionConstant(nodesF32, triangles), lines.get(row++));
        compare(Sections.femWarpingConstant(nodesF32, triangles), lines.get(row++));
        compare(Sections.femShearCentre(nodesF32, triangles), lines.get(row++));
        compare(Sections.femShearAreasPilkey(nodesF32, triangles, 0.3f), lines.get(row++));
        compare(Sections.femShearAreasCowper(nodesF32, triangles, 0.3f), lines.get(row++));
        if (row != lines.size()) throw new AssertionError("extra C result rows");
        System.out.println("extras: " + row + " native comparisons");
    }
}
