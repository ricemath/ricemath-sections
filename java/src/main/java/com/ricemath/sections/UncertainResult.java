package com.ricemath.sections;

import java.util.List;

/** One output of an uncertain call, with its gradient and warnings.
 * The value has the same bits as the plain result.
 */
public final class UncertainResult {
    private final double value;
    private final double stdDev;
    private final String unavailableReason;
    private final double[] gradient;
    private final List<String> warnings;

    UncertainResult(double value, double stdDev, String unavailableReason, double[] gradient, List<String> warnings) {
        this.value = value;
        this.stdDev = stdDev;
        this.unavailableReason = unavailableReason;
        this.gradient = gradient.clone();
        this.warnings = List.copyOf(warnings);
    }

    /** Test whether this output is available.
     * @return false if the output is unavailable (a jump); then {@link #reason()} tells why
     */
    public boolean isAvailable() { return unavailableReason == null; }

    /** Get the value.
     * @return the value, with the same bits as the plain result
     * @throws SectionsException of kind UNAVAILABLE if the output is unavailable
     */
    public double value() { check(); return value; }

    /** Get the standard deviation.
     * @return the standard deviation, in the unit of the value
     * @throws SectionsException of kind UNAVAILABLE if the output is unavailable
     */
    public double stdDev() { check(); return stdDev; }

    /** Get the partial derivatives, one for each input in the order of the plain function.
     * An exact input has its derivative too.
     * @return a copy of the gradient
     */
    public double[] gradient() { return gradient.clone(); }

    /** Get the warnings (near_limit), each naming an input.
     * @return the warnings, empty if none
     */
    public List<String> warnings() { return warnings; }

    /** Get the reason why the output is unavailable.
     * @return the reason, or null if the output is available
     */
    public String reason() { return unavailableReason; }

    private void check() {
        if (unavailableReason != null) {
            throw new SectionsException(SectionsException.Kind.UNAVAILABLE, "output", unavailableReason);
        }
    }

    @Override public String toString() {
        String text = unavailableReason != null ? "unavailable (" + unavailableReason + ")" : value + " +/- " + stdDev;
        return warnings.isEmpty() ? text : text + " " + warnings;
    }
}
