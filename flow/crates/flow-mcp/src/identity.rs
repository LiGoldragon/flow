//! Which thread a call comes from: the exact FlowId, taken whole as it
//! stands. The Nexus resolves its binding, or answers UnknownFlow.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// The variable Flow exports to a thread it launches, and so to every MCP
/// server that thread's harness starts: the thread's FlowId.
pub const FLOW_ID_VARIABLE: &str = "FLOW_ID";

/// The variable naming the absolute path of the Codex binding view: Flow's
/// projection of the native thread ids it has bound, each with its FlowId.
pub const CODEX_BINDINGS_VARIABLE: &str = "FLOW_MCP_CODEX_BINDINGS";

/// A thread's FlowId, as the Flow Nexus binds it to an address. It is never
/// shortened: a FlowId lengthened on a collision is sent at its full length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowId(pub String);

/// How this server learns its thread, fixed when the harness starts it.
pub enum Harness {
    /// A Claude thread's dedicated server: the FlowId it inherits.
    Claude(FlowId),
    /// A Codex server, which may serve several threads: each call is named
    /// only by its thread's binding, never by an inherited FlowId.
    Codex(CodexBindings),
    /// Given neither.
    Unnamed,
}

impl Harness {
    /// A binding view named makes the server a Codex one, whatever FlowId
    /// it may have inherited by accident.
    pub fn at_start(flow_id: Option<String>, codex_bindings: Option<String>) -> Self {
        match (
            codex_bindings,
            flow_id.filter(|flow_id| !flow_id.is_empty()),
        ) {
            (Some(path), _) => Self::Codex(CodexBindings {
                path: PathBuf::from(path),
            }),
            (None, Some(flow_id)) => Self::Claude(FlowId(flow_id)),
            (None, None) => Self::Unnamed,
        }
    }

    /// The FlowId of one tools/call.
    pub fn flow_id(&self, meta: &Value) -> Result<FlowId, CallerRefusal> {
        let thread = meta.get("threadId");
        match (self, thread) {
            (Self::Codex(bindings), Some(thread)) => bindings.flow_id(
                thread
                    .as_str()
                    .ok_or(CallerRefusal::CodexThreadUnreadable)?,
            ),
            (Self::Codex(_), None) => Err(CallerRefusal::CodexThreadUnnamed),
            (Self::Claude(_), Some(_)) => Err(CallerRefusal::CodexBindingsUnnamed),
            (Self::Claude(flow_id), None) => Ok(flow_id.clone()),
            (Self::Unnamed, _) => Err(CallerRefusal::Unnamed),
        }
    }
}

/// The Codex binding view: a JSON array of `[native thread id, FlowId]`
/// pairs, read again on every call.
pub struct CodexBindings {
    path: PathBuf,
}

impl CodexBindings {
    /// The FlowId of the one pair whose thread id is exactly this one.
    fn flow_id(&self, thread: &str) -> Result<FlowId, CallerRefusal> {
        if !Path::is_absolute(&self.path) {
            return Err(CallerRefusal::CodexBindingsUnreadable);
        }
        let text = std::fs::read_to_string(&self.path)
            .map_err(|_| CallerRefusal::CodexBindingsUnreadable)?;
        let pairs = serde_json::from_str::<Vec<(String, String)>>(&text)
            .map_err(|_| CallerRefusal::CodexBindingsUnreadable)?;
        let mut bound = pairs
            .into_iter()
            .filter(|(native, _)| native == thread)
            .map(|(_, flow_id)| flow_id);
        match (bound.next(), bound.next()) {
            (Some(flow_id), None) if !flow_id.is_empty() => Ok(FlowId(flow_id)),
            (Some(_), None) => Err(CallerRefusal::CodexBindingsUnreadable),
            (None, _) => Err(CallerRefusal::CodexThreadUnbound),
            (Some(_), Some(_)) => Err(CallerRefusal::CodexThreadAmbiguous),
        }
    }
}

/// A call whose thread is not known; nothing of it reaches the Nexus.
#[derive(Debug, PartialEq, Eq)]
pub enum CallerRefusal {
    /// The harness gave no FlowId.
    Unnamed,
    /// A call to a Codex server names no thread.
    CodexThreadUnnamed,
    /// The call's threadId is not a string.
    CodexThreadUnreadable,
    /// No Codex binding view was named to this server.
    CodexBindingsUnnamed,
    /// The Codex binding view is not an absolute path to readable pairs.
    CodexBindingsUnreadable,
    /// No pair binds the call's thread.
    CodexThreadUnbound,
    /// More than one pair binds the call's thread.
    CodexThreadAmbiguous,
}

impl CallerRefusal {
    pub fn text(&self) -> String {
        let reason = match self {
            Self::Unnamed => "Unnamed: the harness gave no FlowId",
            Self::CodexThreadUnnamed => {
                "CodexThreadUnnamed: the call to this Codex server names no thread"
            }
            Self::CodexThreadUnreadable => {
                "CodexThreadUnreadable: the call's threadId is not a string"
            }
            Self::CodexBindingsUnnamed => {
                "CodexBindingsUnnamed: no Codex binding view was named to this server"
            }
            Self::CodexBindingsUnreadable => {
                "CodexBindingsUnreadable: the Codex binding view could not be read"
            }
            Self::CodexThreadUnbound => "CodexThreadUnbound: no binding names this thread",
            Self::CodexThreadAmbiguous => {
                "CodexThreadAmbiguous: more than one binding names this thread"
            }
        };
        format!("CallerRefused.{reason}; nothing was sent")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const THREAD: &str = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";

    /// A binding view written to a file of its own, removed when dropped.
    struct View(PathBuf);

    impl Drop for View {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    /// A Codex server whose binding view holds this text.
    fn codex(text: &str) -> (View, Harness) {
        static SEQUENCE: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "flow-mcp-bindings-{}-{}.json",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, text).unwrap();
        let harness = Harness::at_start(
            Some("33b43c".into()),
            Some(path.to_str().unwrap().to_owned()),
        );
        (View(path), harness)
    }

    #[test]
    fn the_flow_id_given_at_start_is_sent_whole() {
        let harness = Harness::at_start(Some("33b43c".into()), None);
        assert_eq!(
            harness.flow_id(&json!({ "claudecode/toolUseId": "t" })),
            Ok(FlowId("33b43c".into()))
        );
    }

    #[test]
    fn a_lengthened_flow_id_is_never_shortened() {
        let harness = Harness::at_start(Some("33b43cb".into()), None);
        assert_eq!(harness.flow_id(&json!({})), Ok(FlowId("33b43cb".into())));
    }

    #[test]
    fn a_server_given_no_flow_id_refuses() {
        assert_eq!(
            Harness::at_start(None, None).flow_id(&json!({})),
            Err(CallerRefusal::Unnamed)
        );
        assert_eq!(
            Harness::at_start(Some(String::new()), None).flow_id(&json!({})),
            Err(CallerRefusal::Unnamed)
        );
    }

    #[test]
    fn a_codex_thread_is_named_by_its_one_exact_binding() {
        let (_view, harness) = codex(&format!(
            r#"[["{THREAD}","3e4f5a1"],["019ad2f1-0000","aaaaaa"]]"#
        ));
        assert_eq!(
            harness.flow_id(&json!({ "threadId": THREAD })),
            Ok(FlowId("3e4f5a1".into()))
        );
    }

    #[test]
    fn a_claude_server_refuses_a_codex_thread() {
        let harness = Harness::at_start(Some("33b43c".into()), None);
        assert_eq!(
            harness.flow_id(&json!({ "threadId": THREAD })),
            Err(CallerRefusal::CodexBindingsUnnamed)
        );
    }

    #[test]
    fn a_codex_thread_matches_only_exactly() {
        let prefix = &THREAD[..20];
        let (_view, harness) = codex(&format!(
            r#"[["{prefix}","3e4f5a"],["{}","bbbbbb"]]"#,
            THREAD.to_uppercase()
        ));
        assert_eq!(
            harness.flow_id(&json!({ "threadId": THREAD })),
            Err(CallerRefusal::CodexThreadUnbound)
        );
    }

    #[test]
    fn a_codex_thread_bound_twice_is_refused() {
        let (_view, harness) = codex(&format!(r#"[["{THREAD}","3e4f5a"],["{THREAD}","3e4f5a"]]"#));
        assert_eq!(
            harness.flow_id(&json!({ "threadId": THREAD })),
            Err(CallerRefusal::CodexThreadAmbiguous)
        );
    }

    #[test]
    fn an_unreadable_binding_view_is_refused() {
        let call = json!({ "threadId": THREAD });
        assert_eq!(
            codex("not json").1.flow_id(&call),
            Err(CallerRefusal::CodexBindingsUnreadable)
        );
        assert_eq!(
            codex(r#"[["a","b","c"]]"#).1.flow_id(&call),
            Err(CallerRefusal::CodexBindingsUnreadable)
        );
        let missing = Harness::at_start(None, Some("/nonexistent/flow-mcp-bindings.json".into()));
        assert_eq!(
            missing.flow_id(&call),
            Err(CallerRefusal::CodexBindingsUnreadable)
        );
        let relative = Harness::at_start(None, Some("bindings.json".into()));
        assert_eq!(
            relative.flow_id(&call),
            Err(CallerRefusal::CodexBindingsUnreadable)
        );
    }

    #[test]
    fn a_codex_server_never_falls_back_to_an_inherited_flow_id() {
        let (_view, harness) = codex(&format!(r#"[["{THREAD}","3e4f5a"]]"#));
        assert_eq!(
            harness.flow_id(&json!({})),
            Err(CallerRefusal::CodexThreadUnnamed)
        );
    }

    #[test]
    fn a_non_string_thread_is_refused() {
        let (_view, harness) = codex("[]");
        assert_eq!(
            harness.flow_id(&json!({ "threadId": 7 })),
            Err(CallerRefusal::CodexThreadUnreadable)
        );
    }
}
