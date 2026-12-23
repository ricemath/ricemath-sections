// Result and input records. Their layout matches the C structs, so no copy is needed.
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

/// <summary>Properties of one cross section (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Section(double Area, double Cx, double Cy, double Ixx, double Iyy, double Ixy, double Polar, double I1, double I2, double Theta, double Rx, double Ry, double R1, double R2, double CLeft, double CRight, double CBottom, double CTop, double ZxBottom, double ZxTop, double ZyLeft, double ZyRight, double Zpx, double Zpy);

/// <summary>Plastic moduli and neutral axis position (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Plastic(double Zpx, double Zpy, double XPna, double YPna);

/// <summary>Shear areas and shear coefficients (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ShearAreas(double Asy, double Asz, double Ky, double Kz);

/// <summary>Second moments of area (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Moments(double Ixx, double Iyy, double Ixy);

/// <summary>Principal second moments and angle in radians (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PrincipalMoments(double I1, double I2, double Theta);

/// <summary>A point (double).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Point(double X, double Y);

/// <summary>One part of a composite section (double).</summary>
/// <param name="Shape">The shape number, one of <see cref="ShapeKind"/>.</param>
/// <param name="Parameters">Up to six values in the argument order of the shape method.</param>
/// <param name="Dx">The Dx value of the part.</param>
/// <param name="Dy">The Dy value of the part.</param>
/// <param name="Angle">The Angle value of the part.</param>
/// <param name="Weight">The Weight value of the part.</param>
public readonly record struct Part(uint Shape, double[] Parameters, double Dx, double Dy, double Angle, double Weight);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativePart
{
    public uint Shape;
    public fixed double Parameters[6];
    public double Dx, Dy, Angle, Weight;
}

/// <summary>Properties of one cross section (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SectionF32(float Area, float Cx, float Cy, float Ixx, float Iyy, float Ixy, float Polar, float I1, float I2, float Theta, float Rx, float Ry, float R1, float R2, float CLeft, float CRight, float CBottom, float CTop, float ZxBottom, float ZxTop, float ZyLeft, float ZyRight, float Zpx, float Zpy);

/// <summary>Plastic moduli and neutral axis position (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PlasticF32(float Zpx, float Zpy, float XPna, float YPna);

/// <summary>Shear areas and shear coefficients (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ShearAreasF32(float Asy, float Asz, float Ky, float Kz);

/// <summary>Second moments of area (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MomentsF32(float Ixx, float Iyy, float Ixy);

/// <summary>Principal second moments and angle in radians (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PrincipalMomentsF32(float I1, float I2, float Theta);

/// <summary>A point (float).</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PointF32(float X, float Y);

/// <summary>One part of a composite section (float).</summary>
/// <param name="Shape">The shape number, one of <see cref="ShapeKind"/>.</param>
/// <param name="Parameters">Up to six values in the argument order of the shape method.</param>
/// <param name="Dx">The Dx value of the part.</param>
/// <param name="Dy">The Dy value of the part.</param>
/// <param name="Angle">The Angle value of the part.</param>
/// <param name="Weight">The Weight value of the part.</param>
public readonly record struct PartF32(uint Shape, float[] Parameters, float Dx, float Dy, float Angle, float Weight);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativePartF32
{
    public uint Shape;
    public fixed float Parameters[6];
    public float Dx, Dy, Angle, Weight;
}

/// <summary>Shape numbers of <see cref="Part"/>.</summary>
public enum ShapeKind : uint
{
    Rectangle, Circle, HollowCircle, HollowRectangle, Ellipse, HollowEllipse, Triangle, Trapezoid,
    RegularPolygon, CircularSector, CircularSegment, Semicircle, IShape, IShapeSymmetric, Channel,
    Tee, Angle, AngleEqual, ZShape,
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected, Found, Index;
    public double ExpectedValue, FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
