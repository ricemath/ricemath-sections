// Generated from capi/include/ricemath_sections.h.
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Sections;

internal static partial class Native
{
    internal const string Lib = "ricemath_sections_capi";

    [LibraryImport(Lib, EntryPoint = "rm_sections_rectangle")]
    internal static partial int Rectangle(double width, double height, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_rectangle_f32")]
    internal static partial int RectangleF32(float width, float height, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circle")]
    internal static partial int Circle(double diameter, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circle_f32")]
    internal static partial int CircleF32(float diameter, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_circle")]
    internal static partial int HollowCircle(double diameter, double thickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_circle_f32")]
    internal static partial int HollowCircleF32(float diameter, float thickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_rectangle")]
    internal static partial int HollowRectangle(double width, double height, double thickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_rectangle_f32")]
    internal static partial int HollowRectangleF32(float width, float height, float thickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_rectangle_rounded")]
    internal static partial int HollowRectangleRounded(double width, double height, double thickness, double outerRadius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_rectangle_rounded_f32")]
    internal static partial int HollowRectangleRoundedF32(float width, float height, float thickness, float outerRadius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_ellipse")]
    internal static partial int Ellipse(double width, double height, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_ellipse_f32")]
    internal static partial int EllipseF32(float width, float height, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_ellipse")]
    internal static partial int HollowEllipse(double width, double height, double innerWidth, double innerHeight, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_hollow_ellipse_f32")]
    internal static partial int HollowEllipseF32(float width, float height, float innerWidth, float innerHeight, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_triangle")]
    internal static partial int Triangle(double @base, double height, double apexOffset, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_triangle_f32")]
    internal static partial int TriangleF32(float @base, float height, float apexOffset, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_trapezoid")]
    internal static partial int Trapezoid(double bottomWidth, double topWidth, double height, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_trapezoid_f32")]
    internal static partial int TrapezoidF32(float bottomWidth, float topWidth, float height, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_regular_polygon")]
    internal static partial int RegularPolygon(uint sides, double circumradius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_regular_polygon_f32")]
    internal static partial int RegularPolygonF32(uint sides, float circumradius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circular_sector")]
    internal static partial int CircularSector(double radius, double halfAngle, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circular_sector_f32")]
    internal static partial int CircularSectorF32(float radius, float halfAngle, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circular_segment")]
    internal static partial int CircularSegment(double radius, double halfAngle, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_circular_segment_f32")]
    internal static partial int CircularSegmentF32(float radius, float halfAngle, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_semicircle")]
    internal static partial int Semicircle(double diameter, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_semicircle_f32")]
    internal static partial int SemicircleF32(float diameter, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape")]
    internal static partial int IShape(double depth, double topWidth, double topThickness, double bottomWidth, double bottomThickness, double webThickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_f32")]
    internal static partial int IShapeF32(float depth, float topWidth, float topThickness, float bottomWidth, float bottomThickness, float webThickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric")]
    internal static partial int IShapeSymmetric(double depth, double flangeWidth, double flangeThickness, double webThickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric_f32")]
    internal static partial int IShapeSymmetricF32(float depth, float flangeWidth, float flangeThickness, float webThickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric_filleted")]
    internal static partial int IShapeSymmetricFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric_filleted_f32")]
    internal static partial int IShapeSymmetricFilletedF32(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel")]
    internal static partial int Channel(double depth, double flangeWidth, double flangeThickness, double webThickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel_f32")]
    internal static partial int ChannelF32(float depth, float flangeWidth, float flangeThickness, float webThickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_tee")]
    internal static partial int Tee(double depth, double flangeWidth, double flangeThickness, double webThickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_tee_f32")]
    internal static partial int TeeF32(float depth, float flangeWidth, float flangeThickness, float webThickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel_filleted")]
    internal static partial int ChannelFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel_filleted_f32")]
    internal static partial int ChannelFilletedF32(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_tee_filleted")]
    internal static partial int TeeFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_tee_filleted_f32")]
    internal static partial int TeeFilletedF32(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle_filleted")]
    internal static partial int AngleFilleted(double legX, double legY, double thickness, double rootRadius, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle_filleted_f32")]
    internal static partial int AngleFilletedF32(float legX, float legY, float thickness, float rootRadius, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric_tapered")]
    internal static partial int IShapeSymmetricTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_i_shape_symmetric_tapered_f32")]
    internal static partial int IShapeSymmetricTaperedF32(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel_tapered")]
    internal static partial int ChannelTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_channel_tapered_f32")]
    internal static partial int ChannelTaperedF32(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle")]
    internal static partial int Angle(double legX, double legY, double thickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle_f32")]
    internal static partial int AngleF32(float legX, float legY, float thickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle_equal")]
    internal static partial int AngleEqual(double leg, double thickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_angle_equal_f32")]
    internal static partial int AngleEqualF32(float leg, float thickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_z_shape")]
    internal static partial int ZShape(double depth, double flangeWidth, double flangeThickness, double webThickness, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_z_shape_f32")]
    internal static partial int ZShapeF32(float depth, float flangeWidth, float flangeThickness, float webThickness, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_polygon")]
    internal static partial int Polygon(ReadOnlySpan<double> xy, nuint count, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_polygon_plastic")]
    internal static partial int PolygonPlastic(ReadOnlySpan<double> xy, nuint count, out Plastic output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_composite")]
    internal static partial int Composite(ReadOnlySpan<NativePart> parts, nuint count, out Section output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_polygon_f32")]
    internal static partial int PolygonF32(ReadOnlySpan<float> xy, nuint count, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_polygon_plastic_f32")]
    internal static partial int PolygonPlasticF32(ReadOnlySpan<float> xy, nuint count, out PlasticF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_composite_f32")]
    internal static partial int CompositeF32(ReadOnlySpan<NativePartF32> parts, nuint count, out SectionF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_circle")]
    internal static partial int TorsionCircle(double diameter, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_circle_f32")]
    internal static partial int TorsionCircleF32(float diameter, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_hollow_circle")]
    internal static partial int TorsionHollowCircle(double diameter, double thickness, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_hollow_circle_f32")]
    internal static partial int TorsionHollowCircleF32(float diameter, float thickness, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_ellipse")]
    internal static partial int TorsionEllipse(double width, double height, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_ellipse_f32")]
    internal static partial int TorsionEllipseF32(float width, float height, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_equilateral_triangle")]
    internal static partial int TorsionEquilateralTriangle(double side, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_equilateral_triangle_f32")]
    internal static partial int TorsionEquilateralTriangleF32(float side, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_rectangle")]
    internal static partial int TorsionRectangle(double width, double height, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_rectangle_f32")]
    internal static partial int TorsionRectangleF32(float width, float height, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_thin_wall_closed")]
    internal static partial int TorsionThinWallClosed(double enclosedArea, ReadOnlySpan<double> segments, nuint count, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_thin_wall_open_approx")]
    internal static partial int TorsionThinWallOpenApprox(ReadOnlySpan<double> segments, nuint count, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_thin_wall_closed_f32")]
    internal static partial int TorsionThinWallClosedF32(float enclosedArea, ReadOnlySpan<float> segments, nuint count, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_torsion_thin_wall_open_approx_f32")]
    internal static partial int TorsionThinWallOpenApproxF32(ReadOnlySpan<float> segments, nuint count, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_torsion_constant")]
    internal static partial int FemTorsionConstant(ReadOnlySpan<double> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_warping_constant")]
    internal static partial int FemWarpingConstant(ReadOnlySpan<double> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, out double output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_centre")]
    internal static partial int FemShearCentre(ReadOnlySpan<double> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, Span<double> output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_areas_pilkey")]
    internal static partial int FemShearAreasPilkey(ReadOnlySpan<double> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, double poissonRatio, out ShearAreas output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_areas_cowper")]
    internal static partial int FemShearAreasCowper(ReadOnlySpan<double> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, double poissonRatio, out ShearAreas output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_torsion_constant_f32")]
    internal static partial int FemTorsionConstantF32(ReadOnlySpan<float> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_warping_constant_f32")]
    internal static partial int FemWarpingConstantF32(ReadOnlySpan<float> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, out float output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_centre_f32")]
    internal static partial int FemShearCentreF32(ReadOnlySpan<float> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, Span<float> output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_areas_pilkey_f32")]
    internal static partial int FemShearAreasPilkeyF32(ReadOnlySpan<float> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, float poissonRatio, out ShearAreasF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_fem_shear_areas_cowper_f32")]
    internal static partial int FemShearAreasCowperF32(ReadOnlySpan<float> nodes, nuint nodeCount, ReadOnlySpan<nuint> triangles, nuint triangleCount, float poissonRatio, out ShearAreasF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_shift")]
    internal static partial int Shift(double ixx, double iyy, double ixy, double area, double dx, double dy, out Moments output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_rotate")]
    internal static partial int Rotate(double ixx, double iyy, double ixy, double angle, out Moments output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_principal")]
    internal static partial int Principal(double ixx, double iyy, double ixy, out PrincipalMoments output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_shift_f32")]
    internal static partial int ShiftF32(float ixx, float iyy, float ixy, float area, float dx, float dy, out MomentsF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_rotate_f32")]
    internal static partial int RotateF32(float ixx, float iyy, float ixy, float angle, out MomentsF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_principal_f32")]
    internal static partial int PrincipalF32(float ixx, float iyy, float ixy, out PrincipalMomentsF32 output, out ErrorDetail detail);
    [LibraryImport(Lib, EntryPoint = "rm_sections_error_kind")]
    internal static partial int ErrorKind(int code);
    [LibraryImport(Lib, EntryPoint = "rm_sections_error_kind_name")]
    internal static partial nint ErrorKindName(int code);
    [LibraryImport(Lib, EntryPoint = "rm_sections_status_name")]
    internal static partial nint StatusName(int code);
    [LibraryImport(Lib, EntryPoint = "rm_sections_version")]
    internal static partial nint Version();
}
