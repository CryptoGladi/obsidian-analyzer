mod connected_components;

use obsidian_parser::prelude::*;
use petgraph::{EdgeType, Graph};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, Clone)]
pub struct GraphMetrics {
    pub count_edges: usize,
    pub count_edges_for_each_notes: Vec<usize>,
    pub connected_components: Vec<usize>,
}

pub struct GraphMetricsBuilder<'a, N, Ty>
where
    N: Note + Send + Sync,
    Ty: EdgeType + Send + Sync,
{
    graph: &'a Graph<&'a N, (), Ty>,
}

impl<'a, N, Ty> GraphMetricsBuilder<'a, N, Ty>
where
    N: Note + Send + Sync,
    Ty: EdgeType + Send + Sync,
{
    pub fn new(graph: &'a Graph<&'a N, (), Ty>) -> Self {
        Self { graph }
    }

    fn count_edges(&self) -> usize {
        log::info!("Counting edges...");
        self.graph.edge_count()
    }

    fn count_edges_for_each_notes(&self) -> Vec<usize> {
        log::info!("Couting edges for each notes...");
        let mut result = vec![0; self.graph.node_count()];

        for note1 in self.graph.node_indices() {
            for note2 in self.graph.node_indices() {
                if note1 == note2 {
                    continue;
                }

                result[note1.index()] += if self.graph.contains_edge(note1, note2) {
                    1
                } else {
                    0
                };
            }
        }

        result
    }

    pub fn build(self) -> GraphMetrics {
        let mut count_edges = Default::default();
        let mut count_edges_for_each_notes = Default::default();
        let mut connected_components = Default::default();
        rayon::scope(|s| {
            s.spawn(|_| {
                count_edges = self.count_edges();
            });

            s.spawn(|_| {
                count_edges_for_each_notes = self.count_edges_for_each_notes();
            });

            s.spawn(|_| {
                connected_components = self.connected_components();
            });
        });

        GraphMetrics {
            count_edges,
            count_edges_for_each_notes,
            connected_components,
        }
    }
}
