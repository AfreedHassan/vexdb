use super::vec2::Vec2;
use std::fmt;
pub struct HNSWIndex {
    vectors: Vec<Vec2>
}

impl HNSWIndex {
    pub fn new(n: u32, bound: f32) ->HNSWIndex {
        let mut rng = rand::rng();
        
        let v: Vec<Vec2> = (0..n) 
            .map(|_| Vec2::random(&mut rng, bound))
            .collect();
        HNSWIndex { vectors: v } 
        
    }

    pub fn query(&self, q_vec: Vec2)  -> Option<&Vec2> {
        self.vectors
            .iter()
            .min_by(|a, b| {
                Vec2::distance(a, &q_vec)
                    .partial_cmp(&Vec2::distance(b, &q_vec))
                    .unwrap()
            })
        
    }
}

impl fmt::Display for HNSWIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "HNSWIndex: {} vectors", self.vectors.len())?;

        for (i, v) in self.vectors.iter().take(5).enumerate() {
            writeln!(f, "  [{}] ({}, {})", i, v.x, v.y)?;
        }

        if self.vectors.len() > 5 {
            writeln!(f, "  ...")?;
        }

        Ok(())
    }
}
