pub mod args;
pub mod common;
pub mod metrics;

use std::{fs::File, io::Write};

use args::Args;
use clap::Parser;
use log::LevelFilter;
use obsidian_parser::prelude::*;
use rayon::prelude::*;

use crate::metrics::{Metrics, MetricsBuilder};

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();
    let args = Args::parse();

    log::info!("Opening vault in {}", args.path.display());

    let options = VaultOptions::new(&args.path);
    let vault: VaultInMemory = VaultBuilder::new(&options)
        .into_par_iter()
        .filter_map(common::ignore_errors)
        .build_vault(&options)
        .expect("Build vault");

    log::info!("Done open vault!");

    let metrics = MetricsBuilder::new(&vault)
        .build()
        .expect("Metrics getting");

    let mut output = File::create(&args.output).expect("Open output file");
    serde_json::to_writer(&mut output, &metrics).expect("json");

    log::info!("Done work");
}
