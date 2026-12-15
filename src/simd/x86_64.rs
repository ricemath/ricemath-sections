//! AVX2 lane kernels. Same operations in the same order as the scalar kernels, no FMA,
//! min and max as ordered compares and blends, so every lane has the scalar bits.
use super::{scalar_edge, scalar_scale};
use crate::batch::kernel::rectangle_terms;
use core::arch::x86_64 as arch;

#[target_feature(enable = "avx2")]
fn lt_pd(a: arch::__m256d, b: arch::__m256d) -> arch::__m256d {
    arch::_mm256_cmp_pd::<{ arch::_CMP_LT_OQ }>(a, b)
}
#[target_feature(enable = "avx2")]
fn gt_pd(a: arch::__m256d, b: arch::__m256d) -> arch::__m256d {
    arch::_mm256_cmp_pd::<{ arch::_CMP_GT_OQ }>(a, b)
}
#[target_feature(enable = "avx2")]
fn lt_ps(a: arch::__m256, b: arch::__m256) -> arch::__m256 {
    arch::_mm256_cmp_ps::<{ arch::_CMP_LT_OQ }>(a, b)
}
#[target_feature(enable = "avx2")]
fn gt_ps(a: arch::__m256, b: arch::__m256) -> arch::__m256 {
    arch::_mm256_cmp_ps::<{ arch::_CMP_GT_OQ }>(a, b)
}

macro_rules! kernels {
    ($t:ty, $w:literal, $v:ty, $edge:ident, $scale:ident, $rect:ident, $loadu:path, $storeu:path,
     $set1:path, $add:path, $sub:path, $mul:path, $div:path, $lt:path, $gt:path, $blend:path,
     $xor:path) => {
        #[target_feature(enable = "avx2")]
        fn ld(a: &[$t; $w]) -> $v {
            // SAFETY: the array holds exactly one vector of lanes; the load is unaligned.
            unsafe { $loadu(a.as_ptr()) }
        }
        #[target_feature(enable = "avx2")]
        fn st(v: $v, a: &mut [$t; $w]) {
            // SAFETY: the array holds exactly one vector of lanes; the store is unaligned.
            unsafe { $storeu(a.as_mut_ptr(), v) }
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
        /// The CPU must support AVX2. All six inputs must have `lanes.len()` elements.
        #[target_feature(enable = "avx2")]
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
                    st($blend(old, c, mask), p);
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
        /// The CPU must support AVX2.
        #[target_feature(enable = "avx2")]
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
                    *dst = $blend(*dst, $xor(*dst, $set1(-0.0)), mask);
                    st(*dst, row);
                }
                unrows(chunk, &s);
            }
            scalar_scale(tail);
        }
        /// # Safety
        /// The CPU must support AVX2. All slices must have the same length.
        #[target_feature(enable = "avx2")]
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
            let [a, x, y, xx, yy, px, py] = out.map(|o| o.split_at_mut(full).1);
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
        4,
        arch::__m256d,
        edge_f64,
        scale_f64,
        rect_f64,
        arch::_mm256_loadu_pd,
        arch::_mm256_storeu_pd,
        arch::_mm256_set1_pd,
        arch::_mm256_add_pd,
        arch::_mm256_sub_pd,
        arch::_mm256_mul_pd,
        arch::_mm256_div_pd,
        super::lt_pd,
        super::gt_pd,
        arch::_mm256_blendv_pd,
        arch::_mm256_xor_pd
    );
}
mod f32k {
    use super::{arch, rectangle_terms, scalar_edge, scalar_scale};
    kernels!(
        f32,
        8,
        arch::__m256,
        edge_f32,
        scale_f32,
        rect_f32,
        arch::_mm256_loadu_ps,
        arch::_mm256_storeu_ps,
        arch::_mm256_set1_ps,
        arch::_mm256_add_ps,
        arch::_mm256_sub_ps,
        arch::_mm256_mul_ps,
        arch::_mm256_div_ps,
        super::lt_ps,
        super::gt_ps,
        arch::_mm256_blendv_ps,
        arch::_mm256_xor_ps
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
    fn zeros<T: Float>(n: usize) -> Vec<T> {
        let mut values = Vec::new();
        values.resize(n, T::ZERO);
        values
    }
    fn val<T: Float>(s: &mut u64) -> T {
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
        ];
        let scales = [1.0_f64, 1024.0, 0.125, 1_048_576.0];
        let picked = usize::try_from(r >> 62).unwrap_or(0);
        let scale = scales.get(picked).copied().unwrap_or(1.0);
        if r % 7 == 0 {
            let i = usize::try_from((r >> 8) % 9).unwrap_or(0);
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
    // Given one low bit, when advanced, then the six distinct terms of the
    // shift/XOR expansion are set in both the returned word and stored state.
    #[test]
    fn mutants_2_next_updates_state_and_returns_it() {
        let mut state = 1;
        let expected = 1 | (1 << 6) | (1 << 13) | (1 << 17) | (1 << 23) | (1 << 30);
        assert_eq!(next(&mut state), expected);
        assert_eq!(state, expected);
        let mut zero = 0;
        assert_eq!(next(&mut zero), 0);
        assert_eq!(zero, 0);
    }

    macro_rules! generator_contract {
        ($t:ty, $sub:expr, $quarter_max:expr, $name:ident) => {
            // Given seeds whose next words select each special entry or scale,
            // when sampled, then exact binary values and signed zeros survive.
            #[test]
            fn $name() {
                // Seeds are inverse images under the invertible shift/XOR map;
                // the selected words are multiples of seven in buckets 0..8.
                let specials: [(u64, u64, $t); 9] = [
                    (0, 0, 0.0),
                    (0xa6e5_776b_1a7a_874d, 0x103, -0.0),
                    (0x4dda_ee56_30f5_2e9b, 0x206, $sub),
                    (0xd00e_4170_6f0a_5a36, 0x302, -$sub),
                    (0xd6f7_b4fb_ab64_6917, 0x405, <$t>::MAX),
                    (0x4b23_1bdd_f49b_1dba, 0x501, -<$t>::MAX),
                    (0xa01c_82e0_de14_b46c, 0x604, $quarter_max),
                    (0x3dc8_2dc6_81eb_c0c1, 0x700, 1.0),
                    (0xe0ad_01a0_9c46_e60f, 0x803, -1.0),
                ];
                for (mut seed, word, expected) in specials {
                    assert_eq!(val::<$t>(&mut seed).to_bits(), expected.to_bits());
                    assert_eq!(seed, word);
                }
                // Upper-word fractions are exact dyadics: 0, 1/4, 1/2,
                // 3/4, 5/16, 5/8, 13/16, across all four scale buckets.
                let scaled: [(u64, u64, $t); 7] = [
                    (0xbe6d_f32f_185a_864d, 1, -0.5),
                    (0x7cf1_e387_0c18_2040, 0x4000_0000_0000_0000, -256.0),
                    (0x479e_34a1_046a_e6cc, 0x8000_0000_0000_0001, 0.0),
                    (0x8502_2409_1028_40c1, 0xc000_0000_0000_0000, 262_144.0),
                    (0xe3cd_9b66_cf1e_2850, 0x5000_0000_0000_0000, -192.0),
                    (0xc78b_364d_9a3c_70a1, 0xa000_0000_0000_0000, 0.015_625),
                    (0x1a3e_5ce8_d32e_48d1, 0xd000_0000_0000_0000, 327_680.0),
                ];
                for (mut seed, word, expected) in scaled {
                    assert_eq!(val::<$t>(&mut seed).to_bits(), expected.to_bits());
                    assert_eq!(seed, word);
                }
            }
        };
    }
    generator_contract!(
        f64,
        f64::from_bits(0x0008_0000_0000_0000),
        f64::from_bits(0x7fcf_ffff_ffff_ffff),
        mutants_2_generator_f64
    );
    generator_contract!(
        f32,
        f32::from_bits(0x0040_0000),
        f32::from_bits(0x7e7f_ffff),
        mutants_2_generator_f32
    );

    // Given NaNs, finite neighbours, infinities and signed zeros, when compared,
    // then only paired NaNs or identical bits are accepted, in either order.
    #[test]
    fn mutants_2_eq_requires_paired_nans_or_equal_bits() {
        let nan = f64::from_bits(0x7ff8_0000_0000_0001);
        for (a, b) in [
            (nan, -f64::NAN),
            (0.0, 0.0),
            (-0.0, -0.0),
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ] {
            assert!(eq(a, b));
            assert!(eq(b, a));
        }
        for (a, b) in [
            (nan, 1.0),
            (0.0, -0.0),
            (1.0, f64::from_bits(1.0_f64.to_bits() + 1)),
            (f64::INFINITY, f64::NEG_INFINITY),
        ] {
            assert!(!eq(a, b));
            assert!(!eq(b, a));
        }
        assert!(eq(f32::NAN, -f32::NAN));
        assert!(!eq(f32::NAN, 1.0_f32));
        assert!(!eq(1.0_f32, f32::NAN));
        assert!(!eq(0.0_f32, -0.0_f32));
        assert!(!eq(1.0_f32, f32::from_bits(1.0_f32.to_bits() + 1)));
    }

    // Given two rows of ten terms, when any single term changes, then same
    // rejects the rows, while accepting unchanged terms and paired NaNs.
    #[test]
    fn mutants_2_same_checks_every_term() {
        let original = [[0.0_f64; 10]; 2];
        assert!(same(&original, &original));
        for row in 0..2 {
            for column in 0..10 {
                let mut changed = original;
                if let Some(value) = changed.get_mut(row).and_then(|r| r.get_mut(column)) {
                    *value = 1.0;
                }
                assert!(!same(&original, &changed));
                assert!(!same(&changed, &original));
            }
        }
        assert!(!same(&[[0.0_f32; 10]], &[[-0.0_f32; 10]]));
        assert!(same(&[[f32::NAN; 10]], &[[-f32::NAN; 10]]));
    }

    macro_rules! compare_masks {
        ($t:ty, $edge:ident, $scale:ident, $name:ident) => {
            // Given eight lanes with known extremes and signs, when the AVX2 kernels
            // run, then the less-than and greater-than masks choose each result.
            #[test]
            fn $name() {
                if !std::is_x86_feature_detected!("avx2") {
                    std::println!("SKIPPED: no avx2");
                    return;
                }
                // Even lanes are beaten by the new corner, odd lanes are not.
                let mut lanes: Vec<[$t; 10]> = (0..8)
                    .map(|k| {
                        if k % 2 == 0 {
                            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, -10.0, 10.0, -10.0]
                        } else {
                            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -10.0, 10.0, -10.0, 10.0]
                        }
                    })
                    .collect();
                let (zero, three, minus_four, one): (Vec<$t>, Vec<$t>, Vec<$t>, Vec<$t>) = (
                    std::vec![0.0; 8],
                    std::vec![3.0; 8],
                    std::vec![-4.0; 8],
                    std::vec![1.0; 8],
                );
                // SAFETY: AVX2 was detected above; all inputs have eight elements.
                unsafe {
                    $edge(
                        [&zero, &zero, &three, &minus_four, &one, &one],
                        &mut lanes,
                    )
                };
                for (k, lane) in lanes.iter().enumerate() {
                    let want: [$t; 4] = if k % 2 == 0 {
                        [3.0, 3.0, -4.0, -4.0]
                    } else {
                        [-10.0, 10.0, -10.0, 10.0]
                    };
                    assert_eq!(lane.get(6..10), Some(&want[..]), "edge lane {k}");
                }
                // A negative first term flips the sign of all six scaled terms.
                let mut neg: Vec<[$t; 10]> = (0..8)
                    .map(|k| {
                        let s: $t = if k % 2 == 0 { -1.0 } else { 1.0 };
                        [2.0 * s, 6.0, 6.0, 12.0, 12.0, 24.0, 5.0, 6.0, 7.0, 8.0]
                    })
                    .collect();
                // SAFETY: AVX2 was detected above.
                unsafe { $scale(&mut neg) };
                for (k, lane) in neg.iter().enumerate() {
                    let want: [$t; 6] = if k % 2 == 0 {
                        [1.0, -1.0, -1.0, -1.0, -1.0, -1.0]
                    } else {
                        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
                    };
                    assert_eq!(lane.get(0..6), Some(&want[..]), "scale lane {k}");
                }
            }
        };
    }
    compare_masks!(f64, edge_f64, scale_f64, mutants_3_masks_f64);
    compare_masks!(f32, edge_f32, scale_f32, mutants_3_masks_f32);

    macro_rules! compare {
        ($t:ty, $edge:ident, $scale:ident, $rect:ident, $name:ident) => {
            #[test]
            fn $name() {
                if !std::is_x86_feature_detected!("avx2") {
                    std::println!("SKIPPED: no avx2");
                    return;
                }
                let mut s = 0x9E37_79B9_7F4A_7C15_u64;
                // 11_118 rounds cover 100_062 lanes and every length from 1 to 17.
                for round in 0..11_118 {
                    let n = round % 17 + 1;
                    let v: Vec<Vec<$t>> = (0..6)
                        .map(|_| (0..n).map(|_| val(&mut s)).collect())
                        .collect();
                    let lanes: Vec<[$t; 10]> =
                        (0..n).map(|_| [(); 10].map(|()| val(&mut s))).collect();
                    let (mut fast, mut slow) = (lanes.clone(), lanes);
                    let r = |i: usize| v.get(i).map_or(&[][..], Vec::as_slice);
                    let all = [r(0), r(1), r(2), r(3), r(4), r(5)];
                    // SAFETY: AVX2 was detected above; all inputs have `n` elements.
                    unsafe { $edge(all, &mut fast) };
                    scalar_edge(all, &mut slow);
                    assert!(same(&fast, &slow), "edge n={n}");
                    // SAFETY: AVX2 was detected above.
                    unsafe { $scale(&mut fast) };
                    scalar_scale(&mut slow);
                    assert!(same(&fast, &slow), "scale n={n}");
                    let mut a: [Vec<$t>; 7] = core::array::from_fn(|_| zeros(n));
                    let mut b = a.clone();
                    let [p, q, r2, s2, t2, u, w] = a.each_mut().map(Vec::as_mut_slice);
                    // SAFETY: AVX2 was detected above; all slices have `n` elements.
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
    compare!(f64, edge_f64, scale_f64, rect_f64, avx2_matches_scalar_f64);
    compare!(f32, edge_f32, scale_f32, rect_f32, avx2_matches_scalar_f32);
}
