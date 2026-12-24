// P/Invoke of the _propagate functions of capi/include/ricemath_sections_uncertain.h (double forms).
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_sections_note_text")]
    internal static partial IntPtr NoteText(int note);

    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_circle_propagate")]
    internal static unsafe partial int TorsionCirclePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_hollow_circle_propagate")]
    internal static unsafe partial int TorsionHollowCirclePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_ellipse_propagate")]
    internal static unsafe partial int TorsionEllipsePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_equilateral_triangle_propagate")]
    internal static unsafe partial int TorsionEquilateralTrianglePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_rectangle_propagate")]
    internal static unsafe partial int TorsionRectanglePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_shift_propagate")]
    internal static unsafe partial int ShiftPropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_sections_rotate_propagate")]
    internal static unsafe partial int RotatePropagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, out ErrorDetail detail);
}
