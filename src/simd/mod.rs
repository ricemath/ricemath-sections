//! Runtime-selected SIMD lane kernels. The scalar kernels stay the bit-exact reference.
use crate::Float;
use crate::batch::BATCH_CHUNK;
use crate::batch::kernel::{PolygonSums, polygon_edge, polygon_scale, rectangle_terms};
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

fn load<T: Float>(lanes: &[[T; 10]]) -> PolygonSums<T> {
    let mut acc = PolygonSums {
        lanes: [[T::ZERO; 10]; BATCH_CHUNK],
    };
    for (d, s) in acc.lanes.iter_mut().zip(lanes) {
        *d = *s;
    }
    acc
}
fn store<T: Float>(lanes: &mut [[T; 10]], acc: &PolygonSums<T>) {
    for (d, s) in lanes.iter_mut().zip(&acc.lanes) {
        *d = *s;
    }
}
/// Runs the scalar edge kernel on a lane slice (at most `BATCH_CHUNK` lanes).
pub(crate) fn scalar_edge<T: Float>(v: [&[T]; 6], lanes: &mut [[T; 10]]) {
    let mut acc = load(lanes);
    let [ox, oy, x, y, nx, ny] = v;
    polygon_edge(ox, oy, x, y, nx, ny, &mut acc);
    store(lanes, &acc);
}
/// Runs the scalar scale kernel on a lane slice (at most `BATCH_CHUNK` lanes).
pub(crate) fn scalar_scale<T: Float>(lanes: &mut [[T; 10]]) {
    let mut acc = load(lanes);
    polygon_scale(&mut acc);
    store(lanes, &acc);
}

/// True when the AVX2 kernels run.
#[cfg(all(target_arch = "x86_64", feature = "std"))]
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let forced = std::env::var("RICEMATH_SECTIONS_BATCH_KERNEL").is_ok_and(|v| v == "scalar");
        !forced && std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    })
}
/// The no_std dispatch policy selects the scalar kernels.
#[cfg(all(target_arch = "x86_64", not(feature = "std")))]
pub(crate) fn enabled() -> bool {
    false
}
/// True when the NEON kernels run.
#[cfg(all(target_arch = "aarch64", target_feature = "neon", feature = "std"))]
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("RICEMATH_SECTIONS_BATCH_KERNEL").is_ok_and(|v| v == "scalar")
    })
}
/// The no_std dispatch policy selects the scalar kernels.
#[cfg(all(target_arch = "aarch64", target_feature = "neon", not(feature = "std")))]
pub(crate) fn enabled() -> bool {
    false
}
/// False: this target has no SIMD kernels.
#[cfg(not(any(
    target_arch = "x86_64",
    all(target_arch = "aarch64", target_feature = "neon")
)))]
pub(crate) fn enabled() -> bool {
    false
}

/// Name of the selected lane kernel.
pub(crate) fn kernel_name() -> &'static str {
    if !enabled() {
        "scalar"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64 neon"
    } else {
        "x86-64-v3 avx2"
    }
}

macro_rules! entry {
    ($edge:ident, $scale:ident, $rect:ident, $t:ty) => {
        pub(crate) fn $edge(v: [&[$t]; 6], lanes: &mut [[$t; 10]]) {
            #[cfg(target_arch = "x86_64")]
            if enabled() && v.iter().all(|s| s.len() == lanes.len()) {
                // SAFETY: `enabled()` is true only when AVX2 is available.
                unsafe { self::x86_64::$edge(v, lanes) };
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if enabled() && v.iter().all(|s| s.len() == lanes.len()) {
                // SAFETY: NEON is in the target baseline of this cfg.
                unsafe { self::aarch64::$edge(v, lanes) };
                return;
            }
            scalar_edge(v, lanes);
        }
        pub(crate) fn $scale(lanes: &mut [[$t; 10]]) {
            #[cfg(target_arch = "x86_64")]
            if enabled() {
                // SAFETY: `enabled()` is true only when AVX2 is available.
                unsafe { self::x86_64::$scale(lanes) };
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if enabled() {
                // SAFETY: NEON is in the target baseline of this cfg.
                unsafe { self::aarch64::$scale(lanes) };
                return;
            }
            scalar_scale(lanes);
        }
        pub(crate) fn $rect(bh: (&[$t], &[$t]), out: [&mut [$t]; 7]) {
            #[cfg(target_arch = "x86_64")]
            if enabled() && out.iter().all(|s| s.len() == bh.0.len()) && bh.1.len() == bh.0.len() {
                // SAFETY: `enabled()` is true only when AVX2 is available.
                unsafe { self::x86_64::$rect(bh, out) };
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if enabled() && out.iter().all(|s| s.len() == bh.0.len()) && bh.1.len() == bh.0.len() {
                // SAFETY: NEON is in the target baseline of this cfg.
                unsafe { self::aarch64::$rect(bh, out) };
                return;
            }
            let [a, x, y, xx, yy, px, py] = out;
            rectangle_terms(bh, a, x, y, xx, yy, px, py);
        }
    };
}
entry!(edge_f64, scale_f64, rect_f64, f64);
entry!(edge_f32, scale_f32, rect_f32, f32);
