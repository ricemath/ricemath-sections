package com.ricemath.sections;

/** A measured number: a value and its standard deviation, in the unit of the value.
 * For a temperature the standard deviation is a difference. A standard deviation of 0 is an exact input.
 * @param value the nominal value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation.
     * @throws SectionsException of kind BAD_STD_DEV if stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new SectionsException(SectionsException.Kind.BAD_STD_DEV, "std_dev",
                    "std_dev must be finite and not negative, found " + stdDev);
        }
    }

    /** Make an exact input (standard deviation 0).
     * @param value the exact value
     * @return the measured number
     */
    public static Measured exact(double value) { return new Measured(value, 0.0); }
}
