//! Tools of the Ever Fire knowledge base: the validator, the compiler and the signer.
//!
//! Validation, compilation, signing and verification read and write local files only and never
//! touch the network. One verb does: `kb candidates fetch` reads the model hub's public API, by
//! starting the system's `curl` (module `hub`; K13, D-K13-14). No HTTP or TLS library is linked.

pub mod bundle;
pub mod candidates;
pub mod checks;
pub mod citable;
pub mod compile;
pub mod findings;
pub mod gate;
pub mod hub;
pub mod index;
pub mod keygen;
pub mod markdown;
pub mod minisign;
pub mod naming;
pub mod repo;
pub mod results;
pub mod safety;
pub mod schemas;
pub mod stats_rows;
pub mod util;
pub mod verify;
pub mod yaml;
