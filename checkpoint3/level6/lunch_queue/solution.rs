// Reference solution — copy into src/lib.rs.

#[derive(Debug, Clone)]
pub struct Queue {
    pub node: Link,
}

pub type Link = Option<Box<Person>>;

#[derive(Debug, Clone)]
pub struct Person {
    pub name: String,
    pub discount: i32,
    pub next_person: Link,
}

impl Queue {
    pub fn new() -> Queue {
        Queue { node: None }
    }

    pub fn add(&mut self, name: String, discount: i32) {
        self.node = Some(Box::new(Person {
            name,
            discount,
            next_person: self.node.take(),
        }));
    }

    pub fn invert_queue(&mut self) {
        let (mut prev, mut cur) = (None, self.node.take());
        while let Some(mut node) = cur {
            cur = node.next_person.take();
            node.next_person = prev;
            prev = Some(node);
        }
        self.node = prev;
    }

    pub fn rm(&mut self) -> Option<(String, i32)> {
        if self.node.as_ref()?.next_person.is_none() {
            let only = self.node.take()?;
            return Some((only.name, only.discount));
        }

        let mut cur = self.node.as_mut()?;
        while cur.next_person.as_ref().unwrap().next_person.is_some() {
            cur = cur.next_person.as_mut().unwrap();
        }
        let last = cur.next_person.take().unwrap();
        Some((last.name, last.discount))
    }

    pub fn search(&self, name: &str) -> Option<(&String, &i32)> {
        let mut link = &self.node;
        while let Some(person) = link {
            if person.name == name {
                return Some((&person.name, &person.discount));
            }
            link = &person.next_person;
        }
        None
    }
}
