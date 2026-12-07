// build.rs discovers dayNN.rs files and generates the module declarations and dispatch.
include!(concat!(env!("OUT_DIR"), "/year2026.rs"));
