use eo::data::EOInt;

pub fn encrypt_string(str: &str, key: EOInt) -> String {
    let buf: Vec<u8> = str.as_bytes().to_vec();
    let mut result: Vec<u8> = Vec::with_capacity(str.len() * 2);

    for (i, &c) in buf.iter().enumerate() {
        let encrypted_value = ((c as i32 + (i + 1) as i32 * key as i32) % 256) as u8;
        result.push(0x41 + encrypted_value / 24);
        result.push(0x41 + encrypted_value % 24);
    }

    String::from_utf8_lossy(&result).to_string()
}

pub fn decrypt_string(encrypted_str: &str, key: EOInt) -> String {
    let buf: Vec<u8> = encrypted_str.as_bytes().to_vec();
    let mut result: Vec<u8> = Vec::with_capacity(encrypted_str.len() / 2);

    for i in 0..buf.len() / 2 {
        let c1 = buf[i * 2] as i32 - 0x41;
        let c2 = buf[i * 2 + 1] as i32 - 0x41;
        let decrypted_value = c1 * 24 + c2 - (i + 1) as i32 * key as i32;
        result.push(decrypted_value as u8);
    }

    String::from_utf8_lossy(&result).to_string()
}
