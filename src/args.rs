use clap::Parser;
use std::path::PathBuf;

fn is_dir(s: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(s);

    if !path.is_dir() {
        return Err(String::from("You need to specify the path to the folder"));
    }

    Ok(path)
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, value_parser = is_dir)]
    pub path: PathBuf,

    #[arg(short, long)]
    pub output: PathBuf,
}
