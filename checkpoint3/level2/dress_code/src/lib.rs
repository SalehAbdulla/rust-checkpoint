#[derive(Debug, PartialEq, Eq)]
pub enum Jacket {
    Flowers,
    White,
    Black
}
#[derive(Debug, PartialEq, Eq)]
pub enum Hat {
    Snapback,
    Baseball,
    Fedora
}
#[derive(Debug, PartialEq, Eq)]
pub struct Outfit {
    pub jacket: Jacket,
    pub hat: Hat
}


pub fn choose_outfit(formality_level: Option<u32>, invitation_message: Result<&str, &str>) -> Outfit {
    let mut hat:Hat = Hat::Baseball;
    let mut jacket:Jacket = Jacket::Black;

    if formality_level == None {
        jacket = Jacket::Flowers;
    } else if formality_level.unwrap() > 0 {
        jacket = Jacket::White;
    } else {
        jacket = Jacket::Black;
    }

    if invitation_message.is_ok() {
        hat = Hat::Fedora;
    } else {
        hat = Hat::Snapback;
    }

    if formality_level == None && invitation_message.is_err() {
        jacket = Jacket::Flowers;
        hat = Hat::Baseball;
    }


    Outfit { jacket: jacket, hat: hat }
}
