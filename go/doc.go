// Package sections calculates the geometric properties of plane cross sections.
// It is a port of the Rust crate ricemath-sections of the same repository.
//
// The package gives area, centroid, second moments of area, principal axes,
// elastic and plastic section moduli and the St. Venant torsion constant.
// It is pure Go and uses the standard library only. It needs no cgo and no other module.
//
// The package is unit-neutral. Use one length unit L for all lengths.
// Areas are in L², moduli are in L³, second moments and torsion constants are in L⁴.
// Angles are in radians. The package has no shape database, no material data and no design code check.
//
// # Types
//
// [Float] is float32 or float64. Each shape is a type, for example [Rectangle],
// [Circle], [IShape], [Angle] and [Composite]. Each shape has a checked constructor,
// for example [NewRectangle]. A constructor returns the shape and an error.
// Call the Section method of the shape to get a [Section].
// [Polygon] and [PolygonPlastic] work on a list of vertices.
// [Shift], [Rotate] and [PrincipalOf] move and turn results.
// The functions with the name prefix Torsion give the torsion constant.
//
// # Errors
//
// A function reports an invalid input as an error value and does not panic.
// Use [errors.Is] with [ErrInvalidInput], [ErrTooFewVertices], [ErrZeroArea]
// and [ErrOutOfRange]. Use [errors.As] with [InvalidInputError],
// [TooFewVerticesError], [ZeroAreaError] or [OutOfRangeError] to read the details.
//
// # Examples
//
// See the examples of this package in example_test.go.
// They are shown on this page with their output.
package sections
