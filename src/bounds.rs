use rand::Rng;

use crate::ray::{Hit, HitRecord, Ray};
use crate::vector::Point3;

#[derive(Clone, Copy)]
pub struct AABB {
    pub min: Point3,
    pub max: Point3,
}

impl AABB {
    pub const fn new(min: Point3, max: Point3) -> Self {
        Self { min, max }
    }

    pub fn hit(&self, r: Ray, t_min: f64, t_max: f64) -> bool {
        // X axis
        let inv_d = r.direction.x().recip();
        let t0 = (self.min.x() - r.origin.x()) * inv_d;
        let t1 = (self.max.x() - r.origin.x()) * inv_d;
        let (t0, t1) = if inv_d < 0. { (t1, t0) } else { (t0, t1) };
        let t_min = if t0 > t_min { t0 } else { t_min };
        let t_max = if t1 < t_max { t1 } else { t_max };
        if t_max <= t_min {
            return false;
        }

        // Y axis
        let inv_d = r.direction.y().recip();
        let t0 = (self.min.y() - r.origin.y()) * inv_d;
        let t1 = (self.max.y() - r.origin.y()) * inv_d;
        let (t0, t1) = if inv_d < 0. { (t1, t0) } else { (t0, t1) };
        let t_min = if t0 > t_min { t0 } else { t_min };
        let t_max = if t1 < t_max { t1 } else { t_max };
        if t_max <= t_min {
            return false;
        }

        // Z axis
        let inv_d = r.direction.z().recip();
        let t0 = (self.min.z() - r.origin.z()) * inv_d;
        let t1 = (self.max.z() - r.origin.z()) * inv_d;
        let (t0, t1) = if inv_d < 0. { (t1, t0) } else { (t0, t1) };
        let t_min = if t0 > t_min { t0 } else { t_min };
        let t_max = if t1 < t_max { t1 } else { t_max };
        if t_max <= t_min {
            return false;
        }

        true
    }
}

impl std::ops::Add for AABB {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let x = self.min.x().min(rhs.min.x());
        let y = self.min.y().min(rhs.min.y());
        let z = self.min.z().min(rhs.min.z());
        let min = Point3::new(x, y, z);

        let x = self.max.x().max(rhs.max.x());
        let y = self.max.y().max(rhs.max.y());
        let z = self.max.z().max(rhs.max.z());
        let max = Point3::new(x, y, z);

        AABB::new(min, max)
    }
}

pub enum BVH {
    Branch {
        left: Box<BVH>,
        right: Box<BVH>,
        bounds: AABB,
    },
    Leaf(Box<dyn Hit + Sync>),
}

impl BVH {
    pub fn create<'a, T: Rng>(
        rng: &mut T,
        mut objects: Vec<Box<dyn Hit + Sync>>,
        time: (f64, f64),
    ) -> Self {
        let empty_bounds = AABB {
            min: Point3::zero(),
            max: Point3::zero(),
        };

        // todo: pick axis randomly
        objects.sort_unstable_by(|a, b| {
            let a = a.bounds(time).unwrap_or(empty_bounds);
            let b = b.bounds(time).unwrap_or(empty_bounds);

            let ax = a.min.x();
            let bx = b.min.x();

            ax.partial_cmp(&bx).expect("bounds to be ordered")
        });

        match objects.len() {
            0 => panic!("expected objects to be non-empty"),
            1 => BVH::Leaf(objects.remove(0)),
            n => {
                let mid = n / 2;
                let right_objects = objects.split_off(mid);
                let left_objects = objects;

                let left = BVH::create(rng, left_objects, time);
                let right = BVH::create(rng, right_objects, time);

                let left_bounds = left.bounds(time).expect("object to have bounds");
                let right_bounds = right.bounds(time).expect("object to have bounds");

                BVH::Branch {
                    left: Box::new(left),
                    right: Box::new(right),
                    bounds: left_bounds + right_bounds,
                }
            }
        }
    }
}

impl Hit for BVH {
    fn hit(&self, r: Ray, t_min: f64, t_max: f64) -> Option<HitRecord<'_>> {
        match self {
            BVH::Branch {
                left,
                right,
                bounds,
            } => {
                if !bounds.hit(r, t_min, t_max) {
                    return None;
                }

                let hit_left = left.hit(r, t_min, t_max);
                let t_max = hit_left.map(|hit| hit.t).unwrap_or(t_max);
                let hit_right = right.hit(r, t_min, t_max);

                hit_right.or(hit_left)
            }

            BVH::Leaf(value) => value.hit(r, t_min, t_max),
        }
    }

    fn bounds(&self, time: (f64, f64)) -> Option<AABB> {
        match self {
            BVH::Branch { bounds, .. } => Some(*bounds),
            BVH::Leaf(value) => value.bounds(time),
        }
    }
}
