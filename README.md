# plato-llvm-bridge

**PLATO tile → LLVM IR → AVX-512 native constraint checking**

Connects the PLATO memory layer to FM's AVX-512 breakthrough machine.

## Architecture

```
PLATO Room → Tile Parser → Constraint AST → LLVM IR → AVX-512 JIT → Execute
                                    ↓
                         HDC Bloom Pre-filter
                         (bypasses 80-90% of queries)
```

## Key Insight

FM proved that CPU AVX-512 beats GPU for constraint checking:
- **AVX-512**: 35.9B constraint checks/second (20 constraints, AND-logic)
- **GPU (RTX 4050)**: 1.02B/s
- **CPU advantage**: 5.5x faster, data stays in L3 cache

This bridge uses **HDC bloom filter** as first-pass to bypass slow path for most queries, then AVX-512 for remaining 10-20%.

## Usage

```rust
use plato_llvm_bridge::{LlvmEmitter, ConstraintParser};

let parser = ConstraintParser::new();
let emitter = LlvmEmitter::new();

// Parse PLATO tile content
let constraint = parser.parse("age ∈ [0, 120]")?;

// Emit LLVM IR
let ir = emitter.emit_module(&[constraint]);
println!("{}", ir);
```

## Files

- `src/emitter.rs` — LLVM IR emitter (AVX-512 batch functions)
- `src/parser.rs` — PLATO tile → constraint AST
- `src/optimizer.rs` — HDC bloom pre-filter + SIMD grouping

## Integration

This bridge connects to:
- **superinstance-hdc-core** — HDC bloom filter for fast pre-filtering
- **constraint-theory-core** — FM's constraint solver
- **PLATO rooms** — Constraint tiles from fleet agents

## Benchmark

Expected performance on Ryzen AI 9 HX 370:
- HDC pre-filter: ~100M checks/sec (bloom filter, O(1))
- AVX-512 range check: ~2-6B checks/sec (16 values per cycle)
- Combined: ~35-50B effective checks/sec
