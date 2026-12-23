package com.ricemath.sections;

import java.util.ArrayList;
import java.util.List;

/** Uncertain moments result of {@code shift} and {@code rotate}.
 * @param ixx the ixx output
 * @param iyy the iyy output
 * @param ixy the ixy output
 */
public record UncertainMoments(UncertainResult ixx, UncertainResult iyy, UncertainResult ixy) {
    /** Get the warnings of all outputs, without repeats.
     * @return the warnings, empty if none
     */
    public List<String> warnings() {
        List<String> all = new ArrayList<>();
        for (UncertainResult r : List.of(ixx, iyy, ixy)) {
            for (String w : r.warnings()) if (!all.contains(w)) all.add(w);
        }
        return List.copyOf(all);
    }
}
