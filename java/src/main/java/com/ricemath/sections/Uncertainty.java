package com.ricemath.sections;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls of the C functions with the ending _propagate. */
final class Uncertainty {
    private static final System.Logger LOG = System.getLogger("com.ricemath.sections");
    private static final int NEAR_LIMIT = 1;
    private static final int UNAVAILABLE = 2;
    private Uncertainty() {}

    static double[] values(Measured[] in) {
        double[] v = new double[in.length];
        for (int i = 0; i < in.length; i++) v[i] = in[i].value();
        return v;
    }

    static double[] devs(Measured[] in) {
        double[] v = new double[in.length];
        for (int i = 0; i < in.length; i++) v[i] = in[i].stdDev();
        return v;
    }

    static UncertainResult[] run(String function, String[] names, int outputs, double[] value, double[] stdDev,
            double[][] corr) {
        int n = names.length;
        if (value.length != n || stdDev.length != n) {
            throw new IllegalArgumentException(function + " requires " + n + " values and " + n + " standard deviations");
        }
        for (double u : stdDev) new Measured(0.0, u); // same check as the constructor
        if (corr != null) {
            if (corr.length != n) throw new IllegalArgumentException("correlation matrix must be " + n + " x " + n);
            for (double[] row : corr) {
                if (row.length != n) throw new IllegalArgumentException("correlation matrix must be " + n + " x " + n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment pv = Native.copy(arena, value);
            MemorySegment ps = Native.copy(arena, stdDev);
            MemorySegment pc = MemorySegment.NULL;
            if (corr != null) {
                double[] flat = new double[n * n];
                for (int i = 0; i < n; i++) System.arraycopy(corr[i], 0, flat, i * n, n);
                pc = Native.copy(arena, flat);
            }
            MemorySegment outValue = arena.allocate(8L * outputs, 8);
            MemorySegment outStd = arena.allocate(8L * outputs, 8);
            MemorySegment outNote = arena.allocate(4L * outputs, 4);
            MemorySegment outGrad = arena.allocate(8L * outputs * n, 8);
            MemoryLayout[] types = new MemoryLayout[6];
            java.util.Arrays.fill(types, ValueLayout.ADDRESS);
            Native.calculate(function + "_propagate", arena, outGrad, types,
                    new Object[] {pv, ps, pc, outValue, outStd, outNote});
            UncertainResult[] result = new UncertainResult[outputs];
            for (int o = 0; o < outputs; o++) {
                double[] grad = new double[n];
                for (int i = 0; i < n; i++) grad[i] = outGrad.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) o * n + i);
                int note = outNote.getAtIndex(ValueLayout.JAVA_INT, o);
                List<String> warnings = new ArrayList<>();
                String reason = null;
                int kind = note & 255;
                int position = note >>> 8;
                if (kind == NEAR_LIMIT) {
                    String text = Native.string("note_text", note);
                    warnings.add("near_limit" + (position > 0 && position <= n ? ": input " + names[position - 1] : "")
                            + ": " + text);
                } else if (kind == UNAVAILABLE) {
                    reason = Native.string("note_text", note);
                }
                result[o] = new UncertainResult(outValue.getAtIndex(ValueLayout.JAVA_DOUBLE, o),
                        outStd.getAtIndex(ValueLayout.JAVA_DOUBLE, o), reason, grad, warnings);
            }
            boolean any = false;
            for (UncertainResult r : result) any |= r.isAvailable();
            if (!any) {
                throw new SectionsException(SectionsException.Kind.UNAVAILABLE, function, result[0].reason());
            }
            List<String> all = new ArrayList<>();
            for (UncertainResult r : result) for (String w : r.warnings()) if (!all.contains(w)) all.add(w);
            if (!all.isEmpty()) LOG.log(System.Logger.Level.WARNING, function + ": " + String.join("; ", all));
            return result;
        }
    }

    static UncertainResult one(String function, String[] names, double[] v, double[] s, double[][] corr) {
        return run(function, names, 1, v, s, corr)[0];
    }

    static UncertainMoments three(String function, String[] names, double[] v, double[] s, double[][] corr) {
        UncertainResult[] r = run(function, names, 3, v, s, corr);
        return new UncertainMoments(r[0], r[1], r[2]);
    }
}
