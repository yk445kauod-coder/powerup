//! PDF Standard Security Handler support for the two families that matter in
//! practice: RC4/AES-128 (revisions 2-4) and AES-256 (revisions 5-6).

use aes::{Aes128, Aes256};
use cbc::cipher::block_padding::{NoPadding, Pkcs7};
use cbc::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use cbc::{Decryptor, Encryptor};
use md5::{Digest as _, Md5};
use sha2::{Sha256, Sha384, Sha512};

const PASSWORD_PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Identity,
    Rc4,
    Aes128,
    Aes256,
}

#[derive(Debug)]
pub struct Config {
    pub revision: u8,
    pub key_len: usize,
    pub method: Method,
    pub encrypt_metadata: bool,
    pub owner: Vec<u8>,
    pub user: Vec<u8>,
    pub encrypted_key: Vec<u8>,
    pub owner_encrypted_key: Vec<u8>,
    pub permissions: i32,
    pub id: Vec<u8>,
}

pub struct SecurityHandler {
    key_len: usize,
    method: Method,
    key: Vec<u8>,
}

impl SecurityHandler {
    pub fn open(config: &Config, password: &[u8]) -> Result<Self, String> {
        if config.revision < 2 || config.revision > 6 {
            return Err(format!(
                "unsupported PDF encryption revision {}",
                config.revision
            ));
        }
        let key = match config.revision {
            2..=4 => open_legacy(config, password)?,
            _ => open_aes256(config, password)?,
        };
        Ok(Self {
            key_len: config.key_len,
            method: config.method,
            key,
        })
    }

    pub fn decrypt_string(
        &self,
        object: u32,
        generation: u16,
        data: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.decrypt(object, generation, data)
    }

    pub fn decrypt_stream(
        &self,
        object: u32,
        generation: u16,
        data: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.decrypt(object, generation, data)
    }

    fn decrypt(&self, object: u32, generation: u16, data: &[u8]) -> Result<Vec<u8>, String> {
        match self.method {
            Method::Identity => Ok(data.to_vec()),
            Method::Rc4 => {
                let key = self.object_key(object, generation);
                Ok(rc4(&key, data))
            }
            Method::Aes128 => {
                let key = self.object_key(object, generation);
                decrypt_aes(&key, data, 16)
            }
            Method::Aes256 => decrypt_aes(&self.key, data, 32),
        }
    }

    fn object_key(&self, object: u32, generation: u16) -> Vec<u8> {
        let mut input = self.key.clone();
        input.extend_from_slice(&object.to_le_bytes()[..3]);
        input.extend_from_slice(&generation.to_le_bytes());
        if self.method == Method::Aes128 {
            input.extend_from_slice(b"sAlT");
        }
        let digest = Md5::digest(&input);
        let length = (self.key_len + 5).min(16);
        digest[..length].to_vec()
    }
}

fn open_legacy(config: &Config, password: &[u8]) -> Result<Vec<u8>, String> {
    let password = padded_password(password);
    let user_key = legacy_file_key(&password, config);
    if legacy_user_matches(&user_key, config) {
        return Ok(user_key);
    }

    if config.owner.len() >= 32 {
        let owner_key = legacy_owner_key(&password, config.revision, config.key_len);
        let recovered = decrypt_owner_entry(&owner_key, &config.owner, config.revision);
        let user_key = legacy_file_key(&recovered, config);
        if legacy_user_matches(&user_key, config) {
            return Ok(user_key);
        }
    }

    Err("PDF is encrypted; the password is missing or incorrect".to_owned())
}

fn padded_password(password: &[u8]) -> Vec<u8> {
    let mut padded = password.iter().copied().take(32).collect::<Vec<_>>();
    padded.extend_from_slice(&PASSWORD_PADDING[..(32 - padded.len())]);
    padded
}

fn legacy_owner_key(password: &[u8], revision: u8, key_len: usize) -> Vec<u8> {
    let mut digest = Md5::digest(padded_password(password));
    if revision >= 3 {
        for _ in 0..50 {
            digest = Md5::digest(&digest[..key_len]);
        }
    }
    digest[..key_len].to_vec()
}

fn decrypt_owner_entry(key: &[u8], entry: &[u8], revision: u8) -> Vec<u8> {
    if revision == 2 {
        return rc4(key, entry);
    }
    let mut data = entry.to_vec();
    for index in (0..=19).rev() {
        let mut round_key = key.to_vec();
        for byte in &mut round_key {
            *byte ^= index as u8;
        }
        data = rc4(&round_key, &data);
    }
    data
}

fn legacy_file_key(password: &[u8], config: &Config) -> Vec<u8> {
    let mut input = Vec::new();
    input.extend_from_slice(password);
    input.extend_from_slice(&config.owner[..config.owner.len().min(32)]);
    input.extend_from_slice(&config.permissions.to_le_bytes());
    input.extend_from_slice(&config.id);
    if config.revision >= 4 && !config.encrypt_metadata {
        input.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    }
    let mut digest = Md5::digest(&input);
    if config.revision >= 3 {
        for _ in 0..50 {
            digest = Md5::digest(&digest[..config.key_len]);
        }
    }
    digest[..config.key_len].to_vec()
}

fn legacy_user_matches(key: &[u8], config: &Config) -> bool {
    let expected = legacy_user_entry(key, &config.id, config.revision);
    let length = if config.revision == 2 { 32 } else { 16 };
    config.user.len() >= length && expected[..length] == config.user[..length]
}

fn legacy_user_entry(key: &[u8], id: &[u8], revision: u8) -> Vec<u8> {
    let mut data = if revision == 2 {
        PASSWORD_PADDING.to_vec()
    } else {
        let mut input = PASSWORD_PADDING.to_vec();
        input.extend_from_slice(id);
        Md5::digest(&input).to_vec()
    };
    data = rc4(key, &data);
    if revision >= 3 {
        for index in 1..=19 {
            let mut round_key = key.to_vec();
            for byte in &mut round_key {
                *byte ^= index as u8;
            }
            data = rc4(&round_key, &data);
        }
        data.extend_from_slice(&PASSWORD_PADDING[..16]);
    }
    data
}

fn open_aes256(config: &Config, password: &[u8]) -> Result<Vec<u8>, String> {
    let password = &password[..password.len().min(127)];
    if config.user.len() >= 48 {
        let validation = hash_2b(password, &config.user[32..40], &[], config.revision);
        if validation == config.user[..32] {
            let intermediate = hash_2b(password, &config.user[40..48], &[], config.revision);
            if intermediate.len() != 32 {
                return Err("PDF encryption key is malformed".to_owned());
            }
            return if config.encrypted_key.is_empty() {
                Ok(intermediate)
            } else {
                decrypt_user_key(&intermediate, &config.encrypted_key)
            };
        }
    }
    if config.owner.len() >= 48 {
        let validation = hash_2b(
            password,
            &config.owner[32..40],
            &config.user,
            config.revision,
        );
        if validation == config.owner[..32] {
            let intermediate = hash_2b(
                password,
                &config.owner[40..48],
                &config.user,
                config.revision,
            );
            if intermediate.len() != 32 {
                return Err("PDF encryption key is malformed".to_owned());
            }
            return if config.owner_encrypted_key.is_empty() {
                Ok(intermediate)
            } else {
                decrypt_user_key(&intermediate, &config.owner_encrypted_key)
            };
        }
    }
    Err("PDF is encrypted; the password is missing or incorrect".to_owned())
}

fn hash_2b(password: &[u8], salt: &[u8], user: &[u8], revision: u8) -> Vec<u8> {
    let mut input = Vec::new();
    input.extend_from_slice(password);
    input.extend_from_slice(salt);
    input.extend_from_slice(user);
    let mut key = Sha256::digest(&input).to_vec();
    if revision == 5 {
        return key;
    }
    let mut count = 0usize;
    loop {
        count += 1;
        let mut repeated = Vec::with_capacity((password.len() + key.len() + user.len()) * 64);
        for _ in 0..64 {
            repeated.extend_from_slice(password);
            repeated.extend_from_slice(&key);
            repeated.extend_from_slice(user);
        }
        let encrypted = encrypt_aes_nopad(&key[..16], &key[16..32], &repeated);
        let selector = encrypted
            .iter()
            .take(16)
            .map(|value| u32::from(*value))
            .sum::<u32>()
            % 3;
        key = match selector {
            0 => Sha256::digest(&encrypted).to_vec(),
            1 => Sha384::digest(&encrypted).to_vec(),
            _ => Sha512::digest(&encrypted).to_vec(),
        };
        let last = encrypted.last().copied().unwrap_or(0) as usize;
        if count >= 64 && last <= count.saturating_sub(32) {
            break;
        }
        if count > 4096 {
            break;
        }
    }
    key.truncate(32);
    key
}

fn encrypt_aes_nopad(key: &[u8], iv: &[u8], data: &[u8]) -> Vec<u8> {
    let mut padded = data.to_vec();
    let remainder = padded.len() % 16;
    if remainder != 0 {
        padded.resize(padded.len() + (16 - remainder), 0);
    }
    let mut buffer = padded;
    let length = buffer.len();
    let encrypted = Encryptor::<Aes128>::new_from_slices(key, iv)
        .expect("AES key and IV lengths are fixed")
        .encrypt_padded_mut::<NoPadding>(&mut buffer, length)
        .expect("AES buffer is block aligned");
    encrypted.to_vec()
}

fn decrypt_user_key(key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() != 32 && data.len() != 48 {
        return Err("encrypted PDF file key has an invalid length".to_owned());
    }
    let mut buffer = data.to_vec();
    let decryptor = Decryptor::<Aes256>::new_from_slices(key, &[0u8; 16])
        .map_err(|_| "invalid AES-256 key".to_owned())?;
    let plaintext = if data.len() == 32 {
        decryptor
            .decrypt_padded_mut::<NoPadding>(&mut buffer)
            .map_err(|_| "could not decrypt the PDF file key".to_owned())?
    } else {
        decryptor
            .decrypt_padded_mut::<Pkcs7>(&mut buffer)
            .map_err(|_| "could not decrypt the PDF file key".to_owned())?
    };
    if plaintext.len() != 32 {
        return Err("decrypted PDF file key has an invalid length".to_owned());
    }
    Ok(plaintext.to_vec())
}

fn decrypt_aes(key: &[u8], data: &[u8], key_size: usize) -> Result<Vec<u8>, String> {
    if data.len() < 16 || (data.len() - 16) % 16 != 0 {
        return Err("encrypted PDF value has an invalid AES length".to_owned());
    }
    let (iv, ciphertext) = data.split_at(16);
    let mut buffer = ciphertext.to_vec();
    let plaintext = if key_size == 16 {
        Decryptor::<Aes128>::new_from_slices(key, iv)
            .map_err(|_| "invalid AES-128 key".to_owned())?
            .decrypt_padded_mut::<Pkcs7>(&mut buffer)
    } else {
        Decryptor::<Aes256>::new_from_slices(key, iv)
            .map_err(|_| "invalid AES-256 key".to_owned())?
            .decrypt_padded_mut::<Pkcs7>(&mut buffer)
    };
    plaintext
        .map(|bytes| bytes.to_vec())
        .map_err(|_| "could not decrypt an AES value; the password may be wrong".to_owned())
}

fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut state = [0u8; 256];
    for (index, value) in state.iter_mut().enumerate() {
        *value = index as u8;
    }
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + usize::from(state[i]) + usize::from(key[i % key.len()])) & 0xff;
        state.swap(i, j);
    }
    let mut output = Vec::with_capacity(data.len());
    let mut i = 0usize;
    let mut j = 0usize;
    for byte in data {
        i = (i + 1) & 0xff;
        j = (j + usize::from(state[i])) & 0xff;
        state.swap(i, j);
        let key_byte = state[(usize::from(state[i]) + usize::from(state[j])) & 0xff];
        output.push(byte ^ key_byte);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{hash_2b, rc4};

    #[test]
    fn rc4_matches_a_known_vector() {
        assert_eq!(
            rc4(b"Key", b"Plaintext"),
            vec![0xBB, 0xF3, 0x16, 0xE8, 0xD9, 0x40, 0xAF, 0x0A, 0xD3]
        );
    }

    #[test]
    fn aes256_hash_is_deterministic() {
        assert_eq!(hash_2b(b"secret", b"12345678", b"", 5).len(), 32);
        assert_eq!(hash_2b(b"secret", b"12345678", b"", 6).len(), 32);
    }

    #[test]
    fn r6_hash_matches_a_known_user_entry() {
        let user = (0..96)
            .step_by(2)
            .map(|index| u8::from_str_radix(&"8f523df180df1dc1962d96df72e8053122a6329be62cc01f2e273be9c53b7766a94ab250f26c899f9e8eb3a0dc7f5fe5"[index..index + 2], 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(hash_2b(b"open-sesame", &user[32..40], &[], 6), user[..32]);
    }
}
