use std::sync::LazyLock;

const FIELD_DEGREE: usize = 17;
const ORDER: usize = 0x7fff;
const POLYNOMIAL: u32 = 0x8003;

struct Tables {
    log: [u16; 0x8000],
    exp: [u16; 0x8000],
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut exp = [0u16; 0x8000];
    let mut log = [0u16; 0x8000];

    exp[0] = 1;
    for i in 1..ORDER {
        let mut value = u32::from(exp[i - 1]) * 2;
        if value & 0x8000 != 0 {
            value ^= POLYNOMIAL;
        }
        exp[i] = value as u16;
    }
    for i in 0..ORDER {
        log[usize::from(exp[i])] = i as u16;
    }

    Tables { log, exp }
});

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GaloisField {
    items: [u16; FIELD_DEGREE],
}

impl GaloisField {
    pub const fn zero() -> Self {
        Self {
            items: [0; FIELD_DEGREE],
        }
    }

    pub const fn new(items: [u16; FIELD_DEGREE]) -> Self {
        Self { items }
    }

    pub fn is_zero(&self) -> bool {
        self.items.iter().all(|&item| item == 0)
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut result = Self::zero();
        for i in 0..FIELD_DEGREE {
            result.items[i] = self.items[i] ^ other.items[i];
        }
        result
    }

    pub fn add_one(&self) -> Self {
        let mut result = *self;
        result.items[0] ^= 1;
        result
    }

    fn full_multiply(result: &mut [u16; 2 * FIELD_DEGREE - 1], a: &Self, b: &Self) {
        result.fill(0);
        let tables = &*TABLES;
        for i in 0..FIELD_DEGREE {
            if a.items[i] == 0 {
                continue;
            }
            for j in 0..FIELD_DEGREE {
                if b.items[j] == 0 {
                    continue;
                }
                let mut g = u32::from(tables.log[usize::from(a.items[i])])
                    + u32::from(tables.log[usize::from(b.items[j])]);
                if g >= ORDER as u32 {
                    g -= ORDER as u32;
                }
                result[i + j] ^= tables.exp[g as usize];
            }
        }
    }

    fn modular_reduction(a: &mut [u16; 2 * FIELD_DEGREE - 1]) {
        for i in (FIELD_DEGREE..2 * FIELD_DEGREE - 1).rev() {
            if a[i] != 0 {
                a[i - FIELD_DEGREE] ^= a[i];
                a[i - FIELD_DEGREE + 3] ^= a[i];
                a[i] = 0;
            }
        }
    }

    pub fn multiply(&self, other: &Self) -> Self {
        let mut temp = [0u16; 2 * FIELD_DEGREE - 1];
        Self::full_multiply(&mut temp, self, other);
        Self::modular_reduction(&mut temp);
        let mut result = Self::zero();
        result.items.copy_from_slice(&temp[..FIELD_DEGREE]);
        result
    }

    pub fn square(&self) -> Self {
        let tables = &*TABLES;
        let mut temp = [0u16; 2 * FIELD_DEGREE - 1];
        for i in 0..FIELD_DEGREE {
            if self.items[i] == 0 {
                continue;
            }
            let mut g = u32::from(tables.log[usize::from(self.items[i])]) * 2;
            if g >= ORDER as u32 {
                g -= ORDER as u32;
            }
            temp[2 * i] = tables.exp[g as usize];
        }
        Self::modular_reduction(&mut temp);
        let mut result = Self::zero();
        result.items.copy_from_slice(&temp[..FIELD_DEGREE]);
        result
    }

    fn add_scaled(
        a: &mut [u16; 2 * FIELD_DEGREE],
        degree_a: &mut usize,
        alpha: u16,
        shift: usize,
        b: &[u16; 2 * FIELD_DEGREE],
        degree_b: usize,
    ) {
        let tables = &*TABLES;
        let log_alpha = u32::from(tables.log[usize::from(alpha)]);
        for i in 0..=degree_b {
            if b[i] == 0 {
                continue;
            }
            let mut g = log_alpha + u32::from(tables.log[usize::from(b[i])]);
            if g >= ORDER as u32 {
                g -= ORDER as u32;
            }
            let index = i + shift;
            a[index] ^= tables.exp[g as usize];
            if a[index] != 0 && index > *degree_a {
                *degree_a = index;
            }
        }
        while *degree_a > 0 && a[*degree_a] == 0 {
            *degree_a -= 1;
        }
    }

    pub fn inverse(&self) -> Self {
        let tables = &*TABLES;

        let mut b = [0u16; 2 * FIELD_DEGREE];
        let mut c = [0u16; 2 * FIELD_DEGREE];
        let mut f = [0u16; 2 * FIELD_DEGREE];
        let mut g = [0u16; 2 * FIELD_DEGREE];

        let mut degree_b = 0usize;
        b[0] = 1;

        let mut degree_c = 0usize;

        let mut degree_f = 0usize;
        let mut is_zero = true;
        for i in 0..FIELD_DEGREE {
            f[i] = self.items[i];
            if f[i] != 0 {
                is_zero = false;
                degree_f = i;
            }
        }
        assert!(!is_zero, "Zero doesn't have an inverse.");

        let mut degree_g = FIELD_DEGREE;
        g[0] = 1;
        g[3] = 1;
        g[FIELD_DEGREE] = 1;

        loop {
            if degree_f == 0 {
                let mut result = Self::zero();
                for i in 0..=degree_b {
                    if b[i] == 0 {
                        continue;
                    }
                    let mut logarithmic = i32::from(tables.log[usize::from(b[i])])
                        - i32::from(tables.log[usize::from(f[0])]);
                    if logarithmic < 0 {
                        logarithmic += ORDER as i32;
                    }
                    result.items[i] = tables.exp[logarithmic as usize];
                }
                return result;
            }

            if degree_f < degree_g {
                std::mem::swap(&mut f, &mut g);
                std::mem::swap(&mut degree_f, &mut degree_g);
                std::mem::swap(&mut b, &mut c);
                std::mem::swap(&mut degree_b, &mut degree_c);
            }

            let shift = degree_f - degree_g;
            let mut logarithmic = i32::from(tables.log[usize::from(f[degree_f])])
                - i32::from(tables.log[usize::from(g[degree_g])]);
            if logarithmic < 0 {
                logarithmic += ORDER as i32;
            }
            let alpha = tables.exp[logarithmic as usize];

            Self::add_scaled(&mut f, &mut degree_f, alpha, shift, &g, degree_g);
            Self::add_scaled(&mut b, &mut degree_b, alpha, shift, &c, degree_c);
        }
    }

    pub fn divide(&self, other: &Self) -> Self {
        self.multiply(&other.inverse())
    }

    pub fn dump(&self) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        let mut index = 0usize;
        let mut left_bits = 8u32;

        for i in 0..FIELD_DEGREE {
            let low8 = self.items[i] as u8;
            let high7 = (self.items[i] >> 8) as u8;

            if left_bits == 8 {
                bytes[index] = low8;
                index += 1;
            } else {
                bytes[index] |= low8 << (8 - left_bits);
                index += 1;
                bytes[index] = low8 >> left_bits;
            }

            if left_bits == 8 {
                bytes[index] = high7;
                left_bits = 1;
            } else if left_bits == 7 {
                bytes[index] |= high7 << 1;
                index += 1;
                left_bits = 8;
            } else {
                bytes[index] |= high7 << (8 - left_bits);
                index += 1;
                bytes[index] = high7 >> left_bits;
                left_bits = 8 - (7 - left_bits);
            }
        }

        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::GaloisField;

    #[test]
    fn multiply_inverse_round_trip() {
        let value = GaloisField::new([
            0x38CC, 0x052F, 0x2510, 0x45AA, 0x1B89, 0x4468, 0x4882, 0x0D67, 0x4FEB, 0x55CE, 0x0025,
            0x4CB7, 0x0CC2, 0x59DC, 0x289E, 0x65E3, 0x56FD,
        ]);
        let inverse = value.inverse();
        assert_eq!(
            value.multiply(&inverse),
            GaloisField::new([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
        );
    }

    #[test]
    fn square_matches_multiply() {
        let value = GaloisField::new([
            0x31A7, 0x65F2, 0x18C4, 0x3412, 0x7388, 0x54C1, 0x539B, 0x4A02, 0x4D07, 0x12D6, 0x7911,
            0x3B5E, 0x4F0E, 0x216F, 0x2BF2, 0x1974, 0x20DA,
        ]);
        assert_eq!(value.square(), value.multiply(&value));
    }
}
