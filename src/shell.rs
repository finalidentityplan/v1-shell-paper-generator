const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub fn base32(data: &[u8]) -> String {
    let mut bits: u32 = 0;
    let mut nbits: u32 = 0;
    let mut out = String::with_capacity((data.len() * 8 + 4) / 5);
    for &b in data {
        bits = (bits << 8) | b as u32;
        nbits += 8;
        while nbits >= 5 {
            nbits -= 5;
            out.push(ALPHABET[((bits >> nbits) & 31) as usize] as char);
        }
    }
    if nbits != 0 {
        out.push(ALPHABET[((bits << (5 - nbits)) & 31) as usize] as char);
    }
    out
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub payload: Vec<u8>,
}

pub fn fragments(cert: &[u8], chunk: usize) -> Vec<Fragment> {
    let n = cert.len().div_ceil(chunk);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let start = i * chunk;
        let end = (start + chunk).min(cert.len());
        let data = &cert[start..end];
        let mut payload = Vec::with_capacity(4 + data.len() + 4);
        payload.extend_from_slice(&(n as u16).to_le_bytes());
        payload.extend_from_slice(&(i as u16).to_le_bytes());
        payload.extend_from_slice(data);
        let crc = crc32fast::hash(&payload);
        payload.extend_from_slice(&crc.to_le_bytes());
        out.push(Fragment { payload });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CERT: &[u8] = include_bytes!("../tests/fixtures/cert.bin");

    #[test]
    fn base32_vector_length() {
        let s = base32(CERT);
        assert_eq!(s.len(), 783);
        assert!(s.starts_with("8S4N0"));
        assert!(s.ends_with("HQQ400"));
    }

    #[test]
    fn fragment_vector() {
        let f = fragments(CERT, 120);
        assert_eq!(f.len(), 5);
        assert_eq!(f[0].payload.len(), 128);
        assert_eq!(&f[0].payload[..4], &[5, 0, 0, 0]);
        assert_eq!(&f[4].payload[..4], &[5, 0, 4, 0]);
        assert_eq!(&f[0].payload[124..], &[0x20, 0x09, 0x5d, 0xda]);
    }
}
