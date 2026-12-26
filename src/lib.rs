//! plato-llvm-bridge: PLATO constraint tiles → LLVM IR
//!
//! Takes constraint tiles from PLATO rooms and compiles them to LLVM IR
//! for FM's AVX-512 machine (Ryzen AI 9 + RTX 4050).
//!
//! ## Architecture
//! ```text
//! PLATO Room → Tile Parser → Constraint AST → LLVM IR → AVX-512 JIT → Execute
//! ```

pub mod emitter;
pub mod optimizer;
pub mod parser;

pub use emitter::LlvmEmitter;
pub use optimizer::ConstraintOptimizer;
pub use parser::ConstraintParser;
