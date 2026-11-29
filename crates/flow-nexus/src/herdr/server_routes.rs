//! Endpoint overrides for exact Herdr sessions. A declared route never falls
//! back to the daemon's default Herdr lookup when its peer is unavailable.

use super::HerdrCli;
use crate::binding::ChecksProcessIdentity;
use crate::live::HoldsLiveValue;
use meta_signal_flow::{HerdrServer, HerdrServerRefusal as Refusal};
use std::{
    io::{Read, Write},
    os::unix::{fs::FileTypeExt, net::UnixStream},
    path::Path,
    time::{Duration, Instant},
};

/// Configure and explicit inventory reads share a single wall-clock
/// deadline (not an idle or per-byte timeout) and a bounded response.
const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(1);
const SNAPSHOT_LIMIT: usize = 8 * 1024 * 1024;
const STOCK_HERDR_PROTOCOL: u64 = 20;

pub(crate) trait VerifiesHerdrServer {
    fn config_home(&self) -> Result<&Path, Refusal>;
    fn connect_exact(&self) -> Result<UnixStream, Refusal>;
    fn verified_snapshot(
        &self,
        cancellation: Option<&crate::observation_lifetime::ObservationCancellation>,
    ) -> Result<String, Refusal>;
}

impl VerifiesHerdrServer for HerdrServer {
    fn config_home(&self) -> Result<&Path, Refusal> {
        let path = Path::new(&self.herdr_server_socket_path.0);
        let name = self.herdr_session_name.0.as_str();
        if !path.is_absolute()
            || path.file_name().and_then(|name| name.to_str()) != Some("herdr.sock")
            || name.is_empty()
            || name.len() > 64
            || name == "."
            || name == ".."
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(Refusal::InvalidEndpoint);
        }
        // Stock Herdr's snapshot contains no session name. Use its stock
        // session namespace (not an arbitrary socket label) as independent
        // evidence of which logical session the peer serves.
        let mut dir = path.parent().ok_or(Refusal::InvalidEndpoint)?;
        if name != "default" {
            if dir.file_name().and_then(|part| part.to_str()) != Some(name) {
                return Err(Refusal::WrongServer);
            }
            dir = dir.parent().ok_or(Refusal::InvalidEndpoint)?;
            if dir.file_name().and_then(|part| part.to_str()) != Some("sessions") {
                return Err(Refusal::WrongServer);
            }
            dir = dir.parent().ok_or(Refusal::InvalidEndpoint)?;
        }
        if dir.file_name().and_then(|part| part.to_str()) != Some("herdr") {
            return Err(Refusal::WrongServer);
        }
        dir.parent().ok_or(Refusal::InvalidEndpoint)
    }

    fn connect_exact(&self) -> Result<UnixStream, Refusal> {
        self.config_home()?;
        let path = Path::new(&self.herdr_server_socket_path.0);
        let metadata = path.symlink_metadata().map_err(|_| Refusal::Unavailable)?;
        if !metadata.file_type().is_socket()
            || path.canonicalize().map_err(|_| Refusal::Unavailable)? != path
        {
            return Err(Refusal::InvalidEndpoint);
        }
        use rustix::net::{AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
        // A full listen backlog must not block the dispatch gate.
        let address = SocketAddrUnix::new(path).map_err(|_| Refusal::InvalidEndpoint)?;
        let fd = rustix::net::socket_with(
            AddressFamily::UNIX,
            SocketType::STREAM,
            SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
            None,
        )
        .map_err(|_| Refusal::Unavailable)?;
        rustix::net::connect(&fd, &address).map_err(|_| Refusal::Unavailable)?;
        let peer = UnixStream::from(fd);
        peer.set_nonblocking(false)
            .map_err(|_| Refusal::Unavailable)?;
        let cred =
            rustix::net::sockopt::socket_peercred(&peer).map_err(|_| Refusal::Unavailable)?;
        if i64::from(cred.pid.as_raw_nonzero().get()) != self.process_identity.process_id.0
            || i64::from(cred.uid.as_raw()) != self.process_identity.process_user_id.0
            || !self.process_identity.is_live_process()
        {
            return Err(Refusal::WrongServer);
        }
        Ok(peer)
    }

    fn verified_snapshot(
        &self,
        cancellation: Option<&crate::observation_lifetime::ObservationCancellation>,
    ) -> Result<String, Refusal> {
        use crate::event_wait::{AwaitsDescriptorInterests, DescriptorInterest, DescriptorWait};
        use crate::observation_lifetime::CancelsObservation;
        use std::os::fd::AsFd;
        let deadline = Instant::now() + SNAPSHOT_TIMEOUT;
        let mut peer = self.connect_exact()?;
        peer.set_nonblocking(true)
            .map_err(|_| Refusal::Unavailable)?;
        let wait = |peer: &UnixStream, interest| {
            if Instant::now() >= deadline {
                return Err(Refusal::Unavailable);
            }
            if let Some(cancellation) = cancellation {
                cancellation.check().map_err(|_| Refusal::Unavailable)?;
            }
            let mut fds = vec![DescriptorWait {
                descriptor: peer.as_fd(),
                interest,
            }];
            if let Some(cancellation) = cancellation {
                fds.push(DescriptorWait {
                    descriptor: cancellation.descriptor(),
                    interest: DescriptorInterest::Readable,
                });
            }
            let ready = fds
                .ready_interests(Some(deadline))
                .map_err(|_| Refusal::Unavailable)?;
            if !ready[0] || ready.get(1) == Some(&true) || Instant::now() >= deadline {
                return Err(Refusal::Unavailable);
            }
            Ok(())
        };
        let mut request =
            &b"{\"id\":\"flow:configure-herdr\",\"method\":\"session.snapshot\",\"params\":{}}\n"[..];
        while !request.is_empty() {
            wait(&peer, DescriptorInterest::Writable)?;
            match peer.write(request) {
                Ok(0) => return Err(Refusal::Unavailable),
                Ok(written) => request = &request[written..],
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return Err(Refusal::Unavailable),
            }
        }
        let mut line = Vec::new();
        let mut bytes = [0; 16 * 1024];
        loop {
            wait(&peer, DescriptorInterest::Readable)?;
            let n = match peer.read(&mut bytes) {
                Ok(0) => return Err(Refusal::WrongServer),
                Ok(n) => n,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(_) => return Err(Refusal::Unavailable),
            };
            let newline = bytes[..n].iter().position(|byte| *byte == b'\n');
            let end = newline.unwrap_or(n);
            if line.len() + end > SNAPSHOT_LIMIT {
                return Err(Refusal::WrongServer);
            }
            line.extend_from_slice(&bytes[..end]);
            if newline.is_some() {
                break;
            }
        }
        let line = String::from_utf8(line).map_err(|_| Refusal::WrongServer)?;
        let reply: serde_json::Value =
            serde_json::from_str(&line).map_err(|_| Refusal::WrongServer)?;
        if reply["id"] != "flow:configure-herdr"
            || reply.pointer("/result/type").and_then(|v| v.as_str()) != Some("session_snapshot")
            || reply
                .pointer("/result/snapshot/protocol")
                .and_then(|v| v.as_u64())
                != Some(STOCK_HERDR_PROTOCOL)
            || !["agents", "panes", "workspaces", "tabs", "layouts"]
                .into_iter()
                .all(|key| reply["result"]["snapshot"][key].is_array())
        {
            return Err(Refusal::WrongServer);
        }
        Ok(line)
    }
}

pub(crate) trait RoutesHerdrServers {
    fn verify_server_declaration(&self, servers: &[HerdrServer]) -> Result<(), Refusal>;
    fn configure_servers(&self, servers: Vec<HerdrServer>);
    fn declared_server(&self, session: &str) -> Option<HerdrServer>;
    /// Path-only legacy consumers cannot carry a verified connection.
    /// Never expose an explicit key to them as ambient or as a pathname.
    fn without_explicit_keys(
        &self,
        local: Option<Vec<crate::caller::HerdrSession>>,
    ) -> Option<Vec<crate::caller::HerdrSession>>;
}

impl RoutesHerdrServers for HerdrCli {
    fn verify_server_declaration(&self, servers: &[HerdrServer]) -> Result<(), Refusal> {
        use std::collections::BTreeSet;
        use std::path::PathBuf;
        if servers.len() > 8 {
            return Err(Refusal::InvalidEndpoint);
        }
        let mut names = BTreeSet::new();
        let mut paths = BTreeSet::<PathBuf>::new();
        for server in servers {
            let path = Path::new(&server.herdr_server_socket_path.0);
            if !names.insert(&server.herdr_session_name.0) || !paths.insert(path.to_path_buf()) {
                return Err(Refusal::InvalidEndpoint);
            }
        }
        for server in servers {
            server.verified_snapshot(None)?;
        }
        Ok(())
    }

    fn configure_servers(&self, servers: Vec<HerdrServer>) {
        self.servers.replace(servers);
    }

    fn declared_server(&self, session: &str) -> Option<HerdrServer> {
        self.servers
            .current()
            .iter()
            .find(|server| server.herdr_session_name.0 == session)
            .cloned()
    }

    fn without_explicit_keys(
        &self,
        local: Option<Vec<crate::caller::HerdrSession>>,
    ) -> Option<Vec<crate::caller::HerdrSession>> {
        let current = self.servers.current();
        let mut local = local?;
        local.retain(|route| {
            !current.iter().any(|server| {
                server.herdr_session_name.0 == route.name
                    || route
                        .socket
                        .canonicalize()
                        .is_ok_and(|listed| listed == Path::new(&server.herdr_server_socket_path.0))
            })
        });
        Some(local)
    }
}
