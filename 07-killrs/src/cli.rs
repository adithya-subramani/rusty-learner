use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "killrs",
    version,
    about = "Free your ports. Eliminate the usual suspects.",
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true
)]
pub struct Cli {
    /// Ports to free
    #[arg(
        required = true,
        num_args = 1..,
        value_parser = clap::value_parser!(u16).range(1..)
    )]
    pub ports: Vec<u16>,

    /// Skip termination confirmation
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Preview targets without terminating them
    #[arg(long)]
    pub dry_run: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Inspect processes listening on specified ports
    Inspect {
        #[arg(
            required = true,
            num_args = 1..,
            value_parser = clap::value_parser!(u16)
        )]
        ports: Vec<u16>,
    },

    /// List all TCP listening ports
    List,

    Config {
        #[command(subcommand)]
        command: Option<ConfigSubCommands>,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigSubCommands {
    Set {
        #[arg(
            required = true,
            num_args = 2..,
            value_parser = clap::value_parser!(String)
        )]
        edits: Vec<String>,
    },
    Reset,
    Path,
}
