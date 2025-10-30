use cidr::Ipv4Cidr;
use core::net::Ipv4Addr;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug)]
pub struct V4Matcher<E> {
    items: BTreeMap<u8, HashMap<Ipv4Addr, Vec<E>>>
}

impl<E> V4Matcher<E> {
    pub fn new() -> Self {
        return V4Matcher { items: BTreeMap::new() };
    }

    pub fn add(&mut self, cidr: &Ipv4Cidr, groups: Vec<E>) {
        let prefix_key = cidr.network_length();
        let mask_key = cidr.mask() & cidr.first_address();

        self.items
            .entry(prefix_key)
            .or_insert_with(HashMap::new)
            .insert(mask_key, groups);
    }

    pub fn matches(&self, address: &Ipv4Addr) -> Vec<&E> {
        let mut result = Vec::new();

        for (&prefix, mask_map) in self.items.iter().rev() {
            let mask: u32 = 0xFFFFFFFF_u32.checked_shl(32_u32 - prefix as u32).unwrap_or(0);

            let key: Ipv4Addr = Ipv4Addr::from_bits(address.to_bits() & mask);

            if let Some(groups) = mask_map.get(&key) {
                result.extend(groups);
            }
        }

        return result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v4_matcher() {
        let mut matcher = V4Matcher::<String>::new();

        let mut result = matcher.matches(&Ipv4Addr::from_str("1.2.3.4").unwrap());
        assert!(result.is_empty());

        let net1 = "V4 Network 1".to_string();
        let net2 = "V4 Network 2".to_string();
        let net3 = "V4 Network 3".to_string();
        let net4 = "V4 Network 4".to_string();

        matcher.add(&Ipv4Cidr::from_str("10.10.10.128/25").unwrap(), vec![net1.clone()]);
        matcher.add(&Ipv4Cidr::from_str("10.10.0.0/16").unwrap(), vec![net2.clone()]);
        matcher.add(&Ipv4Cidr::from_str("10.10.10.0/24").unwrap(), vec![net3.clone()]);
        matcher.add(&Ipv4Cidr::from_str("11.11.11.0/24").unwrap(), vec![net4.clone()]);

        result = matcher.matches(&Ipv4Addr::from_str("10.10.10.129").unwrap());
        let mut expected = vec![&net1, &net3, &net2];
        assert_eq!(result, expected);

        result = matcher.matches(&Ipv4Addr::from_str("10.10.0.129").unwrap());
        expected = vec![&net2];
        assert_eq!(result, expected);
    }

    #[test]
    fn v4_matcher_default_networks() {
        let mut matcher = V4Matcher::<String>::new();

        let net0 = "V4 default".to_string();
        let net1 = "V4 Network 1".to_string();

        matcher.add(&Ipv4Cidr::from_str("0.0.0.0/0").unwrap(), vec![net0.clone()]);
        matcher.add(&Ipv4Cidr::from_str("10.10.0.0/16").unwrap(), vec![net1.clone()]);

        let mut result = matcher.matches(&Ipv4Addr::from_str("10.10.10.10").unwrap());
        let mut expected = vec![&net1, &net0];
        assert_eq!(result, expected);

        result = matcher.matches(&Ipv4Addr::from_str("10.11.10.10").unwrap());
        expected = vec![&net0];
        assert_eq!(result, expected);
    }

    #[test]
    fn v4_matcher_replace_network() {
        let mut matcher = V4Matcher::<String>::new();

        let net0 = "V4 default".to_string();
        let net1 = "V4 Network 1".to_string();
        let net2 = "V4 Network 2".to_string();

        matcher.add(&Ipv4Cidr::from_str("0.0.0.0/0").unwrap(), vec![net0.clone()]);
        matcher.add(&Ipv4Cidr::from_str("10.10.0.0/16").unwrap(), vec![net1.clone()]);

        let mut result = matcher.matches(&Ipv4Addr::from_str("10.10.10.10").unwrap());
        let mut expected = vec![&net1, &net0];
        assert_eq!(result, expected);

        matcher.add(&Ipv4Cidr::from_str("10.10.0.0/16").unwrap(), vec![net2.clone()]);

        result = matcher.matches(&Ipv4Addr::from_str("10.10.10.10").unwrap());
        expected = vec![&net2, &net0];
        assert_eq!(result, expected);
    }
}
