//! omnibor-provenance - Software Heritage provenance verification
//!
//! Extracted from ebomf v0.2.0 - work in progress

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check file origin against Software Heritage archive
    OriginCheck {
        /// File or directory to check
        path: std::path::PathBuf,

        /// Enable fuzzy matching for modified files
        #[arg(long)]
        fuzzy: bool,

        /// Similarity threshold for fuzzy matching (0.0-1.0)
        #[arg(long, default_value = "0.8")]
        similarity_threshold: f64,

        /// Show unified diff of changes
        #[arg(long)]
        diff: bool,

        /// Use live Software Heritage API (rate limited)
        #[arg(long)]
        live: bool,

        /// Summary only (don't show details for each file)
        #[arg(long)]
        summary_only: bool,

        /// JSON output
        #[arg(long)]
        json: bool,
    },

    /// Query Software Heritage API directly
    Swh {
        /// SHA-1 git hash to query
        file_hash: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::OriginCheck { path, .. } => {
            eprintln!("🚧 omnibor-provenance is under development");
            eprintln!();
            eprintln!("For now, please use ebomf v0.2.0-full:");
            eprintln!("  cargo install --git https://github.com/marctjones/ebomf --tag v0.2.0-full");
            eprintln!("  ebomf origin-check {}", path.display());
            eprintln!();
            eprintln!("This feature will be available in omnibor-provenance v0.1.0");
            std::process::exit(1);
        }
        Commands::Swh { file_hash } => {
            eprintln!("🚧 omnibor-provenance is under development");
            eprintln!();
            eprintln!("For now, please use ebomf v0.2.0-full:");
            eprintln!("  cargo install --git https://github.com/marctjones/ebomf --tag v0.2.0-full");
            eprintln!("  ebomf swh {}", file_hash);
            eprintln!();
            eprintln!("This feature will be available in omnibor-provenance v0.1.0");
            std::process::exit(1);
        }
    }
}
