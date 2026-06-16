#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestartPolicy {
    Never,
    OnFailure,
    Always,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Service<'a> {
    pub name: &'a str,
    pub command: &'a str,
    pub restart_policy: RestartPolicy,
}

impl<'a> Service<'a> {
    pub const fn new(name: &'a str, command: &'a str, restart_policy: RestartPolicy) -> Self {
        Self {
            name,
            command,
            restart_policy,
        }
    }
}
