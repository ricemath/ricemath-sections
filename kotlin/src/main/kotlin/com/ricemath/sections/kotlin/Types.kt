// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.sections.kotlin

import com.ricemath.sections.Sections as J

/**
 * Copied section result.
 *
 * Fields: area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, cLeft, cRight, cBottom, cTop, zxBottom, zxTop, zyLeft, zyRight, zpx, zpy.
 */
typealias Section = J.Section

/**
 * Copied section result.
 *
 * Fields: area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, cLeft, cRight, cBottom, cTop, zxBottom, zxTop, zyLeft, zyRight, zpx, zpy.
 */
typealias SectionF32 = J.SectionF32

/**
 * Copied plastic result.
 *
 * Fields: zpx, zpy, xPna, yPna.
 */
typealias Plastic = J.Plastic

/**
 * Copied plastic result.
 *
 * Fields: zpx, zpy, xPna, yPna.
 */
typealias PlasticF32 = J.PlasticF32

/**
 * Copied moments result.
 *
 * Fields: ixx, iyy, ixy.
 */
typealias Moments = J.Moments

/**
 * Copied moments result.
 *
 * Fields: ixx, iyy, ixy.
 */
typealias MomentsF32 = J.MomentsF32

/**
 * Copied principal result.
 *
 * Fields: i1, i2, theta.
 */
typealias Principal = J.Principal

/**
 * Copied principal result.
 *
 * Fields: i1, i2, theta.
 */
typealias PrincipalF32 = J.PrincipalF32

/**
 * Copied shear-area result.
 *
 * Fields: asy, asz, ky, kz.
 */
typealias ShearAreas = J.ShearAreas

/**
 * Copied shear-area result.
 *
 * Fields: asy, asz, ky, kz.
 */
typealias ShearAreasF32 = J.ShearAreasF32

/**
 * Copied point result.
 *
 * Fields: x, y.
 */
typealias Point = J.Point

/**
 * Copied point result.
 *
 * Fields: x, y.
 */
typealias PointF32 = J.PointF32

/**
 * A composite part; params follow the selected shape's argument order.
 *
 * Fields: shape, params, dx, dy, angle, weight.
 */
typealias Part = J.Part

/**
 * A composite part; params follow the selected shape's argument order.
 *
 * Fields: shape, params, dx, dy, angle, weight.
 */
typealias PartF32 = J.PartF32

/** A measured number: a value and its standard deviation. */
typealias Measured = com.ricemath.sections.Measured

/** One output of an uncertain call. */
typealias UncertainResult = com.ricemath.sections.UncertainResult

/** Uncertain moments. */
typealias UncertainMoments = com.ricemath.sections.UncertainMoments

/** The error of a calculation. */
typealias SectionsException = com.ricemath.sections.SectionsException

/** The kind of an error. */
typealias ErrorKind = com.ricemath.sections.SectionsException.Kind

