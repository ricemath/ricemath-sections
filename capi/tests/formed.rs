//! Given generated root and taper references, the C boundary preserves their tolerance.
use ricemath_sections_capi::*;

macro_rules! replay {
    ($name:ident, $t:ident, $kind:literal, $($item:literal => $call:ident),+) => {
        #[test]
        fn $name() {
            let mut count = 0;
            for (text, fillet) in [
                (include_str!("../../tests/data/fillets.tsv"), true),
                (include_str!("../../tests/data/tapered.tsv"), false),
            ] {
                for line in text.lines().filter(|s| !s.starts_with('#') && !s.is_empty()) {
                    let f: Vec<_> = line.split_whitespace().collect();
                    if f[0] != $kind { continue; }
                    let p: Vec<$t> = f[3..8].iter().map(|s| s.parse().unwrap()).collect();
                    let item = match (fillet, f[1]) {
                        (true, "channel") => "channel_filleted",
                        (true, "tee") => "tee_filleted",
                        (true, "angle") => "angle_filleted",
                        (false, "i") => "i_shape_symmetric_tapered",
                        (false, "channel") => "channel_tapered",
                        _ => panic!("unknown reference shape"),
                    };
                    let mut out = core::mem::MaybeUninit::uninit();
                    let mut detail = core::mem::MaybeUninit::uninit();
                    let (a, b, c, d, e) = (p[0], p[1], p[2], p[3], p[4]);
                    let mut call = |last| {
                        // SAFETY: both outputs are aligned writable disjoint stack values.
                        unsafe { match item {
                            "angle_filleted" => angle_call!($t, b, a, c, last, out.as_mut_ptr(), detail.as_mut_ptr()),
                            $($item => $call(a, b, c, d, last, out.as_mut_ptr(), detail.as_mut_ptr()),)+
                            _ => unreachable!(),
                        } }
                    };
                    assert_eq!(call(e), 0, "{item} {}", f[2]);
                    // Given a negative radius or slope, the last input is diagnosed.
                    let status = call(-1.0);
                    assert_eq!(status & 255, 1);
                    assert_eq!(status >> 8, if fillet && f[1] == "angle" { 4 } else { 5 });
                    // SAFETY: the successful call initialized both outputs completely.
                    let s = unsafe { out.assume_init() };
                    let got = [s.area, s.cx, s.cy, s.ixx, s.iyy, s.ixy];
                    for (i, actual) in got.into_iter().enumerate() {
                        let expected: $t = f[8 + i].parse().unwrap();
                        let scale = if i == 5 { s.ixx + s.iyy } else { expected.abs() };
                        assert!((actual - expected).abs() <= 128.0 * <$t>::EPSILON * scale,
                            "{item} {} field {i}", f[2]);
                    }
                    if e > 0.0 { assert!(s.zpx.is_nan() && s.zpy.is_nan()); }
                    count += 1;
                }
            }
            assert_eq!(count, 35);
        }
    };
}
macro_rules! angle_call {
    (f64, $($arg:expr),*) => { rm_sections_angle_filleted($($arg),*) };
    (f32, $($arg:expr),*) => { rm_sections_angle_filleted_f32($($arg),*) };
}
replay!(references_f64, f64, "f64",
    "channel_filleted" => rm_sections_channel_filleted,
    "tee_filleted" => rm_sections_tee_filleted,
    "i_shape_symmetric_tapered" => rm_sections_i_shape_symmetric_tapered,
    "channel_tapered" => rm_sections_channel_tapered);
replay!(references_f32, f32, "f32",
    "channel_filleted" => rm_sections_channel_filleted_f32,
    "tee_filleted" => rm_sections_tee_filleted_f32,
    "i_shape_symmetric_tapered" => rm_sections_i_shape_symmetric_tapered_f32,
    "channel_tapered" => rm_sections_channel_tapered_f32);
