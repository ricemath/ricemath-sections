// Overloads with the same names that take Measured arguments. They call the _propagate C functions.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

public static unsafe partial class SectionLibrary
{
    private unsafe delegate int PropagateFn(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    private static readonly string[] CircleInputs = ["diameter"];
    private static readonly string[] HollowCircleInputs = ["diameter", "thickness"];
    private static readonly string[] SizeInputs = ["width", "height"];
    private static readonly string[] TriangleInputs = ["side"];
    private static readonly string[] MomentInputs = ["ixx", "iyy", "ixy"];
    private static readonly string[] ShiftInputs = ["ixx", "iyy", "ixy", "area", "dx", "dy"];
    private static readonly string[] RotateInputs = ["ixx", "iyy", "ixy", "angle"];
    private static readonly string[] TorsionOutput = ["j"];

    private static unsafe UncertainOutput[] Run(
        PropagateFn function, string[] inputs, string[] outputs,
        ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        Require(value.Length == n, "value must hold " + n + " numbers");
        Require(stdDev.Length == n, "stdDev must hold " + n + " numbers");
        Require(corr.IsEmpty || corr.Length == n * n, "corr must be empty or hold " + n * n + " numbers (row-major)");
        for (int i = 0; i < n; i++) new Measured(value[i], stdDev[i]).Check(i, inputs[i]);

        var outValue = new double[m];
        var outStdDev = new double[m];
        var outNote = new int[m];
        var outGrad = new double[m * n];
        int status;
        ErrorDetail detail;
        fixed (double* v = value, s = stdDev, c = corr, ov = outValue, os = outStdDev, og = outGrad)
        fixed (int* on = outNote)
        {
            status = function(v, s, c, ov, os, on, og, out detail);
        }
        if (status != 0) throw SectionsException.From(status, detail);

        var result = new UncertainOutput[m];
        for (int k = 0; k < m; k++)
        {
            int note = outNote[k];
            int kind = note & 255;
            var warnings = new List<string>();
            string reason = "";
            if (kind == 1)
            {
                int position = (note >> 8) - 1;
                string who = position >= 0 && position < n ? "input " + inputs[position] : "an input";
                warnings.Add("near_limit: " + who + " is within 2 standard deviations of its limit or of a formula seam");
            }
            else if (kind == 2)
            {
                reason = Marshal.PtrToStringUTF8(Native.NoteText(note)) ?? "unavailable";
            }
            result[k] = new UncertainOutput(outputs[k], outValue[k], outStdDev[k], outGrad[(k * n)..((k + 1) * n)], warnings.ToArray(), reason);
        }
        return result;
    }

    private static UncertainOutput[] Run(PropagateFn function, string[] inputs, string[] outputs, params Measured[] x)
    {
        var value = new double[x.Length];
        var stdDev = new double[x.Length];
        for (int i = 0; i < x.Length; i++)
        {
            value[i] = x[i].Value;
            stdDev[i] = x[i].StdDev;
        }
        return Run(function, inputs, outputs, value, stdDev, default);
    }

    private static unsafe UncertainOutput One(PropagateFn function, string[] inputs, params Measured[] x)
    {
        UncertainOutput output = Run(function, inputs, TorsionOutput, x)[0];
        // A function with one output has no output left when it is unavailable: that is an error.
        if (!output.IsAvailable) _ = output.Value;
        return output;
    }

    private static UncertainMoments Moments3(PropagateFn function, string[] inputs, params Measured[] x)
    {
        UncertainOutput[] o = Run(function, inputs, ["ixx", "iyy", "ixy"], x);
        if (!o[0].IsAvailable && !o[1].IsAvailable && !o[2].IsAvailable) _ = o[0].Value;
        return new UncertainMoments(o[0], o[1], o[2]);
    }

    private static unsafe UncertainOutput[] Lower(PropagateFn function, string[] inputs, string[] outputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        UncertainOutput[] o = Run(function, inputs, outputs, value, stdDev, corr);
        bool any = false;
        foreach (UncertainOutput item in o) any |= item.IsAvailable;
        if (!any) _ = o[0].Value;
        return o;
    }

    /// <summary>Torsion constant of a solid round bar with an uncertainty. Calls <c>rm_sections_torsion_circle_propagate</c>.</summary>
    public static UncertainOutput TorsionCircle(Measured diameter) => One(Native.TorsionCirclePropagate, CircleInputs, diameter);

    /// <summary>Torsion constant of a round tube with an uncertainty.</summary>
    public static UncertainOutput TorsionHollowCircle(Measured diameter, Measured thickness) =>
        One(Native.TorsionHollowCirclePropagate, HollowCircleInputs, diameter, thickness);

    /// <summary>Torsion constant of a solid ellipse with an uncertainty.</summary>
    public static UncertainOutput TorsionEllipse(Measured width, Measured height) =>
        One(Native.TorsionEllipsePropagate, SizeInputs, width, height);

    /// <summary>Torsion constant of an equilateral triangle with an uncertainty.</summary>
    public static UncertainOutput TorsionEquilateralTriangle(Measured side) =>
        One(Native.TorsionEquilateralTrianglePropagate, TriangleInputs, side);

    /// <summary>Torsion constant of a solid rectangle with an uncertainty.</summary>
    public static UncertainOutput TorsionRectangle(Measured width, Measured height) =>
        One(Native.TorsionRectanglePropagate, SizeInputs, width, height);

    /// <summary>Moments of area moved to a parallel axis, with an uncertainty.</summary>
    public static UncertainMoments Shift(Measured ixx, Measured iyy, Measured ixy, Measured area, Measured dx, Measured dy) =>
        Moments3(Native.ShiftPropagate, ShiftInputs, ixx, iyy, ixy, area, dx, dy);

    /// <summary>Moments of area about rotated axes (angle in radians), with an uncertainty.</summary>
    public static UncertainMoments Rotate(Measured ixx, Measured iyy, Measured ixy, Measured angle) =>
        Moments3(Native.RotatePropagate, RotateInputs, ixx, iyy, ixy, angle);

    /// <summary>Lower-level form of <c>TorsionCircle</c>: spans and a correlation matrix (n x n, row-major, or empty for independent inputs).</summary>
    public static UncertainOutput[] TorsionCirclePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.TorsionCirclePropagate, CircleInputs, TorsionOutput, value, stdDev, corr);

    /// <summary>Lower-level form of <c>TorsionHollowCircle</c>.</summary>
    public static UncertainOutput[] TorsionHollowCirclePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.TorsionHollowCirclePropagate, HollowCircleInputs, TorsionOutput, value, stdDev, corr);

    /// <summary>Lower-level form of <c>TorsionEllipse</c>.</summary>
    public static UncertainOutput[] TorsionEllipsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.TorsionEllipsePropagate, SizeInputs, TorsionOutput, value, stdDev, corr);

    /// <summary>Lower-level form of <c>TorsionEquilateralTriangle</c>.</summary>
    public static UncertainOutput[] TorsionEquilateralTrianglePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.TorsionEquilateralTrianglePropagate, TriangleInputs, TorsionOutput, value, stdDev, corr);

    /// <summary>Lower-level form of <c>TorsionRectangle</c>.</summary>
    public static UncertainOutput[] TorsionRectanglePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.TorsionRectanglePropagate, SizeInputs, TorsionOutput, value, stdDev, corr);

    /// <summary>Lower-level form of <c>Shift</c>: returns the outputs ixx, iyy, ixy.</summary>
    public static UncertainOutput[] ShiftPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.ShiftPropagate, ShiftInputs, MomentInputs, value, stdDev, corr);

    /// <summary>Lower-level form of <c>Rotate</c>: returns the outputs ixx, iyy, ixy.</summary>
    public static UncertainOutput[] RotatePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Lower(Native.RotatePropagate, RotateInputs, MomentInputs, value, stdDev, corr);
}
