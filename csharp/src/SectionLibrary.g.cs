// Generated from capi/include/ricemath_sections.h.
using System;

namespace RiceMath.Sections;

public static partial class SectionLibrary
{
    /// <summary>Calls <c>rm_sections_rectangle</c>.</summary>
    public static Section Rectangle(double width, double height)
    {
        int status = Native.Rectangle(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_rectangle_f32</c>.</summary>
    public static SectionF32 Rectangle(float width, float height)
    {
        int status = Native.RectangleF32(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circle</c>.</summary>
    public static Section Circle(double diameter)
    {
        int status = Native.Circle(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circle_f32</c>.</summary>
    public static SectionF32 Circle(float diameter)
    {
        int status = Native.CircleF32(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_circle</c>.</summary>
    public static Section HollowCircle(double diameter, double thickness)
    {
        int status = Native.HollowCircle(diameter, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_circle_f32</c>.</summary>
    public static SectionF32 HollowCircle(float diameter, float thickness)
    {
        int status = Native.HollowCircleF32(diameter, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_rectangle</c>.</summary>
    public static Section HollowRectangle(double width, double height, double thickness)
    {
        int status = Native.HollowRectangle(width, height, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_rectangle_f32</c>.</summary>
    public static SectionF32 HollowRectangle(float width, float height, float thickness)
    {
        int status = Native.HollowRectangleF32(width, height, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_rectangle_rounded</c>.</summary>
    public static Section HollowRectangleRounded(double width, double height, double thickness, double outerRadius)
    {
        int status = Native.HollowRectangleRounded(width, height, thickness, outerRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_rectangle_rounded_f32</c>.</summary>
    public static SectionF32 HollowRectangleRounded(float width, float height, float thickness, float outerRadius)
    {
        int status = Native.HollowRectangleRoundedF32(width, height, thickness, outerRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_ellipse</c>.</summary>
    public static Section Ellipse(double width, double height)
    {
        int status = Native.Ellipse(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_ellipse_f32</c>.</summary>
    public static SectionF32 Ellipse(float width, float height)
    {
        int status = Native.EllipseF32(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_ellipse</c>.</summary>
    public static Section HollowEllipse(double width, double height, double innerWidth, double innerHeight)
    {
        int status = Native.HollowEllipse(width, height, innerWidth, innerHeight, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_hollow_ellipse_f32</c>.</summary>
    public static SectionF32 HollowEllipse(float width, float height, float innerWidth, float innerHeight)
    {
        int status = Native.HollowEllipseF32(width, height, innerWidth, innerHeight, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_triangle</c>.</summary>
    public static Section Triangle(double @base, double height, double apexOffset)
    {
        int status = Native.Triangle(@base, height, apexOffset, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_triangle_f32</c>.</summary>
    public static SectionF32 Triangle(float @base, float height, float apexOffset)
    {
        int status = Native.TriangleF32(@base, height, apexOffset, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_trapezoid</c>.</summary>
    public static Section Trapezoid(double bottomWidth, double topWidth, double height)
    {
        int status = Native.Trapezoid(bottomWidth, topWidth, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_trapezoid_f32</c>.</summary>
    public static SectionF32 Trapezoid(float bottomWidth, float topWidth, float height)
    {
        int status = Native.TrapezoidF32(bottomWidth, topWidth, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_regular_polygon</c>.</summary>
    public static Section RegularPolygon(uint sides, double circumradius)
    {
        int status = Native.RegularPolygon(sides, circumradius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_regular_polygon_f32</c>.</summary>
    public static SectionF32 RegularPolygon(uint sides, float circumradius)
    {
        int status = Native.RegularPolygonF32(sides, circumradius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circular_sector</c>.</summary>
    public static Section CircularSector(double radius, double halfAngle)
    {
        int status = Native.CircularSector(radius, halfAngle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circular_sector_f32</c>.</summary>
    public static SectionF32 CircularSector(float radius, float halfAngle)
    {
        int status = Native.CircularSectorF32(radius, halfAngle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circular_segment</c>.</summary>
    public static Section CircularSegment(double radius, double halfAngle)
    {
        int status = Native.CircularSegment(radius, halfAngle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_circular_segment_f32</c>.</summary>
    public static SectionF32 CircularSegment(float radius, float halfAngle)
    {
        int status = Native.CircularSegmentF32(radius, halfAngle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_semicircle</c>.</summary>
    public static Section Semicircle(double diameter)
    {
        int status = Native.Semicircle(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_semicircle_f32</c>.</summary>
    public static SectionF32 Semicircle(float diameter)
    {
        int status = Native.SemicircleF32(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape</c>.</summary>
    public static Section IShape(double depth, double topWidth, double topThickness, double bottomWidth, double bottomThickness, double webThickness)
    {
        int status = Native.IShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_f32</c>.</summary>
    public static SectionF32 IShape(float depth, float topWidth, float topThickness, float bottomWidth, float bottomThickness, float webThickness)
    {
        int status = Native.IShapeF32(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric</c>.</summary>
    public static Section IShapeSymmetric(double depth, double flangeWidth, double flangeThickness, double webThickness)
    {
        int status = Native.IShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric_f32</c>.</summary>
    public static SectionF32 IShapeSymmetric(float depth, float flangeWidth, float flangeThickness, float webThickness)
    {
        int status = Native.IShapeSymmetricF32(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric_filleted</c>.</summary>
    public static Section IShapeSymmetricFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius)
    {
        int status = Native.IShapeSymmetricFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric_filleted_f32</c>.</summary>
    public static SectionF32 IShapeSymmetricFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius)
    {
        int status = Native.IShapeSymmetricFilletedF32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel</c>.</summary>
    public static Section Channel(double depth, double flangeWidth, double flangeThickness, double webThickness)
    {
        int status = Native.Channel(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel_f32</c>.</summary>
    public static SectionF32 Channel(float depth, float flangeWidth, float flangeThickness, float webThickness)
    {
        int status = Native.ChannelF32(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_tee</c>.</summary>
    public static Section Tee(double depth, double flangeWidth, double flangeThickness, double webThickness)
    {
        int status = Native.Tee(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_tee_f32</c>.</summary>
    public static SectionF32 Tee(float depth, float flangeWidth, float flangeThickness, float webThickness)
    {
        int status = Native.TeeF32(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel_filleted</c>.</summary>
    public static Section ChannelFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius)
    {
        int status = Native.ChannelFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel_filleted_f32</c>.</summary>
    public static SectionF32 ChannelFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius)
    {
        int status = Native.ChannelFilletedF32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_tee_filleted</c>.</summary>
    public static Section TeeFilleted(double depth, double flangeWidth, double flangeThickness, double webThickness, double rootRadius)
    {
        int status = Native.TeeFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_tee_filleted_f32</c>.</summary>
    public static SectionF32 TeeFilleted(float depth, float flangeWidth, float flangeThickness, float webThickness, float rootRadius)
    {
        int status = Native.TeeFilletedF32(depth, flangeWidth, flangeThickness, webThickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle_filleted</c>.</summary>
    public static Section AngleFilleted(double legX, double legY, double thickness, double rootRadius)
    {
        int status = Native.AngleFilleted(legX, legY, thickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle_filleted_f32</c>.</summary>
    public static SectionF32 AngleFilleted(float legX, float legY, float thickness, float rootRadius)
    {
        int status = Native.AngleFilletedF32(legX, legY, thickness, rootRadius, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric_tapered</c>.</summary>
    public static Section IShapeSymmetricTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope)
    {
        int status = Native.IShapeSymmetricTapered(depth, flangeWidth, flangeThickness, webThickness, slope, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_i_shape_symmetric_tapered_f32</c>.</summary>
    public static SectionF32 IShapeSymmetricTapered(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope)
    {
        int status = Native.IShapeSymmetricTaperedF32(depth, flangeWidth, flangeThickness, webThickness, slope, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel_tapered</c>.</summary>
    public static Section ChannelTapered(double depth, double flangeWidth, double flangeThickness, double webThickness, double slope)
    {
        int status = Native.ChannelTapered(depth, flangeWidth, flangeThickness, webThickness, slope, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_channel_tapered_f32</c>.</summary>
    public static SectionF32 ChannelTapered(float depth, float flangeWidth, float flangeThickness, float webThickness, float slope)
    {
        int status = Native.ChannelTaperedF32(depth, flangeWidth, flangeThickness, webThickness, slope, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle</c>.</summary>
    public static Section Angle(double legX, double legY, double thickness)
    {
        int status = Native.Angle(legX, legY, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle_f32</c>.</summary>
    public static SectionF32 Angle(float legX, float legY, float thickness)
    {
        int status = Native.AngleF32(legX, legY, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle_equal</c>.</summary>
    public static Section AngleEqual(double leg, double thickness)
    {
        int status = Native.AngleEqual(leg, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_angle_equal_f32</c>.</summary>
    public static SectionF32 AngleEqual(float leg, float thickness)
    {
        int status = Native.AngleEqualF32(leg, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_z_shape</c>.</summary>
    public static Section ZShape(double depth, double flangeWidth, double flangeThickness, double webThickness)
    {
        int status = Native.ZShape(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_z_shape_f32</c>.</summary>
    public static SectionF32 ZShape(float depth, float flangeWidth, float flangeThickness, float webThickness)
    {
        int status = Native.ZShapeF32(depth, flangeWidth, flangeThickness, webThickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_polygon</c>.</summary>
    public static Section Polygon(ReadOnlySpan<double> xy)
    {
        Require(xy.Length % 2 == 0, "xy holds groups of 2 values");
        int status = Native.Polygon(Safe(xy), (nuint)(xy.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_polygon_plastic</c>.</summary>
    public static Plastic PolygonPlastic(ReadOnlySpan<double> xy)
    {
        Require(xy.Length % 2 == 0, "xy holds groups of 2 values");
        int status = Native.PolygonPlastic(Safe(xy), (nuint)(xy.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_composite</c>.</summary>
    public static Section Composite(ReadOnlySpan<Part> parts)
    {
        var partsNative = Convert(parts);
        int status = Native.Composite(partsNative, (nuint)parts.Length, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_polygon_f32</c>.</summary>
    public static SectionF32 Polygon(ReadOnlySpan<float> xy)
    {
        Require(xy.Length % 2 == 0, "xy holds groups of 2 values");
        int status = Native.PolygonF32(Safe(xy), (nuint)(xy.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_polygon_plastic_f32</c>.</summary>
    public static PlasticF32 PolygonPlastic(ReadOnlySpan<float> xy)
    {
        Require(xy.Length % 2 == 0, "xy holds groups of 2 values");
        int status = Native.PolygonPlasticF32(Safe(xy), (nuint)(xy.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_composite_f32</c>.</summary>
    public static SectionF32 Composite(ReadOnlySpan<PartF32> parts)
    {
        var partsNative = Convert(parts);
        int status = Native.CompositeF32(partsNative, (nuint)parts.Length, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_circle</c>.</summary>
    public static double TorsionCircle(double diameter)
    {
        int status = Native.TorsionCircle(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_circle_f32</c>.</summary>
    public static float TorsionCircle(float diameter)
    {
        int status = Native.TorsionCircleF32(diameter, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_hollow_circle</c>.</summary>
    public static double TorsionHollowCircle(double diameter, double thickness)
    {
        int status = Native.TorsionHollowCircle(diameter, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_hollow_circle_f32</c>.</summary>
    public static float TorsionHollowCircle(float diameter, float thickness)
    {
        int status = Native.TorsionHollowCircleF32(diameter, thickness, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_ellipse</c>.</summary>
    public static double TorsionEllipse(double width, double height)
    {
        int status = Native.TorsionEllipse(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_ellipse_f32</c>.</summary>
    public static float TorsionEllipse(float width, float height)
    {
        int status = Native.TorsionEllipseF32(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_equilateral_triangle</c>.</summary>
    public static double TorsionEquilateralTriangle(double side)
    {
        int status = Native.TorsionEquilateralTriangle(side, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_equilateral_triangle_f32</c>.</summary>
    public static float TorsionEquilateralTriangle(float side)
    {
        int status = Native.TorsionEquilateralTriangleF32(side, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_rectangle</c>.</summary>
    public static double TorsionRectangle(double width, double height)
    {
        int status = Native.TorsionRectangle(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_rectangle_f32</c>.</summary>
    public static float TorsionRectangle(float width, float height)
    {
        int status = Native.TorsionRectangleF32(width, height, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_thin_wall_closed</c>.</summary>
    public static double TorsionThinWallClosed(double enclosedArea, ReadOnlySpan<double> segments)
    {
        Require(segments.Length % 2 == 0, "segments holds groups of 2 values");
        int status = Native.TorsionThinWallClosed(enclosedArea, Safe(segments), (nuint)(segments.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_thin_wall_open_approx</c>.</summary>
    public static double TorsionThinWallOpenApprox(ReadOnlySpan<double> segments)
    {
        Require(segments.Length % 2 == 0, "segments holds groups of 2 values");
        int status = Native.TorsionThinWallOpenApprox(Safe(segments), (nuint)(segments.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_thin_wall_closed_f32</c>.</summary>
    public static float TorsionThinWallClosed(float enclosedArea, ReadOnlySpan<float> segments)
    {
        Require(segments.Length % 2 == 0, "segments holds groups of 2 values");
        int status = Native.TorsionThinWallClosedF32(enclosedArea, Safe(segments), (nuint)(segments.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_torsion_thin_wall_open_approx_f32</c>.</summary>
    public static float TorsionThinWallOpenApprox(ReadOnlySpan<float> segments)
    {
        Require(segments.Length % 2 == 0, "segments holds groups of 2 values");
        int status = Native.TorsionThinWallOpenApproxF32(Safe(segments), (nuint)(segments.Length / 2), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_torsion_constant</c>.</summary>
    public static double FemTorsionConstant(ReadOnlySpan<double> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemTorsionConstant(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_warping_constant</c>.</summary>
    public static double FemWarpingConstant(ReadOnlySpan<double> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemWarpingConstant(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_shear_centre</c>.</summary>
    public static Point FemShearCentre(ReadOnlySpan<double> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        Span<double> output = stackalloc double[2];
        int status = Native.FemShearCentre(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), output, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return new Point(output[0], output[1]);
    }

    /// <summary>Calls <c>rm_sections_fem_shear_areas_pilkey</c>.</summary>
    public static ShearAreas FemShearAreasPilkey(ReadOnlySpan<double> nodes, ReadOnlySpan<nuint> triangles, double poissonRatio)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemShearAreasPilkey(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), poissonRatio, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_shear_areas_cowper</c>.</summary>
    public static ShearAreas FemShearAreasCowper(ReadOnlySpan<double> nodes, ReadOnlySpan<nuint> triangles, double poissonRatio)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemShearAreasCowper(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), poissonRatio, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_torsion_constant_f32</c>.</summary>
    public static float FemTorsionConstant(ReadOnlySpan<float> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemTorsionConstantF32(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_warping_constant_f32</c>.</summary>
    public static float FemWarpingConstant(ReadOnlySpan<float> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemWarpingConstantF32(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_shear_centre_f32</c>.</summary>
    public static PointF32 FemShearCentre(ReadOnlySpan<float> nodes, ReadOnlySpan<nuint> triangles)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        Span<float> output = stackalloc float[2];
        int status = Native.FemShearCentreF32(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), output, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return new PointF32(output[0], output[1]);
    }

    /// <summary>Calls <c>rm_sections_fem_shear_areas_pilkey_f32</c>.</summary>
    public static ShearAreasF32 FemShearAreasPilkey(ReadOnlySpan<float> nodes, ReadOnlySpan<nuint> triangles, float poissonRatio)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemShearAreasPilkeyF32(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), poissonRatio, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_fem_shear_areas_cowper_f32</c>.</summary>
    public static ShearAreasF32 FemShearAreasCowper(ReadOnlySpan<float> nodes, ReadOnlySpan<nuint> triangles, float poissonRatio)
    {
        Require(nodes.Length % 2 == 0, "nodes holds groups of 2 values");
        Require(triangles.Length % 3 == 0, "triangles holds groups of 3 node indices");
        int status = Native.FemShearAreasCowperF32(Safe(nodes), (nuint)(nodes.Length / 2), Safe(triangles), (nuint)(triangles.Length / 3), poissonRatio, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_shift</c>.</summary>
    public static Moments Shift(double ixx, double iyy, double ixy, double area, double dx, double dy)
    {
        int status = Native.Shift(ixx, iyy, ixy, area, dx, dy, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_rotate</c>.</summary>
    public static Moments Rotate(double ixx, double iyy, double ixy, double angle)
    {
        int status = Native.Rotate(ixx, iyy, ixy, angle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_principal</c>.</summary>
    public static PrincipalMoments Principal(double ixx, double iyy, double ixy)
    {
        int status = Native.Principal(ixx, iyy, ixy, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_shift_f32</c>.</summary>
    public static MomentsF32 Shift(float ixx, float iyy, float ixy, float area, float dx, float dy)
    {
        int status = Native.ShiftF32(ixx, iyy, ixy, area, dx, dy, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_rotate_f32</c>.</summary>
    public static MomentsF32 Rotate(float ixx, float iyy, float ixy, float angle)
    {
        int status = Native.RotateF32(ixx, iyy, ixy, angle, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }

    /// <summary>Calls <c>rm_sections_principal_f32</c>.</summary>
    public static PrincipalMomentsF32 Principal(float ixx, float iyy, float ixy)
    {
        int status = Native.PrincipalF32(ixx, iyy, ixy, out var result, out var detail);
        if (status != 0) throw SectionsException.From(status, detail);
        return result;
    }
}
