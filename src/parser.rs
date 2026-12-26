//! PLATO tile → constraint AST parser

use std::fmt;

use regex::Regex;

use crate::emitter::{Constraint, ConstraintOp};

pub struct ConstraintParser {
    range_re: Regex,
    enum_re: Regex,
}

impl ConstraintParser {
    pub fn new() -> Self {
        Self {
            range_re: Regex::new(r"(\w+)\s*∈\s*\[(\d+),\s*(\d+)\]").unwrap(),
            enum_re: Regex::new(r"(\w+)\s*∈\s*\{([^}]+)\}").unwrap(),
        }
    }

    /// Parse a PLATO tile content string to constraint AST
    pub fn parse(&self, tile: &str) -> Result<Constraint, ParseError> {
        // Try range constraint: "age ∈ [0, 120]"
        if let Some(caps) = self.range_re.captures(tile) {
            let name = caps.get(1).unwrap().as_str().to_string();
            let min: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
            let max: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
            return Ok(Constraint {
                name,
                op: ConstraintOp::Range { min, max },
            });
        }

        // Try enum constraint: "status ∈ {active, paused, closed}"
        if let Some(caps) = self.enum_re.captures(tile) {
            let name = caps.get(1).unwrap().as_str().to_string();
            let variants: Vec<i64> = caps
                .get(2)
                .unwrap()
                .as_str()
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            return Ok(Constraint {
                name,
                op: ConstraintOp::Enum { variants },
            });
        }

        Err(ParseError("Could not parse constraint".to_string()))
    }

    /// Parse multiple constraints from a tile
    pub fn parse_multi(&self, tile: &str) -> Vec<Constraint> {
        let mut constraints = Vec::new();

        // Split by semicolons or newlines
        for part in tile.split([';', '\n']) {
            let part = part.trim();
            if !part.is_empty() {
                if let Ok(c) = self.parse(part) {
                    constraints.push(c);
                }
            }
        }

        constraints
    }
}

#[derive(Debug)]
pub struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ParseError {}

impl Default for ConstraintParser {
    fn default() -> Self {
        Self::new()
    }
}
