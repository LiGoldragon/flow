//! A launch publishes the stable path. Register and an owner switch can
//! retarget it without changing the running harness.
use crate::generated::{emission::FixedMcpPair, memory::VisitorRegistration};
use flow_ethos::{FlowId, socket_link::NamesSocketLink};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    os::unix::{fs::symlink, net::SocketAddr},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default)]
pub(crate) struct LaunchSockets {
    pub(crate) directory: Option<PathBuf>,
    pub(crate) mcp: Option<PathBuf>,
    pub(crate) fixed_mcp: Option<FixedMcpPair>,
}

#[derive(Clone)]
enum McpSocket {
    Fixed(PathBuf),
    Links(PathBuf),
}

struct McpServers {
    executable: PathBuf,
    entries: Vec<(String, McpSocket)>,
}

/// What a Codex launch gives its thread's start configuration: the Flow MCP
/// servers, and how the thread's shell reaches its link.
#[derive(Default)]
pub(crate) struct CodexStartConfig(pub(crate) BTreeMap<String, serde_json::Value>);

trait NamesMcpServers {
    fn mcp_servers(&self, legacy: McpSocket) -> io::Result<Option<McpServers>>;
}

impl NamesMcpServers for LaunchSockets {
    fn mcp_servers(&self, legacy: McpSocket) -> io::Result<Option<McpServers>> {
        let Some(executable) = &self.mcp else {
            return if self.fixed_mcp.is_some() {
                Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "fixed MCP servers need the Flow MCP executable",
                ))
            } else {
                Ok(None)
            };
        };
        let entries = match &self.fixed_mcp {
            Some(pair) => [&pair.current.0, &pair.next.0]
                .into_iter()
                .map(|entry| {
                    (
                        entry.mcp_server_name.0.clone(),
                        McpSocket::Fixed(entry.mcp_socket_path.0.as_str().into()),
                    )
                })
                .collect(),
            None => vec![("flow".into(), legacy)],
        };
        Ok(Some(McpServers {
            executable: executable.clone(),
            entries,
        }))
    }
}

trait DescribesMcpServers {
    fn stdio_configs(&self) -> io::Result<BTreeMap<String, serde_json::Value>>;
}

impl DescribesMcpServers for McpServers {
    fn stdio_configs(&self) -> io::Result<BTreeMap<String, serde_json::Value>> {
        let text = |path: &Path| {
            path.to_str()
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "Flow MCP paths must be UTF-8")
                })
                .map(str::to_owned)
        };
        let command = text(&self.executable)?;
        self.entries
            .iter()
            .map(|(name, socket)| {
                let args = match socket {
                    McpSocket::Fixed(path) => vec![text(path)?],
                    McpSocket::Links(directory) => vec!["--socket-links".into(), text(directory)?],
                };
                Ok((
                    name.clone(),
                    serde_json::json!({ "command": command, "args": args }),
                ))
            })
            .collect()
    }
}

pub(crate) trait DeclaresClaudeMcpServers {
    fn claude_mcp_config(&self, legacy_socket: &Path) -> io::Result<Option<serde_json::Value>>;
}

impl DeclaresClaudeMcpServers for LaunchSockets {
    fn claude_mcp_config(&self, legacy_socket: &Path) -> io::Result<Option<serde_json::Value>> {
        let Some(servers) = self.mcp_servers(McpSocket::Fixed(legacy_socket.to_owned()))? else {
            return Ok(None);
        };
        let mut entries = servers.stdio_configs()?;
        for entry in entries.values_mut() {
            entry["type"] = "stdio".into();
        }
        Ok(Some(serde_json::json!({ "mcpServers": entries })))
    }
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
        if self.mcp.is_none() && self.fixed_mcp.is_none() {
            return Ok(None);
        }
        let directory = self.directory.as_ref().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Flow MCP requires a socket link directory",
            )
        })?;
        self.mcp_servers(McpSocket::Links(directory.clone()))?
            .map(|servers| {
                Ok(CodexSocketBinding {
                    servers,
                    directory: directory.clone(),
                    view: tempfile::NamedTempFile::new_in(directory)?,
                })
            })
            .transpose()
    }
}

/// The path a flow's shell commands connect to as `FLOW_SOCKET`.
pub(crate) trait NamesShellSocket {
    /// The flow's link when a link directory is configured, else the
    /// ordinary socket itself, as `publish_link` answers.
    fn shell_socket(&self, flow_id: &FlowId, ordinary: &Path) -> PathBuf;
}

impl NamesShellSocket for LaunchSockets {
    fn shell_socket(&self, flow_id: &FlowId, ordinary: &Path) -> PathBuf {
        self.directory
            .as_deref()
            .and_then(|directory| flow_id.socket_link_in(directory))
            .unwrap_or_else(|| ordinary.to_owned())
    }
}

/// This Nexus as its own executable names it: the directory beside the
/// daemon, which holds the `flow` CLI built from the same source.
pub(crate) struct NexusExecutable;

pub(crate) trait NamesFlowCliDirectory {
    /// The parent of this process's executable, read at run time; none when
    /// the operating system does not name it.
    fn flow_cli_directory(&self) -> Option<PathBuf>;
}

impl NamesFlowCliDirectory for NexusExecutable {
    fn flow_cli_directory(&self) -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|executable| executable.parent().map(Path::to_owned))
    }
}

/// The Flow clients a thread is given, `flow-mcp` and the `flow` CLI among
/// them, and where they are found: the directory of the configured harness
/// hook. The hook names the client directory. A deployment declares the hook
/// at a stable path, `<state>/current/bin/flow-hook`, and repoints `current`
/// at each Flow it activates, so a thread composed through that directory
/// (its PATH, its MCP command) finds the current clients and never lags the
/// Nexus. Paths stay as configured: none is resolved to a store path. The
/// hook is read live (`HarnessHookConfiguration` replaces it at a Configure),
/// so a Configure reaches the next launch and the next HarnessReset with no
/// restart of the Nexus. Unconfigured, the hook is the `flow-hook` beside
/// this Nexus's own executable, so the directory is that executable's, as
/// before.
pub(crate) struct FlowClients {
    hook: PathBuf,
}

pub(crate) trait NamesFlowClients {
    /// The clients as the harness hook now configured names them.
    fn flow_clients(&self) -> FlowClients;
}

impl NamesFlowClients for crate::herdr::HerdrCli {
    fn flow_clients(&self) -> FlowClients {
        use crate::live::HoldsLiveValue;
        FlowClients {
            hook: self.harness_hook.current().as_ref().clone(),
        }
    }
}

impl NamesFlowCliDirectory for FlowClients {
    fn flow_cli_directory(&self) -> Option<PathBuf> {
        self.hook
            .parent()
            .filter(|directory| !directory.as_os_str().is_empty())
            .map(Path::to_owned)
            .or_else(|| NexusExecutable.flow_cli_directory())
    }
}

/// The flow tool this Nexus gives its threads: the binary of the crate
/// flow/crates/flow-mcp, which the same package builds beside the daemon.
const FLOW_TOOL: &str = "flow-mcp";

/// Each thread's flow tool is the one in the client directory
/// ([`FlowClients`]), beside this Nexus's own executable when the hook is
/// unconfigured, built from its source at its version (vision:versioning:0,
/// One source).
/// The meta setting OrdinaryMcp says only whether threads get one; a path
/// stored there is not read.
pub(crate) trait NamesFlowTool {
    /// The flow tool beside this Nexus's executable; none when the
    /// operating system does not name the executable.
    fn flow_tool(&self) -> Option<PathBuf>;
    /// Says that `stored`, a flow tool path set through OrdinaryMcp, is not
    /// read, and which flow tool threads get.
    fn report_ignored(&self, stored: &str);
}

impl NamesFlowTool for FlowClients {
    fn flow_tool(&self) -> Option<PathBuf> {
        self.flow_cli_directory()
            .map(|directory| directory.join(FLOW_TOOL))
    }

    fn report_ignored(&self, stored: &str) {
        NexusExecutable.report_ignored(stored)
    }
}

/// The launch sockets with the flow tool the configured clients name, where
/// OrdinaryMcp says threads get one.
pub(crate) trait GivesFlowTool: Sized {
    fn with_flow_tool(self, tool: Option<PathBuf>) -> Self;
}

impl GivesFlowTool for LaunchSockets {
    fn with_flow_tool(self, tool: Option<PathBuf>) -> Self {
        Self {
            mcp: self.mcp.and(tool),
            ..self
        }
    }
}

impl NamesFlowTool for NexusExecutable {
    fn flow_tool(&self) -> Option<PathBuf> {
        self.flow_cli_directory()
            .map(|directory| directory.join(FLOW_TOOL))
    }

    fn report_ignored(&self, stored: &str) {
        eprintln!(
            "flow-nexus: the stored flow tool path {stored} is ignored: threads get {}",
            self.flow_tool()
                .map(|tool| tool.display().to_string())
                .unwrap_or_else(|| "no flow tool, this Nexus's executable being unnamed".into())
        );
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

pub(crate) trait RemovesVisitorLink {
    /// Removes the stable path only while it is still the symlink the
    /// visitor was registered with: the same target and the same device and
    /// inode of the symlink itself. The target need not be live. A path that
    /// differs, or is already missing, is left as it is.
    fn remove_visitor_link(
        &self,
        flow_id: &FlowId,
        registration: &VisitorRegistration,
    ) -> io::Result<()>;
}

impl RemovesVisitorLink for LaunchSockets {
    fn remove_visitor_link(
        &self,
        flow_id: &FlowId,
        registration: &VisitorRegistration,
    ) -> io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let Some(path) = self
            .directory
            .as_deref()
            .and_then(|directory| flow_id.socket_link_in(directory))
        else {
            return Ok(());
        };
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let registered = metadata.is_symlink()
            && i64::try_from(metadata.dev())
                .is_ok_and(|device| device == registration.visitor_link_device.0)
            && i64::try_from(metadata.ino())
                .is_ok_and(|inode| inode == registration.visitor_link_inode.0)
            && fs::read_link(&path).is_ok_and(|target| {
                target.to_str() == Some(registration.visitor_link_target.0.as_str())
            });
        if !registered {
            return Ok(());
        }
        match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

pub(crate) trait RetargetsExistingLink {
    /// The stable path the flow's shell and MCP servers connect to.
    fn link_path(&self) -> &Path;
    fn target(&self) -> &Path;
    fn visitor_stamp(&self) -> io::Result<(String, i64, i64)>;
    fn retarget(self, receiving_socket: &Path) -> io::Result<()>;
}

impl RetargetsExistingLink for ExistingSocketLink {
    fn link_path(&self) -> &Path {
        &self.path
    }

    fn target(&self) -> &Path {
        &self.target
    }

    fn visitor_stamp(&self) -> io::Result<(String, i64, i64)> {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let invalid = || io::Error::from(io::ErrorKind::InvalidData);
        let before = fs::symlink_metadata(&self.path)?;
        if !before.is_symlink()
            || fs::read_link(&self.path)? != self.target
            // The target is followed: A's socket path may be made a link to
            // another Nexus's socket, and the visitor it held stays verified.
            || !fs::metadata(&self.target)?.file_type().is_socket()
        {
            return Err(invalid());
        }
        let after = fs::symlink_metadata(&self.path)?;
        if (before.dev(), before.ino()) != (after.dev(), after.ino()) {
            return Err(invalid());
        }
        Ok((
            self.target.to_str().ok_or_else(invalid)?.to_owned(),
            i64::try_from(after.dev()).map_err(|_| invalid())?,
            i64::try_from(after.ino()).map_err(|_| invalid())?,
        ))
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
    servers: McpServers,
    directory: PathBuf,
    view: tempfile::NamedTempFile,
}

pub(crate) trait DeclaresCodexSocketBinding {
    /// The MCP servers, each naming the binding file, and the thread's shell
    /// environment naming the same file and the link directory: the shared
    /// app-server runs the thread's commands, and the thread has no FlowId
    /// yet, so its shell `flow` finds its link through the binding.
    fn start_config(&self) -> io::Result<CodexStartConfig>;
    /// Writes the binding and keeps the file; its path is the file's.
    fn bind(self, native: &str, flow_id: &FlowId) -> io::Result<PathBuf>;
}

impl DeclaresCodexSocketBinding for CodexSocketBinding {
    fn start_config(&self) -> io::Result<CodexStartConfig> {
        let text = |path: &Path| {
            path.to_str().map(str::to_owned).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "Flow MCP paths must be UTF-8")
            })
        };
        let view = text(self.view.path())?;
        let mut entries = self
            .servers
            .stdio_configs()?
            .into_iter()
            .map(|(name, mut entry)| {
                entry["env"] = serde_json::json!({ "FLOW_MCP_CODEX_BINDINGS": view });
                (format!("mcp_servers.{name}"), entry)
            })
            .collect::<BTreeMap<_, _>>();
        // One key each, so the shared configuration's own `set` entries stay.
        entries.insert(
            "shell_environment_policy.set.FLOW_CODEX_BINDING".into(),
            view.into(),
        );
        entries.insert(
            "shell_environment_policy.set.FLOW_SOCKET_LINKS".into(),
            text(&self.directory)?.into(),
        );
        Ok(CodexStartConfig(entries))
    }

    fn bind(mut self, native: &str, flow_id: &FlowId) -> io::Result<PathBuf> {
        serde_json::to_writer(&mut self.view, &[(native, flow_id.0.as_str())])?;
        self.view.flush()?;
        let (_file, path) = self.view.keep().map_err(|error| error.error)?;
        Ok(path)
    }
}

/// What a launch left in the link directory: its link, and the private
/// binding file a Codex launch kept. A launch that ends refused takes both
/// away; neither is anything a later start reads.
#[derive(Default)]
pub(crate) struct LaunchLeftovers {
    link: Option<PathBuf>,
    binding: Option<PathBuf>,
}

pub(crate) trait RemembersLaunchLeftovers {
    fn linked(&mut self, link: PathBuf);
    /// The link a launch of this FlowId publishes, in the link directory.
    fn expects_link(&mut self, sockets: &LaunchSockets, flow_id: &FlowId);
    fn bound(&mut self, binding: PathBuf);
    /// Removes the link when it is a symlink to Next's own ordinary socket,
    /// and the binding file. A failure is written to stderr; it changes no
    /// refusal.
    fn remove(&mut self, ordinary_socket: &Path);
}

impl RemembersLaunchLeftovers for LaunchLeftovers {
    fn linked(&mut self, link: PathBuf) {
        self.link = Some(link);
    }

    fn expects_link(&mut self, sockets: &LaunchSockets, flow_id: &FlowId) {
        self.link = sockets
            .directory
            .as_deref()
            .and_then(|directory| flow_id.socket_link_in(directory));
    }

    fn bound(&mut self, binding: PathBuf) {
        self.binding = Some(binding);
    }

    fn remove(&mut self, ordinary_socket: &Path) {
        // The binding file goes before the link: a crash between them leaves
        // the link, which names its Nexus and its FlowId, so the next start's
        // sweep finds it; a binding file names neither.
        if let Some(binding) = self.binding.take()
            && let Err(error) = fs::remove_file(&binding)
            && error.kind() != io::ErrorKind::NotFound
        {
            eprintln!(
                "flow-nexus: launch binding file {} not removed: {error}",
                binding.display()
            );
        }
        if let Some(link) = self.link.take() {
            // Only a symlink to this Nexus's socket is this launch's own.
            let ours = fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.is_symlink())
                && fs::read_link(&link).is_ok_and(|target| target == ordinary_socket);
            if ours
                && let Err(error) = fs::remove_file(&link)
                && error.kind() != io::ErrorKind::NotFound
            {
                eprintln!(
                    "flow-nexus: launch link {} not removed: {error}",
                    link.display()
                );
            }
        }
    }
}

/// What ended flows left in the link directory: a launch that died between
/// its link and its refusal leaves both behind, and a flow that ended
/// leaves its link and its binding file. At start, before anything is
/// served, each link that is a symlink to this Nexus's ordinary socket and
/// whose FlowId this Nexus does not hold as live is removed, after the
/// binding file naming that FlowId. A binding file is known as this
/// Nexus's only through its link: an empty one, or one whose link is gone
/// or another Nexus's, stays.
pub(crate) trait SweepsLinkDirectory {
    /// The paths removed; nothing when no link directory is configured.
    fn sweep_unheld(
        &self,
        ordinary_socket: &Path,
        held: &std::collections::BTreeSet<String>,
    ) -> io::Result<Vec<PathBuf>>;
}

impl SweepsLinkDirectory for LaunchSockets {
    fn sweep_unheld(
        &self,
        ordinary_socket: &Path,
        held: &std::collections::BTreeSet<String>,
    ) -> io::Result<Vec<PathBuf>> {
        let Some(directory) = &self.directory else {
            return Ok(Vec::new());
        };
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut links = BTreeMap::new();
        let mut bindings = Vec::new();
        for entry in entries {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.is_symlink() {
                if let Some(flow_id) = name.strip_suffix(".sock")
                    && FlowId(flow_id.to_owned())
                        .socket_link_in(directory)
                        .as_ref()
                        == Some(&path)
                    && fs::read_link(&path).is_ok_and(|target| target == ordinary_socket)
                {
                    links.insert(flow_id.to_owned(), path);
                }
            } else if metadata.is_file()
                && name.starts_with(".tmp")
                && let Ok(text) = fs::read(&path)
                && let Ok(pairs) = serde_json::from_slice::<Vec<(String, String)>>(&text)
                && let [(_, flow_id)] = pairs.as_slice()
            {
                bindings.push((flow_id.clone(), path));
            }
        }
        let mut removed = Vec::new();
        let mut remove = |path: PathBuf| match fs::remove_file(&path) {
            Ok(()) => {
                removed.push(path);
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        };
        for (flow_id, link) in links
            .into_iter()
            .filter(|(flow_id, _)| !held.contains(flow_id))
        {
            for (_, binding) in bindings.iter().filter(|(bound, _)| *bound == flow_id) {
                remove(binding.clone())?;
            }
            remove(link)?;
        }
        Ok(removed)
    }
}

#[cfg(test)]
pub(crate) trait NamesFixtureFixedMcpPair {
    fn fixed_mcp_fixture(&self) -> FixedMcpPair;
}

#[cfg(test)]
impl NamesFixtureFixedMcpPair for Path {
    fn fixed_mcp_fixture(&self) -> FixedMcpPair {
        use crate::generated::emission::{
            Current, McpServerName, McpSocketPath, NamedMcpSocket, Next,
        };
        let at = |name: &str, socket: &str| NamedMcpSocket {
            mcp_server_name: McpServerName(name.into()),
            mcp_socket_path: McpSocketPath(self.join(socket).to_str().unwrap().into()),
        };
        FixedMcpPair {
            current: Current(at("flow", "current.sock")),
            next: Next(at("flow-next", "next.sock")),
        }
    }
}

pub(crate) trait FindsSwitchLinks {
    fn switch_link_paths(&self, incumbent: &Path) -> io::Result<Vec<String>>;
}

impl FindsSwitchLinks for LaunchSockets {
    fn switch_link_paths(&self, incumbent: &Path) -> io::Result<Vec<String>> {
        let Some(directory) = &self.directory else {
            return Ok(Vec::new());
        };
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| name.strip_suffix(".sock")) else {
                continue;
            };
            if !entry.file_type()?.is_symlink()
                || FlowId(id.to_owned()).socket_link_in(directory).as_ref() != Some(&path)
                || fs::read_link(&path)? != incumbent
            {
                continue;
            }
            paths.push(path.into_os_string().into_string().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "SocketLink path is not UTF-8")
            })?);
        }
        paths.sort();
        Ok(paths)
    }
}

pub(crate) trait MovesSwitchLinks {
    fn to_successor(&self) -> io::Result<()>;
    fn to_incumbent(&self) -> io::Result<()>;
    fn all_at_successor(&self) -> io::Result<bool>;
}

trait MovesExactLinks {
    fn move_between(&self, other: &Path, receiving: &Path) -> io::Result<()>;
}

impl MovesExactLinks for [String] {
    fn move_between(&self, other: &Path, receiving: &Path) -> io::Result<()> {
        for path in self.iter().map(PathBuf::from) {
            let target = fs::read_link(&path)?;
            if target == other {
                ExistingSocketLink { path, target }.retarget(receiving)?;
            } else if target != receiving {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "SocketLink {} no longer names either switch place",
                        path.display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

impl MovesSwitchLinks for crate::store::switch::SealedHandoff {
    fn to_successor(&self) -> io::Result<()> {
        self.link_paths.move_between(
            Path::new(&self.incumbent_socket),
            Path::new(&self.successor_socket),
        )
    }

    fn to_incumbent(&self) -> io::Result<()> {
        self.link_paths.move_between(
            Path::new(&self.successor_socket),
            Path::new(&self.incumbent_socket),
        )
    }

    fn all_at_successor(&self) -> io::Result<bool> {
        for path in &self.link_paths {
            match fs::read_link(path) {
                Ok(target) if target == Path::new(&self.successor_socket) => (),
                Ok(_) => return Ok(false),
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::InvalidInput
                    ) =>
                {
                    return Ok(false);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(true)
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
            ..LaunchSockets::default()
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

    /// A visitor's link names A's socket path. When A stops and that path is
    /// made a link to another Nexus's socket, the stamp is the one held
    /// before: the target is followed to the socket it now names. A path
    /// that names nothing stamps nothing.
    #[test]
    fn a_visitor_stamp_follows_a_target_made_a_link_to_another_socket() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("v0670-flow.sock");
        let next = root.path().join("v0810-flow.sock");
        let a_socket = UnixListener::bind(&a).unwrap();
        let _next_socket = UnixListener::bind(&next).unwrap();
        let id = FlowId("935cb9".into());
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            ..LaunchSockets::default()
        };
        links.publish_link(&id, &a).unwrap();
        let held = links.existing_link(&id).unwrap().visitor_stamp().unwrap();
        drop(a_socket);
        fs::remove_file(&a).unwrap();
        std::os::unix::fs::symlink(&next, &a).unwrap();
        assert_eq!(
            links.existing_link(&id).unwrap().visitor_stamp().unwrap(),
            held
        );
        fs::remove_file(&a).unwrap();
        assert!(links.existing_link(&id).unwrap().visitor_stamp().is_err());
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
            ..LaunchSockets::default()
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
            fixed_mcp: None,
        };
        let binding = links.prepare_codex_binding().unwrap().unwrap();
        let configs = binding.start_config().unwrap();
        let config = &configs.0["mcp_servers.flow"];
        let view = PathBuf::from(config["env"]["FLOW_MCP_CODEX_BINDINGS"].as_str().unwrap());
        assert_eq!(config["args"][0], "--socket-links");
        assert_eq!(view.parent(), Some(root.path()));
        // The thread's shell names the same binding and the link directory.
        assert_eq!(
            configs.0["shell_environment_policy.set.FLOW_CODEX_BINDING"],
            view.to_str().unwrap()
        );
        assert_eq!(
            configs.0["shell_environment_policy.set.FLOW_SOCKET_LINKS"],
            root.path().to_str().unwrap()
        );
        assert!(fs::read(&view).unwrap().is_empty());
        let native = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        binding.bind(native, &FlowId("019ad2f".into())).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(&view).unwrap()).unwrap(),
            serde_json::json!([[native, "019ad2f"]])
        );
    }

    #[test]
    fn the_start_sweep_takes_away_only_unheld_links_to_this_nexus_and_their_bindings() {
        let root = tempfile::tempdir().unwrap();
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            mcp: Some(root.path().join("flow-mcp")),
            fixed_mcp: None,
        };
        let ordinary = root.path().join("flow.sock");
        let _listener = UnixListener::bind(&ordinary).unwrap();
        let other = root.path().join("other.sock");
        let _other = UnixListener::bind(&other).unwrap();
        let link = |flow_id: &str, target: &Path| {
            links.publish_link(&FlowId(flow_id.into()), target).unwrap()
        };
        let bound = |flow_id: &str| {
            links
                .prepare_codex_binding()
                .unwrap()
                .unwrap()
                .bind("thread", &FlowId(flow_id.into()))
                .unwrap()
        };
        // A crash between the link and the refusal left both.
        let dead = link("0a1b2c", &ordinary);
        let dead_binding = bound("0a1b2c");
        // A Claude launch's link has no binding.
        let dead_claude = link("1b2c3d", &ordinary);
        // A held flow keeps its link and binding.
        let live = link("2c3d4e", &ordinary);
        let live_binding = bound("2c3d4e");
        // Another Nexus's link, and a binding whose link is not this
        // Nexus's, are never taken.
        let foreign = link("3d4e5f", &other);
        let foreign_binding = bound("3d4e5f");
        // A binding before its thread was bound names nothing.
        let unbound = links.prepare_codex_binding().unwrap().unwrap();
        let (_, unbound) = unbound.view.keep().unwrap();
        // A retarget's staging directory is no binding.
        let staging = tempfile::Builder::new().tempdir_in(root.path()).unwrap();
        let held = ["2c3d4e".to_owned()].into_iter().collect();
        let mut removed = links.sweep_unheld(&ordinary, &held).unwrap();
        removed.sort();
        let mut expected = vec![dead.clone(), dead_binding.clone(), dead_claude.clone()];
        expected.sort();
        assert_eq!(removed, expected);
        for gone in [&dead, &dead_binding, &dead_claude] {
            assert!(fs::symlink_metadata(gone).is_err(), "{}", gone.display());
        }
        for kept in [&live, &live_binding, &foreign, &foreign_binding, &unbound] {
            assert!(fs::symlink_metadata(kept).is_ok(), "{}", kept.display());
        }
        assert!(staging.path().is_dir());
        // Swept again, nothing is left to take.
        assert!(links.sweep_unheld(&ordinary, &held).unwrap().is_empty());
        // No link directory: nothing is swept.
        assert!(
            LaunchSockets::default()
                .sweep_unheld(&ordinary, &held)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_refused_launch_takes_away_its_link_and_binding_file_and_only_those() {
        let root = tempfile::tempdir().unwrap();
        let links = LaunchSockets {
            directory: Some(root.path().to_owned()),
            mcp: Some(root.path().join("flow-mcp")),
            fixed_mcp: None,
        };
        let ordinary = root.path().join("flow.sock");
        let _listener = UnixListener::bind(&ordinary).unwrap();
        let mut leftovers = LaunchLeftovers::default();
        let own = links
            .publish_link(&FlowId("0a1b2c".into()), &ordinary)
            .unwrap();
        leftovers.linked(own.clone());
        let binding = links.prepare_codex_binding().unwrap().unwrap();
        leftovers.bound(binding.bind("thread", &FlowId("0a1b2c".into())).unwrap());
        // A link another Nexus owns, with the same FlowId's name, is never
        // taken away.
        let other = root.path().join("other.sock");
        let _other = UnixListener::bind(&other).unwrap();
        let foreign = links
            .publish_link(&FlowId("3d4e5f".into()), &other)
            .unwrap();
        let mut foreigner = LaunchLeftovers::default();
        foreigner.linked(foreign.clone());

        leftovers.remove(&ordinary);
        foreigner.remove(&ordinary);

        assert!(fs::symlink_metadata(&own).is_err());
        assert!(fs::symlink_metadata(&foreign).is_ok());
        let left = fs::read_dir(root.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(left.len(), 3, "{left:?}");
        // Removing again, with nothing left, changes nothing and does not fail.
        leftovers.remove(&ordinary);
    }
}
