//! A new launch publishes the stable path. Register alone can retarget an
//! existing link, and neither operation changes the running harness.
use flow_ethos::{FlowId, socket_link::NamesSocketLink};
use std::{
    fs,
    io::{self, Write},
    os::unix::{fs::symlink, net::SocketAddr},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default)]
pub(crate) struct LaunchSockets {
    pub(crate) directory: Option<PathBuf>,
    pub(crate) mcp: Option<PathBuf>,
}

pub(crate) trait LinksOrdinarySocket {
    fn publish_link(&self, flow_id: &FlowId, target: &Path) -> io::Result<PathBuf>;
    fn prepare_codex_binding(&self) -> io::Result<Option<CodexSocketBinding>>;
}

impl LinksOrdinarySocket for LaunchSockets {
    fn publish_link(&self, flow_id: &FlowId, target: &Path) -> io::Result<PathBuf> {
        let Some(directory) = &self.directory else {
            return Ok(target.to_owned());
        };
        let path = flow_id.socket_link_in(directory).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid FlowId or link directory",
            )
        })?;
        if !target.is_absolute() || target == path {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the ordinary socket must name a different absolute path",
            ));
        }
        // Reject an unusable client address before exposing it to a harness.
        SocketAddr::from_pathname(&path)?;
        match symlink(target, &path) {
            Ok(()) => Ok(path),
            Err(error)
                if error.kind() == io::ErrorKind::AlreadyExists
                    && fs::read_link(&path).is_ok_and(|existing| existing == target) =>
            {
                Ok(path)
            }
            Err(error) => Err(error),
        }
    }

    fn prepare_codex_binding(&self) -> io::Result<Option<CodexSocketBinding>> {
        let Some(executable) = &self.mcp else {
            return Ok(None);
        };
        let directory = self.directory.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Flow MCP requires a socket link directory",
            )
        })?;
        let view = tempfile::NamedTempFile::new_in(directory)?;
        Ok(Some(CodexSocketBinding {
            executable: executable.clone(),
            directory: directory.clone(),
            view,
        }))
    }
}

/// The observed stable path and its target. This is a snapshot, not an
/// interprocess lease: a different Nexus may still have effects in flight.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ExistingSocketLink {
    path: PathBuf,
    target: PathBuf,
}

pub(crate) trait ObservesSocketLinks {
    fn existing_link(&self, flow_id: &FlowId) -> io::Result<ExistingSocketLink>;
}

impl ObservesSocketLinks for LaunchSockets {
    fn existing_link(&self, flow_id: &FlowId) -> io::Result<ExistingSocketLink> {
        let path = self
            .directory
            .as_deref()
            .and_then(|directory| flow_id.socket_link_in(directory))
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "no configured link path")
            })?;
        SocketAddr::from_pathname(&path)?;
        let target = fs::read_link(&path)?;
        if !target.is_absolute() || target == path {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the existing link does not name a different absolute path",
            ));
        }
        Ok(ExistingSocketLink { path, target })
    }
}

pub(crate) trait RetargetsExistingLink {
    fn target(&self) -> &Path;
    fn retarget(self, receiving_socket: &Path) -> io::Result<()>;
}

impl RetargetsExistingLink for ExistingSocketLink {
    fn target(&self) -> &Path {
        &self.target
    }

    fn retarget(self, receiving_socket: &Path) -> io::Result<()> {
        use std::os::unix::fs::FileTypeExt;
        if !receiving_socket.is_absolute()
            || receiving_socket == self.path
            || !fs::symlink_metadata(receiving_socket)?
                .file_type()
                .is_socket()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the receiving path is not an absolute ordinary socket",
            ));
        }
        SocketAddr::from_pathname(receiving_socket)?;
        let parent = self.path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "link has no parent directory")
        })?;
        let staging = tempfile::tempdir_in(parent)?;
        // The temporary object is on the same filesystem as the link. It
        // never names a third-party path for cleanup.
        let replacement =
            staging.path().join(self.path.file_name().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "link has no filename")
            })?);
        symlink(receiving_socket, &replacement)?;
        if fs::read_link(&self.path)? != self.target {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "the observed socket link changed before retargeting",
            ));
        }
        if self.target == receiving_socket {
            return Ok(());
        }
        fs::rename(replacement, self.path)
    }
}

/// The app-server needs its MCP config before it allocates a thread ID.
/// Keep one private file for that launch, then give it the one exact
/// native binding before any turn starts. It is independent of either
/// place's live Codex binding view and of either Nexus process.
pub(crate) struct CodexSocketBinding {
    executable: PathBuf,
    directory: PathBuf,
    view: tempfile::NamedTempFile,
}

pub(crate) trait DeclaresCodexSocketBinding {
    fn server_config(&self) -> io::Result<serde_json::Value>;
    fn bind(self, native: &str, flow_id: &FlowId) -> io::Result<()>;
}

impl DeclaresCodexSocketBinding for CodexSocketBinding {
    fn server_config(&self) -> io::Result<serde_json::Value> {
        let text = |path: &Path| {
            path.to_str().map(str::to_owned).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "Flow MCP paths must be UTF-8")
            })
        };
        Ok(serde_json::json!({
            "command": text(&self.executable)?,
            "args": ["--socket-links", text(&self.directory)?],
            "env": { "FLOW_MCP_CODEX_BINDINGS": text(self.view.path())? },
        }))
    }

    fn bind(mut self, native: &str, flow_id: &FlowId) -> io::Result<()> {
        serde_json::to_writer(&mut self.view, &[(native, flow_id.0.as_str())])?;
        self.view.flush()?;
        self.view.keep().map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn a_launch_creates_one_stable_link_without_stealing_an_existing_one() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("a.sock");
        let socket = UnixListener::bind(&target).unwrap();
        let id = FlowId("831cdf1".into());
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            mcp: None,
        };
        let path = links.publish_link(&id, &target).unwrap();
        assert_eq!(path, root.path().join("831cdf1.sock"));
        assert_eq!(fs::read_link(&path).unwrap(), target);
        let _peer = std::os::unix::net::UnixStream::connect(&path).unwrap();
        socket.accept().unwrap();
        assert_eq!(links.publish_link(&id, &target).unwrap(), path);
        let other = root.path().join("b.sock");
        assert!(links.publish_link(&id, &other).is_err());
        assert_eq!(fs::read_link(&path).unwrap(), target);
        assert!(
            links
                .publish_link(&FlowId("../831cdf1".into()), &target)
                .is_err()
        );
        let second = FlowId("831cdf2".into());
        let regular = second.socket_link_in(root.path()).unwrap();
        fs::write(&regular, b"not a link").unwrap();
        assert!(links.publish_link(&second, &target).is_err());
        assert_eq!(fs::read(&regular).unwrap(), b"not a link");
    }

    #[test]
    fn handoff_retargets_an_existing_path_and_leaves_connections_open() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("old.sock");
        let new = root.path().join("new.sock");
        let first = UnixListener::bind(&old).unwrap();
        let second = UnixListener::bind(&new).unwrap();
        let id = FlowId("831cdf1".into());
        let missing = FlowId("831cdf2".into());
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            mcp: None,
        };
        assert!(links.existing_link(&missing).is_err());
        let path = links.publish_link(&id, &old).unwrap();
        let mut client = std::os::unix::net::UnixStream::connect(&path).unwrap();
        let (mut old_peer, _) = first.accept().unwrap();
        let observed = links.existing_link(&id).unwrap();
        let stale = links.existing_link(&id).unwrap();
        assert_eq!(observed.target(), old);
        observed.retarget(&new).unwrap();
        assert!(stale.retarget(&old).is_err());
        assert_eq!(fs::read_link(&path).unwrap(), new);
        let _new_client = std::os::unix::net::UnixStream::connect(&path).unwrap();
        second.accept().unwrap();
        client.write_all(b"still connected").unwrap();
        let mut received = [0; 15];
        std::io::Read::read_exact(&mut old_peer, &mut received).unwrap();
        assert_eq!(&received, b"still connected");
        fs::remove_file(&path).unwrap();
        fs::write(&path, b"not a link").unwrap();
        assert!(links.existing_link(&id).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"not a link");
    }

    #[test]
    fn a_codex_launch_declares_a_private_binding_then_names_one_exact_thread() {
        let root = tempfile::tempdir().unwrap();
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            mcp: Some(root.path().join("flow-mcp")),
        };
        let binding = links.prepare_codex_binding().unwrap().unwrap();
        let config = binding.server_config().unwrap();
        let view = PathBuf::from(config["env"]["FLOW_MCP_CODEX_BINDINGS"].as_str().unwrap());
        assert_eq!(config["args"][0], "--socket-links");
        assert_eq!(view.parent(), Some(root.path()));
        assert!(fs::read(&view).unwrap().is_empty());
        let native = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        binding.bind(native, &FlowId("019ad2f".into())).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(&view).unwrap()).unwrap(),
            serde_json::json!([[native, "019ad2f"]])
        );
    }
}
