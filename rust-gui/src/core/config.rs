use std::sync::LazyLock;

use num_bigint::BigUint;

use super::ec::Point;
use super::gf::GaloisField;

pub fn order() -> &'static BigUint {
    static ORDER: LazyLock<BigUint> = LazyLock::new(|| {
        BigUint::parse_bytes(
            b"1026dd85081b82314691ced9bbec30547840e4bf72d8b5e0d258442bbcd31",
            16,
        )
        .expect("valid group order")
    });
    &ORDER
}

pub fn private_key() -> &'static BigUint {
    static PRIVATE_KEY: LazyLock<BigUint> = LazyLock::new(|| {
        BigUint::parse_bytes(
            b"59fe6abcca90bdb95f0105271fa85fb9f11f467450c1ae9044b7fd61d65e",
            16,
        )
        .expect("valid private key")
    });
    &PRIVATE_KEY
}

pub fn generator() -> &'static Point {
    static GENERATOR: LazyLock<Point> = LazyLock::new(|| Point {
        x: GaloisField::new([
            0x38CC, 0x052F, 0x2510, 0x45AA, 0x1B89, 0x4468, 0x4882, 0x0D67, 0x4FEB, 0x55CE, 0x0025,
            0x4CB7, 0x0CC2, 0x59DC, 0x289E, 0x65E3, 0x56FD,
        ]),
        y: GaloisField::new([
            0x31A7, 0x65F2, 0x18C4, 0x3412, 0x7388, 0x54C1, 0x539B, 0x4A02, 0x4D07, 0x12D6, 0x7911,
            0x3B5E, 0x4F0E, 0x216F, 0x2BF2, 0x1974, 0x20DA,
        ]),
    });
    &GENERATOR
}

pub fn public_key() -> &'static Point {
    static PUBLIC_KEY: LazyLock<Point> = LazyLock::new(|| Point {
        x: GaloisField::new([
            0x3A1A, 0x1109, 0x268A, 0x12F7, 0x3734, 0x75F0, 0x576C, 0x2EA4, 0x4813, 0x3F62, 0x0567,
            0x784D, 0x753D, 0x6D92, 0x366C, 0x1107, 0x3861,
        ]),
        y: GaloisField::new([
            0x6C20, 0x6027, 0x1B22, 0x7A87, 0x43C4, 0x1908, 0x2449, 0x4675, 0x7933, 0x2E66, 0x32F5,
            0x2A58, 0x1145, 0x74AC, 0x36D0, 0x2731, 0x12B6,
        ]),
    });
    &PUBLIC_KEY
}
