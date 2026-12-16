use num_bigint::BigUint;
use num_traits::Zero;

use super::config;
use super::sha1::sha1;
use crate::platform;

pub struct RegisterInfo {
    pub user: Vec<u8>,
    pub license: Vec<u8>,
    pub uid: String,
    pub items: [String; 4],
    pub checksum: u32,
    pub hex_data: String,
}

fn be_u32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn generate_private_key(seed: &[u8]) -> BigUint {
    let mut generator = [0u32; 6];

    if seed.is_empty() {
        generator[1] = 0xEB3E_B781;
        generator[2] = 0x5026_5329;
        generator[3] = 0xDC5E_F4A3;
        generator[4] = 0x6847_B9D5;
        generator[5] = 0xCDE4_3B4C;
    } else {
        let digest = sha1(seed);
        for i in 0..5 {
            generator[i + 1] = be_u32(&digest[i * 4..i * 4 + 4]);
        }
    }

    let mut raw_private_key = [0u16; 15];
    for i in 0..15u32 {
        generator[0] = i + 1;
        let mut bytes = [0u8; 24];
        for (slot, word) in generator.iter().enumerate() {
            bytes[slot * 4..slot * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        let digest = sha1(&bytes);
        raw_private_key[i as usize] = (be_u32(&digest) & 0xFFFF) as u16;
    }

    let mut bytes = [0u8; 30];
    for (i, word) in raw_private_key.iter().enumerate() {
        bytes[i * 2..i * 2 + 2].copy_from_slice(&word.to_le_bytes());
    }
    BigUint::from_bytes_le(&bytes)
}

fn generate_public_key_sm2_compressed_format(message: &[u8]) -> String {
    let private_key = generate_private_key(message);
    let public_key = config::generator().multiply(&private_key);
    let compressed = public_key.dump_compressed();

    let mut x_integer = BigUint::from_bytes_be(&compressed[1..]);
    x_integer <<= 1;
    if compressed[0] == 0x03 {
        x_integer |= BigUint::from(1u8);
    }

    let mut hex = x_integer.to_str_radix(16);
    if hex.len() < 64 {
        hex.insert_str(0, &"0".repeat(64 - hex.len()));
    }
    hex
}

fn sample_nonzero_scalar<F>(order: &BigUint, mut fill: F) -> Result<BigUint, String>
where
    F: FnMut(&mut [u8]) -> Result<(), String>,
{
    assert!(
        *order > BigUint::from(1u8),
        "group order must be greater than one"
    );
    let bits = order.bits();
    let mut bytes = vec![0u8; bits.div_ceil(8) as usize];
    let mask = 0xffu8 >> ((8 - bits % 8) % 8);

    loop {
        fill(&mut bytes)?;
        if let Some(last) = bytes.last_mut() {
            *last &= mask;
        }
        let candidate = BigUint::from_bytes_le(&bytes);
        if !candidate.is_zero() && candidate < *order {
            return Ok(candidate);
        }
    }
}

fn generate_random_integer() -> Result<BigUint, String> {
    sample_nonzero_scalar(config::order(), platform::fill_secure_random)
}

fn generate_hash_integer(message: &[u8]) -> BigUint {
    let digest = sha1(message);
    let mut raw_hash = [0u32; 10];
    for i in 0..5 {
        raw_hash[i] = be_u32(&digest[i * 4..i * 4 + 4]);
    }
    raw_hash[5] = 0x0FFD_8D43;
    raw_hash[6] = 0xB4E3_3C7C;
    raw_hash[7] = 0x5346_1BD1;
    raw_hash[8] = 0x0F27_A546;
    raw_hash[9] = 0x1050_D90D;

    let mut bytes = [0u8; 40];
    for (i, word) in raw_hash.iter().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    BigUint::from_bytes_le(&bytes[..30])
}

fn sign(data: &[u8]) -> Result<(BigUint, BigUint), String> {
    let order = config::order();
    let private_key = config::private_key();
    let hash = generate_hash_integer(data);

    loop {
        let random = generate_random_integer()?;

        let point = config::generator().multiply(&random);
        let x_integer = BigUint::from_bytes_le(&point.x.dump());
        let r = (&x_integer + &hash) % order;
        if r.is_zero() || (&r + &random) == *order {
            continue;
        }

        let product = (private_key * &r) % order;
        let s = if random >= product {
            &random - &product
        } else {
            order + &random - &product
        } % order;
        if s.is_zero() {
            continue;
        }

        return Ok((r, s));
    }
}

pub fn crc32(parts: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for part in parts {
        for &byte in *part {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
    }
    crc
}

fn padded_hex(value: &BigUint) -> String {
    let mut hex = value.to_str_radix(16);
    if hex.len() < 60 {
        hex.insert_str(0, &"0".repeat(60 - hex.len()));
    }
    hex
}

pub fn generate_register_info(user: &[u8], license: &[u8]) -> Result<RegisterInfo, String> {
    let temp = generate_public_key_sm2_compressed_format(user);
    let item3 = format!("60{}", &temp[..48]);
    let item0 = generate_public_key_sm2_compressed_format(item3.as_bytes());
    let uid = format!("{}{}", &temp[48..], &item0[..4]);

    let item1 = loop {
        let (r, s) = sign(license)?;
        let r_hex = padded_hex(&r);
        let s_hex = padded_hex(&s);
        if r_hex.len() == 60 && s_hex.len() == 60 {
            break format!("60{s_hex}{r_hex}");
        }
    };

    let mut signed_data = Vec::with_capacity(user.len() + item0.len());
    signed_data.extend_from_slice(user);
    signed_data.extend_from_slice(item0.as_bytes());

    let item2 = loop {
        let (r, s) = sign(&signed_data)?;
        let r_hex = padded_hex(&r);
        let s_hex = padded_hex(&s);
        if r_hex.len() == 60 && s_hex.len() == 60 {
            break format!("60{s_hex}{r_hex}");
        }
    };

    let items = [item0, item1, item2, item3];
    let checksum = crc32(&[
        license,
        user,
        items[0].as_bytes(),
        items[1].as_bytes(),
        items[2].as_bytes(),
        items[3].as_bytes(),
    ]);

    let hex_data = format!(
        "{}{}{}{}{}{}{}{}{:010}",
        items[0].len(),
        items[1].len(),
        items[2].len(),
        items[3].len(),
        items[0],
        items[1],
        items[2],
        items[3],
        checksum
    );

    if hex_data.len() % 54 != 0 {
        return Err("Internal error: the length of register data is not correct.".to_owned());
    }

    Ok(RegisterInfo {
        user: user.to_vec(),
        license: license.to_vec(),
        uid,
        items,
        checksum,
        hex_data,
    })
}

pub fn build_reg_file_bytes(info: &RegisterInfo) -> Vec<u8> {
    let mut output = Vec::new();
    output.extend_from_slice(b"RAR registration data\r\n");
    output.extend_from_slice(&info.user);
    output.extend_from_slice(b"\r\n");
    output.extend_from_slice(&info.license);
    output.extend_from_slice(b"\r\n");
    output.extend_from_slice(b"UID=");
    output.extend_from_slice(info.uid.as_bytes());
    output.extend_from_slice(b"\r\n");
    for chunk in info.hex_data.as_bytes().chunks(54) {
        output.extend_from_slice(chunk);
        output.extend_from_slice(b"\r\n");
    }
    output
}

pub fn build_display_text(
    info: &RegisterInfo,
    display_user: &str,
    display_license: &str,
) -> String {
    let mut output = String::new();
    output.push_str("RAR registration data\n");
    output.push_str(display_user);
    output.push('\n');
    output.push_str(display_license);
    output.push('\n');
    output.push_str("UID=");
    output.push_str(&info.uid);
    output.push('\n');
    let bytes = info.hex_data.as_bytes();
    let mut offset = 0;
    while offset < bytes.len() {
        let end = (offset + 54).min(bytes.len());
        output.push_str(std::str::from_utf8(&bytes[offset..end]).expect("hex data is ASCII"));
        output.push('\n');
        offset = end;
    }
    output.pop();
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(item: &str, message: &[u8]) -> bool {
        if item.len() != 122 || !item.starts_with("60") {
            return false;
        }
        let s = BigUint::parse_bytes(&item.as_bytes()[2..62], 16).unwrap();
        let r = BigUint::parse_bytes(&item.as_bytes()[62..122], 16).unwrap();
        if s.is_zero() || r.is_zero() || s >= *config::order() || r >= *config::order() {
            return false;
        }

        let digest = sha1(message);
        let mut bytes = [0u8; 30];
        for i in 0..20 {
            bytes[i] = digest[(i / 4) * 4 + 3 - i % 4];
        }
        bytes[20..].copy_from_slice(&[0x43, 0x8d, 0xfd, 0x0f, 0x7c, 0x3c, 0xe3, 0xb4, 0xd1, 0x1b]);
        let e = BigUint::from_bytes_le(&bytes);

        let point = config::generator()
            .multiply(&s)
            .add(&config::public_key().multiply(&r));
        if point.is_at_infinity() {
            return false;
        }
        let x = BigUint::from_bytes_le(&point.x.dump());
        (x + e) % config::order() == r
    }

    #[test]
    fn configured_keys_match() {
        assert_eq!(
            &config::generator().multiply(config::private_key()),
            config::public_key()
        );
        assert!(config::generator()
            .multiply(config::order())
            .is_at_infinity());
    }

    #[test]
    fn known_fixtures() {
        let fixtures = [
            (
                b"Github".as_slice(),
                b"Single PC usage license".as_slice(),
                "3a3d02329a32b63da7d8",
                "a7d8753c5e7037d83011171578c57042fa30c506caae9954e4853d415ec594e4",
                "609b185eede7ed46566b10bf033daa6384062b259194b1acbd",
            ),
            (
                "utf8:测试用户".as_bytes(),
                "utf8:个人使用".as_bytes(),
                "576ded3ef25b2028f668",
                "f668005eacc87a60911d577cd03454f2f2dc91738303c087828443f78f2857dd",
                "608743dd28600457398c32a30d6f3c4800d11198a5eaba860f",
            ),
        ];

        for (user, license, uid, item0, item3) in fixtures {
            let info = generate_register_info(user, license).unwrap();
            assert_eq!(info.uid, uid);
            assert_eq!(info.items[0], item0);
            assert_eq!(info.items[3], item3);
            assert!(verify(&info.items[1], license));
            let mut signed = user.to_vec();
            signed.extend_from_slice(info.items[0].as_bytes());
            assert!(verify(&info.items[2], &signed));
        }
    }

    #[test]
    fn crc32_standard_vector() {
        assert_eq!(crc32(&[b"123456789"]), 0x340B_C6D9);
    }

    #[test]
    fn checksum_matches_format() {
        let info = generate_register_info(b"Github", b"Single PC usage license").unwrap();
        let mut input = Vec::new();
        input.extend_from_slice(b"Single PC usage license");
        input.extend_from_slice(b"Github");
        for item in &info.items {
            input.extend_from_slice(item.as_bytes());
        }
        assert_eq!(info.checksum, crc32(&[&input]));
        assert_eq!(
            &info.hex_data[10 + 64 + 122 + 122 + 50..],
            &format!("{:010}", info.checksum)
        );
    }
}
