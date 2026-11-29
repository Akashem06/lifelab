use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use bio_core::Alphabet;
use clap::{Parser, Subcommand, ValueEnum};
use mc_model::{Alignment, GeneSymbol};

#[derive(Debug, Parser)]
#[command(name = "mclock", about = "Molecular Clock command line tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print Jukes-Cantor distances for a pre-aligned FASTA file.
    Distances {
        fasta: PathBuf,
        #[arg(long, value_enum, default_value_t = Kind::Protein)]
        kind: Kind,
    },
    /// Run the full pipeline for one gene and print the tree in Newick format.
    Run {
        gene: String,
        #[arg(long, default_value = "vertebrates")]
        set: String,
    },
    /// Precompute a gene pack for instant loading in the web app.
    Pack {
        gene: String,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Kind {
    Dna,
    Protein,
}

impl From<Kind> for Alphabet {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Dna => Alphabet::Dna,
            Kind::Protein => Alphabet::Protein,
        }
    }
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Distances { fasta, kind } => distances(&fasta, kind.into()),
        Command::Run { gene, .. } | Command::Pack { gene, .. } => {
            GeneSymbol::parse(&gene)?;
            bail!("not implemented yet: needs alignment and tree stages (milestone 1)")
        }
    }
}

fn distances(path: &PathBuf, alphabet: Alphabet) -> Result<()> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {path:?}"))?;
    let alignment = Alignment::new(bio_core::fasta::parse(&text, alphabet)?)?;
    let matrix = mc_phylo::distance::matrix(&alignment, alphabet.states())?;
    for (i, row) in alignment.rows().iter().enumerate() {
        let cells: Vec<String> = matrix.row(i).iter().map(|d| format!("{d:.4}")).collect();
        println!("{:<12} {}", row.id(), cells.join(" "));
    }
    Ok(())
}
