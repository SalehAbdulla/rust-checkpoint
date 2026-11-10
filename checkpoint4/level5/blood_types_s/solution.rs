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
    pub fn can_receive_from(self, other: Self) -> bool {
        let a = self.antigen == Antigen::AB ||
                other.antigen == Antigen::O ||
                self.antigen == other.antigen;

        let b = self.rh_factor == RhFactor::Positive ||
                other.rh_factor == RhFactor::Negative;

        a && b
    }

    pub fn donors(self) -> Vec<Self> {
        let mut result = Vec::new();

        let aaa = [Antigen::A, Antigen::B, Antigen::AB, Antigen::O];
        let sign = [RhFactor::Positive, RhFactor::Negative];

        for a in aaa {
            for b in sign {
                let blood = BloodType {
                    antigen: a,
                    rh_factor: b,
                };

                if self.can_receive_from(blood) {
                    result.push(blood);
                }
            }
        }

        result
    }

    pub fn recipients(self) -> Vec<Self> {
        let mut result = Vec::new();

        let aaa = [Antigen::A, Antigen::B, Antigen::AB, Antigen::O];
        let sign = [RhFactor::Positive, RhFactor::Negative];

        for a in aaa {
            for b in sign {
                let blood = BloodType {
                    antigen: a,
                    rh_factor: b,
                };

                if blood.can_receive_from(self) {
                    result.push(blood);
                }
            }
        }

        result
    }
}
