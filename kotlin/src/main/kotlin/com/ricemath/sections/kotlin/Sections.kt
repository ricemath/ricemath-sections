// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.sections.kotlin

import com.ricemath.sections.Sections as J

/** The calls of ricemath-sections. Each call goes to the Java class. */
object Sections {
    /**
     * Composite shape identifier for rectangle.
     */
    const val SHAPE_RECTANGLE: Int = 0

    /**
     * Composite shape identifier for circle.
     */
    const val SHAPE_CIRCLE: Int = 1

    /**
     * Composite shape identifier for hollow circle.
     */
    const val SHAPE_HOLLOW_CIRCLE: Int = 2

    /**
     * Composite shape identifier for hollow rectangle.
     */
    const val SHAPE_HOLLOW_RECTANGLE: Int = 3

    /**
     * Composite shape identifier for ellipse.
     */
    const val SHAPE_ELLIPSE: Int = 4

    /**
     * Composite shape identifier for hollow ellipse.
     */
    const val SHAPE_HOLLOW_ELLIPSE: Int = 5

    /**
     * Composite shape identifier for triangle.
     */
    const val SHAPE_TRIANGLE: Int = 6

    /**
     * Composite shape identifier for trapezoid.
     */
    const val SHAPE_TRAPEZOID: Int = 7

    /**
     * Composite shape identifier for regular polygon.
     */
    const val SHAPE_REGULAR_POLYGON: Int = 8

    /**
     * Composite shape identifier for circular sector.
     */
    const val SHAPE_CIRCULAR_SECTOR: Int = 9

    /**
     * Composite shape identifier for circular segment.
     */
    const val SHAPE_CIRCULAR_SEGMENT: Int = 10

    /**
     * Composite shape identifier for semicircle.
     */
    const val SHAPE_SEMICIRCLE: Int = 11

    /**
     * Composite shape identifier for i shape.
     */
    const val SHAPE_I_SHAPE: Int = 12

    /**
     * Composite shape identifier for i shape symmetric.
     */
    const val SHAPE_I_SHAPE_SYMMETRIC: Int = 13

    /**
     * Composite shape identifier for channel.
     */
    const val SHAPE_CHANNEL: Int = 14

    /**
     * Composite shape identifier for tee.
     */
    const val SHAPE_TEE: Int = 15

    /**
     * Composite shape identifier for angle.
     */
    const val SHAPE_ANGLE: Int = 16

    /**
     * Composite shape identifier for angle equal.
     */
    const val SHAPE_ANGLE_EQUAL: Int = 17

    /**
     * Composite shape identifier for z shape.
     */
    const val SHAPE_Z_SHAPE: Int = 18

    /**
     * Call `rm_sections_rectangle`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_rectangle`
     */
    @JvmStatic
    fun rectangle(width: Double, height: Double): Section = J.rectangle(width, height)

    /**
     * Call `rm_sections_rectangle_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_rectangle_f32`
     */
    @JvmStatic
    fun rectangle(width: Float, height: Float): SectionF32 = J.rectangle(width, height)

    /**
     * Call `rm_sections_circle`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circle`
     */
    @JvmStatic
    fun circle(diameter: Double): Section = J.circle(diameter)

    /**
     * Call `rm_sections_circle_f32`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circle_f32`
     */
    @JvmStatic
    fun circle(diameter: Float): SectionF32 = J.circle(diameter)

    /**
     * Call `rm_sections_hollow_circle`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_circle`
     */
    @JvmStatic
    fun hollowCircle(diameter: Double, thickness: Double): Section = J.hollowCircle(diameter, thickness)

    /**
     * Call `rm_sections_hollow_circle_f32`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_circle_f32`
     */
    @JvmStatic
    fun hollowCircle(diameter: Float, thickness: Float): SectionF32 = J.hollowCircle(diameter, thickness)

    /**
     * Call `rm_sections_hollow_rectangle`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_rectangle`
     */
    @JvmStatic
    fun hollowRectangle(width: Double, height: Double, thickness: Double): Section = J.hollowRectangle(width, height, thickness)

    /**
     * Call `rm_sections_hollow_rectangle_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_rectangle_f32`
     */
    @JvmStatic
    fun hollowRectangle(width: Float, height: Float, thickness: Float): SectionF32 = J.hollowRectangle(width, height, thickness)

    /**
     * Call `rm_sections_hollow_rectangle_rounded`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param outerRadius outerRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_rectangle_rounded`
     */
    @JvmStatic
    fun hollowRectangleRounded(width: Double, height: Double, thickness: Double, outerRadius: Double): Section = J.hollowRectangleRounded(width, height, thickness, outerRadius)

    /**
     * Call `rm_sections_hollow_rectangle_rounded_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param outerRadius outerRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_rectangle_rounded_f32`
     */
    @JvmStatic
    fun hollowRectangleRounded(width: Float, height: Float, thickness: Float, outerRadius: Float): SectionF32 = J.hollowRectangleRounded(width, height, thickness, outerRadius)

    /**
     * Call `rm_sections_ellipse`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_ellipse`
     */
    @JvmStatic
    fun ellipse(width: Double, height: Double): Section = J.ellipse(width, height)

    /**
     * Call `rm_sections_ellipse_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_ellipse_f32`
     */
    @JvmStatic
    fun ellipse(width: Float, height: Float): SectionF32 = J.ellipse(width, height)

    /**
     * Call `rm_sections_hollow_ellipse`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param innerWidth innerWidth input; lengths in one unit and angles in radians
     * @param innerHeight innerHeight input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_ellipse`
     */
    @JvmStatic
    fun hollowEllipse(width: Double, height: Double, innerWidth: Double, innerHeight: Double): Section = J.hollowEllipse(width, height, innerWidth, innerHeight)

    /**
     * Call `rm_sections_hollow_ellipse_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param innerWidth innerWidth input; lengths in one unit and angles in radians
     * @param innerHeight innerHeight input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_hollow_ellipse_f32`
     */
    @JvmStatic
    fun hollowEllipse(width: Float, height: Float, innerWidth: Float, innerHeight: Float): SectionF32 = J.hollowEllipse(width, height, innerWidth, innerHeight)

    /**
     * Call `rm_sections_triangle`.
     * @param base base input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param apexOffset apexOffset input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_triangle`
     */
    @JvmStatic
    fun triangle(base: Double, height: Double, apexOffset: Double): Section = J.triangle(base, height, apexOffset)

    /**
     * Call `rm_sections_triangle_f32`.
     * @param base base input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @param apexOffset apexOffset input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_triangle_f32`
     */
    @JvmStatic
    fun triangle(base: Float, height: Float, apexOffset: Float): SectionF32 = J.triangle(base, height, apexOffset)

    /**
     * Call `rm_sections_trapezoid`.
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_trapezoid`
     */
    @JvmStatic
    fun trapezoid(bottomWidth: Double, topWidth: Double, height: Double): Section = J.trapezoid(bottomWidth, topWidth, height)

    /**
     * Call `rm_sections_trapezoid_f32`.
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_trapezoid_f32`
     */
    @JvmStatic
    fun trapezoid(bottomWidth: Float, topWidth: Float, height: Float): SectionF32 = J.trapezoid(bottomWidth, topWidth, height)

    /**
     * Call `rm_sections_regular_polygon`.
     * @param sides sides input; lengths in one unit and angles in radians
     * @param circumradius circumradius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_regular_polygon`
     */
    @JvmStatic
    fun regularPolygon(sides: Int, circumradius: Double): Section = J.regularPolygon(sides, circumradius)

    /**
     * Call `rm_sections_regular_polygon_f32`.
     * @param sides sides input; lengths in one unit and angles in radians
     * @param circumradius circumradius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_regular_polygon_f32`
     */
    @JvmStatic
    fun regularPolygon(sides: Int, circumradius: Float): SectionF32 = J.regularPolygon(sides, circumradius)

    /**
     * Call `rm_sections_circular_sector`.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circular_sector`
     */
    @JvmStatic
    fun circularSector(radius: Double, halfAngle: Double): Section = J.circularSector(radius, halfAngle)

    /**
     * Call `rm_sections_circular_sector_f32`.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circular_sector_f32`
     */
    @JvmStatic
    fun circularSector(radius: Float, halfAngle: Float): SectionF32 = J.circularSector(radius, halfAngle)

    /**
     * Call `rm_sections_circular_segment`.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circular_segment`
     */
    @JvmStatic
    fun circularSegment(radius: Double, halfAngle: Double): Section = J.circularSegment(radius, halfAngle)

    /**
     * Call `rm_sections_circular_segment_f32`.
     * @param radius radius input; lengths in one unit and angles in radians
     * @param halfAngle halfAngle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_circular_segment_f32`
     */
    @JvmStatic
    fun circularSegment(radius: Float, halfAngle: Float): SectionF32 = J.circularSegment(radius, halfAngle)

    /**
     * Call `rm_sections_semicircle`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_semicircle`
     */
    @JvmStatic
    fun semicircle(diameter: Double): Section = J.semicircle(diameter)

    /**
     * Call `rm_sections_semicircle_f32`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_semicircle_f32`
     */
    @JvmStatic
    fun semicircle(diameter: Float): SectionF32 = J.semicircle(diameter)

    /**
     * Call `rm_sections_i_shape`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param topThickness topThickness input; lengths in one unit and angles in radians
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param bottomThickness bottomThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape`
     */
    @JvmStatic
    fun iShape(depth: Double, topWidth: Double, topThickness: Double, bottomWidth: Double, bottomThickness: Double, webThickness: Double): Section = J.iShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)

    /**
     * Call `rm_sections_i_shape_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param topWidth topWidth input; lengths in one unit and angles in radians
     * @param topThickness topThickness input; lengths in one unit and angles in radians
     * @param bottomWidth bottomWidth input; lengths in one unit and angles in radians
     * @param bottomThickness bottomThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_f32`
     */
    @JvmStatic
    fun iShape(depth: Float, topWidth: Float, topThickness: Float, bottomWidth: Float, bottomThickness: Float, webThickness: Float): SectionF32 = J.iShape(depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness)

    /**
     * Call `rm_sections_i_shape_symmetric`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric`
     */
    @JvmStatic
    fun iShapeSymmetric(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double): Section = J.iShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_i_shape_symmetric_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric_f32`
     */
    @JvmStatic
    fun iShapeSymmetric(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float): SectionF32 = J.iShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_i_shape_symmetric_filleted`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric_filleted`
     */
    @JvmStatic
    fun iShapeSymmetricFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double): Section = J.iShapeSymmetricFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_i_shape_symmetric_filleted_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric_filleted_f32`
     */
    @JvmStatic
    fun iShapeSymmetricFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float): SectionF32 = J.iShapeSymmetricFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_channel_filleted`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel_filleted`
     */
    @JvmStatic
    fun channelFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double): Section = J.channelFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_channel_filleted_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel_filleted_f32`
     */
    @JvmStatic
    fun channelFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float): SectionF32 = J.channelFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_tee_filleted`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_tee_filleted`
     */
    @JvmStatic
    fun teeFilleted(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, rootRadius: Double): Section = J.teeFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_tee_filleted_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_tee_filleted_f32`
     */
    @JvmStatic
    fun teeFilleted(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, rootRadius: Float): SectionF32 = J.teeFilleted(depth, flangeWidth, flangeThickness, webThickness, rootRadius)

    /**
     * Call `rm_sections_angle_filleted`.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle_filleted`
     */
    @JvmStatic
    fun angleFilleted(legX: Double, legY: Double, thickness: Double, rootRadius: Double): Section = J.angleFilleted(legX, legY, thickness, rootRadius)

    /**
     * Call `rm_sections_angle_filleted_f32`.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @param rootRadius rootRadius input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle_filleted_f32`
     */
    @JvmStatic
    fun angleFilleted(legX: Float, legY: Float, thickness: Float, rootRadius: Float): SectionF32 = J.angleFilleted(legX, legY, thickness, rootRadius)

    /**
     * Call `rm_sections_i_shape_symmetric_tapered`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric_tapered`
     */
    @JvmStatic
    fun iShapeSymmetricTapered(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, slope: Double): Section = J.iShapeSymmetricTapered(depth, flangeWidth, flangeThickness, webThickness, slope)

    /**
     * Call `rm_sections_i_shape_symmetric_tapered_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_i_shape_symmetric_tapered_f32`
     */
    @JvmStatic
    fun iShapeSymmetricTapered(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, slope: Float): SectionF32 = J.iShapeSymmetricTapered(depth, flangeWidth, flangeThickness, webThickness, slope)

    /**
     * Call `rm_sections_channel_tapered`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel_tapered`
     */
    @JvmStatic
    fun channelTapered(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, slope: Double): Section = J.channelTapered(depth, flangeWidth, flangeThickness, webThickness, slope)

    /**
     * Call `rm_sections_channel_tapered_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @param slope slope input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel_tapered_f32`
     */
    @JvmStatic
    fun channelTapered(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float, slope: Float): SectionF32 = J.channelTapered(depth, flangeWidth, flangeThickness, webThickness, slope)

    /**
     * Call `rm_sections_channel`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel`
     */
    @JvmStatic
    fun channel(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double): Section = J.channel(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_channel_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_channel_f32`
     */
    @JvmStatic
    fun channel(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float): SectionF32 = J.channel(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_tee`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_tee`
     */
    @JvmStatic
    fun tee(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double): Section = J.tee(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_tee_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_tee_f32`
     */
    @JvmStatic
    fun tee(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float): SectionF32 = J.tee(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_angle`.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle`
     */
    @JvmStatic
    fun angle(legX: Double, legY: Double, thickness: Double): Section = J.angle(legX, legY, thickness)

    /**
     * Call `rm_sections_angle_f32`.
     * @param legX legX input; lengths in one unit and angles in radians
     * @param legY legY input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle_f32`
     */
    @JvmStatic
    fun angle(legX: Float, legY: Float, thickness: Float): SectionF32 = J.angle(legX, legY, thickness)

    /**
     * Call `rm_sections_angle_equal`.
     * @param leg leg input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle_equal`
     */
    @JvmStatic
    fun angleEqual(leg: Double, thickness: Double): Section = J.angleEqual(leg, thickness)

    /**
     * Call `rm_sections_angle_equal_f32`.
     * @param leg leg input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_angle_equal_f32`
     */
    @JvmStatic
    fun angleEqual(leg: Float, thickness: Float): SectionF32 = J.angleEqual(leg, thickness)

    /**
     * Call `rm_sections_z_shape`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_z_shape`
     */
    @JvmStatic
    fun zShape(depth: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double): Section = J.zShape(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_z_shape_f32`.
     * @param depth depth input; lengths in one unit and angles in radians
     * @param flangeWidth flangeWidth input; lengths in one unit and angles in radians
     * @param flangeThickness flangeThickness input; lengths in one unit and angles in radians
     * @param webThickness webThickness input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_z_shape_f32`
     */
    @JvmStatic
    fun zShape(depth: Float, flangeWidth: Float, flangeThickness: Float, webThickness: Float): SectionF32 = J.zShape(depth, flangeWidth, flangeThickness, webThickness)

    /**
     * Call `rm_sections_polygon`.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_polygon`
     */
    @JvmStatic
    fun polygon(xy: DoubleArray): Section = J.polygon(xy)

    /**
     * Call `rm_sections_polygon_plastic`.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_polygon_plastic`
     */
    @JvmStatic
    fun polygonPlastic(xy: DoubleArray): Plastic = J.polygonPlastic(xy)

    /**
     * Call `rm_sections_composite`.
     * @param parts parts input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_composite`
     */
    @JvmStatic
    fun composite(parts: Array<Part>): Section = J.composite(parts)

    /**
     * Call `rm_sections_polygon_f32`.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_polygon_f32`
     */
    @JvmStatic
    fun polygon(xy: FloatArray): SectionF32 = J.polygon(xy)

    /**
     * Call `rm_sections_polygon_plastic_f32`.
     * @param xy xy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_polygon_plastic_f32`
     */
    @JvmStatic
    fun polygonPlastic(xy: FloatArray): PlasticF32 = J.polygonPlastic(xy)

    /**
     * Call `rm_sections_composite_f32`.
     * @param parts parts input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_composite_f32`
     */
    @JvmStatic
    fun composite(parts: Array<PartF32>): SectionF32 = J.composite(parts)

    /**
     * Call `rm_sections_torsion_circle`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_circle`
     */
    @JvmStatic
    fun torsionCircle(diameter: Double): Double = J.torsionCircle(diameter)

    /**
     * Call `rm_sections_torsion_circle_f32`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_circle_f32`
     */
    @JvmStatic
    fun torsionCircle(diameter: Float): Float = J.torsionCircle(diameter)

    /**
     * Call `rm_sections_torsion_hollow_circle`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_hollow_circle`
     */
    @JvmStatic
    fun torsionHollowCircle(diameter: Double, thickness: Double): Double = J.torsionHollowCircle(diameter, thickness)

    /**
     * Call `rm_sections_torsion_hollow_circle_f32`.
     * @param diameter diameter input; lengths in one unit and angles in radians
     * @param thickness thickness input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_hollow_circle_f32`
     */
    @JvmStatic
    fun torsionHollowCircle(diameter: Float, thickness: Float): Float = J.torsionHollowCircle(diameter, thickness)

    /**
     * Call `rm_sections_torsion_ellipse`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_ellipse`
     */
    @JvmStatic
    fun torsionEllipse(width: Double, height: Double): Double = J.torsionEllipse(width, height)

    /**
     * Call `rm_sections_torsion_ellipse_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_ellipse_f32`
     */
    @JvmStatic
    fun torsionEllipse(width: Float, height: Float): Float = J.torsionEllipse(width, height)

    /**
     * Call `rm_sections_torsion_equilateral_triangle`.
     * @param side side input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_equilateral_triangle`
     */
    @JvmStatic
    fun torsionEquilateralTriangle(side: Double): Double = J.torsionEquilateralTriangle(side)

    /**
     * Call `rm_sections_torsion_equilateral_triangle_f32`.
     * @param side side input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_equilateral_triangle_f32`
     */
    @JvmStatic
    fun torsionEquilateralTriangle(side: Float): Float = J.torsionEquilateralTriangle(side)

    /**
     * Call `rm_sections_torsion_rectangle`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_rectangle`
     */
    @JvmStatic
    fun torsionRectangle(width: Double, height: Double): Double = J.torsionRectangle(width, height)

    /**
     * Call `rm_sections_torsion_rectangle_f32`.
     * @param width width input; lengths in one unit and angles in radians
     * @param height height input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_rectangle_f32`
     */
    @JvmStatic
    fun torsionRectangle(width: Float, height: Float): Float = J.torsionRectangle(width, height)

    /**
     * Call `rm_sections_torsion_thin_wall_closed`.
     * @param enclosedArea enclosedArea input; lengths in one unit and angles in radians
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_thin_wall_closed`
     */
    @JvmStatic
    fun torsionThinWallClosed(enclosedArea: Double, segments: DoubleArray): Double = J.torsionThinWallClosed(enclosedArea, segments)

    /**
     * Call `rm_sections_torsion_thin_wall_open_approx`.
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_thin_wall_open_approx`
     */
    @JvmStatic
    fun torsionThinWallOpenApprox(segments: DoubleArray): Double = J.torsionThinWallOpenApprox(segments)

    /**
     * Call `rm_sections_torsion_thin_wall_closed_f32`.
     * @param enclosedArea enclosedArea input; lengths in one unit and angles in radians
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_thin_wall_closed_f32`
     */
    @JvmStatic
    fun torsionThinWallClosed(enclosedArea: Float, segments: FloatArray): Float = J.torsionThinWallClosed(enclosedArea, segments)

    /**
     * Call `rm_sections_torsion_thin_wall_open_approx_f32`.
     * @param segments segments input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_torsion_thin_wall_open_approx_f32`
     */
    @JvmStatic
    fun torsionThinWallOpenApprox(segments: FloatArray): Float = J.torsionThinWallOpenApprox(segments)

    /**
     * Call `rm_sections_fem_torsion_constant`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_torsion_constant`
     */
    @JvmStatic
    fun femTorsionConstant(nodes: DoubleArray, triangles: LongArray): Double = J.femTorsionConstant(nodes, triangles)

    /**
     * Call `rm_sections_fem_warping_constant`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied warping constant in length to the sixth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_warping_constant`
     */
    @JvmStatic
    fun femWarpingConstant(nodes: DoubleArray, triangles: LongArray): Double = J.femWarpingConstant(nodes, triangles)

    /**
     * Call `rm_sections_fem_shear_centre`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_centre`
     */
    @JvmStatic
    fun femShearCentre(nodes: DoubleArray, triangles: LongArray): Point = J.femShearCentre(nodes, triangles)

    /**
     * Call `rm_sections_fem_shear_areas_pilkey`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_areas_pilkey`
     */
    @JvmStatic
    fun femShearAreasPilkey(nodes: DoubleArray, triangles: LongArray, poissonRatio: Double): ShearAreas = J.femShearAreasPilkey(nodes, triangles, poissonRatio)

    /**
     * Call `rm_sections_fem_shear_areas_cowper`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_areas_cowper`
     */
    @JvmStatic
    fun femShearAreasCowper(nodes: DoubleArray, triangles: LongArray, poissonRatio: Double): ShearAreas = J.femShearAreasCowper(nodes, triangles, poissonRatio)

    /**
     * Call `rm_sections_fem_torsion_constant_f32`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied torsion or warping constant in length to the fourth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_torsion_constant_f32`
     */
    @JvmStatic
    fun femTorsionConstant(nodes: FloatArray, triangles: LongArray): Float = J.femTorsionConstant(nodes, triangles)

    /**
     * Call `rm_sections_fem_warping_constant_f32`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied warping constant in length to the sixth power
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_warping_constant_f32`
     */
    @JvmStatic
    fun femWarpingConstant(nodes: FloatArray, triangles: LongArray): Float = J.femWarpingConstant(nodes, triangles)

    /**
     * Call `rm_sections_fem_shear_centre_f32`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_centre_f32`
     */
    @JvmStatic
    fun femShearCentre(nodes: FloatArray, triangles: LongArray): PointF32 = J.femShearCentre(nodes, triangles)

    /**
     * Call `rm_sections_fem_shear_areas_pilkey_f32`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_areas_pilkey_f32`
     */
    @JvmStatic
    fun femShearAreasPilkey(nodes: FloatArray, triangles: LongArray, poissonRatio: Float): ShearAreasF32 = J.femShearAreasPilkey(nodes, triangles, poissonRatio)

    /**
     * Call `rm_sections_fem_shear_areas_cowper_f32`.
     * @param nodes nodes input; lengths in one unit and angles in radians
     * @param triangles triangles input; lengths in one unit and angles in radians
     * @param poissonRatio poissonRatio input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_fem_shear_areas_cowper_f32`
     */
    @JvmStatic
    fun femShearAreasCowper(nodes: FloatArray, triangles: LongArray, poissonRatio: Float): ShearAreasF32 = J.femShearAreasCowper(nodes, triangles, poissonRatio)

    /**
     * Call `rm_sections_shift`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param area area input; lengths in one unit and angles in radians
     * @param dx dx input; lengths in one unit and angles in radians
     * @param dy dy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_shift`
     */
    @JvmStatic
    fun shift(ixx: Double, iyy: Double, ixy: Double, area: Double, dx: Double, dy: Double): Moments = J.shift(ixx, iyy, ixy, area, dx, dy)

    /**
     * Call `rm_sections_rotate`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param angle angle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_rotate`
     */
    @JvmStatic
    fun rotate(ixx: Double, iyy: Double, ixy: Double, angle: Double): Moments = J.rotate(ixx, iyy, ixy, angle)

    /**
     * Call `rm_sections_principal`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_principal`
     */
    @JvmStatic
    fun principal(ixx: Double, iyy: Double, ixy: Double): Principal = J.principal(ixx, iyy, ixy)

    /**
     * Call `rm_sections_shift_f32`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param area area input; lengths in one unit and angles in radians
     * @param dx dx input; lengths in one unit and angles in radians
     * @param dy dy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_shift_f32`
     */
    @JvmStatic
    fun shift(ixx: Float, iyy: Float, ixy: Float, area: Float, dx: Float, dy: Float): MomentsF32 = J.shift(ixx, iyy, ixy, area, dx, dy)

    /**
     * Call `rm_sections_rotate_f32`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @param angle angle input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_rotate_f32`
     */
    @JvmStatic
    fun rotate(ixx: Float, iyy: Float, ixy: Float, angle: Float): MomentsF32 = J.rotate(ixx, iyy, ixy, angle)

    /**
     * Call `rm_sections_principal_f32`.
     * @param ixx ixx input; lengths in one unit and angles in radians
     * @param iyy iyy input; lengths in one unit and angles in radians
     * @param ixy ixy input; lengths in one unit and angles in radians
     * @return copied result
     * @throws SectionsException if the C library rejects the input
     *
     * C functions: `rm_sections_principal_f32`
     */
    @JvmStatic
    fun principal(ixx: Float, iyy: Float, ixy: Float): PrincipalF32 = J.principal(ixx, iyy, ixy)

    /**
     * Decode a C code into an error kind.
     * @param code encoded C code
     * @return error kind
     *
     * C functions: `rm_sections_error_kind`
     */
    @JvmStatic
    fun errorKind(code: Int): ErrorKind = J.errorKind(code)

    /**
     * Get a C error kind name.
     * @param code encoded C code
     * @return static error name, copied to Java
     *
     * C functions: `rm_sections_error_kind_name`
     */
    @JvmStatic
    fun errorKindName(code: Int): String = J.errorKindName(code)

    /**
     * Get a C status name.
     * @param status encoded C status
     * @return status name, copied to Java
     *
     * C functions: `rm_sections_status_name`
     */
    @JvmStatic
    fun statusName(status: Int): String = J.statusName(status)

    /**
     * Get the native library version.
     * @return version string
     *
     * C functions: `rm_sections_version`
     */
    @JvmStatic
    fun version(): String = J.version()

    /**
     * Call `rm_sections_torsion_circle_propagate` with one measured number for each input, in the order of the plain method.
     * @param diameter measured diameter (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_circle_propagate`
     */
    @JvmStatic
    fun torsionCircle(diameter: Measured): UncertainResult = J.torsionCircle(diameter)

    /**
     * Call `rm_sections_torsion_circle_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_circle_propagate`
     */
    @JvmStatic
    fun torsionCirclePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainResult = J.torsionCirclePropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_torsion_hollow_circle_propagate` with one measured number for each input, in the order of the plain method.
     * @param diameter measured diameter (value and standard deviation)
     * @param thickness measured thickness (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_hollow_circle_propagate`
     */
    @JvmStatic
    fun torsionHollowCircle(diameter: Measured, thickness: Measured): UncertainResult = J.torsionHollowCircle(diameter, thickness)

    /**
     * Call `rm_sections_torsion_hollow_circle_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_hollow_circle_propagate`
     */
    @JvmStatic
    fun torsionHollowCirclePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainResult = J.torsionHollowCirclePropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_torsion_ellipse_propagate` with one measured number for each input, in the order of the plain method.
     * @param width measured width (value and standard deviation)
     * @param height measured height (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_ellipse_propagate`
     */
    @JvmStatic
    fun torsionEllipse(width: Measured, height: Measured): UncertainResult = J.torsionEllipse(width, height)

    /**
     * Call `rm_sections_torsion_ellipse_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_ellipse_propagate`
     */
    @JvmStatic
    fun torsionEllipsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainResult = J.torsionEllipsePropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_torsion_equilateral_triangle_propagate` with one measured number for each input, in the order of the plain method.
     * @param side measured side (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_equilateral_triangle_propagate`
     */
    @JvmStatic
    fun torsionEquilateralTriangle(side: Measured): UncertainResult = J.torsionEquilateralTriangle(side)

    /**
     * Call `rm_sections_torsion_equilateral_triangle_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_equilateral_triangle_propagate`
     */
    @JvmStatic
    fun torsionEquilateralTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainResult = J.torsionEquilateralTrianglePropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_torsion_rectangle_propagate` with one measured number for each input, in the order of the plain method.
     * @param width measured width (value and standard deviation)
     * @param height measured height (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_rectangle_propagate`
     */
    @JvmStatic
    fun torsionRectangle(width: Measured, height: Measured): UncertainResult = J.torsionRectangle(width, height)

    /**
     * Call `rm_sections_torsion_rectangle_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_torsion_rectangle_propagate`
     */
    @JvmStatic
    fun torsionRectanglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainResult = J.torsionRectanglePropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_shift_propagate` with one measured number for each input, in the order of the plain method.
     * @param ixx measured ixx (value and standard deviation)
     * @param iyy measured iyy (value and standard deviation)
     * @param ixy measured ixy (value and standard deviation)
     * @param area measured area (value and standard deviation)
     * @param dx measured dx (value and standard deviation)
     * @param dy measured dy (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_shift_propagate`
     */
    @JvmStatic
    fun shift(ixx: Measured, iyy: Measured, ixy: Measured, area: Measured, dx: Measured, dy: Measured): UncertainMoments = J.shift(ixx, iyy, ixy, area, dx, dy)

    /**
     * Call `rm_sections_shift_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_shift_propagate`
     */
    @JvmStatic
    fun shiftPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainMoments = J.shiftPropagate(value, stdDev, corr)

    /**
     * Call `rm_sections_rotate_propagate` with one measured number for each input, in the order of the plain method.
     * @param ixx measured ixx (value and standard deviation)
     * @param iyy measured iyy (value and standard deviation)
     * @param ixy measured ixy (value and standard deviation)
     * @param angle measured angle (value and standard deviation)
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_rotate_propagate`
     */
    @JvmStatic
    fun rotate(ixx: Measured, iyy: Measured, ixy: Measured, angle: Measured): UncertainMoments = J.rotate(ixx, iyy, ixy, angle)

    /**
     * Call `rm_sections_rotate_propagate` with arrays and a correlation matrix.
     * @param value input values, in the order of the plain method
     * @param stdDev standard deviations, one for each input
     * @param corr correlation matrix (inputs x inputs), or null for independent inputs
     * @return the uncertain result: value, standard deviation, gradient and warnings
     * @throws SectionsException if the C library rejects the input, or no output is available
     *
     * C functions: `rm_sections_rotate_propagate`
     */
    @JvmStatic
    fun rotatePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): UncertainMoments = J.rotatePropagate(value, stdDev, corr)

    /** Make a composite part with default values.
     * @param shape shape identifier, one of the `SHAPE_` constants
     * @param params up to six dimensions
     * @param dx horizontal translation, default 0
     * @param dy vertical translation, default 0
     * @param angle rotation in radians, default 0
     * @param weight signed area multiplier, default 1
     */
    @JvmStatic
    fun part(
        shape: Int,
        params: DoubleArray,
        dx: Double = 0.0,
        dy: Double = 0.0,
        angle: Double = 0.0,
        weight: Double = 1.0,
    ): Part = Part(shape, params, dx, dy, angle, weight)

    /** Make a float composite part with default values.
     * @param shape shape identifier, one of the `SHAPE_` constants
     * @param params up to six dimensions
     * @param dx horizontal translation, default 0
     * @param dy vertical translation, default 0
     * @param angle rotation in radians, default 0
     * @param weight signed area multiplier, default 1
     */
    @JvmStatic
    fun partF32(
        shape: Int,
        params: FloatArray,
        dx: Float = 0.0f,
        dy: Float = 0.0f,
        angle: Float = 0.0f,
        weight: Float = 1.0f,
    ): PartF32 = PartF32(shape, params, dx, dy, angle, weight)
}
