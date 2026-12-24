using System;
using System.Text;

namespace RiceMath.Sections;

/// <summary>The kind of a failed calculation.</summary>
public enum SectionErrorKind
{
    InvalidInput = 1,
    TooFewVertices = 2,
    ZeroArea = 3,
    OutOfRange = 4,
    NullPointer = 5,
    Panic = 6,
    UnknownError = 7,

    /// <summary>A standard deviation is negative, infinite or NaN (uncertain calls only).</summary>
    BadStdDev = 8,

    /// <summary>The correlation matrix is not valid (uncertain calls only).</summary>
    BadCorrelation = 9,

    /// <summary>No output has a correct standard deviation, or an unavailable output was read.</summary>
    Unavailable = 10,
}

/// <summary>Thrown when the C library rejects an input. The process keeps running.</summary>
public sealed class SectionsException : Exception
{
    /// <summary>The kind of the error.</summary>
    public SectionErrorKind Kind { get; }

    /// <summary>The encoded C diagnostic: kind + 256 * (position + 1).</summary>
    public int Code { get; }

    /// <summary>Flags: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.</summary>
    public uint Set { get; }

    /// <summary>The expected count, when flag 1 is set.</summary>
    public ulong Expected { get; }

    /// <summary>The count found, when flag 2 is set.</summary>
    public ulong Found { get; }

    /// <summary>The index of the faulty item, when flag 4 is set.</summary>
    public ulong Index { get; }

    /// <summary>The expected value, when flag 8 is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>The value found, when flag 16 is set.</summary>
    public double FoundValue { get; }

    /// <summary>The name of the input or result that failed.</summary>
    public string Field { get; }

    /// <summary>The reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>The zero-based C argument position, or -1 when no argument applies.</summary>
    public int ArgumentPosition => (Code >> 8) - 1;

    internal SectionsException(
        SectionErrorKind kind, int code, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Code = code;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    internal static unsafe SectionsException From(int status, in ErrorDetail detail)
    {
        int code = detail.Code != 0 ? detail.Code : status;
        int raw = code & 255;
        SectionErrorKind kind = raw is >= 1 and <= 10 ? (SectionErrorKind)raw : SectionErrorKind.UnknownError;
        fixed (ErrorDetail* d = &detail)
        {
            return new SectionsException(
                kind, code, d->Set, d->Expected, d->Found, d->Index, d->ExpectedValue, d->FoundValue,
                Text(d->Field, 32), Text(d->Reason, 128));
        }
    }

    private static unsafe string Text(byte* bytes, int max)
    {
        int length = 0;
        while (length < max && bytes[length] != 0) length++;
        return Encoding.UTF8.GetString(bytes, length);
    }
}
