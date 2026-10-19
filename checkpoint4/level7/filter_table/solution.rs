// Reference solution — copy into src/lib.rs.

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub headers: Vec<String>,
    pub body: Vec<Vec<String>>,
}

impl Table {
    pub fn new() -> Table {
        Table {
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: &[String]) {
        self.body.push(row.to_vec());
    }

    pub fn filter_col(&self, filter: impl Fn(&str) -> bool) -> Option<Self> {
        let kept: Vec<usize> = self
            .headers
            .iter()
            .enumerate()
            .filter(|(_, h)| filter(h))
            .map(|(i, _)| i)
            .collect();

        if kept.is_empty() {
            return None;
        }

        Some(Table {
            headers: kept.iter().map(|&i| self.headers[i].clone()).collect(),
            body: self
                .body
                .iter()
                .map(|row| kept.iter().map(|&i| row[i].clone()).collect())
                .collect(),
        })
    }

    pub fn filter_row(&self, col_name: &str, filter: impl Fn(&str) -> bool) -> Option<Self> {
        let col = self.headers.iter().position(|h| h == col_name)?;
        Some(Table {
            headers: self.headers.clone(),
            body: self
                .body
                .iter()
                .filter(|row| filter(&row[col]))
                .cloned()
                .collect(),
        })
    }
}
