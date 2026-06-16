#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    Dev,
    Uat,
    Pre,
    Prod,
    Lts,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Release<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub channel: Channel,
    pub target_arch: &'a str,
}

impl<'a> Release<'a> {
    pub const fn new(name: &'a str, version: &'a str, channel: Channel, target_arch: &'a str) -> Self {
        Self {
            name,
            version,
            channel,
            target_arch,
        }
    }
}
