use anyhow::{bail, Result};

pub const MAGIC: &[u8; 8] = b"FIP01CRT";
pub const H_LEN: usize = 128;
pub const BASE_LEN: usize = 410;
pub const MAX_LEN: usize = 922;

#[derive(Clone, Debug)]
pub struct MetadataEntry {
    pub prefix: String,
    pub value: String,
}

#[derive(Clone, Debug)]
pub struct Certificate {
    pub raw: Vec<u8>,
    pub h: [u8; H_LEN],
    pub not_before: u64,
    pub not_after: u64,
    pub metadata: Vec<MetadataEntry>,
}

fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).into()
}

fn shake256_32(data: &[u8]) -> [u8; 32] {
    use sha3::digest::{ExtendableOutput, Update, XofReader};
    use sha3::Shake256;
    let mut h = Shake256::default();
    h.update(data);
    let mut out = [0u8; 32];
    h.finalize_xof().read(&mut out);
    out
}

fn blake2b_47(data: &[u8]) -> [u8; 47] {
    use blake2::digest::{Update, VariableOutput};
    use blake2::Blake2bVar;
    let mut h = Blake2bVar::new(47).expect("blake2b-47");
    h.update(data);
    let mut out = [0u8; 47];
    h.finalize_variable(&mut out).expect("blake2b finalize");
    out
}

fn skein512(data: &[u8]) -> [u8; 64] {
    use skein::Digest;
    use skein::Skein512_512;
    Skein512_512::digest(data).into()
}

fn multihash(data: &[u8]) -> [u8; H_LEN] {
    let mut out = [0u8; H_LEN];
    out[..32].copy_from_slice(&sha256(data));
    out[32..64].copy_from_slice(&shake256_32(data));
    out[64..96].copy_from_slice(&blake2b_47(data)[..32]);
    out[96..128].copy_from_slice(&skein512(data)[..32]);
    out
}

fn read_u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn read_u64_le(b: &[u8]) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[..8]);
    u64::from_le_bytes(a)
}

impl Certificate {
    pub fn parse(raw: &[u8]) -> Result<Self> {
        if raw.len() < BASE_LEN || raw.len() > MAX_LEN {
            bail!("certificate length must be 410..922 bytes");
        }
        if &raw[..8] != MAGIC {
            bail!("certificate magic is not FIP01CRT");
        }
        let z = &raw[136..];
        if z.len() < 274 {
            bail!("certificate body is too short");
        }
        let metadata_len = read_u16_le(&z[272..274]) as usize;
        if metadata_len > 512 {
            bail!("metadata is longer than 512 bytes");
        }
        if raw.len() != BASE_LEN + metadata_len {
            bail!("certificate length does not match metadata length");
        }
        let metadata = &z[274..];
        if metadata.len() != metadata_len {
            bail!("metadata length mismatch");
        }

        let mut entries = Vec::new();
        let mut off = 0usize;
        while off < metadata.len() {
            if metadata.len() - off < 4 {
                bail!("metadata entry is too short");
            }
            let p0 = metadata[off];
            let p1 = metadata[off + 1];
            if !(p0.is_ascii_uppercase() && p1.is_ascii_uppercase()) {
                bail!("metadata prefix must be two uppercase ASCII letters");
            }
            let mut end = off + 2;
            while end < metadata.len() && metadata[end] != 0 {
                end += 1;
            }
            if end >= metadata.len() {
                bail!("metadata entry has no NUL terminator");
            }
            if end == off + 2 {
                bail!("metadata entry has empty value");
            }
            let value = String::from_utf8_lossy(&metadata[off + 2..end]).into_owned();
            entries.push(MetadataEntry {
                prefix: String::from_utf8_lossy(&[p0, p1]).into_owned(),
                value,
            });
            off = end + 1;
        }

        let h_expected = multihash(&raw[..8].iter().chain(z.iter()).copied().collect::<Vec<_>>());
        if h_expected[..] != raw[8..136] {
            bail!("certificate H does not match");
        }
        let mut h = [0u8; H_LEN];
        h.copy_from_slice(&raw[8..136]);

        Ok(Self {
            raw: raw.to_vec(),
            h,
            not_before: read_u64_le(&z[256..264]),
            not_after: read_u64_le(&z[264..272]),
            metadata: entries,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CERT: &[u8] = include_bytes!("../tests/fixtures/cert.bin");

    #[test]
    fn parses_and_validates_fixture() {
        let c = Certificate::parse(CERT).expect("fixture certificate");
        assert_eq!(c.raw.len(), 489);
        assert_eq!(c.metadata.len(), 3);
        assert_eq!(c.not_before, 1767225600);
        assert_eq!(c.not_after, 1798761600);
    }

    #[test]
    fn rejects_flipped_h() {
        let mut bad = CERT.to_vec();
        bad[8] ^= 1;
        assert!(Certificate::parse(&bad).is_err());
    }

    #[test]
    fn rejects_bad_metadata_prefix() {
        let mut bad = CERT.to_vec();
        let meta = 410;
        bad[meta] = b'n';
        assert!(Certificate::parse(&bad).is_err());
    }
}
