// Reference solution — copy into src/lib.rs.

#[derive(Debug, PartialEq, Eq)]
pub struct OfficeWorker {
    pub name: String,
    pub age: u8,
    pub role: WorkerRole,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkerRole {
    Admin,
    User,
    Guest,
}

impl From<&str> for WorkerRole {
    fn from(s: &str) -> Self {
        match s {
            "admin" => WorkerRole::Admin,
            "user" => WorkerRole::User,
            _ => WorkerRole::Guest,
        }
    }
}

impl From<&str> for OfficeWorker {
    fn from(s: &str) -> Self {
        let mut parts = s.split(',');
        OfficeWorker {
            name: parts.next().unwrap().to_string(),
            age: parts.next().unwrap().parse().unwrap(),
            role: WorkerRole::from(parts.next().unwrap()),
        }
    }
}
