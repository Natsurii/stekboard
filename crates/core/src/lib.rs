//! State machine, ownership, and authz for Stekboard.
//!
//! This crate is the only owner of behaviour. Transports translate requests
//! into intent verbs and call in here; they never hold a DB handle, and neither
//! RLS nor the schema re-implements a rule that lives in this module.
