#[derive(Debug, PartialEq, Eq)]
pub enum Jacket {
    Black,
    White,
    Flowers
}

#[derive(Debug, PartialEq, Eq)]
pub enum Hat {
    Snapback,
    Baseball,
    Fedora,
}


#[derive(Debug, PartialEq, Eq)]
pub struct  Outfit {
    pub jacket: Jacket,
    pub hat: Hat,
}

pub fn choose_outfit(formality_level: Option<u32>, invitation_message: Result<&str, &str>) -> Outfit {
    
    let mut jacket: Jacket = if formality_level == None {
            Jacket::Flowers
        } else if formality_level.unwrap() > 0 {
            Jacket::White
        } else {
            Jacket::Black
        };

    let mut hat: Hat = if invitation_message.is_ok() {
            Hat::Fedora
        } else {
            Hat::Snapback
        };

    if formality_level == None && invitation_message.is_err() {
        jacket = Jacket::Flowers;
        hat = Hat::Baseball;
    }
    

    Outfit { jacket, hat }
}
