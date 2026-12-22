package com.ricemath.sections;

/** Plain Java binding tests. */
public final class BindingTest {
    private BindingTest() {}
    /** Run the binding checks.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Sections.rectangle(2.0, 3.0).area() != 6.0) {
            throw new AssertionError("rectangle area");
        }
    }
}
