#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Fetch,
    Align,
    Tree,
    Reconstruct,
    Timeline,
}

impl Stage {
    pub const ALL: [Self; 5] = [
        Self::Fetch,
        Self::Align,
        Self::Tree,
        Self::Reconstruct,
        Self::Timeline,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::Align => "align",
            Self::Tree => "tree",
            Self::Reconstruct => "reconstruct",
            Self::Timeline => "timeline",
        }
    }

    /// Bump when a stage's output changes for the same input. Invalidates this
    /// stage and every stage after it (ADR 0008).
    pub fn version(self) -> u32 {
        match self {
            Self::Fetch => 1,
            Self::Align => 1,
            Self::Tree => 1,
            Self::Reconstruct => 1,
            Self::Timeline => 1,
        }
    }

    pub fn position(self) -> usize {
        self as usize
    }
}
