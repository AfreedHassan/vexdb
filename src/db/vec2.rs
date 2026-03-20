use rand::{Rng, RngExt};

#[derive(Debug)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Vec2 {
        Vec2 {x: x, y: y} 
    }
    pub fn random<R: Rng>(rng: &mut R, bound: f32) -> Vec2 {
        Vec2 {
            x: rng.random_range(-bound..bound),
            y: rng.random_range(-bound..bound),
        }
    }
    pub fn distance(cur: &Vec2, other: &Vec2) -> f32 {
        (cur.x - other.x).powi(2) + (cur.y - other.y).powi(2)
    }
}
