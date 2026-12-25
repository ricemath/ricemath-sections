//! Numbers with an uncertainty: the `_u` and `_propagate` C exports.
//!
//! The plain exports do not change. A `_u` export takes one `RmMeasured` for each real input; a
//! `_propagate` export takes arrays and an optional correlation matrix. An error writes nothing
//! to the outputs. A warning or an unavailable output gives status 0 and a note.

use super::{
    Fault, RM_SECTIONS_INVALID_INPUT, RM_SECTIONS_NULL_POINTER, RM_SECTIONS_PANIC,
    RM_SECTIONS_UNKNOWN_ERROR, RmSectionsErrorDetail, array, error_code, fault_of, finish,
};
use core::array::from_fn;
use ricemath_sections::Float;
use ricemath_sections::torsion;
use ricemath_sections::transform::{self, MomentsPropagated, PrincipalPropagated};
use ricemath_sections::uncertain::{Field, Propagated, UncertainError, WarningKind};

/// Status: a standard deviation is negative, infinite or NaN.
pub const RM_SECTIONS_BAD_STD_DEV: i32 = 8;
/// Status: the correlation matrix is not valid.
pub const RM_SECTIONS_BAD_CORRELATION: i32 = 9;
/// Status: the only output (or every output) is unavailable.
pub const RM_SECTIONS_UNAVAILABLE: i32 = 10;
/// Note kind: `near_limit` (the result is valid).
pub const RM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: `unavailable` (value and `std_dev` are NaN).
pub const RM_NOTE_UNAVAILABLE: i32 = 2;

/// A measured input. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation (0 is exact).
    pub std_dev: T,
}

/// A measured output. The layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value: the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// The outputs of an uncertain `shift` or `rotate`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMomentsU<T> {
    /// The second moment about x.
    pub ixx: RmMeasuredOut<T>,
    /// The second moment about y.
    pub iyy: RmMeasuredOut<T>,
    /// The product moment.
    pub ixy: RmMeasuredOut<T>,
}

/// The outputs of an uncertain `principal`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPrincipalU<T> {
    /// The larger principal moment.
    pub i1: RmMeasuredOut<T>,
    /// The smaller principal moment.
    pub i2: RmMeasuredOut<T>,
    /// The angle of the first principal axis.
    pub theta: RmMeasuredOut<T>,
}

/// Static text of a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sections_note_text(note: i32) -> *const core::ffi::c_char {
    let text: &'static [u8] = match note & 255 {
        0 => b"nothing to report\0",
        RM_NOTE_NEAR_LIMIT => {
            b"near_limit: the result is valid; an input is within 2 standard deviations of its limit or of a formula seam\0"
        }
        RM_NOTE_UNAVAILABLE => b"unavailable: no correct std_dev; value and std_dev are NaN\0",
        _ => b"unknown note\0",
    };
    text.as_ptr().cast()
}

struct Done<T, const N: usize, const M: usize> {
    outs: [(T, T, i32); M],
    grad: [[T; N]; M],
}

fn position(names: &[&str], input: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == input)
        .and_then(|p| i32::try_from(p).ok())
        .map_or(0, |p| 256 * (p + 1))
}

fn to_fault(e: UncertainError, names: &[&'static str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: RM_SECTIONS_BAD_STD_DEV + position(names, input),
            field: input,
            reason: "std_dev is negative, infinite or NaN",
            found: None,
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_SECTIONS_BAD_CORRELATION,
            field: "corr",
            reason,
            found: None,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_SECTIONS_UNAVAILABLE,
            field: "",
            reason: u.reason,
            found: None,
        },
        UncertainError::Plain(e) => fault_of(&e, names),
        _ => Fault {
            code: RM_SECTIONS_UNKNOWN_ERROR,
            field: "",
            reason: "",
            found: None,
        },
    }
}

type Raw<T, const N: usize, const M: usize> = Result<([Field<T>; M], [[T; N]; M]), UncertainError>;

fn single_out<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Raw<T, N, 1> {
    r.map(|p| ([Ok(p.output)], [p.gradient]))
}

fn moments_out<T: Float, const N: usize>(
    r: Result<MomentsPropagated<T, N>, UncertainError>,
) -> Raw<T, N, 3> {
    r.map(|p| ([p.output.ixx, p.output.iyy, p.output.ixy], p.gradient))
}

fn principal_out<T: Float>(
    r: Result<PrincipalPropagated<T>, UncertainError>,
) -> Raw<T, 3, 3> {
    r.map(|p| ([p.output.i1, p.output.i2, p.output.theta], p.gradient))
}

fn compute<T: Float, const N: usize, const M: usize>(
    names: [&'static str; N],
    raw: Raw<T, N, M>,
) -> Result<Done<T, N, M>, Fault> {
    let (fields, grad) = raw.map_err(|e| to_fault(e, &names))?;
    if let Some(Err(u)) = fields.first().filter(|_| fields.iter().all(Result::is_err)) {
        return Err(to_fault(UncertainError::Unavailable(*u), &names));
    }
    let nan = T::from_f64(f64::NAN);
    let outs = fields.map(|r| match r {
        Ok(u) => {
            let note = u.warning.map_or(0, |w| {
                // The only kind today; a new kind needs its own note number.
                debug_assert!(matches!(w.kind, WarningKind::NearLimit));
                RM_NOTE_NEAR_LIMIT + position(&names, w.input)
            });
            (u.value, u.std_dev, note)
        }
        Err(_) => (nan, nan, RM_NOTE_UNAVAILABLE),
    });
    Ok(Done { outs, grad })
}

fn null_fault(name: &'static str, args: &[&str]) -> Fault {
    Fault {
        code: error_code(RM_SECTIONS_NULL_POINTER, name, args),
        field: name,
        reason: "the pointer is null",
        found: None,
    }
}

fn panic_fault() -> Fault {
    Fault {
        code: RM_SECTIONS_PANIC,
        field: "",
        reason: "the library had an internal error",
        found: None,
    }
}

fn fix(mut fault: Fault, args: &[&str]) -> Fault {
    if matches!(
        fault.code,
        RM_SECTIONS_INVALID_INPUT | RM_SECTIONS_NULL_POINTER
    ) {
        fault.code = error_code(fault.code, fault.field, args);
    }
    fault
}

// SAFETY contract: `out` is valid for `M` consecutive writes.
unsafe fn run_u<T: Float, const N: usize, const M: usize>(
    out: *mut RmMeasuredOut<T>,
    names: [&'static str; N],
    args: &[&str],
    inputs: [RmMeasured<T>; N],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Raw<T, N, M>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault("out", args));
    }
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        compute(
            names,
            f(inputs.map(|m| m.value), inputs.map(|m| m.std_dev), None),
        )
    }));
    match r {
        Ok(Ok(d)) => {
            for (k, o) in d.outs.iter().enumerate() {
                // SAFETY: the caller guarantees room for M outputs; k < M.
                unsafe {
                    put(
                        out,
                        k,
                        RmMeasuredOut {
                            value: o.0,
                            std_dev: o.1,
                            note: o.2,
                        },
                    );
                }
            }
            Ok(())
        }
        Ok(Err(e)) => Err(fix(e, args)),
        Err(_) => Err(panic_fault()),
    }
}

// SAFETY contract: `p` is valid for a write at offset `k`.
unsafe fn put<T>(p: *mut T, k: usize, v: T) {
    let q = p.wrapping_add(k);
    // SAFETY: the caller guarantees the offset is inside the allocation.
    unsafe { q.write(v) };
}

struct Outs<T> {
    value: *mut T,
    std_dev: *mut T,
    note: *mut i32,
    grad: *mut T,
}

// SAFETY contract: the arrays have N (or N*N, or M, or M*N) elements; see the header.
unsafe fn run_p<T: Float, const N: usize, const M: usize>(
    names: [&'static str; N],
    inputs: (*const T, *const T, *const T),
    outs: &Outs<T>,
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Raw<T, N, M>,
) -> Result<(), Fault> {
    const ARGS: [&str; 7] = [
        "value",
        "std_dev",
        "corr",
        "out_value",
        "out_std_dev",
        "out_note",
        "out_grad",
    ];
    for (p, name) in [
        (outs.value.is_null(), "out_value"),
        (outs.std_dev.is_null(), "out_std_dev"),
        (outs.note.is_null(), "out_note"),
    ] {
        if p {
            return Err(null_fault(name, &ARGS));
        }
    }
    // SAFETY: the caller provides N values and N std_dev; null is checked inside.
    let v = unsafe { array(inputs.0, N, "value") }.map_err(|e| fix(e, &ARGS))?;
    // SAFETY: as above.
    let s = unsafe { array(inputs.1, N, "std_dev") }.map_err(|e| fix(e, &ARGS))?;
    let corr = if inputs.2.is_null() {
        None
    } else {
        // SAFETY: the caller provides N*N values when corr is not null.
        let c = unsafe { array(inputs.2, N * N, "corr") }.map_err(|e| fix(e, &ARGS))?;
        let at = |i: usize| c.get(i).copied().unwrap_or(T::ZERO);
        Some(from_fn::<_, N, _>(|i| {
            from_fn::<_, N, _>(|j| at(i * N + j))
        }))
    };
    let va = <[T; N]>::try_from(v).unwrap_or([T::ZERO; N]);
    let sa = <[T; N]>::try_from(s).unwrap_or([T::ZERO; N]);
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        compute(names, f(va, sa, corr.as_ref()))
    }));
    let d = match r {
        Ok(Ok(d)) => d,
        Ok(Err(mut e)) => {
            if e.code & 255 == RM_SECTIONS_BAD_STD_DEV {
                e.code = RM_SECTIONS_BAD_STD_DEV + 256 * 2;
            }
            return Err(fix(e, &ARGS));
        }
        Err(_) => return Err(panic_fault()),
    };
    for (k, o) in d.outs.iter().enumerate() {
        // SAFETY: the caller guarantees M elements; the pointers are not null.
        // SAFETY: as above.
        unsafe { put(outs.value, k, o.0) };
        // SAFETY: as above.
        unsafe { put(outs.std_dev, k, o.1) };
        // SAFETY: as above.
        unsafe { put(outs.note, k, o.2) };
    }
    if !outs.grad.is_null() {
        for (k, row) in d.grad.iter().enumerate() {
            for (i, g) in row.iter().enumerate() {
                // SAFETY: the caller guarantees M*N elements when out_grad is not null.
                unsafe { put(outs.grad, k * N + i, *g) };
            }
        }
    }
    Ok(())
}

macro_rules! export_pair {
    ($t:ty, $u:ident, $p:ident, $out:ty, $m:ident, $prop:ident, $adapt:ident, [$($arg:ident),+]) => {
        /// Uncertain call: one measured number for each input, in the order of the plain function.
        /// # Safety
        /// A non-null `out` must be aligned and writable for the output record, with no concurrent access.
        /// `detail` is null or aligned and valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u($($arg: RmMeasured<$t>,)+ out: *mut $out, detail: *mut RmSectionsErrorDetail) -> i32 {
            // SAFETY: the caller guarantees the output pointer requirements.
            let r = unsafe {
                run_u(out.cast::<RmMeasuredOut<$t>>(), [$(stringify!($arg)),+], &[$(stringify!($arg),)+ "out"], [$($arg),+],
                    |v, s, c| $adapt($m::$prop::<$t>(v, s, c)))
            };
            finish(r, detail)
        }
        /// Lower-level form: arrays of values and standard deviations, an optional correlation matrix
        /// (n x n, row-major, null for independent inputs), and the full gradient (outputs x inputs).
        /// # Safety
        /// `value` and `std_dev` hold one element for each input, `corr` is null or holds n*n elements,
        /// the outputs hold one element for each output, `out_grad` is null or holds outputs*inputs elements.
        /// `detail` is null or aligned and valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(
            value: *const $t, std_dev: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmSectionsErrorDetail,
        ) -> i32 {
            // SAFETY: the caller guarantees the array sizes.
            let r = unsafe {
                run_p([$(stringify!($arg)),+], (value, std_dev, corr),
                    &Outs { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad },
                    |v, s, c| $adapt($m::$prop::<$t>(v, s, c)))
            };
            finish(r, detail)
        }
    };
}

// The names are written out: macro_rules cannot join identifiers.
export_pair!(
    f64,
    rm_sections_torsion_circle_u,
    rm_sections_torsion_circle_propagate,
    RmMeasuredOut<f64>,
    torsion,
    torsion_circle_propagate,
    single_out,
    [diameter]
);
export_pair!(
    f32,
    rm_sections_torsion_circle_f32_u,
    rm_sections_torsion_circle_f32_propagate,
    RmMeasuredOut<f32>,
    torsion,
    torsion_circle_propagate,
    single_out,
    [diameter]
);
export_pair!(
    f64,
    rm_sections_torsion_hollow_circle_u,
    rm_sections_torsion_hollow_circle_propagate,
    RmMeasuredOut<f64>,
    torsion,
    torsion_hollow_circle_propagate,
    single_out,
    [diameter, thickness]
);
export_pair!(
    f32,
    rm_sections_torsion_hollow_circle_f32_u,
    rm_sections_torsion_hollow_circle_f32_propagate,
    RmMeasuredOut<f32>,
    torsion,
    torsion_hollow_circle_propagate,
    single_out,
    [diameter, thickness]
);
export_pair!(
    f64,
    rm_sections_torsion_ellipse_u,
    rm_sections_torsion_ellipse_propagate,
    RmMeasuredOut<f64>,
    torsion,
    torsion_ellipse_propagate,
    single_out,
    [width, height]
);
export_pair!(
    f32,
    rm_sections_torsion_ellipse_f32_u,
    rm_sections_torsion_ellipse_f32_propagate,
    RmMeasuredOut<f32>,
    torsion,
    torsion_ellipse_propagate,
    single_out,
    [width, height]
);
export_pair!(
    f64,
    rm_sections_torsion_equilateral_triangle_u,
    rm_sections_torsion_equilateral_triangle_propagate,
    RmMeasuredOut<f64>,
    torsion,
    torsion_equilateral_triangle_propagate,
    single_out,
    [side]
);
export_pair!(
    f32,
    rm_sections_torsion_equilateral_triangle_f32_u,
    rm_sections_torsion_equilateral_triangle_f32_propagate,
    RmMeasuredOut<f32>,
    torsion,
    torsion_equilateral_triangle_propagate,
    single_out,
    [side]
);
export_pair!(
    f64,
    rm_sections_torsion_rectangle_u,
    rm_sections_torsion_rectangle_propagate,
    RmMeasuredOut<f64>,
    torsion,
    torsion_rectangle_propagate,
    single_out,
    [width, height]
);
export_pair!(
    f32,
    rm_sections_torsion_rectangle_f32_u,
    rm_sections_torsion_rectangle_f32_propagate,
    RmMeasuredOut<f32>,
    torsion,
    torsion_rectangle_propagate,
    single_out,
    [width, height]
);
export_pair!(
    f64,
    rm_sections_shift_u,
    rm_sections_shift_propagate,
    RmMomentsU<f64>,
    transform,
    shift_propagate,
    moments_out,
    [ixx, iyy, ixy, area, dx, dy]
);
export_pair!(
    f32,
    rm_sections_shift_f32_u,
    rm_sections_shift_f32_propagate,
    RmMomentsU<f32>,
    transform,
    shift_propagate,
    moments_out,
    [ixx, iyy, ixy, area, dx, dy]
);
export_pair!(
    f64,
    rm_sections_rotate_u,
    rm_sections_rotate_propagate,
    RmMomentsU<f64>,
    transform,
    rotate_propagate,
    moments_out,
    [ixx, iyy, ixy, angle]
);
export_pair!(
    f32,
    rm_sections_rotate_f32_u,
    rm_sections_rotate_f32_propagate,
    RmMomentsU<f32>,
    transform,
    rotate_propagate,
    moments_out,
    [ixx, iyy, ixy, angle]
);
export_pair!(
    f64,
    rm_sections_principal_u,
    rm_sections_principal_propagate,
    RmPrincipalU<f64>,
    transform,
    principal_propagate,
    principal_out,
    [ixx, iyy, ixy]
);
export_pair!(
    f32,
    rm_sections_principal_f32_u,
    rm_sections_principal_f32_propagate,
    RmPrincipalU<f32>,
    transform,
    principal_propagate,
    principal_out,
    [ixx, iyy, ixy]
);
