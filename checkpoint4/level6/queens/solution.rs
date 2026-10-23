// Reference solution — copy into src/lib.rs.

#[derive(Debug, Clone, Copy)]
pub struct ChessPosition {
    pub rank: usize,
    pub file: usize,
}

impl ChessPosition {
    pub fn new(rank: usize, file: usize) -> Option<Self> {
        (rank < 8 && file < 8).then_some(Self { rank, file })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Queen {
    pub position: ChessPosition,
}

impl Queen {
    pub fn new(position: ChessPosition) -> Self {
        Self { position }
    }

    pub fn can_attack(self, other: Self) -> bool {
        let (a, b) = (self.position, other.position);
        a.rank == b.rank
            || a.file == b.file
            || a.rank.abs_diff(b.rank) == a.file.abs_diff(b.file)
    }
}
