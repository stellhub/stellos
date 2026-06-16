#![cfg_attr(not(test), no_std)]

use stellos_core::{Channel, Release};

pub const KERNEL_NAME: &str = "stellos-kernel";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootPhase {
    Reset,
    MemoryReady,
    RuntimeReady,
    ServicesReady,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BootState<'a> {
    pub release: Release<'a>,
    pub phase: BootPhase,
}

impl<'a> BootState<'a> {
    pub const fn initial(version: &'a str, target_arch: &'a str) -> Self {
        Self {
            release: Release::new("StellOS", version, Channel::Dev, target_arch),
            phase: BootPhase::Reset,
        }
    }

    pub const fn advance(self, phase: BootPhase) -> Self {
        Self {
            release: self.release,
            phase,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BootPhase, BootState};

    #[test]
    fn advances_boot_state() {
        let state = BootState::initial("0.1.0", "x86_64").advance(BootPhase::RuntimeReady);

        assert_eq!(state.release.name, "StellOS");
        assert_eq!(state.phase, BootPhase::RuntimeReady);
    }
}
