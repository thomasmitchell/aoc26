use std::collections::{HashMap, HashSet};

//Undirected graph
pub struct AdjacencyList {
    list: HashMap<String, HashSet<String>>
}

impl AdjacencyList {
    pub fn new() -> Self {
        Self{
            list: HashMap::new(),
        }
    }

    pub fn add_edge(&mut self, node1: &String, node2: &String) {
        self.list.entry(node1.clone())
            .or_insert(HashSet::new())
            .insert(node2.clone());
        self.list.entry(node2.clone())
            .or_insert(HashSet::new())
            .insert(node1.clone());
    }

    #[allow(dead_code)]
    pub fn get_connections(&self, node: &String) -> Option<Vec<&String>> {
        let connections = self.list.get(node);
        Some(connections?.iter().collect())
    }

    pub fn recurse_get_connections(&self, node: &String) -> Option<Vec<String>> {
        if !self.list.contains_key(node) {
            return None;
        }

        let mut seen = HashSet::new();
        self.recurse_get_connections_recursion(node, &mut seen);
        Some(seen.iter().map(|node| node.clone()).collect())
    }

    fn recurse_get_connections_recursion(&self, node: &String, acc: &mut HashSet<String>) {
        acc.insert(node.clone());
        let deps = self.list.get(node).unwrap();
        for dep in deps {
            if acc.contains(dep) {
                continue
            }

            self.recurse_get_connections_recursion(dep, acc);
        }
    }
}
