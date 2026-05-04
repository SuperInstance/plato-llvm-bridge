//! Constraint optimizer — HDC bloom pre-filter + constraint grouping

use crate::emitter::{Constraint, ConstraintOp};

pub struct ConstraintOptimizer;

impl ConstraintOptimizer {
    /// Group constraints by type for SIMD batch processing
    pub fn group_for_simd(constraints: &[Constraint]) -> SimdGroups {
        let mut range_groups = Vec::new();
        let mut enum_groups = Vec::new();
        let mut complex = Vec::new();

        for c in constraints {
            match &c.op {
                ConstraintOp::Range { .. } => range_groups.push(c.clone()),
                ConstraintOp::Enum { .. } => enum_groups.push(c.clone()),
                _ => complex.push(c.clone()),
            }
        }

        SimdGroups {
            ranges: range_groups,
            enums: enum_groups,
            complex,
        }
    }

    /// Emit HDC bloom filter parameters for pre-filtering
    pub fn bloom_params(&self, constraints: &[Constraint]) -> BloomParams {
        let n = constraints.len();
        let k = ((n as f64) * 0.7) as usize; // optimal k for bloom
        let m = ((n as f64) * 8.0) as usize; // 8 bits per element
        
        BloomParams {
            size_bits: m,
            hash_count: k,
            expected_entries: n,
        }
    }
}

pub struct SimdGroups {
    pub ranges: Vec<Constraint>,
    pub enums: Vec<Constraint>,
    pub complex: Vec<Constraint>,
}

#[derive(Debug)]
pub struct BloomParams {
    pub size_bits: usize,
    pub hash_count: usize,
    pub expected_entries: usize,
}
