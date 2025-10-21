use cidr::Ipv4Cidr;
use core::net::Ipv4Addr;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, PartialEq, Clone)]
pub struct MachineGroup(String);

#[derive(Debug)]
pub struct V4Matcher {
    items: BTreeMap<u8, HashMap<Ipv4Addr, Vec<MachineGroup>>>
}

impl V4Matcher {
    pub fn new() -> Self {
        return V4Matcher { items: BTreeMap::new() };
    }

    pub fn add(&mut self, cidr: &Ipv4Cidr, groups: Vec<MachineGroup>) {
        let prefix_key = cidr.network_length();
        let mask_key = cidr.mask() & cidr.first_address();

        if let Some(mask_map) = self.items.get_mut(&prefix_key) {
            mask_map.insert(mask_key, groups);
        } else {
            let mask_map = HashMap::from([(mask_key, groups)]);
            self.items.insert(prefix_key, mask_map);
        }
    }

    pub fn matches(&self, address: &Ipv4Addr) -> Vec<&MachineGroup> {
        let mut matches = self.items
            .iter()
            .map(|(prefix, mask_map)| {
                mask_map
                    .get(&(address & Ipv4Cidr::new(Ipv4Addr::UNSPECIFIED, *prefix).unwrap().mask()))
                })
            .flatten()
            .flat_map(|g| g)
            .collect::<Vec<&MachineGroup>>();
        
        matches.reverse();

        return matches;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v4_matcher() {
        let mut matcher = V4Matcher::new();

        let mut result = matcher.matches(&Ipv4Addr::from_str("1.2.3.4").unwrap());
        assert!(result.is_empty());

        let net1 = MachineGroup("V4 Network 1".to_string());
        let net2 = MachineGroup("V4 Network 2".to_string());
        let net3 = MachineGroup("V4 Network 3".to_string());
        let net4 = MachineGroup("V4 Network 4".to_string());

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
        let mut matcher = V4Matcher::new();

        let net0 = MachineGroup("V4 default".to_string());
        let net1 = MachineGroup("V4 Network 1".to_string());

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
        let mut matcher = V4Matcher::new();

        let net0 = MachineGroup("V4 default".to_string());
        let net1 = MachineGroup("V4 Network 1".to_string());
        let net2 = MachineGroup("V4 Network 2".to_string());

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
