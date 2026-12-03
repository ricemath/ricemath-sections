//! NEON lane kernels. Same operations in the same order as the scalar kernels, no fused
//! multiply-add, min and max as ordered compares and selects, so every lane has the scalar bits.
use super::{scalar_edge, scalar_scale};
use crate::batch::kernel::rectangle_terms;
use core::arch::aarch64 as arch;

macro_rules! kernels {
    ($t:ty, $w:literal, $v:ty, $edge:ident, $scale:ident, $rect:ident, $ld1:path, $st1:path,
     $set1:path, $add:path, $sub:path, $mul:path, $div:path, $lt:path, $gt:path, $bsl:path,
     $neg:path) => {
        #[target_feature(enable = "neon")]
        fn ld(a: &[$t; $w]) -> $v {
            // SAFETY: the array holds exactly one vector of lanes.
            unsafe { $ld1(a.as_ptr()) }
        }
        #[target_feature(enable = "neon")]
        fn st(v: $v, a: &mut [$t; $w]) {
            // SAFETY: the array holds exactly one vector of lanes.
            unsafe { $st1(a.as_mut_ptr(), v) }
        }
        fn rows(chunk: &[[$t; 10]]) -> [[$t; $w]; 10] {
            let mut s = [[0.0; $w]; 10];
            for (k, lane) in chunk.iter().enumerate() {
                for (row, &val) in s.iter_mut().zip(lane) {
                    if let Some(d) = row.get_mut(k) {
                        *d = val;
                    }
                }
            }
            s
        }
        fn unrows(chunk: &mut [[$t; 10]], s: &[[$t; $w]; 10]) {
            for (k, lane) in chunk.iter_mut().enumerate() {
                for (row, d) in s.iter().zip(lane.iter_mut()) {
                    if let Some(&val) = row.get(k) {
                        *d = val;
                    }
                }
            }
        }
        /// # Safety
        /// The CPU must support NEON. All six inputs must have `lanes.len()` elements.
        #[target_feature(enable = "neon")]
        pub(in crate::simd) unsafe fn $edge(v: [&[$t]; 6], lanes: &mut [[$t; 10]]) {
            let full = lanes.len() - lanes.len() % $w;
            let (head, tail) = lanes.split_at_mut(full);
            for (k, chunk) in head.chunks_exact_mut($w).enumerate() {
                let r = v.map(|s| {
                    s.get(k * $w..k * $w + $w)
                        .and_then(|c| <&[$t; $w]>::try_from(c).ok())
                });
                let [Some(ox), Some(oy), Some(x), Some(y), Some(nx), Some(ny)] = r else {
                    continue;
                };
                let (ox, oy) = (ld(ox), ld(oy));
                let (x0, y0) = ($sub(ld(x), ox), $sub(ld(y), oy));
                let (x1, y1) = ($sub(ld(nx), ox), $sub(ld(ny), oy));
                let cr = $sub($mul(x0, y1), $mul(x1, y0));
                let two = $set1(2.0);
                let mut s = rows(chunk);
                let [a, sx, sy, sxx, syy, sxy, x_min, x_max, y_min, y_max] = s.each_mut();
                let upd = |p: &mut [$t; $w], d: $v| st($add(ld(p), d), p);
                upd(a, cr);
                upd(sx, $mul(cr, $add(x0, x1)));
                upd(sy, $mul(cr, $add(y0, y1)));
                upd(
                    sxx,
                    $mul(cr, $add($add($mul(y0, y0), $mul(y0, y1)), $mul(y1, y1))),
                );
                upd(
                    syy,
                    $mul(cr, $add($add($mul(x0, x0), $mul(x0, x1)), $mul(x1, x1))),
                );
                let t = $add(
                    $add($mul(x0, y1), $mul($mul(two, x0), y0)),
                    $mul($mul(two, x1), y1),
                );
                upd(sxy, $mul(cr, $add(t, $mul(x1, y0))));
                let pick = |p: &mut [$t; $w], c: $v, lt: bool| {
                    let old = ld(p);
                    let mask = if lt { $lt(c, old) } else { $gt(c, old) };
                    st($bsl(mask, c, old), p);
                };
                pick(x_min, x0, true);
                pick(x_max, x0, false);
                pick(y_min, y0, true);
                pick(y_max, y0, false);
                unrows(chunk, &s);
            }
            let [ox, oy, x, y, nx, ny] = v.map(|s| s.get(full..).unwrap_or(&[]));
            scalar_edge([ox, oy, x, y, nx, ny], tail);
        }
        /// # Safety
        /// The CPU must support NEON.
        #[target_feature(enable = "neon")]
        pub(in crate::simd) unsafe fn $scale(lanes: &mut [[$t; 10]]) {
            let full = lanes.len() - lanes.len() % $w;
            let (head, tail) = lanes.split_at_mut(full);
            for chunk in head.chunks_exact_mut($w) {
                let mut s = rows(chunk);
                let mut r = [$set1(0.0); 6];
                for ((dst, row), d) in r.iter_mut().zip(&s).zip([2.0, 6.0, 6.0, 12.0, 12.0, 24.0]) {
                    *dst = $div(ld(row), $set1(d));
                }
                let mask = $lt(r[0], $set1(0.0));
                for (dst, row) in r.iter_mut().zip(s.iter_mut()) {
                    *dst = $bsl(mask, $neg(*dst), *dst);
                    st(*dst, row);
                }
                unrows(chunk, &s);
            }
            scalar_scale(tail);
        }
        /// # Safety
        /// The CPU must support NEON. All slices must have the same length.
        #[target_feature(enable = "neon")]
        pub(in crate::simd) unsafe fn $rect(bh: (&[$t], &[$t]), mut out: [&mut [$t]; 7]) {
            let full = bh.0.len() - bh.0.len() % $w;
            let pairs = bh.0.chunks_exact($w).zip(bh.1.chunks_exact($w));
            for (k, (b, h)) in pairs.enumerate() {
                let (Ok(b), Ok(h)) = (<&[$t; $w]>::try_from(b), <&[$t; $w]>::try_from(h)) else {
                    continue;
                };
                let (b, h) = (ld(b), ld(h));
                let (half, twelve, four) = ($set1(0.5), $set1(12.0), $set1(4.0));
                let bh_ = $mul(b, h);
                let terms = [
                    bh_,
                    $mul(b, half),
                    $mul(h, half),
                    $div($mul($mul(bh_, h), h), twelve),
                    $div($mul($mul($mul(h, b), b), b), twelve),
                    $div($mul(bh_, h), four),
                    $div($mul($mul(h, b), b), four),
                ];
                let mut r = [[0.0; $w]; 7];
                for (row, term) in r.iter_mut().zip(terms) {
                    st(term, row);
                }
                for (o, row) in out.iter_mut().zip(&r) {
                    if let Some(d) = o.get_mut(k * $w..k * $w + $w) {
                        d.copy_from_slice(row);
                    }
                }
            }
            let [a, x, y, xx, yy, px, py] = out.map(|o| o.get_mut(full..).unwrap_or_default());
            let (b, h) = (
                bh.0.get(full..).unwrap_or(&[]),
                bh.1.get(full..).unwrap_or(&[]),
            );
            rectangle_terms((b, h), a, x, y, xx, yy, px, py);
        }
    };
}
mod f64k {
    use super::{arch, rectangle_terms, scalar_edge, scalar_scale};
    kernels!(
        f64,
        2,
        arch::float64x2_t,
        edge_f64,
        scale_f64,
        rect_f64,
        arch::vld1q_f64,
        arch::vst1q_f64,
        arch::vdupq_n_f64,
        arch::vaddq_f64,
        arch::vsubq_f64,
        arch::vmulq_f64,
        arch::vdivq_f64,
        arch::vcltq_f64,
        arch::vcgtq_f64,
        arch::vbslq_f64,
        arch::vnegq_f64
    );
}
mod f32k {
    use super::{arch, rectangle_terms, scalar_edge, scalar_scale};
    kernels!(
        f32,
        4,
        arch::float32x4_t,
        edge_f32,
        scale_f32,
        rect_f32,
        arch::vld1q_f32,
        arch::vst1q_f32,
        arch::vdupq_n_f32,
        arch::vaddq_f32,
        arch::vsubq_f32,
        arch::vmulq_f32,
        arch::vdivq_f32,
        arch::vcltq_f32,
        arch::vcgtq_f32,
        arch::vbslq_f32,
        arch::vnegq_f32
    );
}
pub(in crate::simd) use f32k::{edge_f32, rect_f32, scale_f32};
pub(in crate::simd) use f64k::{edge_f64, rect_f64, scale_f64};

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::{edge_f32, edge_f64, rect_f32, rect_f64, scale_f32, scale_f64};
    use super::{rectangle_terms, scalar_edge, scalar_scale};
    use crate::Float;
    use std::vec::Vec;

    fn next(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    fn zeros<T: Float + Default>(n: usize) -> Vec<T> {
        let mut values = Vec::new();
        values.resize(n, T::ZERO);
        values
    }
    fn val<T: Float + Default + core::ops::Rem<Output = T>>(s: &mut u64) -> T {
        let r = next(s);
        let sub = T::MIN_POSITIVE / T::TWO;
        let special = [
            T::ZERO,
            -T::ZERO,
            sub,
            -sub,
            T::MAX,
            -T::MAX,
            T::MAX / T::from_f64(4.0),
            T::ONE,
            -T::ONE,
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NEG_INFINITY),
            T::from_f64(f64::NAN),
        ];
        let scales = [1.0_f64, 1024.0, 0.125, 1_048_576.0];
        let picked = usize::try_from(r >> 62).unwrap_or(0);
        let scale = scales.get(picked).copied().unwrap_or(1.0);
        if r % 7 == 0 {
            let i = usize::try_from((r >> 8) % 12).unwrap_or(0);
            return special.get(i).copied().unwrap_or(T::ZERO);
        }
        let unit = f64::from(u32::try_from(r >> 32).unwrap_or(0)) / 4_294_967_296.0;
        T::from_f64((unit - 0.5) * scale)
    }
    fn eq<T: Float>(a: T, b: T) -> bool {
        (a.is_nan() && b.is_nan()) || a.to_f64().to_bits() == b.to_f64().to_bits()
    }
    fn same<T: Float>(a: &[[T; 10]], b: &[[T; 10]]) -> bool {
        a.iter()
            .zip(b)
            .all(|(x, y)| x.iter().zip(y).all(|(&p, &q)| eq(p, q)))
    }

    #[test]
    fn next_returns_and_updates_exact_state() {
        // Carry-free bit-set arithmetic gives these images of the input bits.
        for (initial, expected) in [
            (0, 0),
            (1, 0x4082_2041),
            (0x8000_0000_0000_0000, 0x8100_0000_0000_0000),
            (0x9e37_79b9_7f4a_7c15, 0xdc1b_77ae_0bf3_4dad),
        ] {
            let mut state = initial;
            assert_eq!(next(&mut state), expected);
            assert_eq!(state, expected);
        }
    }

    macro_rules! helper_contracts {
        ($t:ty, $zeros:ident, $val:ident, $eq:ident, $same:ident) => {
            #[test]
            fn $zeros() {
                for n in [0, 1, 2, 4, 9] {
                    let values = zeros::<$t>(n);
                    assert_eq!(values.len(), n);
                    for value in values {
                        assert_eq!(value.to_bits(), 0);
                    }
                }
            }

            #[test]
            fn $val() {
                // Seeds are preimages under the invertible XOR shifts. Their images
                // are multiples of seven with successive special-value indices.
                let sub = <$t>::from_bits(<$t>::MIN_POSITIVE.to_bits() >> 1);
                for (seed, image, expected) in [
                    (0, 0, 0.0),
                    (0xa6e5_776b_1a7a_874d, 0x103, -0.0),
                    (0x4dda_ee56_30f5_2e9b, 0x206, sub),
                    (0xd00e_4170_6f0a_5a36, 0x302, -sub),
                    (0xd6f7_b4fb_ab64_6917, 0x405, <$t>::MAX),
                    (0x4b23_1bdd_f49b_1dba, 0x501, -<$t>::MAX),
                    (0xa01c_82e0_de14_b46c, 0x604, <$t>::MAX * 0.25),
                    (0x3dc8_2dc6_81eb_c0c1, 0x700, 1.0),
                    (0xe0ad_01a0_9c46_e60f, 0x803, -1.0),
                    (0xc314_5da9_dbe3_14ef, 0x906, <$t>::INFINITY),
                    (0x9646_37bb_e936_3b74, 0xa02, <$t>::NEG_INFINITY),
                ] {
                    let mut state = seed;
                    let actual = val::<$t>(&mut state);
                    assert_eq!(state, image);
                    assert_eq!(actual.to_bits(), expected.to_bits(), "seed={seed:x}");
                }
                let mut state = 0xc934_8d6c_9a26_e50f;
                assert!(val::<$t>(&mut state).is_nan());
                assert_eq!(state, 0xb05);

                // Exact dyadic values cover every scale and both signs, including
                // the midpoint and the largest possible upper 32-bit integer.
                for (seed, expected) in [
                    (0x7ffb_ffdb_f6cd_9224, -0.5),
                    (0x3e78_f1c3_860c_1020, -0.375),
                    (0x030a_1c5c_fad5_b264, -256.0),
                    (0x8608_3855_eafd_f2a5, 0.0),
                    (0xfaf9_dbd2_e6e5_d2e5, 262_144.0),
                    (0xaaa5_5525_4912_3870, 524_287.999_755_859_4),
                ] {
                    let actual = val::<$t>(&mut { seed });
                    assert_eq!(actual.to_bits(), <$t>::from_f64(expected).to_bits());
                }
            }

            #[test]
            fn $eq() {
                let nan = <$t>::NAN;
                let payload = <$t>::from_bits(nan.to_bits() | 1);
                for (a, b) in [
                    (0.0, 0.0),
                    (-0.0, -0.0),
                    (-1.0, -1.0),
                    (<$t>::INFINITY, <$t>::INFINITY),
                    (<$t>::NEG_INFINITY, <$t>::NEG_INFINITY),
                    (nan, nan),
                    (nan, payload),
                    (nan, -payload),
                ] {
                    assert!(eq::<$t>(a, b));
                }
                for (a, b) in [
                    (0.0, -0.0),
                    (-0.0, 0.0),
                    (1.0, -1.0),
                    (nan, 1.0),
                    (1.0, nan),
                    (<$t>::INFINITY, <$t>::NEG_INFINITY),
                ] {
                    assert!(!eq::<$t>(a, b));
                }
            }

            #[test]
            fn $same() {
                assert!(same::<$t>(&[], &[]));
                let a = [[0.0; 10]; 2];
                assert!(same::<$t>(&a, &a));
                for row in 0..2 {
                    for column in 0..10 {
                        let mut b = a;
                        if let Some(value) = b.get_mut(row).and_then(|r| r.get_mut(column)) {
                            *value = -0.0;
                        }
                        assert!(!same::<$t>(&a, &b), "row={row} column={column}");
                    }
                }
                let a = [[<$t>::NAN; 10]; 2];
                let b = [[-<$t>::NAN; 10]; 2];
                assert!(same::<$t>(&a, &b));
            }
        };
    }
    helper_contracts!(
        f64,
        zeros_have_requested_length_and_positive_zero_f64,
        val_covers_specials_and_scales_f64,
        eq_accepts_only_matching_bits_or_two_nans_f64,
        same_checks_every_lane_field_f64
    );
    helper_contracts!(
        f32,
        zeros_have_requested_length_and_positive_zero_f32,
        val_covers_specials_and_scales_f32,
        eq_accepts_only_matching_bits_or_two_nans_f32,
        same_checks_every_lane_field_f32
    );
    macro_rules! compare {
        ($t:ty, $edge:ident, $scale:ident, $rect:ident, $name:ident) => {
            #[test]
            fn $name() {
                let mut s = 0x9E37_79B9_7F4A_7C15_u64;
                // 20_007 rounds cover 100_035 lanes and every length from 1 to 9.
                for round in 0..20_007 {
                    let n = round % 9 + 1;
                    let v: Vec<Vec<$t>> = (0..6)
                        .map(|_| (0..n).map(|_| val(&mut s)).collect())
                        .collect();
                    let lanes: Vec<[$t; 10]> =
                        (0..n).map(|_| [(); 10].map(|()| val(&mut s))).collect();
                    let (mut fast, mut slow) = (lanes.clone(), lanes);
                    let r = |i: usize| v.get(i).map_or(&[][..], Vec::as_slice);
                    let all = [r(0), r(1), r(2), r(3), r(4), r(5)];
                    // SAFETY: NEON is in the target baseline; all inputs have `n` elements.
                    unsafe { $edge(all, &mut fast) };
                    scalar_edge(all, &mut slow);
                    assert!(same(&fast, &slow), "edge n={n}");
                    // SAFETY: NEON is in the target baseline.
                    unsafe { $scale(&mut fast) };
                    scalar_scale(&mut slow);
                    assert!(same(&fast, &slow), "scale n={n}");
                    let mut a: [Vec<$t>; 7] = core::array::from_fn(|_| zeros(n));
                    let mut b = a.clone();
                    let [p, q, r2, s2, t2, u, w] = a.each_mut().map(Vec::as_mut_slice);
                    // SAFETY: NEON is in the target baseline; all slices have `n` elements.
                    unsafe { $rect((r(0), r(1)), [p, q, r2, s2, t2, u, w]) };
                    let [p, q, r2, s2, t2, u, w] = b.each_mut().map(Vec::as_mut_slice);
                    rectangle_terms((r(0), r(1)), p, q, r2, s2, t2, u, w);
                    let flat = |m: &[Vec<$t>]| m.iter().flatten().copied().collect::<Vec<$t>>();
                    assert!(
                        flat(&a).iter().zip(flat(&b)).all(|(&x, y)| eq(x, y)),
                        "rect n={n}"
                    );
                }
            }
        };
    }
    compare!(f64, edge_f64, scale_f64, rect_f64, neon_matches_scalar_f64);
    compare!(f32, edge_f32, scale_f32, rect_f32, neon_matches_scalar_f32);
}
