mod http;

use std::{collections::HashMap, path::PathBuf};

use anyhow::{bail, Context, Result};
use bio_core::Alphabet;
use clap::{Parser, Subcommand, ValueEnum};
use mc_model::{Alignment, GeneSymbol, SpeciesSet, Tree};
use mc_pipeline::{Inferred, Request};
use worker_bridge::{NeverCancel, NullSink};

use crate::http::HttpSource;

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
        #[arg(long, value_enum, default_value_t = Set::Vertebrates)]
        set: Set,
        #[arg(long, default_value = "http://127.0.0.1:8787")]
        proxy: String,
        /// Reference Newick tree to report the Robinson-Foulds distance against.
        /// Leaves may be species names or the protein IDs the proxy returned.
        #[arg(long)]
        compare: Option<PathBuf>,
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

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Set {
    Mammals,
    Vertebrates,
}

impl From<Set> for SpeciesSet {
    fn from(set: Set) -> Self {
        match set {
            Set::Mammals => SpeciesSet::Mammals,
            Set::Vertebrates => SpeciesSet::Vertebrates,
        }
    }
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
        Command::Run {
            gene,
            set,
            proxy,
            compare,
        } => run(&gene, set.into(), &proxy, compare.as_ref()),
        Command::Pack { gene, .. } => {
            GeneSymbol::parse(&gene)?;
            bail!("not implemented yet: needs ancestral reconstruction (milestone 2)")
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

fn run(gene: &str, set: SpeciesSet, proxy: &str, compare: Option<&PathBuf>) -> Result<()> {
    let request = Request {
        symbol: GeneSymbol::parse(gene)?,
        species_set: set,
    };
    let source = HttpSource::new(proxy);
    let inferred = pollster::block_on(mc_pipeline::run_tree(
        &source,
        &request,
        &NullSink,
        &NeverCancel,
    ))
    .with_context(|| format!("running {gene} through {proxy}"))?;
    println!("{}", inferred.tree.to_newick()?);
    if let Some(path) = compare {
        report_distance(&inferred, path)?;
    }
    Ok(())
}

fn report_distance(inferred: &Inferred, path: &PathBuf) -> Result<()> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {path:?}"))?;
    let mut reference = Tree::from_newick(text.trim())?;
    let species: HashMap<&str, &str> = inferred
        .orthologs
        .records
        .iter()
        .map(|r| (r.protein_id.as_str(), r.species.as_str()))
        .collect();
    reference.relabel(|label| species.get(label).map(|s| (*s).to_owned()));
    let taxa: Vec<&str> = species.values().copied().collect();
    let rf = mc_phylo::compare::robinson_foulds(&inferred.tree, &reference, &taxa)?;
    eprintln!(
        "Robinson-Foulds distance to {}: {rf} (0 = same topology, max {})",
        path.display(),
        2 * taxa.len().saturating_sub(3)
    );
    Ok(())
}
