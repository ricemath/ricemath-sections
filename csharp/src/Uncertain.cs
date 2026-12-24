// Numbers with an uncertainty. Plain calls do not use anything in this file.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;

namespace RiceMath.Sections;

/// <summary>One measured number: a value and its standard deviation (the unit of the value).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. 0 is an exact input. It must be finite and not negative.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: the standard deviation is 0.</summary>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Throws <see cref="SectionsException"/> (kind BadStdDev) when StdDev is negative, infinite or NaN.</summary>
    public void Check() => Check(-1, "");

    internal void Check(int position, string input)
    {
        if (StdDev >= 0.0 && !double.IsInfinity(StdDev)) return;
        string where = input.Length == 0 ? "" : " of " + input;
        throw new SectionsException(
            SectionErrorKind.BadStdDev, (int)SectionErrorKind.BadStdDev + 256 * (position + 1), 16, 0, 0, 0, 0.0, StdDev,
            "std_dev", "std_dev" + where + " must be finite and not negative");
    }
}

/// <summary>One output with its standard deviation and its gradient. Read <see cref="Warnings"/>.</summary>
public sealed record UncertainOutput
{
    private readonly double _value;
    private readonly double _stdDev;

    internal UncertainOutput(string name, double value, double stdDev, double[] gradient, string[] warnings, string reason)
    {
        Name = name;
        _value = value;
        _stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>The name of the output.</summary>
    public string Name { get; }

    /// <summary>False when the standard deviation of this output has no correct value (the other outputs are normal).</summary>
    public bool IsAvailable => Reason.Length == 0;

    /// <summary>The reason when <see cref="IsAvailable"/> is false, else an empty text.</summary>
    public string Reason { get; }

    /// <summary>The value. It has the same bits as the plain result. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? _value : throw Unavailable();

    /// <summary>The standard deviation. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? _stdDev : throw Unavailable();

    /// <summary>The partial derivative for each input, in the order of the plain method. Exact inputs are included.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>The near_limit warnings. Each names an input. An empty list means nothing to report.</summary>
    public IReadOnlyList<string> Warnings { get; }

    private SectionsException Unavailable() => new(
        SectionErrorKind.Unavailable, (int)SectionErrorKind.Unavailable, 0, 0, 0, 0, 0.0, 0.0, Name, Reason);

    /// <summary>The value, the standard deviation and the warnings as text.</summary>
    public override string ToString()
    {
        var text = new StringBuilder(Name).Append(": ");
        if (!IsAvailable) text.Append("unavailable (").Append(Reason).Append(')');
        else text.Append(_value.ToString("R", CultureInfo.InvariantCulture)).Append(" +/- ").Append(_stdDev.ToString("R", CultureInfo.InvariantCulture));
        foreach (string warning in Warnings) text.Append("; WARNING ").Append(warning);
        return text.ToString();
    }
}

/// <summary>Moments of area with an uncertainty (Shift and Rotate).</summary>
/// <param name="Ixx">The Ixx output.</param>
/// <param name="Iyy">The Iyy output.</param>
/// <param name="Ixy">The Ixy output.</param>
public sealed record UncertainMoments(UncertainOutput Ixx, UncertainOutput Iyy, UncertainOutput Ixy)
{
    /// <summary>The warnings of all outputs.</summary>
    public IReadOnlyList<string> Warnings
    {
        get
        {
            var all = new List<string>();
            foreach (UncertainOutput o in new[] { Ixx, Iyy, Ixy })
            {
                foreach (string w in o.Warnings) if (!all.Contains(w)) all.Add(w);
            }
            return all;
        }
    }

    /// <summary>The three outputs, one in each line, each with its warnings.</summary>
    public override string ToString() => Ixx + "\n" + Iyy + "\n" + Ixy;
}
