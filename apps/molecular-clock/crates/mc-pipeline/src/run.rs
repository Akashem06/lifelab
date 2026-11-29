use bio_core::{Alphabet, Sequence};
use mc_align::{scoring::Blosum62, GapPenalty};
use mc_fetch::DataSource;
use mc_model::{wire::OrthologsResponse, Alignment, GeneSymbol, SpeciesSet, Tree};
use mc_phylo::{Jc69, SubstitutionModel};
use mc_timeline::Timeline;
use worker_bridge::{CancelToken, Progress, ProgressSink};

use crate::{PipelineError, Stage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub symbol: GeneSymbol,
    pub species_set: SpeciesSet,
}

/// Output of the fetch, align and tree stages. Tree leaves are labeled by species.
#[derive(Debug, Clone, PartialEq)]
pub struct Inferred {
    pub orthologs: OrthologsResponse,
    pub alignment: Alignment,
    pub tree: Tree,
}

pub async fn run(
    source: &impl DataSource,
    request: &Request,
    progress: &impl ProgressSink,
    cancel: &impl CancelToken,
) -> Result<Timeline, PipelineError> {
    let Inferred {
        alignment,
        mut tree,
        ..
    } = run_tree(source, request, progress, cancel).await?;
    let model = Jc69::new(Alphabet::Protein.states());
    mc_phylo::likelihood::optimize_branches(&mut tree, &alignment, &model, 1e-4, cancel)?;

    enter(Stage::Reconstruct, progress, cancel)?;
    let ancestors = mc_ancestral::marginal(&tree, &alignment, &model, cancel)?;

    enter(Stage::Timeline, progress, cancel)?;
    Ok(mc_timeline::build(tree, &alignment, ancestors))
}

/// Fetch, align and neighbor-joining only: the part that needs no likelihood code.
pub async fn run_tree(
    source: &impl DataSource,
    request: &Request,
    progress: &impl ProgressSink,
    cancel: &impl CancelToken,
) -> Result<Inferred, PipelineError> {
    enter(Stage::Fetch, progress, cancel)?;
    let orthologs = source
        .orthologs(&request.symbol, request.species_set)
        .await?;
    let proteins = proteins(&orthologs)?;

    enter(Stage::Align, progress, cancel)?;
    let alignment = mc_align::progressive::align(
        &proteins,
        &Blosum62,
        GapPenalty::BLOSUM62_DEFAULT,
        &WithinStage {
            stage: Stage::Align,
            outer: progress,
        },
        cancel,
    )?;

    enter(Stage::Tree, progress, cancel)?;
    let model = Jc69::new(Alphabet::Protein.states());
    let labels: Vec<String> = proteins.iter().map(|s| s.id().to_owned()).collect();
    let distances = mc_phylo::distance::matrix(&alignment, model.states())?;
    let tree = mc_phylo::nj::neighbor_joining(&distances, &labels)?;
    Ok(Inferred {
        orthologs,
        alignment,
        tree,
    })
}

fn enter(
    stage: Stage,
    progress: &impl ProgressSink,
    cancel: &impl CancelToken,
) -> Result<(), PipelineError> {
    cancel.check()?;
    tracing::debug!(stage = stage.name(), "entering stage");
    progress.report(overall(stage, 0.0));
    Ok(())
}

fn overall(stage: Stage, within: f32) -> Progress {
    Progress {
        stage: stage.name().to_owned(),
        fraction: (stage.position() as f32 + within.clamp(0.0, 1.0)) / Stage::ALL.len() as f32,
    }
}

/// Rescales a stage's own 0..1 progress into the pipeline-wide fraction.
struct WithinStage<'a, P> {
    stage: Stage,
    outer: &'a P,
}

impl<P: ProgressSink> ProgressSink for WithinStage<'_, P> {
    fn report(&self, progress: Progress) {
        self.outer.report(overall(self.stage, progress.fraction));
    }
}

fn proteins(response: &OrthologsResponse) -> Result<Vec<Sequence>, PipelineError> {
    response
        .records
        .iter()
        .map(|r| {
            Ok(Sequence::new(
                &r.species,
                Alphabet::Protein,
                r.protein.as_bytes(),
            )?)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use mc_fetch::{FetchError, MockSource};
    use worker_bridge::{AtomicCancel, ChannelSink, NeverCancel, NullSink};

    use super::*;

    fn request() -> Request {
        Request {
            symbol: GeneSymbol::parse("RHO").unwrap(),
            species_set: SpeciesSet::Vertebrates,
        }
    }

    #[test]
    fn stops_before_fetching_when_cancelled() {
        let cancel = AtomicCancel::default();
        cancel.cancel();
        let (tx, rx) = std::sync::mpsc::channel();
        let result = pollster::block_on(run(
            &MockSource::default(),
            &request(),
            &ChannelSink(tx),
            &cancel,
        ));
        assert_eq!(result, Err(PipelineError::Cancelled));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn surfaces_fetch_errors() {
        let result = pollster::block_on(run(
            &MockSource::default(),
            &request(),
            &NullSink,
            &NeverCancel,
        ));
        assert_eq!(
            result,
            Err(PipelineError::Fetch(FetchError::NotFound("RHO".into())))
        );
    }
}
