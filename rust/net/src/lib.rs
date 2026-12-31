//! Playing together: one player hosts, the others connect to them. Knows nothing about Godot.
//! `protocol` is what travels, `session` what the host decides, `interp` smooths what arrives,
//! `link` moves the bytes.
pub mod interp;
pub mod link;
pub mod protocol;
pub mod session;
