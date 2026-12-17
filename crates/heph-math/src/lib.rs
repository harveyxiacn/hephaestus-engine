#![forbid(unsafe_code)]
use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};
use serde::{Deserialize, Serialize};
use softfloat::F32;
use std::ops::*;

/// IEEE binary32 storage. Native floats are used only at the I/O boundary.
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct DF32(pub u32);
impl DF32 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(0x3f800000);
    pub const fn from_bits(bits: u32) -> Self {
        if bits & 0x7fffffff > 0x7f800000 {
            Self(0x7fc00000)
        } else {
            Self(bits)
        }
    }
    pub fn to_bits(self) -> u32 {
        self.0
    }
    pub fn to_f32(self) -> f32 {
        f32::from_bits(self.0)
    }
    pub fn from_f32(v: f32) -> Self {
        Self::from_bits(v.to_bits())
    }
    pub fn from_i64(n: i64) -> Self {
        if n == 0 {
            return Self::ZERO;
        }
        let m = n.unsigned_abs();
        let top = 63 - m.leading_zeros();
        let sig = if top <= 23 {
            m << (23 - top)
        } else {
            rounded(m as i128, 1i128 << (top - 23)) as u64
        };
        Self(((n < 0) as u32) << 31 | (((top + 126) << 23) + sig as u32))
    }
    fn soft(self) -> F32 {
        F32::from_bits(self.0)
    }
    fn wrap(x: F32) -> Self {
        Self::from_bits(x.to_bits())
    }
    // Finite nonzero values are exactly significand * 2^exponent.
    fn parts(self) -> (i128, i32) {
        let exp = ((self.0 >> 23) & 255) as i32;
        let frac = (self.0 & 0x7fffff) as i128;
        if exp == 0 {
            (frac, -149)
        } else {
            (frac | 1 << 23, exp - 150)
        }
    }
    // Round once at the destination spacing, including gradual underflow.
    fn pack(sign: u32, n: i128, d: i128, exp: i32) -> Self {
        let mut log = d.leading_zeros() as i32 - n.leading_zeros() as i32;
        if (n << (-log).max(0)) < (d << log.max(0)) {
            log -= 1
        }
        let top = log + exp;
        if top < -150 {
            return Self(sign);
        }
        if top > 127 {
            return Self(sign | 0x7f800000);
        }
        let spacing = (top - 23).max(-149);
        let shift = exp - spacing;
        let mantissa = rounded(n << shift.max(0), d << (-shift).max(0));
        Self(sign | ((((spacing + 149) as u32) << 23) + mantissa as u32))
    }
    pub fn sqrt(self) -> Self {
        Self::wrap(self.soft().sqrt())
    }
    pub fn sin_cos(self) -> (Self, Self) {
        (Self::wrap(self.soft().sin()), Self::wrap(self.soft().cos()))
    }
    pub fn sin(self) -> Self {
        self.sin_cos().0
    }
    pub fn cos(self) -> Self {
        self.sin_cos().1
    }
    pub fn abs(self) -> Self {
        Self(self.0 & 0x7fffffff)
    }
    pub fn is_finite(self) -> bool {
        self.abs().0 < 0x7f800000
    }
    pub fn canonical(self) -> Self {
        if self.abs().0 == 0 {
            Self::ZERO
        } else {
            Self::from_bits(self.0)
        }
    }
    pub fn min(self, r: Self) -> Self {
        if r < self { r } else { self }
    }
    pub fn max(self, r: Self) -> Self {
        if r > self { r } else { self }
    }
    pub fn clamp(self, l: Self, h: Self) -> Self {
        self.max(l).min(h)
    }
}
impl From<f32> for DF32 {
    fn from(n: f32) -> Self {
        Self::from_f32(n)
    }
}
impl PartialEq for DF32 {
    fn eq(&self, r: &Self) -> bool {
        self.partial_cmp(r) == Some(std::cmp::Ordering::Equal)
    }
}
impl PartialOrd for DF32 {
    fn partial_cmp(&self, r: &Self) -> Option<std::cmp::Ordering> {
        self.soft().cmp(r.soft())
    }
}
impl Neg for DF32 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from_bits(self.0 ^ 0x80000000)
    }
}
impl Add for DF32 {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self::wrap(self.soft().add(r.soft()))
    }
}
impl Sub for DF32 {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self::wrap(self.soft().sub(r.soft()))
    }
}
impl Mul for DF32 {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        if !self.is_finite() || !r.is_finite() || self.abs().0 == 0 || r.abs().0 == 0 {
            return Self::wrap(self.soft().mul(r.soft()));
        }
        let (a, e) = self.parts();
        let (b, f) = r.parts();
        Self::pack((self.0 ^ r.0) & 0x80000000, a * b, 1, e + f)
    }
}
impl Div for DF32 {
    type Output = Self;
    fn div(self, r: Self) -> Self {
        if !self.is_finite() || !r.is_finite() || self.abs().0 == 0 || r.abs().0 == 0 {
            return Self::wrap(self.soft().div(r.soft()));
        }
        let (a, e) = self.parts();
        let (b, f) = r.parts();
        Self::pack((self.0 ^ r.0) & 0x80000000, a, b, e - f)
    }
}

fn rounded(n: i128, d: i128) -> i128 {
    let q = n / d;
    let twice = (n % d).abs() * 2;
    if twice > d.abs() || (twice == d.abs() && q & 1 != 0) {
        q + n.signum() * d.signum()
    } else {
        q
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Fix32(pub i64);
impl Fix32 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1 << 32);
    pub fn from_int(n: i32) -> Self {
        Self((n as i64) << 32)
    }
    pub fn from_ratio(n: i32, d: i32) -> Self {
        Self::from_int(n) / Self::from_int(d)
    }
    pub fn to_df32(self) -> DF32 {
        DF32::from_i64(self.0) * DF32(0x2f800000)
    }
    pub fn div_with_error(self, r: Self) -> (Self, bool) {
        if r.0 == 0 {
            (Self(if self.0 < 0 { i64::MIN } else { i64::MAX }), true)
        } else {
            (
                Self(rounded((self.0 as i128) << 32, r.0 as i128) as i64),
                false,
            )
        }
    }
}
impl Add for Fix32 {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self(self.0.wrapping_add(r.0))
    }
}
impl Sub for Fix32 {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self(self.0.wrapping_sub(r.0))
    }
}
impl Neg for Fix32 {
    type Output = Self;
    fn neg(self) -> Self {
        Self(self.0.wrapping_neg())
    }
}
impl Mul for Fix32 {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        Self(rounded(self.0 as i128 * r.0 as i128, 1 << 32) as i64)
    }
}
impl Div for Fix32 {
    type Output = Self;
    fn div(self, r: Self) -> Self {
        self.div_with_error(r).0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vector<const N: usize>(#[serde(with = "array")] pub [DF32; N]);
mod array {
    use super::*;
    pub fn serialize<S: serde::Serializer, const N: usize>(
        a: &[DF32; N],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        a.as_slice().serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>, const N: usize>(
        d: D,
    ) -> Result<[DF32; N], D::Error> {
        Vec::<DF32>::deserialize(d)?
            .try_into()
            .map_err(|_| serde::de::Error::custom("vector length"))
    }
}
pub type Vec2 = Vector<2>;
pub type Vec3 = Vector<3>;
impl<const N: usize> Default for Vector<N> {
    fn default() -> Self {
        Self::ZERO
    }
}
impl<const N: usize> Vector<N> {
    pub const ZERO: Self = Self([DF32::ZERO; N]);
    pub fn axis(i: usize) -> Self {
        let mut a = Self::ZERO;
        a[i] = DF32::ONE;
        a
    }
    pub fn dot(self, r: Self) -> DF32 {
        (0..N).fold(DF32::ZERO, |s, i| s + self[i] * r[i])
    }
    pub fn length(self) -> DF32 {
        self.dot(self).sqrt()
    }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l == DF32::ZERO {
            Self::ZERO
        } else {
            self * (DF32::ONE / l)
        }
    }
    pub fn to_array(self) -> [f32; N] {
        self.0.map(DF32::to_f32)
    }
}
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        [x, y, z].into()
    }
    pub fn cross(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            self[j] * b[k] - self[k] * b[j]
        }))
    }
}
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        [x, y].into()
    }
}
impl<const N: usize> From<[f32; N]> for Vector<N> {
    fn from(a: [f32; N]) -> Self {
        Self(a.map(DF32::from))
    }
}
impl<const N: usize> Index<usize> for Vector<N> {
    type Output = DF32;
    fn index(&self, i: usize) -> &DF32 {
        &self.0[i]
    }
}
impl<const N: usize> IndexMut<usize> for Vector<N> {
    fn index_mut(&mut self, i: usize) -> &mut DF32 {
        &mut self.0[i]
    }
}
impl<const N: usize> Add for Vector<N> {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self[i] + r[i]))
    }
}
impl<const N: usize> Sub for Vector<N> {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self(std::array::from_fn(|i| self[i] - r[i]))
    }
}
impl<const N: usize> Mul<DF32> for Vector<N> {
    type Output = Self;
    fn mul(self, r: DF32) -> Self {
        Self(std::array::from_fn(|i| self[i] * r))
    }
}
impl<const N: usize> Neg for Vector<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self(std::array::from_fn(|i| -self[i]))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quat {
    pub xyz: Vec3,
    pub w: DF32,
}
impl Default for Quat {
    fn default() -> Self {
        Self {
            xyz: Vec3::ZERO,
            w: DF32::ONE,
        }
    }
}
impl Quat {
    pub fn normalized(self) -> Self {
        let l = (self.xyz.dot(self.xyz) + self.w * self.w).sqrt();
        if l == DF32::ZERO {
            return Self::default();
        }
        Self {
            xyz: self.xyz * (DF32::ONE / l),
            w: self.w / l,
        }
    }
    pub fn conjugate(self) -> Self {
        Self {
            xyz: -self.xyz,
            w: self.w,
        }
    }
    pub fn rotate(self, p: Vec3) -> Vec3 {
        let t = self.xyz.cross(p) * DF32::from(2.);
        p + t * self.w + self.xyz.cross(t)
    }
    pub fn yaw(a: DF32) -> Self {
        let (s, w) = (a * DF32::from(0.5)).sin_cos();
        Self {
            xyz: Vec3::axis(1) * s,
            w,
        }
    }
}
impl Mul for Quat {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        Self {
            xyz: self.xyz * r.w + r.xyz * self.w + self.xyz.cross(r.xyz),
            w: self.w * r.w - self.xyz.dot(r.xyz),
        }
    }
}
#[derive(Clone, Debug)]
pub struct DeterministicRng(ChaCha8Rng);
impl DeterministicRng {
    pub fn stream(namespace: &str, uid: &str, seed: u64) -> Self {
        let mut h = blake3::Hasher::new();
        for s in [namespace, uid] {
            h.update(&(s.len() as u64).to_le_bytes());
            h.update(s.as_bytes());
        }
        h.update(&seed.to_le_bytes());
        Self(ChaCha8Rng::from_seed(*h.finalize().as_bytes()))
    }
    pub fn next_u32(&mut self) -> u32 {
        self.0.next_u32()
    }
    pub fn position(&self) -> u128 {
        self.0.get_word_pos()
    }
    pub fn seek(&mut self, pos: u128) {
        self.0.set_word_pos(pos)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        let h = Fix32::from_ratio(1, 2);
        assert_eq!(Fix32(-3) * h, Fix32(-2));
        assert_eq!(Fix32(1) * h, Fix32::ZERO);
        assert_eq!(Fix32(i64::MAX) + Fix32(1), Fix32(i64::MIN));
        assert_eq!(h.div_with_error(Fix32::ZERO), (Fix32(i64::MAX), true));
        assert_eq!((DF32(1) + DF32(1)).0, 2);
        assert_eq!((DF32::ONE + DF32(0x33800000)).0, DF32::ONE.0);
        assert_eq!(DF32::from(-1.).sqrt().0, 0x7fc00000);
        assert_eq!(DF32::from(4.).sqrt(), DF32::from(2.));
        assert_eq!(DF32::ZERO.sin_cos(), (DF32::ZERO, DF32::ONE));
    }
    #[test]
    fn streams() {
        let mut r = DeterministicRng::stream("vehicle", "a", 42);
        let v = r.next_u32();
        r.seek(0);
        assert_eq!(v, r.next_u32());
        assert_ne!(v, DeterministicRng::stream("vehicle", "b", 42).next_u32());
    }
}

#[cfg(test)]
mod conformance;
