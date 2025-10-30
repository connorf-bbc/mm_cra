mod hash;
pub mod lpm;
mod machine;

use core::net::Ipv4Addr;
use std::collections::HashMap;

struct MatchmakerState {
    request_frequency: HashMap<String, u32>,
    routes: lpm::V4Matcher<machine::MachineGroup>,
}

struct Request {
    ip: Ipv4Addr,
    vpid: String,
    on_demand: bool,
}

fn cra(matchmaker_state: &MatchmakerState, request: &Request) -> Option<String> {
    let k = get_serving_machine_count(&matchmaker_state.request_frequency, &request.vpid, request.on_demand);
    let p = get_popularity_score(&matchmaker_state.request_frequency, &request.vpid, request.on_demand);
    let vipd_hash = hash::fnv1a_str(&request.vpid, None);

    let mut fallback_machines = Vec::new();

    for group in matchmaker_state.routes.matches(&request.ip) {
        let mut machines: Vec<_> = group.machines
            .iter()
            .filter(|m| m.popularity_threshold >= p)
            .filter(|m| !group.is_core || m.is_active)
            .collect();
        
        if machines.is_empty() {
            continue;
        }

        fallback_machines.extend(machines.clone());

        if 0 < k && k < machines.len() as i32 {
            machines.sort_unstable_by(|a, b| {
                let wa = rendezvous_hash_weighting(&a, vipd_hash);
                let wb = rendezvous_hash_weighting(&b, vipd_hash);

                wb.total_cmp(&wa)
            });

            machines.truncate(k as usize);
        }

        let min_utilisation: f64 = group.machines
            .iter()
            .map(|m| m.utilisation)
            .min_by(|a, b| a.total_cmp(&b))
            .unwrap();
        
        let random_f: f64 = rand::random::<f64>();

        if random_f.total_cmp(&min_utilisation) == std::cmp::Ordering::Less {
            continue;
        }

        if let Some(machine) = weighted_random_choice(
            &group.machines,
            |m| (1.0 - m.utilisation) * m.traffic_weight
        ) && machine.is_active {
            return Some(machine.name.clone());
        }

    }

    return weighted_random_choice(&fallback_machines, |_| 1.0).map(|m| m.name.clone());
}

fn get_serving_machine_count(req_per_min: &HashMap<String, u32>, vpid: &str, on_demand: bool) -> i32 {
    if !req_per_min.contains_key(vpid) {
        if on_demand {
            return 1;
        } else {
            return -1;
        }
    }

    let freq = *req_per_min.get(vpid).unwrap();

    if freq > 200 {
        return -1;
    }
    

    std::cmp::max((freq/5) as i32, 1)
}

fn get_popularity_score(req_per_min: &HashMap<String, u32>, vpid: &str, on_demand: bool) -> f64 {
    if !req_per_min.contains_key(vpid) {
        if on_demand {
            return 1.0;
        } else {
            return 0.0;
        }
    }

    let freq = *req_per_min.get(vpid).unwrap();

    if freq > 200 {
        return 0.0;
    }

    let mut all_freqs: Vec<u32> = req_per_min.values().copied().collect();
    all_freqs.sort_unstable();
    all_freqs.dedup();
    all_freqs.reverse();

    let mut i = 0;
    for f in all_freqs.iter() {
        i += 1;

        if *f == freq {
            return i as f64 / all_freqs.len() as f64;
        }
    }

    return 1.0;
}

fn rendezvous_hash_weighting(machine: &machine::Machine, vipd_hash: u64) -> f64 {
    // I do think this is a bit "magic", especially the use of ln
    // and so would like to dig deeper.
    // eg why not just sort by hash then truncate then do a weighted pick using sw_m / sum_m sw_m as
    // weight - it's something about selecting them multiple times clearly
    // Also seems like storage weight is a function of machine cache capacities in the group
    // rather than needing to be a manual parameter.

    let hash = hash::fnv1a_str(&machine.name, Some(vipd_hash));
    let scaled = hash as f64 / f64::MAX;

    return machine.storage_weight / (-1.0 * scaled.ln());
}

fn weighted_random_choice<T>(vec: &Vec<T>, weight: fn(&T) -> f64) -> Option<&T> {
    let sum_weights: f64 = vec.iter().map(weight).sum();

    let random_f: f64 = rand::random::<f64>() * sum_weights;

    let mut sum: f64 = 0.0;

    for elem in vec {
        sum += weight(elem);
        if random_f < sum {
            return Some(elem);
        }
    }

    return None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machinecount() {
        let mut req_per_min = HashMap::new();
        req_per_min.insert(String::from("vpid1"), 0);
        req_per_min.insert(String::from("vpid2"), 1);
        req_per_min.insert(String::from("vpid3"), 5);
        req_per_min.insert(String::from("vpid4"), 9);
        req_per_min.insert(String::from("vpid5"), 10);
        req_per_min.insert(String::from("vpid6"), 101);
        req_per_min.insert(String::from("vpid7"), 199);
        req_per_min.insert(String::from("vpid8"), 200);
        req_per_min.insert(String::from("vpid9"), 201);
        req_per_min.insert(String::from("vpid10"), 1000);

        let mut result = get_serving_machine_count(&req_per_min, "vpid0", true);
        assert_eq!(result, 1);

        result = get_serving_machine_count(&req_per_min, "vpid0", false);
        assert_eq!(result, -1);

        result = get_serving_machine_count(&req_per_min, "vpid1", true);
        assert_eq!(result, 1);

        result = get_serving_machine_count(&req_per_min, "vpid2", true);
        assert_eq!(result, 1);

        result = get_serving_machine_count(&req_per_min, "vpid3", true);
        assert_eq!(result, 1);

        result = get_serving_machine_count(&req_per_min, "vpid4", true);
        assert_eq!(result, 1);

        result = get_serving_machine_count(&req_per_min, "vpid5", true);
        assert_eq!(result, 2);

        result = get_serving_machine_count(&req_per_min, "vpid6", true);
        assert_eq!(result, 20);

        result = get_serving_machine_count(&req_per_min, "vpid7", true);
        assert_eq!(result, 39);

        result = get_serving_machine_count(&req_per_min, "vpid8", true);
        assert_eq!(result, 40);

        result = get_serving_machine_count(&req_per_min, "vpid9", true);
        assert_eq!(result, -1);

        result = get_serving_machine_count(&req_per_min, "vpid10", true);
        assert_eq!(result, -1);
    }

    #[test]
    fn popscore() {
        let mut req_freq = HashMap::new();
        // P = 128
        req_freq.insert(String::from("vpid1"), 2);      // R = 5
        req_freq.insert(String::from("vpid2"), 1);      // R = 6
        req_freq.insert(String::from("vpid3"), 101);    // R = 1
        req_freq.insert(String::from("vpid4"), 5);      // R = 4
        req_freq.insert(String::from("vpid5"), 10);     // R = 2
        req_freq.insert(String::from("vpid6"), 9);      // R = 3
        req_freq.insert(String::from("vpid7"), 9);      // R = 3

        let mut result = get_popularity_score(&req_freq, "vpid0", true);
        assert_eq!(result, 1.0);

        result = get_popularity_score(&req_freq, "vpid0", false);
        assert_eq!(result, 0.0);

        result = get_popularity_score(&req_freq, "vpid1", true);
        assert_eq!(result, 5.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid2", true);
        assert_eq!(result, 6.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid3", true);
        assert_eq!(result, 1.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid4", true);
        assert_eq!(result, 4.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid5", true);
        assert_eq!(result, 2.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid6", true);
        assert_eq!(result, 3.0 / 6.0);

        result = get_popularity_score(&req_freq, "vpid7", true);
        assert_eq!(result, 3.0 / 6.0);
    }
}
