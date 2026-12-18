package sections

import (
	"math"
	"testing"
)

// Checks of the filleted I shape and the rounded hollow rectangle: identities from the corner geometry and the constructor limits.
// The replay against the Rust fixtures is not run here: the Go fixture folder has no filleted or rounded rows.

func TestFilletAddsFourCornerPiecesOfAreaOneMinusQuarterPi(t *testing.T) {
	sharp, err := NewIShapeSymmetric[float64](10, 6, 1, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	r := 0.4
	f, err := NewIShapeSymmetricFilleted[float64](10, 6, 1, 0.5, r)
	if err != nil {
		t.Fatal(err)
	}
	if f.RootRadius() != r {
		t.Errorf("root radius %g, want %g", f.RootRadius(), r)
	}
	s, err := sharp.Section()
	if err != nil {
		t.Fatal(err)
	}
	g, err := f.Section()
	if err != nil {
		t.Fatal(err)
	}
	want := s.Area + 4*(1-math.Pi/4)*r*r
	if math.Abs(g.Area-want) > 1e-12 {
		t.Errorf("area %g, want %g", g.Area, want)
	}
	// The flange width is 6, so the centroid is at x = 3 and at mid-depth y = 5.
	if math.Abs(g.Cx-3) > 1e-12 || math.Abs(g.Cy-5) > 1e-12 {
		t.Errorf("centroid (%g, %g), want (3, 5)", g.Cx, g.Cy)
	}
	if !(g.Ixx > s.Ixx && g.Iyy > s.Iyy) {
		t.Errorf("fillets must add inertia: Ixx %g vs %g, Iyy %g vs %g", g.Ixx, s.Ixx, g.Iyy, s.Iyy)
	}
}

func TestTinyFilletIsNearlySharp(t *testing.T) {
	sharp, err := NewIShapeSymmetric[float64](10, 6, 1, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	f, err := NewIShapeSymmetricFilleted[float64](10, 6, 1, 0.5, 1e-6)
	if err != nil {
		t.Fatal(err)
	}
	s, err := sharp.Section()
	if err != nil {
		t.Fatal(err)
	}
	g, err := f.Section()
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(g.Ixx-s.Ixx) > 1e-9*s.Ixx || math.Abs(g.Zpx-s.Zpx) > 1e-9*s.Zpx {
		t.Errorf("Ixx %g vs %g, Zpx %g vs %g", g.Ixx, s.Ixx, g.Zpx, s.Zpx)
	}
}

func TestFilletLimitsAreRejected(t *testing.T) {
	// Web-side limit: 2 r must be below flange_width - web_thickness = 5.5; flange-side limit: below depth - 2 t = 8.
	if _, err := NewIShapeSymmetricFilleted[float64](10, 6, 1, 0.5, 2.75); err == nil {
		t.Error("r with 2r = flange_width - web_thickness must be rejected")
	}
	if _, err := NewIShapeSymmetricFilleted[float64](10, 6, 1, 0.5, 4); err == nil {
		t.Error("r with 2r = depth - 2t must be rejected")
	}
	if _, err := NewIShapeSymmetricFilleted[float64](10, 6, 1, 0.5, 0); err == nil {
		t.Error("zero root radius must be rejected")
	}
}

func TestRoundedTubeSectionAndLimits(t *testing.T) {
	tube, err := NewHollowRectangleRounded[float64](8, 6, 0.5, 1)
	if err != nil {
		t.Fatal(err)
	}
	if tube.OuterRadius() != 1 {
		t.Errorf("outer radius %g, want 1", tube.OuterRadius())
	}
	s, err := tube.Section()
	if err != nil {
		t.Fatal(err)
	}
	sharp, err := NewHollowRectangle[float64](8, 6, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	ss, err := sharp.Section()
	if err != nil {
		t.Fatal(err)
	}
	if !(s.Area > 0 && s.Area < ss.Area) || !(s.Zpx > 0 && s.Zpy > 0) {
		t.Errorf("rounded area %g must be positive and below sharp area %g", s.Area, ss.Area)
	}
	if math.Abs(s.Cx-4) > 1e-12 || math.Abs(s.Cy-3) > 1e-12 {
		t.Errorf("centroid (%g, %g), want (4, 3)", s.Cx, s.Cy)
	}
	// Radius equal to the thickness, radius at half the height (2 r not below 6), and zero: all rejected.
	for _, ro := range []float64{0.5, 3, 0} {
		if _, err := NewHollowRectangleRounded[float64](8, 6, 0.5, ro); err == nil {
			t.Errorf("outer radius %g must be rejected", ro)
		}
	}
}
