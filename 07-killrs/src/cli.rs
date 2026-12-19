use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "killrs",
    version,
    about = "Free your ports. Eliminate the usual suspects."
)]
pub struct Cli {
    /// Porst to free
    #[arg(required = true, num_args = 1.., value_parser = clap::value_parser!(u16).range(1..))]
    pub ports: Vec<u16>,

    /// Skip termination confirmation
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Previeq targets without terminating them
    #[arg(long)]
    pub dry_run: bool,
}
