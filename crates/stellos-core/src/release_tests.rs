#[cfg(test)]
mod tests {
    use crate::{Channel, Release};

    #[test]
    fn creates_release_metadata() {
        let release = Release::new("StellOS", "0.1.0", Channel::Dev, "x86_64");

        assert_eq!(release.name, "StellOS");
        assert_eq!(release.version, "0.1.0");
        assert_eq!(release.channel, Channel::Dev);
        assert_eq!(release.target_arch, "x86_64");
    }
}
