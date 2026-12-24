using System;
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

/// <summary>Cross-section calculations of the C library. All methods are thread safe.</summary>
public static partial class SectionLibrary
{
    private static void Require(bool condition, string message)
    {
        if (!condition) throw new ArgumentException(message);
    }

    // An empty span has a null address; the C library would report a null pointer, not the real fault.
    private static ReadOnlySpan<T> Safe<T>(ReadOnlySpan<T> span) where T : unmanaged =>
        span.IsEmpty ? new T[1] : span;

    private static unsafe NativePart[] Convert(ReadOnlySpan<Part> parts)
    {
        var result = new NativePart[Math.Max(parts.Length, 1)];
        for (int i = 0; i < parts.Length; i++)
        {
            Part p = parts[i];
            Require(p.Parameters is { Length: <= 6 }, "Parameters holds at most 6 values");
            result[i].Shape = p.Shape;
            for (int j = 0; j < p.Parameters.Length; j++) result[i].Parameters[j] = p.Parameters[j];
            result[i].Dx = p.Dx;
            result[i].Dy = p.Dy;
            result[i].Angle = p.Angle;
            result[i].Weight = p.Weight;
        }
        return result;
    }

    private static unsafe NativePartF32[] Convert(ReadOnlySpan<PartF32> parts)
    {
        var result = new NativePartF32[Math.Max(parts.Length, 1)];
        for (int i = 0; i < parts.Length; i++)
        {
            PartF32 p = parts[i];
            Require(p.Parameters is { Length: <= 6 }, "Parameters holds at most 6 values");
            result[i].Shape = p.Shape;
            for (int j = 0; j < p.Parameters.Length; j++) result[i].Parameters[j] = p.Parameters[j];
            result[i].Dx = p.Dx;
            result[i].Dy = p.Dy;
            result[i].Angle = p.Angle;
            result[i].Weight = p.Weight;
        }
        return result;
    }

    /// <summary>Calls <c>rm_sections_error_kind</c>: the kind of an encoded diagnostic.</summary>
    public static SectionErrorKind ErrorKind(int code)
    {
        int kind = Native.ErrorKind(code);
        return kind is >= 1 and <= 10 ? (SectionErrorKind)kind : SectionErrorKind.UnknownError;
    }

    /// <summary>Calls <c>rm_sections_error_kind_name</c>.</summary>
    public static string ErrorKindName(int code) => Marshal.PtrToStringUTF8(Native.ErrorKindName(code)) ?? "";

    /// <summary>Calls <c>rm_sections_status_name</c>.</summary>
    public static string StatusName(int status) => Marshal.PtrToStringUTF8(Native.StatusName(status)) ?? "";

    /// <summary>Calls <c>rm_sections_version</c>: the version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? "";
}
