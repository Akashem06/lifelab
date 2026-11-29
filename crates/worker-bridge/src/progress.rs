use std::sync::mpsc::Sender;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub stage: String,
    pub fraction: f32,
}

pub trait ProgressSink {
    fn report(&self, progress: Progress);
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NullSink;

impl ProgressSink for NullSink {
    fn report(&self, _progress: Progress) {}
}

/// Native sink: forwards progress to another thread. A dropped receiver is ignored.
#[derive(Debug, Clone)]
pub struct ChannelSink(pub Sender<Progress>);

impl ProgressSink for ChannelSink {
    fn report(&self, progress: Progress) {
        let _ = self.0.send(progress);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_sink_delivers() {
        let (tx, rx) = std::sync::mpsc::channel();
        ChannelSink(tx).report(Progress {
            stage: "align".into(),
            fraction: 0.5,
        });
        assert_eq!(rx.recv().unwrap().stage, "align");
    }
}
