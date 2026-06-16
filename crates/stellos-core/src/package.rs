#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageKind {
    Kernel,
    Runtime,
    Service,
    Tool,
    Library,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Package<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub kind: PackageKind,
    pub checksum: &'a str,
}

impl<'a> Package<'a> {
    pub const fn new(name: &'a str, version: &'a str, kind: PackageKind, checksum: &'a str) -> Self {
        Self {
            name,
            version,
            kind,
            checksum,
        }
    }
}
