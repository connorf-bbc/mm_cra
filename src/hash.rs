const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325_u64;
const FNV_PRIME: u64 = 0x100000001b3_u64;

pub fn fnv1a_str(s: &str, maybe_h: Option<u64>) -> u64 {
    fnv1a(s.as_bytes(), maybe_h)
}

fn fnv1a(bytes: &[u8], maybe_h: Option<u64>) -> u64 {
    let mut hash = maybe_h.unwrap_or(FNV_OFFSET_BASIS);

    for b in bytes {
        hash = hash ^ *b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }

    return hash;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fnv1a() {
        assert_eq!(
            fnv1a(&vec![], None),
            FNV_OFFSET_BASIS
        );

        assert_eq!(
            fnv1a_str("When I grow up, I want to be a number!", None),
            0xdf326c3b35547dfc_u64
        );

        let mut h = fnv1a_str("foo", Some(FNV_OFFSET_BASIS));
        assert_eq!(h, 0xdcb27518fed9d577_u64);

        h = fnv1a_str("bar", Some(h));
        assert_eq!(h, 0x85944171f73967e8_u64);

        assert_eq!(h, fnv1a("foobar".as_bytes(), None));
    }
}
