//! Platform-independent contribution artwork primitives.

/// The five contribution intensity levels, from empty to maximum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Level {
    #[default]
    Empty = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Max = 4,
}

impl Level {
    pub const ALL: [Self; 5] = [Self::Empty, Self::Low, Self::Medium, Self::High, Self::Max];
}
