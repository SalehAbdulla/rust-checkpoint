pub enum AccessLevel {
    Guest,
    Normal,
    Admin
}

pub struct User {
    pub name: String,
    pub access_level: AccessLevel
}

impl User {
    pub fn new(name: String, level: AccessLevel) -> Self {
        Self { name, access_level: level }
    }

    pub fn send_name(&self) -> Option<&str> {
        match self.access_level {
            AccessLevel::Guest => None,
            _ => Some(&self.name)
        }
    }
}

pub fn check_user_name(user: &User) -> (bool, &str) {
    if user.send_name() == None {
        (false, "ERROR: User is guest")
    } else {
        (true, user.send_name().unwrap())
    }
}
