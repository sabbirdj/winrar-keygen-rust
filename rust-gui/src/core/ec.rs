use num_bigint::BigUint;

use super::gf::GaloisField;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: GaloisField,
    pub y: GaloisField,
}

impl Point {
    pub const fn infinity() -> Self {
        Self {
            x: GaloisField::zero(),
            y: GaloisField::zero(),
        }
    }

    pub fn is_at_infinity(&self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }

    pub fn double(&self) -> Self {
        if self.is_at_infinity() {
            return Self::infinity();
        }

        let slope = self.y.divide(&self.x).add(&self.x);
        let new_x = slope.square().add(&slope);
        let new_y = slope.add_one().multiply(&new_x).add(&self.x.square());

        Self { x: new_x, y: new_y }
    }

    pub fn add(&self, other: &Self) -> Self {
        if self.is_at_infinity() {
            return *other;
        }
        if other.is_at_infinity() {
            return *self;
        }
        if self.x == other.x {
            if self.y == other.y {
                return self.double();
            }
            return Self::infinity();
        }

        let slope = self.y.add(&other.y).divide(&self.x.add(&other.x));
        let new_x = slope.square().add(&slope).add(&self.x).add(&other.x);
        let new_y = slope.multiply(&self.x.add(&new_x)).add(&new_x).add(&self.y);

        Self { x: new_x, y: new_y }
    }

    pub fn multiply(&self, scalar: &BigUint) -> Self {
        let mut result = Self::infinity();
        let mut temp = *self;
        let bits = scalar.bits();

        for i in 0..bits {
            if scalar.bit(i) {
                result = result.add(&temp);
            }
            temp = temp.double();
        }

        result
    }

    pub fn dump_compressed(&self) -> Vec<u8> {
        if self.is_at_infinity() {
            return vec![0x00];
        }

        let prefix = if self.y.divide(&self.x).dump()[0] & 1 != 0 {
            0x03
        } else {
            0x02
        };

        let mut x_bytes = self.x.dump();
        x_bytes.reverse();

        let mut result = Vec::with_capacity(33);
        result.push(prefix);
        result.extend_from_slice(&x_bytes);
        result
    }
}
