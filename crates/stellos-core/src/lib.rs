#![cfg_attr(not(test), no_std)]

pub mod package;
pub mod release;
pub mod service;

pub use package::{Package, PackageKind};
pub use release::{Channel, Release};
pub use service::{RestartPolicy, Service};

#[cfg(test)]
mod release_tests;
