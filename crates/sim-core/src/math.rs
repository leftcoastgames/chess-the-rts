//! math.rs
//! Produces: F64x2 — the simulation's vector type.  The core computes in f64
//! (decision D2: parity with the prototype's numbers); f32 exists only at the
//! view boundary.
//! Consumes: nothing.

use std::ops::{Add, Mul, Sub};

/// A 2-vector in simulation units (px), f64 all the way down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct F64x2 {
    pub x: f64,
    pub y: f64,
}

impl F64x2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub fn dist_to(self, other: Self) -> f64 {
        (self - other).length()
    }

    /// Unit vector toward `other` (ZERO when they coincide).
    pub fn dir_to(self, other: Self) -> Self {
        let d = other - self;
        let len = d.length();
        if len < 1e-12 {
            Self::ZERO
        } else {
            Self::new(d.x / len, d.y / len)
        }
    }

    /// Bearing (angle from +x) of the direction `self → target`.
    pub fn bearing_to(self, target: Self) -> f64 {
        (target.y - self.y).atan2(target.x - self.x)
    }

    /// Rotate the vector by `facing` radians (the lattice's local → world map:
    /// local +x is "forward along the facing", local +y is "to the right").
    pub fn rotated(self, facing: f64) -> Self {
        let (sin, cos) = facing.sin_cos();
        Self::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }
}

/// Wrap an angle to [-π, π] (01_util.js lerpAngle's wrap, no interpolation).
pub fn wrap_angle(a: f64) -> f64 {
    let mut a = a % (std::f64::consts::TAU);
    if a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    } else if a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    a
}

impl Add for F64x2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for F64x2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f64> for F64x2 {
    type Output = Self;
    fn mul(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn rotation_maps_forward_to_facing() {
        let v = F64x2::new(10.0, 0.0).rotated(FRAC_PI_2);
        assert!((v.x - 0.0).abs() < 1e-12 && (v.y - 10.0).abs() < 1e-12);
    }

    #[test]
    fn wrap_keeps_shortest_path() {
        assert!((wrap_angle(PI + 0.1) - (-PI + 0.1)).abs() < 1e-12);
        assert!((wrap_angle(-PI - 0.1) - (PI - 0.1)).abs() < 1e-12);
        assert!((wrap_angle(0.3) - 0.3).abs() < 1e-12);
    }
}
