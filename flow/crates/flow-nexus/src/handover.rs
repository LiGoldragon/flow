//! The handover a successor flow is given: its predecessor's handover text,
//! placed whole in the successor's first prompt after the brief, followed
//! only by the requests its permaflow still owes an answer.
//!
//! The composition asks one source, [`YieldsHandover`], for the text of a
//! predecessor and places whatever it yields; where the text lives is the
//! source's alone. Runtime launches use only the live Memory source, while
//! [`HandoverFile`] remains the file-backed capability for callers that choose
//! it. A source is selected through
//! [`crate::composition::OpensLaunchComposer::with_handover_source`]; the order
//! of the prompt does not change.

use signal_flow::{Address, FlowId, HandoverFault, HandoverFileRefusal, HandoverPath};
use std::path::Path;

/// The text file a StartWithHandover names. It is read once, with the
/// Nexus owner's rights, and must be at an absolute path, readable, UTF-8
/// text and not empty.
pub(crate) trait ReadsHandoverFile {
    fn handover_text(&self) -> Result<String, HandoverFileRefusal>;
}

impl ReadsHandoverFile for HandoverPath {
    fn handover_text(&self) -> Result<String, HandoverFileRefusal> {
        let path = Path::new(&self.0);
        if !path.is_absolute() {
            return Err(HandoverFileRefusal::NotAbsolute);
        }
        let bytes = std::fs::read(path).map_err(|_| HandoverFileRefusal::Unreadable)?;
        let text = String::from_utf8(bytes).map_err(|_| HandoverFileRefusal::NotText)?;
        if text.is_empty() {
            return Err(HandoverFileRefusal::Empty);
        }
        Ok(text)
    }
}

/// Only one complete section is a startup handover. Title and description
/// belong to the handover's read APIs, not to the successor's prompt.
pub(crate) trait SuppliesHandoverBody {
    fn handover_body(&self) -> Option<&str>;
}

impl SuppliesHandoverBody for [signal_flow::Section] {
    fn handover_body(&self) -> Option<&str> {
        match self {
            [section] if !section.body.0.trim().is_empty() => Some(&section.body.0),
            _ => None,
        }
    }
}

/// An existing typed Refresh refusal, without changing the public wire.
pub(crate) trait RequiresKeptHandover {
    fn missing_handover_rejection(&self) -> signal_flow::RefreshRejection;
    fn missing_handover_context(&self) -> signal_flow::ContextRefusal;
}

impl RequiresKeptHandover for FlowId {
    fn missing_handover_rejection(&self) -> signal_flow::RefreshRejection {
        use signal_flow::{RefreshRejection, ReplaceRejection, StartRejection};
        RefreshRejection::SuccessorRefused(ReplaceRejection::LaunchRefused(
            StartRejection::ContextRefused(self.missing_handover_context()),
        ))
    }

    fn missing_handover_context(&self) -> signal_flow::ContextRefusal {
        signal_flow::ContextRefusal::ComposerRejected(format!(
            "flow {} has no current kept handover with exactly one nonempty section",
            self.0
        ))
    }
}

/// What a source holds of a predecessor's handover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handover {
    /// The predecessor left none: nothing is placed.
    Absent,
    /// The handover text, to be placed whole.
    Text(String),
    /// The source holds one it could not read whole, for this fault. The
    /// launch is refused `HandoverUnreadable` with it.
    Unreadable(HandoverFault),
}

/// Yields the handover of a predecessor flow.
///
/// `launch_root` is the root the successor runs in; a source that is not
/// kept under a root ignores it.
pub trait YieldsHandover: std::fmt::Debug + Send + Sync {
    fn handover(&self, address: &Address, predecessor: &str, launch_root: &Path) -> Handover;
    fn requires_launch_root(&self) -> bool {
        true
    }
}

/// A predecessor must be a single flow name, including when no current
/// seat record can exist for a malformed value.
pub(crate) trait NamesPredecessor {
    fn names_predecessor(&self) -> bool;
}

impl NamesPredecessor for str {
    fn names_predecessor(&self) -> bool {
        !self.is_empty()
            && self
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    }
}

/// The file-backed source: `flows/<predecessor FlowId>/handover.md` under
/// the launch root. A missing file, or an empty one, is [`Handover::Absent`];
/// a predecessor that names no flow, a file that cannot be read, or one that
/// is not UTF-8, is [`Handover::Unreadable`].
#[derive(Clone, Copy, Debug, Default)]
pub struct HandoverFile;

impl YieldsHandover for HandoverFile {
    fn handover(&self, _address: &Address, predecessor: &str, launch_root: &Path) -> Handover {
        // A FlowId names a directory: letters, digits, hyphen and underscore.
        if !predecessor.names_predecessor() {
            return Handover::Unreadable(HandoverFault::InvalidPredecessor);
        }
        let path = launch_root
            .join("flows")
            .join(predecessor)
            .join("handover.md");
        match std::fs::read(&path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) if text.is_empty() => Handover::Absent,
                Ok(text) => Handover::Text(text),
                Err(_) => Handover::Unreadable(HandoverFault::NotUtf8),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Handover::Absent,
            Err(error) => Handover::Unreadable(HandoverFault::Unreadable(format!(
                "{}: {error}",
                path.display()
            ))),
        }
    }
}

/// The line placed directly before the requests a successor's predecessor
/// left open, naming that predecessor by its FlowId.
pub trait FramesOpenRequests {
    fn open_requests_line(&self) -> String;
}

impl FramesOpenRequests for FlowId {
    /// `self` is the predecessor's FlowId.
    fn open_requests_line(&self) -> String {
        format!(
            "Flow {}, which this flow succeeds, left these requests open; answer each by its id.",
            self.0
        )
    }
}
