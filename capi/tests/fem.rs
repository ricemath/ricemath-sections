//! C ABI of the finite-element functions agrees with the Rust results.
#![allow(clippy::float_cmp, clippy::unwrap_used, clippy::indexing_slicing)]

use ricemath_sections::fem;
use ricemath_sections_capi::*;

/// Rectangle `w` by `h` split in `n` by `n` cells of two triangles.
fn mesh(w: f64, h: f64, n: usize) -> (Vec<[f64; 2]>, Vec<[usize; 3]>) {
    let mut nodes = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            nodes.push([w * i as f64 / n as f64, h * j as f64 / n as f64]);
        }
    }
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

#[test]
fn f64_results_equal_rust() {
    let (nodes, tris) = mesh(2.0, 1.0, 4);
    let mut work = vec![0.0; fem::shear_work_len(nodes.len())];
    let (np, tp) = (nodes.as_ptr().cast::<f64>(), tris.as_ptr().cast::<usize>());
    let mut out = 0.0;
    assert_eq!(
        unsafe {
            rm_sections_fem_torsion_constant(
                np,
                nodes.len(),
                tp,
                tris.len(),
                &mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        out,
        fem::torsion_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    assert_eq!(
        unsafe {
            rm_sections_fem_warping_constant(
                np,
                nodes.len(),
                tp,
                tris.len(),
                &mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        out,
        fem::warping_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    let mut c = [0.0; 2];
    assert_eq!(
        unsafe {
            rm_sections_fem_shear_centre(
                np,
                nodes.len(),
                tp,
                tris.len(),
                &mut c,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        c,
        fem::shear_centre_trefftz(&nodes, &tris, &mut work).unwrap()
    );
    let mut s = RmSectionsShearAreas {
        asy: 0.0,
        asz: 0.0,
        ky: 0.0,
        kz: 0.0,
    };
    assert_eq!(
        unsafe {
            rm_sections_fem_shear_areas_pilkey(
                np,
                nodes.len(),
                tp,
                tris.len(),
                0.3,
                &mut s,
                core::ptr::null_mut(),
            )
        },
        0
    );
    let w = fem::shear_areas_pilkey(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz, s.ky, s.kz), (w.asy, w.asz, w.ky, w.kz));
    assert_eq!(
        unsafe {
            rm_sections_fem_shear_areas_cowper(
                np,
                nodes.len(),
                tp,
                tris.len(),
                0.3,
                &mut s,
                core::ptr::null_mut(),
            )
        },
        0
    );
    let w = fem::shear_areas_cowper(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz, s.ky, s.kz), (w.asy, w.asz, w.ky, w.kz));
}

#[test]
fn f32_results_equal_rust() {
    let (n64, tris) = mesh(2.0, 1.0, 4);
    let nodes: Vec<[f32; 2]> = n64.iter().map(|p| [p[0] as f32, p[1] as f32]).collect();
    let mut work = vec![0.0_f32; fem::shear_work_len(nodes.len())];
    let (np, tp) = (nodes.as_ptr().cast::<f32>(), tris.as_ptr().cast::<usize>());
    let mut out = 0.0_f32;
    assert_eq!(
        unsafe {
            rm_sections_fem_torsion_constant_f32(
                np,
                nodes.len(),
                tp,
                tris.len(),
                &mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(
        out,
        fem::torsion_constant_fem(&nodes, &tris, &mut work).unwrap()
    );
    let mut s = RmSectionsShearAreas {
        asy: 0.0_f32,
        asz: 0.0,
        ky: 0.0,
        kz: 0.0,
    };
    assert_eq!(
        unsafe {
            rm_sections_fem_shear_areas_cowper_f32(
                np,
                nodes.len(),
                tp,
                tris.len(),
                0.3,
                &mut s,
                core::ptr::null_mut(),
            )
        },
        0
    );
    let w = fem::shear_areas_cowper(&nodes, &tris, 0.3, &mut work).unwrap();
    assert_eq!((s.asy, s.asz), (w.asy, w.asz));
}

#[test]
fn errors_use_status_codes() {
    let (nodes, tris) = mesh(1.0, 1.0, 2);
    let (np, tp) = (nodes.as_ptr().cast::<f64>(), tris.as_ptr().cast::<usize>());
    let mut out = 0.0;
    let mut d = core::mem::MaybeUninit::<RmSectionsErrorDetail>::uninit();
    let code = unsafe {
        rm_sections_fem_torsion_constant(
            core::ptr::null(),
            4,
            tp,
            tris.len(),
            &mut out,
            d.as_mut_ptr(),
        )
    };
    assert_eq!(code, RM_SECTIONS_NULL_POINTER + 256);
    let code = unsafe {
        rm_sections_fem_torsion_constant(
            np,
            nodes.len(),
            tp,
            tris.len(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_SECTIONS_NULL_POINTER + 256 * 5);
    let mut s = RmSectionsShearAreas {
        asy: 0.0,
        asz: 0.0,
        ky: 0.0,
        kz: 0.0,
    };
    let code = unsafe {
        rm_sections_fem_shear_areas_pilkey(
            np,
            nodes.len(),
            tp,
            tris.len(),
            0.9,
            &mut s,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_SECTIONS_INVALID_INPUT + 256 * 5);
}
