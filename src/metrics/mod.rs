pub mod graph;

use graph::GraphMetrics;
use obsidian_parser::prelude::*;
use petgraph::graph::{DiGraph, UnGraph};
use serde::{Deserialize, Serialize};

use crate::{common, metrics::graph::GraphMetricsBuilder};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone)]
pub struct Metrics {
    count_notes: usize,
    count_word_for_each_notes: Vec<usize>,
    ungraph: GraphMetrics,
    digraph: GraphMetrics,
}

pub struct MetricsBuilder<'a, N>
where
    N: Note,
{
    vault: &'a Vault<N>,
}

impl<'a, N> MetricsBuilder<'a, N>
where
    N: Note + Clone + Send + Sync,
    N::Error: Send,
{
    pub fn new(vault: &'a Vault<N>) -> Self {
        Self { vault }
    }

    fn count_notes(&self) -> usize {
        log::info!("Counting notes...");
        self.vault.count_notes()
    }

    fn count_word_for_each_notes(&self) -> Vec<usize> {
        log::info!("Couting word for each notes...");
        self.vault
            .notes()
            .iter()
            .map(|note| note.content())
            .filter_map(common::ignore_errors)
            .map(|content| content.split_whitespace().count())
            .collect()
    }

    fn ungraph(&self) -> Result<GraphMetrics, N::Error> {
        log::info!("Getting ungraph...");
        let ungraph = self.vault.par_get_ungraph()?;

        Ok(GraphMetricsBuilder::new(&ungraph).build())
    }

    fn digraph(&self) -> Result<GraphMetrics, N::Error> {
        log::info!("Getting digraph...");
        let digraph = self.vault.par_get_digraph()?;

        Ok(GraphMetricsBuilder::new(&digraph).build())
    }

    pub fn build(self) -> Result<Metrics, N::Error> {
        let mut count_notes = Default::default();
        let mut count_word_for_each_notes = Default::default();
        let mut ungraph = Default::default();
        let mut digraph = Default::default();
        rayon::scope(|s| {
            s.spawn(|_| {
                count_notes = self.count_notes();
            });

            s.spawn(|_| {
                count_word_for_each_notes = self.count_word_for_each_notes();
            });

            s.spawn(|_| {
                ungraph = self.ungraph().unwrap();
            });

            s.spawn(|_| {
                digraph = self.digraph().unwrap();
            });
        });

        Ok(Metrics {
            count_notes,
            count_word_for_each_notes,
            ungraph,
            digraph,
        })
    }
}
