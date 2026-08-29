use anyhow;
use clap::Parser;

use fanyi_cli::{cli, handler};

fn main() -> anyhow::Result<()> {
    let cli_inst = cli::Cli::parse();
    if cli_inst.init_config {
        return handler::init_config_file();
    }
    handler::translate(cli_inst)
}
