//! Geometric properties of plane cross sections, for `f32` and `f64`: area, centroid, second
//! moments of area, principal axes, radii of gyration, elastic and plastic section moduli,
//! and St. Venant torsion constants.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral. Give all lengths in one length unit; the results are in that
//! unit: the area in unit^2, the moduli in unit^3, the second moments and torsion constants
//! in unit^4. Angles are in radians.
//!
//! Standard shapes, polygons, composite sections and torsion functions are available at
//! the crate root and through their public modules.
//!
//! Root imports can be used together to build and compare sections:
//!
//! ```
//! use ricemath_sections::{
//!     Rectangle, HollowRectangle, Triangle, CircularSector, CircularSegment, IShape,
//!     Channel, Angle, polygon, polygon_plastic, Composite, torsion_rectangle, Shape,
//! };
//! let rectangle = Rectangle::new(4.0_f64, 6.0)?.section()?;
//! assert!(HollowRectangle::new(4.0, 6.0, 0.5)?.section()?.area < rectangle.area);
//! assert_eq!(Triangle::new(4.0, 6.0, 2.0)?.section()?.area, rectangle.area / 2.0);
//! assert!(CircularSector::new(2.0, 1.0)?.section()?.area > 0.0);
//! assert!(CircularSegment::new(2.0, 1.0)?.section()?.area > 0.0);
//! assert!(IShape::symmetric(6.0, 4.0, 0.5, 0.5)?.section()?.area > 0.0);
//! assert!(Channel::new(6.0, 4.0, 0.5, 0.5)?.section()?.area > 0.0);
//! assert!(Angle::equal(4.0, 0.5)?.section()?.area > 0.0);
//! let vertices = [[0.0, 0.0], [4.0, 0.0], [4.0, 6.0], [0.0, 6.0]];
//! assert_eq!(polygon(&vertices)?.area, rectangle.area);
//! assert_eq!(polygon_plastic(&vertices)?.zpx, rectangle.zpx.unwrap());
//! let mut composite = Composite::new();
//! composite.add(&rectangle, 0.0, 0.0, 0.0, 1.0)?;
//! assert_eq!(composite.section()?.area, rectangle.area);
//! assert!(torsion_rectangle(4.0, 6.0)? > 0.0);
//! # Ok::<(), ricemath_sections::Error>(())
//! ```
//!
//! This crate gives geometry only. It has no shape database, no design code check and no
//! units. The results are not a design: the user is responsible for their use.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. It depends
//! on `libm` for elementary functions and `ricemath-core` for shared numeric and measured-value
//! types. All transcendental math goes through `libm`, so results are the same bits on every
//! platform.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod input;
mod number;
mod rects;
mod section;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod angle_z;
pub mod basic;
pub mod batch;
pub mod channel_tee;
pub mod circular;
pub mod composite;
pub mod fem;
mod fillets;
pub mod hollow_box_ellipse;
pub mod i_shape;
pub mod plastic;
pub mod polygon;
pub mod segment;
pub mod straight;
mod tapered;
pub mod torsion;
pub mod transform;
pub mod uncertain;

pub use float::Float;
pub use input::Error;
pub use number::{ExactNumber, Fraction};
pub use section::{Plastic, Section, Shape};

// Root-level re-exports of the geometry API.
pub use angle_z::{Angle, ZShape};
pub use basic::{Circle, HollowCircle, Rectangle};
pub use channel_tee::{Channel, Tee};
pub use circular::{CircularSector, Semicircle};
pub use composite::Composite;
pub use hollow_box_ellipse::{Ellipse, HollowEllipse, HollowRectangle};
pub use i_shape::IShape;
pub use plastic::polygon_plastic;
pub use polygon::polygon;
pub use segment::CircularSegment;
pub use straight::{RegularPolygon, Trapezoid, Triangle};
pub use torsion::{
    torsion_circle, torsion_ellipse, torsion_equilateral_triangle, torsion_hollow_circle,
    torsion_rectangle, torsion_thin_wall_closed, torsion_thin_wall_open_approx,
};
pub use torsion::{
    torsion_circle_ratio, torsion_ellipse_ratio, torsion_equilateral_triangle_ratio,
    torsion_hollow_circle_ratio, torsion_rectangle_ratio, torsion_thin_wall_closed_ratio,
};
pub use transform::{Moments, Principal, principal, rotate, rotate_ratio, shift, shift_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
