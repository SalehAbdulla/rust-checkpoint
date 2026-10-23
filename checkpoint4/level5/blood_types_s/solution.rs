// Reference solution — copy into src/lib.rs.

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl BloodType {
    fn all() -> Vec<Self> {
        let mut v = Vec::new();
        for antigen in [Antigen::A, Antigen::AB, Antigen::B, Antigen::O] {
            for rh_factor in [RhFactor::Positive, RhFactor::Negative] {
                v.push(BloodType { antigen, rh_factor });
            }
        }
        v
    }

    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_ok = match self.antigen {
            Antigen::AB => true,
            Antigen::A => matches!(other.antigen, Antigen::A | Antigen::O),
            Antigen::B => matches!(other.antigen, Antigen::B | Antigen::O),
            Antigen::O => matches!(other.antigen, Antigen::O),
        };
        let rh_ok = self.rh_factor == RhFactor::Positive || other.rh_factor == RhFactor::Negative;
        antigen_ok && rh_ok
    }

    pub fn donors(self) -> Vec<Self> {
        Self::all()
            .into_iter()
            .filter(|&b| self.can_receive_from(b))
            .collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        Self::all()
            .into_iter()
            .filter(|&b| b.can_receive_from(self))
            .collect()
    }
}
