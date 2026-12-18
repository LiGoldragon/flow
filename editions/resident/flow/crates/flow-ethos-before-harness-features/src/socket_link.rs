//! The shared name of a flow's ordinary socket link. The directory is
//! supplied by configuration, not derived from any Nexus's place.
use crate::FlowId;
use std::path::{Path, PathBuf};

pub trait NamesSocketLink {
    fn socket_link_in(&self, directory: &Path) -> Option<PathBuf>;
}

impl NamesSocketLink for FlowId {
    fn socket_link_in(&self, directory: &Path) -> Option<PathBuf> {
        if !directory.is_absolute()
            || self.0.is_empty()
            || !self
                .0
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return None;
        }
        Some(directory.join(format!("{}.sock", self.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_uses_the_full_alias_and_accepts_no_path_component() {
        let root = Path::new("/fixture/run/flow");
        assert_eq!(
            FlowId("831cdf1".into()).socket_link_in(root).unwrap(),
            root.join("831cdf1.sock")
        );
        for name in ["", "..", "../831cdf", "/831cdf", "831CDF"] {
            assert!(FlowId(name.into()).socket_link_in(root).is_none());
        }
        assert!(
            FlowId("831cdf".into())
                .socket_link_in(Path::new("relative"))
                .is_none()
        );
    }
}
