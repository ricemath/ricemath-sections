package com.ricemath.sections;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Geometric section properties through the C library. Lengths use one caller-selected unit;
 * areas use its square, moduli its cube and moments its fourth power. Angles are radians.
 * All results own their values. Each calculation uses a confined arena.
 */
public final class Sections {
    private Sections() {}
    /** Copied section result.
     * @param area area value in the units described above
     * @param cx cx value in the units described above
     * @param cy cy value in the units described above
     * @param ixx ixx value in the units described above
     * @param iyy iyy value in the units described above
     * @param ixy ixy value in the units described above
     * @param polar polar value in the units described above
     * @param i1 i1 value in the units described above
     * @param i2 i2 value in the units described above
     * @param theta theta value in the units described above
     * @param rx rx value in the units described above
     * @param ry ry value in the units described above
     * @param r1 r1 value in the units described above
     * @param r2 r2 value in the units described above
     * @param cLeft cLeft value in the units described above
     * @param cRight cRight value in the units described above
     * @param cBottom cBottom value in the units described above
     * @param cTop cTop value in the units described above
     * @param zxBottom zxBottom value in the units described above
     * @param zxTop zxTop value in the units described above
     * @param zyLeft zyLeft value in the units described above
     * @param zyRight zyRight value in the units described above
     * @param zpx zpx value in the units described above
     * @param zpy zpy value in the units described above
     */
    public record Section(double area, double cx, double cy, double ixx, double iyy, double ixy, double polar, double i1, double i2, double theta, double rx, double ry, double r1, double r2, double cLeft, double cRight, double cBottom, double cTop, double zxBottom, double zxTop, double zyLeft, double zyRight, double zpx, double zpy) {}

    /** Copied section result.
     * @param area area value in the units described above
     * @param cx cx value in the units described above
     * @param cy cy value in the units described above
     * @param ixx ixx value in the units described above
     * @param iyy iyy value in the units described above
     * @param ixy ixy value in the units described above
     * @param polar polar value in the units described above
     * @param i1 i1 value in the units described above
     * @param i2 i2 value in the units described above
     * @param theta theta value in the units described above
     * @param rx rx value in the units described above
     * @param ry ry value in the units described above
     * @param r1 r1 value in the units described above
     * @param r2 r2 value in the units described above
     * @param cLeft cLeft value in the units described above
     * @param cRight cRight value in the units described above
     * @param cBottom cBottom value in the units described above
     * @param cTop cTop value in the units described above
     * @param zxBottom zxBottom value in the units described above
     * @param zxTop zxTop value in the units described above
     * @param zyLeft zyLeft value in the units described above
     * @param zyRight zyRight value in the units described above
     * @param zpx zpx value in the units described above
     * @param zpy zpy value in the units described above
     */
    public record SectionF32(float area, float cx, float cy, float ixx, float iyy, float ixy, float polar, float i1, float i2, float theta, float rx, float ry, float r1, float r2, float cLeft, float cRight, float cBottom, float cTop, float zxBottom, float zxTop, float zyLeft, float zyRight, float zpx, float zpy) {}

    /** Copied plastic result.
     * @param zpx zpx value in the units described above
     * @param zpy zpy value in the units described above
     * @param xPna xPna value in the units described above
     * @param yPna yPna value in the units described above
     */
    public record Plastic(double zpx, double zpy, double xPna, double yPna) {}

    /** Copied plastic result.
     * @param zpx zpx value in the units described above
     * @param zpy zpy value in the units described above
     * @param xPna xPna value in the units described above
     * @param yPna yPna value in the units described above
     */
    public record PlasticF32(float zpx, float zpy, float xPna, float yPna) {}

    /** Copied moments result.
     * @param ixx ixx value in the units described above
     * @param iyy iyy value in the units described above
     * @param ixy ixy value in the units described above
     */
    public record Moments(double ixx, double iyy, double ixy) {}

    /** Copied moments result.
     * @param ixx ixx value in the units described above
     * @param iyy iyy value in the units described above
     * @param ixy ixy value in the units described above
     */
    public record MomentsF32(float ixx, float iyy, float ixy) {}

    /** Copied principal result.
     * @param i1 i1 value in the units described above
     * @param i2 i2 value in the units described above
     * @param theta theta value in the units described above
     */
    public record Principal(double i1, double i2, double theta) {}

    /** Copied principal result.
     * @param i1 i1 value in the units described above
     * @param i2 i2 value in the units described above
     * @param theta theta value in the units described above
     */
    public record PrincipalF32(float i1, float i2, float theta) {}

    /** Copied shear-area result.
     * @param asy asy value in the units described above
     * @param asz asz value in the units described above
     * @param ky ky value in the units described above
     * @param kz kz value in the units described above
     */
    public record ShearAreas(double asy, double asz, double ky, double kz) {}

    /** Copied shear-area result.
     * @param asy asy value in the units described above
     * @param asz asz value in the units described above
     * @param ky ky value in the units described above
     * @param kz kz value in the units described above
     */
    public record ShearAreasF32(float asy, float asz, float ky, float kz) {}

    /** Copied point result.
     * @param x x value in the units described above
     * @param y y value in the units described above
     */
    public record Point(double x, double y) {}

    /** Copied point result.
     * @param x x value in the units described above
     * @param y y value in the units described above
     */
    public record PointF32(float x, float y) {}

    /** A composite part; params follow the selected shape's argument order.
     * @param shape shape identifier, as in the C header
     * @param params up to six dimensions, padded with zeros
     * @param dx horizontal translation
     * @param dy vertical translation
     * @param angle rotation in radians
     * @param weight signed area multiplier
     */
    public record Part(int shape, double[] params, double dx, double dy, double angle, double weight) {
        /** Copy and pad dimensions. */
        public Part {
            if (params.length > 6) throw new IllegalArgumentException("at most six shape parameters");
            params = java.util.Arrays.copyOf(params, 6);
        }
        /** Return a copy of the dimensions.
         * @return the six dimensions
         */
        @Override public double[] params() { return params.clone(); }
    }
    /** A composite part; params follow the selected shape's argument order.
     * @param shape shape identifier, as in the C header
     * @param params up to six dimensions, padded with zeros
     * @param dx horizontal translation
     * @param dy vertical translation
     * @param angle rotation in radians
     * @param weight signed area multiplier
     */
    public record PartF32(int shape, float[] params, float dx, float dy, float angle, float weight) {
        /** Copy and pad dimensions. */
        public PartF32 {
            if (params.length > 6) throw new IllegalArgumentException("at most six shape parameters");
            params = java.util.Arrays.copyOf(params, 6);
        }
        /** Return a copy of the dimensions.
         * @return the six dimensions
         */
        @Override public float[] params() { return params.clone(); }
    }
    /** Composite shape identifier for rectangle. */
    public static final int SHAPE_RECTANGLE = 0;
    /** Composite shape identifier for circle. */
    public static final int SHAPE_CIRCLE = 1;
    /** Composite shape identifier for hollow circle. */
    public static final int SHAPE_HOLLOW_CIRCLE = 2;
    /** Composite shape identifier for hollow rectangle. */
    public static final int SHAPE_HOLLOW_RECTANGLE = 3;
    /** Composite shape identifier for ellipse. */
    public static final int SHAPE_ELLIPSE = 4;
    /** Composite shape identifier for hollow ellipse. */
    public static final int SHAPE_HOLLOW_ELLIPSE = 5;
    /** Composite shape identifier for triangle. */
    public static final int SHAPE_TRIANGLE = 6;
    /** Composite shape identifier for trapezoid. */
    public static final int SHAPE_TRAPEZOID = 7;
    /** Composite shape identifier for regular polygon. */
    public static final int SHAPE_REGULAR_POLYGON = 8;
    /** Composite shape identifier for circular sector. */
    public static final int SHAPE_CIRCULAR_SECTOR = 9;
    /** Composite shape identifier for circular segment. */
    public static final int SHAPE_CIRCULAR_SEGMENT = 10;
    /** Composite shape identifier for semicircle. */
    public static final int SHAPE_SEMICIRCLE = 11;
    /** Composite shape identifier for i shape. */
    public static final int SHAPE_I_SHAPE = 12;
    /** Composite shape identifier for i shape symmetric. */
    public static final int SHAPE_I_SHAPE_SYMMETRIC = 13;
    /** Composite shape identifier for channel. */
    public static final int SHAPE_CHANNEL = 14;
    /** Composite shape identifier for tee. */
    public static final int SHAPE_TEE = 15;
    /** Composite shape identifier for angle. */
    public static final int SHAPE_ANGLE = 16;
    /** Composite shape identifier for angle equal. */
    public static final int SHAPE_ANGLE_EQUAL = 17;
    /** Composite shape identifier for z shape. */
    public static final int SHAPE_Z_SHAPE = 18;

    /** Call {@code rm_sections_rectangle}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section rectangle(double width, double height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("rectangle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_rectangle_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 rectangle(float width, float height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("rectangle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_circle}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section circle(double diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("circle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE}, new Object[] {diameter});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_circle_f32}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 circle(float diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("circle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT}, new Object[] {diameter});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_hollow_circle}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section hollowCircle(double diameter, double thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("hollow_circle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {diameter, thickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_hollow_circle_f32}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 hollowCircle(float diameter, float thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("hollow_circle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {diameter, thickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_hollow_rectangle}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section hollowRectangle(double width, double height, double thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("hollow_rectangle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height, thickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_hollow_rectangle_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 hollowRectangle(float width, float height, float thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("hollow_rectangle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height, thickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_hollow_rectangle_rounded}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param outerRadius outerRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section hollowRectangleRounded(double width, double height, double thickness, double outerRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("hollow_rectangle_rounded", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height, thickness, outerRadius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_hollow_rectangle_rounded_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param outerRadius outerRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 hollowRectangleRounded(float width, float height, float thickness, float outerRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("hollow_rectangle_rounded_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height, thickness, outerRadius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_ellipse}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section ellipse(double width, double height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("ellipse", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_ellipse_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 ellipse(float width, float height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("ellipse_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_hollow_ellipse}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param innerWidth innerWidth input; lengths in one unit and angles in radians
     * @param innerHeight innerHeight input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section hollowEllipse(double width, double height, double innerWidth, double innerHeight) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("hollow_ellipse", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height, innerWidth, innerHeight});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_hollow_ellipse_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param innerWidth innerWidth input; lengths in one unit and angles in radians
     * @param innerHeight innerHeight input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 hollowEllipse(float width, float height, float innerWidth, float innerHeight) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("hollow_ellipse_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height, innerWidth, innerHeight});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_triangle}.
     * @param base base input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param apexOffset apexOffset input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section triangle(double base, double height, double apexOffset) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("triangle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {base, height, apexOffset});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_triangle_f32}.
     * @param base base input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param apexOffset apexOffset input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 triangle(float base, float height, float apexOffset) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("triangle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {base, height, apexOffset});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_trapezoid}.
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section trapezoid(double bottomWidth, double topWidth, double height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("trapezoid", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {bottomWidth, topWidth, height});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_trapezoid_f32}.
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 trapezoid(float bottomWidth, float topWidth, float height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("trapezoid_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {bottomWidth, topWidth, height});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_regular_polygon}.
     * @param sides sides input; lengths in one unit and angles in radians
     * @param circumradius circumradius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section regularPolygon(int sides, double circumradius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("regular_polygon", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE}, new Object[] {sides, circumradius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_regular_polygon_f32}.
     * @param sides sides input; lengths in one unit and angles in radians
     * @param circumradius circumradius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 regularPolygon(int sides, float circumradius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("regular_polygon_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT}, new Object[] {sides, circumradius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_circular_sector}.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section circularSector(double radius, double halfAngle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("circular_sector", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {radius, halfAngle});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_circular_sector_f32}.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 circularSector(float radius, float halfAngle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("circular_sector_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {radius, halfAngle});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_circular_segment}.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section circularSegment(double radius, double halfAngle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("circular_segment", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {radius, halfAngle});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_circular_segment_f32}.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 circularSegment(float radius, float halfAngle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("circular_segment_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {radius, halfAngle});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_semicircle}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section semicircle(double diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("semicircle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE}, new Object[] {diameter});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_semicircle_f32}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 semicircle(float diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("semicircle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT}, new Object[] {diameter});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_i_shape}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param topThickness topThickness input; lengths in one unit and angles in radians
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param bottomThickness bottomThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section iShape(double depth, double topWidth, double topThickness, double bottomWidth, double bottomThickness, double webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("i_shape", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_i_shape_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param topThickness topThickness input; lengths in one unit and angles in radians
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param bottomThickness bottomThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 iShape(float depth, float topWidth, float topThickness, float bottomWidth, float bottomThickness, float webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("i_shape_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section iShapeSymmetric(double depth, double flangeWidth, double flangeThickness, double webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("i_shape_symmetric", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 iShapeSymmetric(float depth, float flangeWidth, float flangeThickness, float webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("i_shape_symmetric_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric_filleted}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section iShapeSymmetricFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("i_shape_symmetric_filleted", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric_filleted_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 iShapeSymmetricFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("i_shape_symmetric_filleted_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_channel_filleted}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section channelFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("channel_filleted", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_channel_filleted_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 channelFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("channel_filleted_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_tee_filleted}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section teeFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("tee_filleted", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_tee_filleted_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 teeFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("tee_filleted_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, rootRadius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_angle_filleted}.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section angleFilleted(double legX, double legY, double thickness, double rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("angle_filleted", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {legX, legY, thickness, rootRadius});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_angle_filleted_f32}.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 angleFilleted(float legX, float legY, float thickness, float rootRadius) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("angle_filleted_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {legX, legY, thickness, rootRadius});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric_tapered}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section iShapeSymmetricTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("i_shape_symmetric_tapered", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, slope});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_i_shape_symmetric_tapered_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 iShapeSymmetricTapered(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("i_shape_symmetric_tapered_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, slope});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_channel_tapered}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section channelTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("channel_tapered", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, slope});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_channel_tapered_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 channelTapered(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("channel_tapered_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness, slope});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_channel}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section channel(double depth, double flangeWidth, double flangeThickness, double webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("channel", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_channel_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 channel(float depth, float flangeWidth, float flangeThickness, float webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("channel_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_tee}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section tee(double depth, double flangeWidth, double flangeThickness, double webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("tee", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_tee_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 tee(float depth, float flangeWidth, float flangeThickness, float webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("tee_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_angle}.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section angle(double legX, double legY, double thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("angle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {legX, legY, thickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_angle_f32}.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 angle(float legX, float legY, float thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("angle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {legX, legY, thickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_angle_equal}.
     * @param leg leg input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section angleEqual(double leg, double thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("angle_equal", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {leg, thickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_angle_equal_f32}.
     * @param leg leg input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 angleEqual(float leg, float thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("angle_equal_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {leg, thickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_z_shape}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section zShape(double depth, double flangeWidth, double flangeThickness, double webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("z_shape", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_z_shape_f32}.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 zShape(float depth, float flangeWidth, float flangeThickness, float webThickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("z_shape_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {depth, flangeWidth, flangeThickness, webThickness});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_polygon}.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section polygon(double[] xy) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(xy.length, 2, "xy");
            MemorySegment xyMemory = Native.copy(arena, xy);
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("polygon", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {xyMemory, Native.size(xy.length / 2)});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_polygon_plastic}.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Plastic polygonPlastic(double[] xy) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(xy.length, 2, "xy");
            MemorySegment xyMemory = Native.copy(arena, xy);
            MemorySegment out = arena.allocate(32, 8);
            Native.calculate("polygon_plastic", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {xyMemory, Native.size(xy.length / 2)});
            return new Plastic(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }

    /** Call {@code rm_sections_composite}.
     * @param parts parts input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Section composite(Part[] parts) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment partsMemory = parts(arena, parts);
            MemorySegment out = arena.allocate(192, 8);
            Native.calculate("composite", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {partsMemory, Native.size(parts.length / 1)});
            return new Section(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24), out.get(ValueLayout.JAVA_DOUBLE, 32), out.get(ValueLayout.JAVA_DOUBLE, 40), out.get(ValueLayout.JAVA_DOUBLE, 48), out.get(ValueLayout.JAVA_DOUBLE, 56), out.get(ValueLayout.JAVA_DOUBLE, 64), out.get(ValueLayout.JAVA_DOUBLE, 72), out.get(ValueLayout.JAVA_DOUBLE, 80), out.get(ValueLayout.JAVA_DOUBLE, 88), out.get(ValueLayout.JAVA_DOUBLE, 96), out.get(ValueLayout.JAVA_DOUBLE, 104), out.get(ValueLayout.JAVA_DOUBLE, 112), out.get(ValueLayout.JAVA_DOUBLE, 120), out.get(ValueLayout.JAVA_DOUBLE, 128), out.get(ValueLayout.JAVA_DOUBLE, 136), out.get(ValueLayout.JAVA_DOUBLE, 144), out.get(ValueLayout.JAVA_DOUBLE, 152), out.get(ValueLayout.JAVA_DOUBLE, 160), out.get(ValueLayout.JAVA_DOUBLE, 168), out.get(ValueLayout.JAVA_DOUBLE, 176), out.get(ValueLayout.JAVA_DOUBLE, 184));
        }
    }

    /** Call {@code rm_sections_polygon_f32}.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 polygon(float[] xy) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(xy.length, 2, "xy");
            MemorySegment xyMemory = Native.copy(arena, xy);
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("polygon_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {xyMemory, Native.size(xy.length / 2)});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_polygon_plastic_f32}.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static PlasticF32 polygonPlastic(float[] xy) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(xy.length, 2, "xy");
            MemorySegment xyMemory = Native.copy(arena, xy);
            MemorySegment out = arena.allocate(16, 4);
            Native.calculate("polygon_plastic_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {xyMemory, Native.size(xy.length / 2)});
            return new PlasticF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }

    /** Call {@code rm_sections_composite_f32}.
     * @param parts parts input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static SectionF32 composite(PartF32[] parts) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment partsMemory = parts(arena, parts);
            MemorySegment out = arena.allocate(96, 4);
            Native.calculate("composite_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {partsMemory, Native.size(parts.length / 1)});
            return new SectionF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12), out.get(ValueLayout.JAVA_FLOAT, 16), out.get(ValueLayout.JAVA_FLOAT, 20), out.get(ValueLayout.JAVA_FLOAT, 24), out.get(ValueLayout.JAVA_FLOAT, 28), out.get(ValueLayout.JAVA_FLOAT, 32), out.get(ValueLayout.JAVA_FLOAT, 36), out.get(ValueLayout.JAVA_FLOAT, 40), out.get(ValueLayout.JAVA_FLOAT, 44), out.get(ValueLayout.JAVA_FLOAT, 48), out.get(ValueLayout.JAVA_FLOAT, 52), out.get(ValueLayout.JAVA_FLOAT, 56), out.get(ValueLayout.JAVA_FLOAT, 60), out.get(ValueLayout.JAVA_FLOAT, 64), out.get(ValueLayout.JAVA_FLOAT, 68), out.get(ValueLayout.JAVA_FLOAT, 72), out.get(ValueLayout.JAVA_FLOAT, 76), out.get(ValueLayout.JAVA_FLOAT, 80), out.get(ValueLayout.JAVA_FLOAT, 84), out.get(ValueLayout.JAVA_FLOAT, 88), out.get(ValueLayout.JAVA_FLOAT, 92));
        }
    }

    /** Call {@code rm_sections_torsion_circle}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionCircle(double diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_circle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE}, new Object[] {diameter});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_circle_f32}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionCircle(float diameter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_circle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT}, new Object[] {diameter});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_hollow_circle}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionHollowCircle(double diameter, double thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_hollow_circle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {diameter, thickness});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_hollow_circle_f32}.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionHollowCircle(float diameter, float thickness) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_hollow_circle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {diameter, thickness});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_ellipse}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionEllipse(double width, double height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_ellipse", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_ellipse_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionEllipse(float width, float height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_ellipse_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_equilateral_triangle}.
     * @param side side input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionEquilateralTriangle(double side) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_equilateral_triangle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE}, new Object[] {side});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_equilateral_triangle_f32}.
     * @param side side input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionEquilateralTriangle(float side) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_equilateral_triangle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT}, new Object[] {side});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_rectangle}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionRectangle(double width, double height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_rectangle", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {width, height});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_rectangle_f32}.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionRectangle(float width, float height) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_rectangle_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {width, height});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_thin_wall_closed}.
     * @param enclosedArea enclosedArea input; lengths in one unit and angles in radians
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionThinWallClosed(double enclosedArea, double[] segments) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(segments.length, 2, "segments");
            MemorySegment segmentsMemory = Native.copy(arena, segments);
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_thin_wall_closed", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {enclosedArea, segmentsMemory, Native.size(segments.length / 2)});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_thin_wall_open_approx}.
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double torsionThinWallOpenApprox(double[] segments) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(segments.length, 2, "segments");
            MemorySegment segmentsMemory = Native.copy(arena, segments);
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("torsion_thin_wall_open_approx", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {segmentsMemory, Native.size(segments.length / 2)});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_torsion_thin_wall_closed_f32}.
     * @param enclosedArea enclosedArea input; lengths in one unit and angles in radians
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionThinWallClosed(float enclosedArea, float[] segments) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(segments.length, 2, "segments");
            MemorySegment segmentsMemory = Native.copy(arena, segments);
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_thin_wall_closed_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {enclosedArea, segmentsMemory, Native.size(segments.length / 2)});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_torsion_thin_wall_open_approx_f32}.
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float torsionThinWallOpenApprox(float[] segments) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(segments.length, 2, "segments");
            MemorySegment segmentsMemory = Native.copy(arena, segments);
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("torsion_thin_wall_open_approx_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE}, new Object[] {segmentsMemory, Native.size(segments.length / 2)});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_fem_torsion_constant}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double femTorsionConstant(double[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("fem_torsion_constant", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_fem_warping_constant}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied warping constant in length to the sixth power
     * @throws SectionsException if the C library rejects the input
     */
    public static double femWarpingConstant(double[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(8, 8);
            Native.calculate("fem_warping_constant", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /** Call {@code rm_sections_fem_shear_centre}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Point femShearCentre(double[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(16, 8);
            Native.calculate("fem_shear_centre", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return new Point(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /** Call {@code rm_sections_fem_shear_areas_pilkey}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static ShearAreas femShearAreasPilkey(double[] nodes, long[] triangles, double poissonRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(32, 8);
            Native.calculate("fem_shear_areas_pilkey", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_DOUBLE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3), poissonRatio});
            return new ShearAreas(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }

    /** Call {@code rm_sections_fem_shear_areas_cowper}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static ShearAreas femShearAreasCowper(double[] nodes, long[] triangles, double poissonRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(32, 8);
            Native.calculate("fem_shear_areas_cowper", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_DOUBLE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3), poissonRatio});
            return new ShearAreas(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }

    /** Call {@code rm_sections_fem_torsion_constant_f32}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float femTorsionConstant(float[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("fem_torsion_constant_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_fem_warping_constant_f32}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied warping constant in length to the sixth power
     * @throws SectionsException if the C library rejects the input
     */
    public static float femWarpingConstant(float[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(4, 4);
            Native.calculate("fem_warping_constant_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /** Call {@code rm_sections_fem_shear_centre_f32}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static PointF32 femShearCentre(float[] nodes, long[] triangles) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(8, 4);
            Native.calculate("fem_shear_centre_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3)});
            return new PointF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /** Call {@code rm_sections_fem_shear_areas_pilkey_f32}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static ShearAreasF32 femShearAreasPilkey(float[] nodes, long[] triangles, float poissonRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(16, 4);
            Native.calculate("fem_shear_areas_pilkey_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_FLOAT}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3), poissonRatio});
            return new ShearAreasF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }

    /** Call {@code rm_sections_fem_shear_areas_cowper_f32}.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static ShearAreasF32 femShearAreasCowper(float[] nodes, long[] triangles, float poissonRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Native.multiple(nodes.length, 2, "nodes");
            MemorySegment nodesMemory = Native.copy(arena, nodes);
            Native.multiple(triangles.length, 3, "triangles");
            MemorySegment trianglesMemory = Native.copy(arena, triangles);
            MemorySegment out = arena.allocate(16, 4);
            Native.calculate("fem_shear_areas_cowper_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.ADDRESS, Native.SIZE, ValueLayout.ADDRESS, Native.SIZE, ValueLayout.JAVA_FLOAT}, new Object[] {nodesMemory, Native.size(nodes.length / 2), trianglesMemory, Native.size(triangles.length / 3), poissonRatio});
            return new ShearAreasF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }

    /** Call {@code rm_sections_shift}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param area area input; lengths in one unit and angles in radians
     * @param dx dx input; lengths in one unit and angles in radians
     * @param dy dy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Moments shift(double ixx, double iyy, double ixy, double area, double dx, double dy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            Native.calculate("shift", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {ixx, iyy, ixy, area, dx, dy});
            return new Moments(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Call {@code rm_sections_rotate}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param angle angle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Moments rotate(double ixx, double iyy, double ixy, double angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            Native.calculate("rotate", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {ixx, iyy, ixy, angle});
            return new Moments(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Call {@code rm_sections_principal}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static Principal principal(double ixx, double iyy, double ixy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            Native.calculate("principal", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE}, new Object[] {ixx, iyy, ixy});
            return new Principal(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /** Call {@code rm_sections_shift_f32}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param area area input; lengths in one unit and angles in radians
     * @param dx dx input; lengths in one unit and angles in radians
     * @param dy dy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static MomentsF32 shift(float ixx, float iyy, float ixy, float area, float dx, float dy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            Native.calculate("shift_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {ixx, iyy, ixy, area, dx, dy});
            return new MomentsF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Call {@code rm_sections_rotate_f32}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param angle angle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static MomentsF32 rotate(float ixx, float iyy, float ixy, float angle) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            Native.calculate("rotate_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {ixx, iyy, ixy, angle});
            return new MomentsF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /** Call {@code rm_sections_principal_f32}.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     */
    public static PrincipalF32 principal(float ixx, float iyy, float ixy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            Native.calculate("principal_f32", arena, out, new java.lang.foreign.MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT}, new Object[] {ixx, iyy, ixy});
            return new PrincipalF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    private static MemorySegment parts(Arena arena, Part[] parts) {
        MemorySegment memory = arena.allocate(Math.max(1L, (long) parts.length * 88), 8);
        for (int i = 0; i < parts.length; i++) {
            Part part = java.util.Objects.requireNonNull(parts[i]);
            long start = (long) i * 88;
            memory.set(ValueLayout.JAVA_INT, start, part.shape());
            double[] values = part.params();
            for (int j = 0; j < 6; j++) memory.set(ValueLayout.JAVA_DOUBLE, start + 8 + (long) j * 8, values[j]);
            memory.set(ValueLayout.JAVA_DOUBLE, start + 56, part.dx());
            memory.set(ValueLayout.JAVA_DOUBLE, start + 64, part.dy());
            memory.set(ValueLayout.JAVA_DOUBLE, start + 72, part.angle());
            memory.set(ValueLayout.JAVA_DOUBLE, start + 80, part.weight());
        }
        return memory;
    }

    private static MemorySegment parts(Arena arena, PartF32[] parts) {
        MemorySegment memory = arena.allocate(Math.max(1L, (long) parts.length * 44), 4);
        for (int i = 0; i < parts.length; i++) {
            PartF32 part = java.util.Objects.requireNonNull(parts[i]);
            long start = (long) i * 44;
            memory.set(ValueLayout.JAVA_INT, start, part.shape());
            float[] values = part.params();
            for (int j = 0; j < 6; j++) memory.set(ValueLayout.JAVA_FLOAT, start + 4 + (long) j * 4, values[j]);
            memory.set(ValueLayout.JAVA_FLOAT, start + 28, part.dx());
            memory.set(ValueLayout.JAVA_FLOAT, start + 32, part.dy());
            memory.set(ValueLayout.JAVA_FLOAT, start + 36, part.angle());
            memory.set(ValueLayout.JAVA_FLOAT, start + 40, part.weight());
        }
        return memory;
    }

    /** Decode a C code into an error kind.
     * @param code encoded C code
     * @return error kind
     */
    public static SectionsException.Kind errorKind(int code) {
        return SectionsException.Kind.fromCode(Native.integer("error_kind", code));
    }
    /** Get a C error kind name.
     * @param code encoded C code
     * @return static error name, copied to Java
     */
    public static String errorKindName(int code) { return Native.string("error_kind_name", code); }
    /** Get a C status name.
     * @param status encoded C status
     * @return status name, copied to Java
     */
    public static String statusName(int status) { return Native.string("status_name", status); }
    /** Get the native library version.
     * @return version string
     */
    public static String version() { return Native.string("version"); }

    // Numbers with an uncertainty. The plain methods above do not change.
    /** Call {@code rm_sections_torsion_circle_propagate} with one measured number for each input, in the order of the plain method.
     * @param diameter measured diameter (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionCircle(Measured diameter) {
        Measured[] in = {diameter};
        return Uncertainty.one("torsion_circle", new String[] {"diameter"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_torsion_circle_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionCirclePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.one("torsion_circle", new String[] {"diameter"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_torsion_hollow_circle_propagate} with one measured number for each input, in the order of the plain method.
     * @param diameter measured diameter (value and standard deviation)
     * @param thickness measured thickness (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionHollowCircle(Measured diameter, Measured thickness) {
        Measured[] in = {diameter, thickness};
        return Uncertainty.one("torsion_hollow_circle", new String[] {"diameter", "thickness"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_torsion_hollow_circle_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionHollowCirclePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.one("torsion_hollow_circle", new String[] {"diameter", "thickness"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_torsion_ellipse_propagate} with one measured number for each input, in the order of the plain method.
     * @param width measured width (value and standard deviation)
     * @param height measured height (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionEllipse(Measured width, Measured height) {
        Measured[] in = {width, height};
        return Uncertainty.one("torsion_ellipse", new String[] {"width", "height"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_torsion_ellipse_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionEllipsePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.one("torsion_ellipse", new String[] {"width", "height"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_torsion_equilateral_triangle_propagate} with one measured number for each input, in the order of the plain method.
     * @param side measured side (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionEquilateralTriangle(Measured side) {
        Measured[] in = {side};
        return Uncertainty.one("torsion_equilateral_triangle", new String[] {"side"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_torsion_equilateral_triangle_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionEquilateralTrianglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.one("torsion_equilateral_triangle", new String[] {"side"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_torsion_rectangle_propagate} with one measured number for each input, in the order of the plain method.
     * @param width measured width (value and standard deviation)
     * @param height measured height (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionRectangle(Measured width, Measured height) {
        Measured[] in = {width, height};
        return Uncertainty.one("torsion_rectangle", new String[] {"width", "height"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_torsion_rectangle_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainResult torsionRectanglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.one("torsion_rectangle", new String[] {"width", "height"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_shift_propagate} with one measured number for each input, in the order of the plain method.
     * @param ixx measured ixx (value and standard deviation)
     * @param iyy measured iyy (value and standard deviation)
     * @param ixy measured ixy (value and standard deviation)
     * @param area measured area (value and standard deviation)
     * @param dx measured dx (value and standard deviation)
     * @param dy measured dy (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainMoments shift(Measured ixx, Measured iyy, Measured ixy, Measured area, Measured dx, Measured dy) {
        Measured[] in = {ixx, iyy, ixy, area, dx, dy};
        return Uncertainty.three("shift", new String[] {"ixx", "iyy", "ixy", "area", "dx", "dy"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_shift_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainMoments shiftPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.three("shift", new String[] {"ixx", "iyy", "ixy", "area", "dx", "dy"}, value, stdDev, corr);
    }

    /** Call {@code rm_sections_rotate_propagate} with one measured number for each input, in the order of the plain method.
     * @param ixx measured ixx (value and standard deviation)
     * @param iyy measured iyy (value and standard deviation)
     * @param ixy measured ixy (value and standard deviation)
     * @param angle measured angle (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainMoments rotate(Measured ixx, Measured iyy, Measured ixy, Measured angle) {
        Measured[] in = {ixx, iyy, ixy, angle};
        return Uncertainty.three("rotate", new String[] {"ixx", "iyy", "ixy", "angle"}, Uncertainty.values(in), Uncertainty.devs(in), null);
    }

    /** Call {@code rm_sections_rotate_propagate} with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     */
    public static UncertainMoments rotatePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Uncertainty.three("rotate", new String[] {"ixx", "iyy", "ixy", "angle"}, value, stdDev, corr);
    }
}
