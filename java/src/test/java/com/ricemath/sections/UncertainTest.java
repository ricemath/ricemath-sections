package com.ricemath.sections;

import java.nio.file.Files;
import java.nio.file.Path;

/** Tests of the uncertain overloads: plain calls, the reference table, errors and warnings. */
public final class UncertainTest {
    private UncertainTest() {}

    private static void require(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    private static boolean same(double a, double b) {
        return Double.doubleToLongBits(a) == Double.doubleToLongBits(b);
    }

    /** Plain calls with double and float arguments compile without a cast and keep their bits. */
    private static void plainCalls() {
        double j = Sections.torsionCircle(10.0);
        float jf = Sections.torsionCircle(10.0f);
        Sections.Moments m = Sections.rotate(5.0, 2.0, 0.5, 0.3);
        Sections.MomentsF32 mf = Sections.rotate(5.0f, 2.0f, 0.5f, 0.3f);
        require(Double.isFinite(j) && Float.isFinite(jf) && Double.isFinite(m.ixx()) && Float.isFinite(mf.ixx()), "plain");
        UncertainResult u = Sections.torsionCircle(Measured.exact(10.0));
        require(same(u.value(), j), "uncertain value has the plain bits");
        require(u.stdDev() == 0.0, "all inputs exact gives std_dev 0");
        UncertainMoments um = Sections.rotate(Measured.exact(5.0), Measured.exact(2.0), Measured.exact(0.5),
                Measured.exact(0.3));
        require(same(um.ixx().value(), m.ixx()) && same(um.iyy().value(), m.iyy()) && same(um.ixy().value(), m.ixy()),
                "moments bits");
    }

    private static double[] parse(String text) {
        String[] f = text.split(",");
        double[] v = new double[f.length];
        for (int i = 0; i < f.length; i++) v[i] = Double.parseDouble(f[i]);
        return v;
    }

    private static Measured[] ones(double[] v) {
        Measured[] m = new Measured[v.length];
        for (int i = 0; i < v.length; i++) m[i] = new Measured(v[i], 1.0);
        return m;
    }

    private static UncertainResult call(String name, String output, double[] v) {
        Measured[] m = ones(v);
        if (name.equals("shift") || name.equals("rotate")) {
            UncertainMoments r = name.equals("shift")
                    ? Sections.shift(m[0], m[1], m[2], m[3], m[4], m[5]) : Sections.rotate(m[0], m[1], m[2], m[3]);
            return output.equals("ixx") ? r.ixx() : output.equals("iyy") ? r.iyy() : r.ixy();
        }
        return switch (name) {
            case "torsion_circle" -> Sections.torsionCircle(m[0]);
            case "torsion_hollow_circle" -> Sections.torsionHollowCircle(m[0], m[1]);
            case "torsion_ellipse" -> Sections.torsionEllipse(m[0], m[1]);
            case "torsion_equilateral_triangle" -> Sections.torsionEquilateralTriangle(m[0]);
            case "torsion_rectangle" -> Sections.torsionRectangle(m[0], m[1]);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    /** Replay the reference table: gradient and std_dev agree. */
    private static void reference(String file) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of(file))) {
            if (line.isEmpty() || line.startsWith("#")) continue;
            String[] f = line.split("\t");
            double[] v = parse(f[2]);
            double[] expected = parse(f[3]);
            UncertainResult r = call(f[0], f[1], v);
            double[] g = r.gradient();
            require(g.length == expected.length, line);
            double sum = 0;
            for (int i = 0; i < g.length; i++) {
                double tolerance = 1e-9 * Math.max(Math.abs(expected[i]), 1e-300);
                require(Math.abs(g[i] - expected[i]) <= tolerance, f[0] + " " + f[1] + " gradient " + i + ": " + g[i]);
                sum += expected[i] * expected[i];
            }
            require(Math.abs(r.stdDev() - Math.sqrt(sum)) <= 1e-9 * Math.sqrt(sum) + 1e-300, f[0] + " std_dev");
            count++;
        }
        require(count > 20, "table rows");
    }

    private static SectionsException failure(Runnable action) {
        try {
            action.run();
        } catch (SectionsException error) {
            return error;
        }
        throw new AssertionError("no exception");
    }

    /** Errors name the reason and the input; limits give the result with a warning. */
    private static void errorsAndWarnings() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            SectionsException e = failure(() -> new Measured(1.0, bad));
            require(e.kind == SectionsException.Kind.BAD_STD_DEV && e.getMessage().contains("std_dev"), "std_dev " + bad);
        }
        SectionsException e = failure(() -> Sections.torsionCircle(new Measured(-1.0, 0.1)));
        require(e.kind == SectionsException.Kind.INVALID_INPUT && e.field.equals("diameter"), "nominal outside range");
        try {
            Sections.torsionCirclePropagate(new double[] {1.0, 2.0}, new double[] {0.1, 0.1}, null);
            throw new AssertionError("array length check");
        } catch (IllegalArgumentException expected) {
            require(expected.getMessage().contains("torsion_circle"), "length message");
        }
    }

    private static void warnings() {
        UncertainResult r = Sections.torsionCircle(new Measured(1.0, 0.6));
        require(r.warnings().size() == 1 && r.warnings().get(0).contains("diameter"), "near_limit names the input");
        require(r.toString().contains("near_limit"), "toString shows warnings");
        require(r.isAvailable() && Double.isFinite(r.stdDev()), "full result");
        UncertainResult far = Sections.torsionCircle(new Measured(10.0, 0.1));
        require(far.warnings().isEmpty(), "no warning far from the limit");
        double[][] corr = {{1.0, 0.5}, {0.5, 1.0}};
        UncertainResult linked = Sections.torsionRectanglePropagate(new double[] {6.0, 4.0}, new double[] {0.1, 0.1}, corr);
        UncertainResult free = Sections.torsionRectanglePropagate(new double[] {6.0, 4.0}, new double[] {0.1, 0.1}, null);
        double[] g = free.gradient();
        double expected = Math.sqrt(0.01 * (g[0] * g[0] + g[1] * g[1] + 2 * 0.5 * g[0] * g[1]));
        require(Math.abs(linked.stdDev() - expected) <= 1e-12 * expected, "correlation");
    }

    /** Run the tests.
     * @param args the path of the reference table
     * @throws Exception if a test fails
     */
    public static void main(String[] args) throws Exception {
        plainCalls();
        reference(args.length > 0 ? args[0] : "tests/data/uncertain_reference.tsv");
        errorsAndWarnings();
        warnings();
        System.out.println("uncertain ok");
    }
}
