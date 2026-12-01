package sections

import "testing"

func channelOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewChannel(p[0], p[1], p[2], p[3]))
}

func teeOf[T Float](p []T) (Section[T], error) { return sectionOf[T](NewTee(p[0], p[1], p[2], p[3])) }

func TestReplayChannelAndTee(t *testing.T) {
	replayShape(t, "channel", channelOf[float64], 30, 20)
	replayShape(t, "channel", channelOf[float32], 30, 22)
	replayShape(t, "tee", teeOf[float64], 30, 20)
	replayShape(t, "tee", teeOf[float32], 30, 22)
}

var channelTeeCases = [][4]float64{{10, 4, 1, 0.5}, {3.7, 2.1, 0.3, 0.2}, {250, 80, 12, 7}}

// partMoments gives the Ixx and Iyy of a rectangle w x h about the point (px, py), for a whole with its centroid at (cx, cy).
func partMoments(t *testing.T, w, h, px, py float64, whole Section[float64]) (float64, float64) {
	t.Helper()
	r, m := rectangle(t, w, h)
	s := Shift(m, r.Area, whole.Cx-px, whole.Cy-py)
	return s.Ixx, s.Iyy
}

func TestChannelPartsGiveTheWhole(t *testing.T) {
	for _, c := range channelTeeCases {
		d, bf, tf, tw := c[0], c[1], c[2], c[3]
		s := must(t, channelOf[float64], d, bf, tf, tw)
		area := 2*bf*tf + tw*(d-2*tf)
		a, _ := partMoments(t, bf, tf, bf/2, tf/2, s)
		b, _ := partMoments(t, bf, tf, bf/2, d-tf/2, s)
		w, _ := partMoments(t, tw, d-2*tf, tw/2, d/2, s)
		within(t, 16, [3]float64{s.Area, area, area}, [3]float64{a + b + w, s.Ixx, s.Ixx})
		within(t, 8, [3]float64{s.Cy, d / 2, d})
	}
}

func TestTeePartsGiveTheWhole(t *testing.T) {
	for _, c := range channelTeeCases {
		d, bf, tf, tw := c[0], c[1], c[2], c[3]
		s := must(t, teeOf[float64], d, bf, tf, tw)
		area := bf*tf + tw*(d-tf)
		ax, ay := partMoments(t, bf, tf, bf/2, d-tf/2, s)
		bx, by := partMoments(t, tw, d-tf, bf/2, (d-tf)/2, s)
		within(t, 16, [3]float64{s.Area, area, area}, [3]float64{ax + bx, s.Ixx, s.Ixx}, [3]float64{ay + by, s.Iyy, s.Iyy})
		within(t, 8, [3]float64{s.Cx, bf / 2, bf})
	}
}
