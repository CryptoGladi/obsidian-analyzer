use obsidian_parser::prelude::*;
use petgraph::EdgeType;
use petgraph::visit::{VisitMap, Visitable};
use petgraph::{Graph, graph::NodeIndex};
use std::collections::HashSet;

fn get_connected_components<N, E, Ty: EdgeType>(
    graph: &Graph<N, E, Ty>,
) -> Vec<HashSet<NodeIndex>> {
    let mut components = Vec::new();
    let mut visited = graph.visit_map();

    for node_idx in graph.node_indices() {
        if !visited.is_visited(&node_idx) {
            let mut current_component = HashSet::new();
            let mut q = std::collections::VecDeque::new();

            q.push_back(node_idx);
            visited.visit(node_idx);
            current_component.insert(node_idx);

            while let Some(u) = q.pop_front() {
                for neighbor in graph.neighbors(u) {
                    if !visited.is_visited(&neighbor) {
                        visited.visit(neighbor);
                        q.push_back(neighbor);
                        current_component.insert(neighbor);
                    }
                }
            }
            components.push(current_component);
        }
    }
    components
}

impl<'a, N, Ty> super::GraphMetricsBuilder<'a, N, Ty>
where
    N: Note + Send + Sync,
    Ty: EdgeType + Send + Sync,
{
    pub(super) fn connected_components(&self) -> Vec<usize> {
        log::info!("Getting connected components");
        get_connected_components(&self.graph)
            .into_iter()
            .map(|x| x.len())
            .collect()
    }
}
