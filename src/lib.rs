//! Geometric properties of plane cross sections, for `f32` and `f64`: area, centroid, second
//! moments of area, principal axes, radii of gyration, elastic and plastic section moduli,
//! and St. Venant torsion constants.
//!
//! The crate is unit-neutral. Give all lengths in one length unit; the results are in that
//! unit: the area in unit^2, the moduli in unit^3, the second moments and torsion constants
//! in unit^4. Angles are in radians.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the shared API ([`Float`], [`Error`], [`Section`], [`Shape`], [`Plastic`], the
//! transform rules [`shift()`], [`rotate()`], [`principal()`]) and the shapes [`Rectangle`],
//! [`Circle`] and [`HollowCircle`] are written. Each other module holds the description of
//! the items that a row writes; they are called by their module path, for example
//! `ricemath_sections::straight::Triangle`.
//!
//! This crate gives geometry only. It has no shape database, no design code check and no
//! units. The results are not a design: the user is responsible for their use.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_sections::{HollowCircle, Shape};
//! // A pipe of outer diameter 100 and wall 5 (any one length unit).
//! let s = HollowCircle::new(100.0_f64, 5.0)?.section()?;
//! assert!((s.area - core::f64::consts::PI * 5.0 * 95.0).abs() < 1e-10);
//! assert_eq!(s.c_top, 50.0);
//! assert!((s.zx_top - s.ixx / 50.0).abs() < 1e-9);
//! # Ok::<(), ricemath_sections::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod input;
mod rects;
mod section;

pub mod angle_z;
pub mod basic;
pub mod channel_tee;
pub mod circular;
pub mod composite;
pub mod hollow_box_ellipse;
pub mod i_shape;
pub mod plastic;
pub mod polygon;
pub mod segment;
pub mod straight;
pub mod torsion;
pub mod transform;

pub use float::Float;
pub use input::Error;
pub use section::{Plastic, Section, Shape};

// Root-level re-exports. A function row adds nothing here: the report row of release 0.1
// adds the re-exports of the items that the other rows wrote.
pub use basic::{Circle, HollowCircle, Rectangle};
pub use transform::{Moments, Principal, principal, rotate, shift};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
