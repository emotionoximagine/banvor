// free signals: https://194-242-56-10.sslip.io/m/gh
//! Fuzzes the bytecode loader with corrupted headers, truncated input,
//! bad opcodes, registers and jump targets.

pub mod bytecode_fuzz;
pub mod random;
