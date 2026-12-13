#[derive(Debug, clap::Subcommand)]
pub enum OutputsCommand {
    #[command(subcommand)]
    ObsidianIndex(ObsidianIndexCommand),
    List,
    Build {
        #[arg(long)]
        kind: String,
        #[arg(long = "record")]
        records: Vec<String>,
        #[arg(long)]
        sublibrary: Option<String>,
        #[arg(long, requires = "sublibrary")]
        sublibrary_version: Option<u32>,
        #[arg(long)]
        description: String,
        #[arg(long, default_value = "babata-default/v1")]
        template_version: String,
    },
    Status {
        #[arg(long)]
        output: String,
    },
    Verify {
        #[arg(long)]
        output: String,
    },
    Delete {
        #[arg(long)]
        output: String,
    },
    Rebuild {
        #[arg(long)]
        output: String,
    },
}

#[derive(Debug, clap::Subcommand)]
pub enum ObsidianIndexCommand {
    Build {
        #[arg(long)]
        project: std::path::PathBuf,
        #[arg(long)]
        plan: std::path::PathBuf,
        #[arg(long)]
        mermaid_cli: std::path::PathBuf,
    },
    Verify {
        #[arg(long)]
        id: String,
        #[arg(long)]
        project: std::path::PathBuf,
    },
    Restore {
        #[arg(long)]
        id: String,
        #[arg(long)]
        destination: std::path::PathBuf,
    },
}
