//! C ABI of the finite-element functions agrees with the Rust results.
#![allow(
    clippy::float_cmp,
    clippy::unwrap_used,
    reason = "a test compares exact results and may panic"
)]

use core::ptr::{null, null_mut};
use ricemath_sections::fem;
use ricemath_sections_capi::{
    RM_SECTIONS_INVALID_INPUT, RM_SECTIONS_NULL_POINTER, RmSectionsErrorDetail,
    RmSectionsShearAreas, rm_sections_fem_shear_areas_cowper,
    rm_sections_fem_shear_areas_cowper_f32, rm_sections_fem_shear_areas_pilkey,
    rm_sections_fem_shear_centre, rm_sections_fem_torsion_constant,
    rm_sections_fem_torsion_constant_f32, rm_sections_fem_warping_constant,
};

/// Rectangle `w` by `h` split in `n` by `n` cells of two triangles.
fn mesh(w: f64, h: f64, n: u32) -> (Vec<[f64; 2]>, Vec<[usize; 3]>) {
    let mut nodes = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            nodes.push([
                w * f64::from(i) / f64::from(n),
                h * f64::from(j) / f64::from(n),
            ]);
        }
    }
    let n = n as usize;
    let mut tris = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let a = j * (n + 1) + i;
            let b = a + 1;
            let c = a + n + 1;
            let d = c + 1;
            tris.push([a, b, d]);
            tris.push([a, d, c]);
        }
    }
    (nodes, tris)
}

fn empty<T: Default>() -> RmSectionsShearAreas<T> {
    RmSectionsShearAreas {
        asy: T::default(),
        asz: T::default(),
        ky: T::default(),
        kz: T::default(),
    }
}

#[test]
fn f64_results_equal_rust() {
    let (nodes, tris) = mesh(2.0, 1.0, 4);
    let mut work = vec![0.0; fem::shear_work_len(nodes.len())];
    let (np, tp) = (nodes.as_ptr().cast::<f64>(), tris.as_ptr().cast::<usize>());
    let (nn, nt) = (nodes.len(), tris.len());
    let mut out = 0.0;
    // SAFETY: the arrays hold `nn` pairs and `nt` triples; `out` is writable.
    let code =
        unsafe { rm_sections_fem_torsion_constant(np, nn, tp, nt, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        fem::torsion_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    // SAFETY: as above.
    let code =
        unsafe { rm_sections_fem_warping_constant(np, nn, tp, nt, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        fem::warping_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    let mut c = [0.0; 2];
    // SAFETY: as above.
    let code = unsafe { rm_sections_fem_shear_centre(np, nn, tp, nt, &raw mut c, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(
        c,
        fem::shear_centre_trefftz(&nodes, &tris, &mut work).unwrap()
    );
    let mut s = empty::<f64>();
    // SAFETY: as above.
    let code =
        unsafe { rm_sections_fem_shear_areas_pilkey(np, nn, tp, nt, 0.3, &raw mut s, null_mut()) };
    assert_eq!(code, 0);
    let w = fem::shear_areas_pilkey(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz, s.ky, s.kz), (w.asy, w.asz, w.ky, w.kz));
    // SAFETY: as above.
    let code =
        unsafe { rm_sections_fem_shear_areas_cowper(np, nn, tp, nt, 0.3, &raw mut s, null_mut()) };
    assert_eq!(code, 0);
    let w = fem::shear_areas_cowper(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz, s.ky, s.kz), (w.asy, w.asz, w.ky, w.kz));
}

#[test]
fn f32_results_equal_rust() {
    let (_, tris) = mesh(2.0, 1.0, 1);
    let nodes: [[f32; 2]; 4] = [[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [2.0, 1.0]];
    let mut work = vec![0.0_f32; fem::shear_work_len(nodes.len())];
    let (np, tp) = (nodes.as_ptr().cast::<f32>(), tris.as_ptr().cast::<usize>());
    let (nn, nt) = (nodes.len(), tris.len());
    let mut out = 0.0_f32;
    // SAFETY: the arrays hold `nn` pairs and `nt` triples; `out` is writable.
    let code =
        unsafe { rm_sections_fem_torsion_constant_f32(np, nn, tp, nt, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        fem::torsion_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    let mut s = empty::<f32>();
    // SAFETY: as above.
    let code = unsafe {
        rm_sections_fem_shear_areas_cowper_f32(np, nn, tp, nt, 0.3, &raw mut s, null_mut())
    };
    assert_eq!(code, 0);
    let w = fem::shear_areas_cowper(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz), (w.asy, w.asz));
}

#[test]
fn errors_use_status_codes() {
    let (nodes, tris) = mesh(1.0, 1.0, 2);
    let (np, tp) = (nodes.as_ptr().cast::<f64>(), tris.as_ptr().cast::<usize>());
    let (nn, nt) = (nodes.len(), tris.len());
    let mut out = 0.0;
    let mut d = core::mem::MaybeUninit::<RmSectionsErrorDetail>::uninit();
    // SAFETY: a null node array is refused before any read.
    let code = unsafe {
        rm_sections_fem_torsion_constant(null(), 4, tp, nt, &raw mut out, d.as_mut_ptr())
    };
    assert_eq!(code, RM_SECTIONS_NULL_POINTER + 256);
    // SAFETY: a null output is refused before any write.
    let code = unsafe { rm_sections_fem_torsion_constant(np, nn, tp, nt, null_mut(), null_mut()) };
    assert_eq!(code, RM_SECTIONS_NULL_POINTER + 256 * 5);
    let mut s = empty::<f64>();
    // SAFETY: the arrays hold `nn` pairs and `nt` triples; `s` is writable.
    let code =
        unsafe { rm_sections_fem_shear_areas_pilkey(np, nn, tp, nt, 0.9, &raw mut s, null_mut()) };
    assert_eq!(code, RM_SECTIONS_INVALID_INPUT + 256 * 5);
}
