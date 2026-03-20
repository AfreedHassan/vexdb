use super::vec2::Vec2;
use super::index::HNSWIndex;
use std::fmt;

pub struct Collection {
    index: HNSWIndex,
}

impl Collection {
    pub fn new(n: u32, bound: f32) -> Collection {
        Collection { index: HNSWIndex::new(n, bound) }
    }
    pub fn query(&self, q_vec : Vec2) -> Option<&Vec2> {
        self.index.query(q_vec)
    }
}

impl fmt::Display for Collection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Collection")?;
        write!(f, "{}", self.index)
    }
}
