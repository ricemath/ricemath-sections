package sections

import (
	"errors"
	"strconv"
)

// The sentinel of each error type, for errors.Is.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrTooFewVertices = errors.New("too few vertices")
	ErrZeroArea       = errors.New("zero area")
	ErrOutOfRange     = errors.New("out of range")
)

// InvalidInputError reports an input that is not valid.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// TooFewVerticesError reports a polygon with fewer than 3 vertices.
type TooFewVerticesError struct{ Count int }

func (e *TooFewVerticesError) Error() string {
	return "a polygon needs at least 3 vertices, got " + strconv.Itoa(e.Count)
}

// Is reports whether target is ErrTooFewVertices.
func (e *TooFewVerticesError) Is(target error) bool { return target == ErrTooFewVertices }

// ZeroAreaError reports an area of 0.
type ZeroAreaError struct{}

func (e *ZeroAreaError) Error() string { return "the area is 0" }

// Is reports whether target is ErrZeroArea.
func (e *ZeroAreaError) Is(target error) bool { return target == ErrZeroArea }

// OutOfRangeError reports a result that is out of the range of the float type.
type OutOfRangeError struct{ Name string }

func (e *OutOfRangeError) Error() string {
	return "result " + e.Name + " is out of the range of the float type"
}

// Is reports whether target is ErrOutOfRange.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }
