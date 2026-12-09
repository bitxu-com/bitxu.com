use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    Arm64,
    Amd64,
}

impl Arch {
    pub fn as_str(self) -> &'static str {
        match self {
            Arch::Arm64 => "arm64",
            Arch::Amd64 => "amd64",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeRole {
    Controller,
    StackableNode,
}

impl NodeRole {
    pub fn as_str(self) -> &'static str {
        match self {
            NodeRole::Controller => "controller",
            NodeRole::StackableNode => "stackable_node",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StorageClass {
    BitxuPool,
    BitxuLocal,
}

impl StorageClass {
    pub fn as_str(self) -> &'static str {
        match self {
            StorageClass::BitxuPool => "bitxu-pool",
            StorageClass::BitxuLocal => "bitxu-local",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInventory {
    pub node_id: String,
    pub hostname: String,
    pub role: NodeRole,
    pub arch: Arch,
    pub cpu_cores: f64,
    pub ram_mb: u64,
    pub disk_gb: f64,
    #[serde(default)]
    pub accelerators: Vec<String>,
}

impl NodeInventory {
    pub fn k8s_labels(&self) -> BTreeMap<String, String> {
        let mut labels = BTreeMap::new();
        labels.insert("bitxu.com/role".into(), self.role.as_str().into());
        labels.insert("bitxu.com/arch".into(), self.arch.as_str().into());
        labels.insert("bitxu.com/cpu-cores".into(), format!("{:.2}", self.cpu_cores));
        labels.insert("bitxu.com/ram-mb".into(), self.ram_mb.to_string());
        labels.insert("bitxu.com/disk-gb".into(), format!("{:.1}", self.disk_gb));
        let accel = if self.accelerators.is_empty() {
            "none".into()
        } else {
            self.accelerators.join(",")
        };
        labels.insert("bitxu.com/accel".into(), accel);
        labels
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterInventory {
    pub nodes: BTreeMap<String, NodeInventory>,
}

impl ClusterInventory {
    pub fn add_node(&mut self, node: NodeInventory) {
        self.nodes.insert(node.node_id.clone(), node);
    }

    pub fn remove_node(&mut self, node_id: &str) -> Option<NodeInventory> {
        self.nodes.remove(node_id)
    }

    pub fn get_node(&self, node_id: &str) -> Option<&NodeInventory> {
        self.nodes.get(node_id)
    }

    pub fn total_cpu_cores(&self) -> f64 {
        self.nodes.values().map(|n| n.cpu_cores).sum()
    }

    pub fn total_ram_mb(&self) -> u64 {
        self.nodes.values().map(|n| n.ram_mb).sum()
    }

    pub fn total_disk_gb(&self) -> f64 {
        self.nodes.values().map(|n| n.disk_gb).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_cluster_resources_and_emits_k8s_labels() {
        let mut cluster = ClusterInventory::default();
        let controller = NodeInventory {
            node_id: "ctrl-01".into(),
            hostname: "bitxu-ctrl".into(),
            role: NodeRole::Controller,
            arch: Arch::Arm64,
            cpu_cores: 4.0,
            ram_mb: 4096,
            disk_gb: 64.0,
            accelerators: vec![],
        };
        let labels = controller.k8s_labels();
        assert_eq!(labels.get("bitxu.com/arch").map(String::as_str), Some("arm64"));
        assert_eq!(labels.get("bitxu.com/accel").map(String::as_str), Some("none"));
        assert_eq!(labels.get("bitxu.com/ram-mb").map(String::as_str), Some("4096"));

        cluster.add_node(controller);
        cluster.add_node(NodeInventory {
            node_id: "node-media".into(),
            hostname: "orange-pi-media".into(),
            role: NodeRole::StackableNode,
            arch: Arch::Arm64,
            cpu_cores: 8.0,
            ram_mb: 8192,
            disk_gb: 500.0,
            accelerators: vec!["npu-rknn".into()],
        });

        assert_eq!(cluster.nodes.len(), 2);
        assert!((cluster.total_cpu_cores() - 12.0).abs() < f64::EPSILON);
        assert_eq!(cluster.total_ram_mb(), 12288);
        assert!((cluster.total_disk_gb() - 564.0).abs() < f64::EPSILON);
    }
}
