use bio_core::{Alphabet, Sequence};
use mc_align::{scoring::MatchMismatch, GapPenalty};
use mc_fetch::DataSource;
use mc_model::{wire::OrthologsResponse, GeneSymbol, SpeciesSet};
use mc_phylo::{Jc69, SubstitutionModel};
use mc_timeline::Timeline;
use worker_bridge::{CancelToken, Progress, ProgressSink};

use crate::{PipelineError, Stage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub symbol: GeneSymbol,
    pub species_set: SpeciesSet,
}

pub async fn run(
    source: &impl DataSource,
    request: &Request,
    progress: &impl ProgressSink,
    cancel: &impl CancelToken,
) -> Result<Timeline, PipelineError> {
    let enter = |stage: Stage| -> Result<(), PipelineError> {
        cancel.check()?;
        tracing::debug!(stage = stage.name(), "entering stage");
        progress.report(Progress {
            stage: stage.name().to_owned(),
            fraction: stage.position() as f32 / Stage::ALL.len() as f32,
        });
        Ok(())
    };

    enter(Stage::Fetch)?;
    let orthologs = source
        .orthologs(&request.symbol, request.species_set)
        .await?;
    let proteins = proteins(&orthologs)?;

    enter(Stage::Align)?;
    let scoring = MatchMismatch {
        matched: 4,
        mismatched: -1,
    };
    let alignment = mc_align::progressive::align(
        &proteins,
        &scoring,
        GapPenalty::BLOSUM62_DEFAULT,
        progress,
        cancel,
    )?;

    enter(Stage::Tree)?;
    let model = Jc69::new(Alphabet::Protein.states());
    let labels: Vec<String> = proteins.iter().map(|s| s.id().to_owned()).collect();
    let distances = mc_phylo::distance::matrix(&alignment, model.states())?;
    let mut tree = mc_phylo::nj::neighbor_joining(&distances, &labels)?;
    mc_phylo::likelihood::optimize_branches(&mut tree, &alignment, &model, 1e-4, cancel)?;

    enter(Stage::Reconstruct)?;
    let ancestors = mc_ancestral::marginal(&tree, &alignment, &model, cancel)?;

    enter(Stage::Timeline)?;
    Ok(mc_timeline::build(tree, &alignment, ancestors))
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
            symbol: GeneSymbol::parse("HBB").unwrap(),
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
            Err(PipelineError::Fetch(FetchError::NotFound("HBB".into())))
        );
    }
}
