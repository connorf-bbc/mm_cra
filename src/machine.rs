#[derive(Debug, PartialEq, Clone)]
pub struct Machine {
    pub name: String,
    pub is_active: bool,
    pub storage_weight: f64,
    pub traffic_weight: f64,
    pub popularity_threshold: f64,
    pub utilisation: f64,
}

#[derive(Debug, PartialEq, Clone)]
pub struct MachineGroup {
    pub machines: Vec<Machine>,
    pub is_core: bool,
}
