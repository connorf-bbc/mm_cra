mod lpm;

use std::collections::HashMap;

pub fn cra(req_per_min: &HashMap<String, u32>, vpid: &str, on_demand: bool) {
    let k = get_serving_machine_count(req_per_min, vpid, on_demand);
    let p = get_popularity_score(req_per_min, vpid, on_demand);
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

fn get_popularity_score(req_per_min: &HashMap<String, u32>, vpid: &str, on_demand: bool) -> f32 {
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
            return i as f32 / all_freqs.len() as f32;
        }
    }

    return 1.0;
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

        // TODO: treat missing vpids correctly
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

        // TODO: treat missing vpids correctly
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
