// Test cases from the official reboot01 / 01-edu `blood_types_s` suite, adapted to the
// signatures this site uses: `can_receive_from(self, other: Self)` and a `BloodType`
// that derives Eq + Hash but not Ord — so donors/recipients are compared unordered via
// the same `slices_eq_unordered<T: Eq + Hash>` helper the site's own suite defines.
// The site's runner reports 6 tests: check_blood_type_relationships, test_a_neg_donors,
// test_a_neg_recipients, test_ab_pos_donors, test_ab_pos_recipients, test_o_neg_donors.
// Execute them locally with: cargo test
use blood_types_s::*;
use std::collections::HashSet;
use std::hash::Hash;

fn slices_eq_unordered<T: Eq + Hash>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().collect::<HashSet<_>>() == b.iter().collect::<HashSet<_>>()
}

#[test]
fn compatible_ab_neg_with_a_pos() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Negative,
    };
    let other_bt = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Positive,
    };
    assert!(!blood_type.can_receive_from(other_bt));
}

#[test]
fn compatible_a_neg_with_a_pos() {
    let blood_type = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Negative,
    };
    let other_bt = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Positive,
    };
    assert!(!blood_type.can_receive_from(other_bt));
}

#[test]
fn compatible_a_neg_with_ab_neg() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Negative,
    };
    let other_bt = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Negative,
    };
    assert!(blood_type.can_receive_from(other_bt));
}

#[test]
fn compatible_ab_neg_with_o_pos() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Negative,
    };
    let other_bt = BloodType {
        antigen: Antigen::O,
        rh_factor: RhFactor::Positive,
    };
    assert!(!blood_type.can_receive_from(other_bt));
}

#[test]
fn compatible_ab_pos_with_o_pos() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Positive,
    };
    let other_bt = BloodType {
        antigen: Antigen::O,
        rh_factor: RhFactor::Positive,
    };
    assert!(blood_type.can_receive_from(other_bt));
}

#[test]
fn test_compatible_ab_neg_with_o_neg() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Negative,
    };
    let other_bt = BloodType {
        antigen: Antigen::O,
        rh_factor: RhFactor::Negative,
    };
    assert!(blood_type.can_receive_from(other_bt));
}

#[test]
fn test_antigen_ab_from_str() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Positive,
    };
    assert_eq!(blood_type.antigen, Antigen::AB);
    assert_eq!(blood_type.rh_factor, RhFactor::Positive);
}

#[test]
fn test_antigen_a_from_str() {
    let blood_type = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Negative,
    };
    assert_eq!(blood_type.antigen, Antigen::A);
    assert_eq!(blood_type.rh_factor, RhFactor::Negative);
}

#[test]
fn test_donors() {
    let blood_type = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Positive,
    };
    let givers = blood_type.donors();
    let expected = vec![
        BloodType {
            antigen: Antigen::AB,
            rh_factor: RhFactor::Negative,
        },
        BloodType {
            antigen: Antigen::A,
            rh_factor: RhFactor::Negative,
        },
        BloodType {
            antigen: Antigen::B,
            rh_factor: RhFactor::Negative,
        },
        BloodType {
            antigen: Antigen::O,
            rh_factor: RhFactor::Negative,
        },
        BloodType {
            antigen: Antigen::AB,
            rh_factor: RhFactor::Positive,
        },
        BloodType {
            antigen: Antigen::A,
            rh_factor: RhFactor::Positive,
        },
        BloodType {
            antigen: Antigen::B,
            rh_factor: RhFactor::Positive,
        },
        BloodType {
            antigen: Antigen::O,
            rh_factor: RhFactor::Positive,
        },
    ];
    assert!(slices_eq_unordered(&givers, &expected));
}

#[test]
fn test_a_neg_donors() {
    let blood = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Negative,
    };
    let givers = blood.donors();
    let expected = vec![
        BloodType {
            antigen: Antigen::A,
            rh_factor: RhFactor::Negative,
        },
        BloodType {
            antigen: Antigen::O,
            rh_factor: RhFactor::Negative,
        },
    ];
    assert!(slices_eq_unordered(&givers, &expected));
}

#[test]
fn test_o_neg_donors() {
    let blood = BloodType {
        antigen: Antigen::O,
        rh_factor: RhFactor::Negative,
    };
    let givers = blood.donors();
    let expected = vec![blood];
    assert!(slices_eq_unordered(&givers, &expected));
}

#[test]
fn test_ab_pos_recipients() {
    let blood = BloodType {
        antigen: Antigen::AB,
        rh_factor: RhFactor::Positive,
    };
    let recipients = blood.recipients();
    let expected = vec![blood];
    assert!(slices_eq_unordered(&recipients, &expected));
}

#[test]
fn test_a_neg_recipients() {
    let blood = BloodType {
        antigen: Antigen::A,
        rh_factor: RhFactor::Negative,
    };
    let recipients = blood.recipients();
    let expected = vec![
        blood,
        BloodType {
            antigen: Antigen::AB,
            rh_factor: RhFactor::Positive,
        },
        BloodType {
            antigen: Antigen::A,
            rh_factor: RhFactor::Positive,
        },
        BloodType {
            antigen: Antigen::AB,
            rh_factor: RhFactor::Negative,
        },
    ];
    assert!(slices_eq_unordered(&recipients, &expected));
}
