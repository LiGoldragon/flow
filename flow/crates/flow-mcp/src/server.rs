//! The MCP side: newline-delimited JSON-RPC on stdio, one tool.

use crate::{
    identity::Harness,
    nexus::{NexusCall, Reply},
};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

const PROTOCOL_VERSION: &str = "2025-06-18";
const LINE_CAPACITY: usize = 1024 * 1024;

/// The tools this server offers, each one Nexus socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Flow,
    FlowMeta,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Self::Flow => "flow",
            Self::FlowMeta => "flow_meta",
        }
    }

    pub fn server_name(self) -> &'static str {
        match self {
            Self::Flow => "flow-mcp",
            Self::FlowMeta => "flow-meta-mcp",
        }
    }

    fn catalog(self) -> Value {
        let (description, example) = match self {
            Self::Flow => (
                "Send one request to the Flow Nexus, written as the datom the flow command takes, and read its reply. The sender is never written: the harness names the calling thread.",
                "One Flow Input datom, e.g. Send.{ { Direction System } Notice.«The fix is landed.» }; a recipient is a faculty, written { Role Domain }",
            ),
            Self::FlowMeta => (
                "Send one request to the Flow Nexus's meta Signal, written as the datom the flow-meta command takes, and read its reply. The sender is never written: the harness names the calling thread.",
                "One Flow meta Input datom, e.g. Configuration",
            ),
        };
        json!({ "tools": [{
            "name": self.name(),
            "description": description,
            "inputSchema": {
                "type": "object",
                "properties": { "request": { "type": "string", "description": example } },
                "required": ["request"],
                "additionalProperties": false
            }
        }]})
    }
}

pub struct Server<'a> {
    pub tool: Tool,
    pub nexus: &'a dyn NexusCall,
    pub harness: Harness,
    initialized: bool,
}

/// One tools/call's outcome, as the model reads it.
struct ToolResult {
    text: String,
    is_error: bool,
}

impl ToolResult {
    fn value(self) -> Value {
        json!({ "content": [{ "type": "text", "text": self.text }], "isError": self.is_error })
    }
}

impl<'a> Server<'a> {
    pub fn new(tool: Tool, nexus: &'a dyn NexusCall, harness: Harness) -> Self {
        Self {
            tool,
            nexus,
            harness,
            initialized: false,
        }
    }

    fn error(id: Value, code: i64, message: &str) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
    }

    /// Answers one JSON-RPC message; a notification has no answer.
    pub fn answer(&mut self, message: &Value) -> Option<Value> {
        let method = message.get("method").and_then(Value::as_str);
        let id = message.get("id").cloned()?;
        if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Some(Self::error(id, -32600, "Invalid Request"));
        }
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            Some("initialize") => {
                self.initialized = true;
                json!({
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": self.tool.server_name(), "version": env!("CARGO_PKG_VERSION") }
                })
            }
            Some("ping") => json!({}),
            _ if !self.initialized => {
                return Some(Self::error(id, -32002, "MCP initialization is incomplete"));
            }
            Some("tools/list") => self.tool.catalog(),
            Some("tools/call") => match self.call(&params) {
                Ok(result) => result.value(),
                Err((code, text)) => return Some(Self::error(id, code, &text)),
            },
            _ => return Some(Self::error(id, -32601, "Method not found")),
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn call(&self, params: &Value) -> Result<ToolResult, (i64, String)> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if name != self.tool.name() {
            return Err((-32602, format!("unknown tool {name}")));
        }
        let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
        let request = match arguments.as_object() {
            Some(object) if object.len() == 1 => object.get("request").and_then(Value::as_str),
            _ => None,
        }
        .ok_or((
            -32602,
            "the one argument is request, a datom string".to_owned(),
        ))?;
        let meta = params.get("_meta").cloned().unwrap_or(Value::Null);
        let flow_id = match self.harness.flow_id(&meta) {
            Ok(flow_id) => flow_id,
            Err(refusal) => {
                eprintln!("{}: refused: {}", self.tool.server_name(), refusal.text());
                return Ok(ToolResult {
                    text: refusal.text(),
                    is_error: true,
                });
            }
        };
        let reply = self.nexus.call(flow_id.clone(), request.to_owned());
        eprintln!(
            "{}: from {} -> {reply:?}",
            self.tool.server_name(),
            flow_id.0
        );
        Ok(match reply {
            Reply::Answered(text) => ToolResult {
                text,
                is_error: false,
            },
            Reply::Unsent(text) => ToolResult {
                text: format!("Unsent: {text}"),
                is_error: true,
            },
            Reply::Uncertain(text) => ToolResult {
                text: format!("Uncertain: {text}"),
                is_error: true,
            },
        })
    }

    /// Serves until the harness closes stdin.
    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let answer = if line.len() > LINE_CAPACITY {
                Some(Self::error(Value::Null, -32600, "message exceeds 1 MiB"))
            } else {
                match serde_json::from_str::<Value>(&line) {
                    Ok(message) => self.answer(&message),
                    Err(_) => Some(Self::error(Value::Null, -32700, "Parse error")),
                }
            };
            if let Some(answer) = answer {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::FlowId;
    use std::cell::RefCell;

    struct Recording(RefCell<Vec<(FlowId, String)>>);
    impl NexusCall for Recording {
        fn call(&self, flow_id: FlowId, request: String) -> Reply {
            self.0.borrow_mut().push((flow_id, request));
            Reply::Answered("Sent.k7ph".into())
        }
    }

    fn session(started: Option<&str>, lines: &[Value]) -> (Vec<Value>, Vec<(FlowId, String)>) {
        let nexus = Recording(RefCell::new(vec![]));
        let harness = Harness::at_start(started.map(str::to_owned), None);
        let mut server = Server::new(Tool::Flow, &nexus, harness);
        let input = lines
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let mut output = vec![];
        server.serve(input.as_bytes(), &mut output).unwrap();
        let answers = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        (answers, nexus.0.into_inner())
    }

    fn initialize() -> Vec<Value> {
        vec![
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        ]
    }

    const GIVEN_FLOW_ID: &str = "33b43c";

    #[test]
    fn a_claude_call_reaches_the_nexus_with_its_flow_id() {
        let mut lines = initialize();
        lines.push(json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
            "name":"flow","arguments":{"request":"Queues"},"_meta":{"claudecode/toolUseId":"toolu_1"}}}));
        let (answers, calls) = session(Some(GIVEN_FLOW_ID), &lines);
        assert_eq!(calls, vec![(FlowId("33b43c".into()), "Queues".into())]);
        assert_eq!(answers[1]["result"]["content"][0]["text"], "Sent.k7ph");
        assert_eq!(answers[1]["result"]["isError"], false);
    }

    #[test]
    fn a_codex_call_never_reaches_the_nexus() {
        let mut lines = initialize();
        lines.push(
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
            "name":"flow","arguments":{"request":"Queues"},
            "_meta":{"threadId":"019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7"}}}),
        );
        let (answers, calls) = session(Some(GIVEN_FLOW_ID), &lines);
        assert!(calls.is_empty());
        assert_eq!(answers[1]["result"]["isError"], true);
    }

    #[test]
    fn an_unnamed_call_never_reaches_the_nexus() {
        let mut lines = initialize();
        lines.push(
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
            "name":"flow","arguments":{"request":"Queues"}}}),
        );
        let (answers, calls) = session(None, &lines);
        assert!(calls.is_empty());
        assert_eq!(answers[1]["result"]["isError"], true);
    }

    #[test]
    fn a_sender_argument_is_refused() {
        let mut lines = initialize();
        lines.push(
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{
            "name":"flow","arguments":{"request":"Queues","threadId":"forged"}}}),
        );
        let (answers, calls) = session(Some(GIVEN_FLOW_ID), &lines);
        assert!(calls.is_empty());
        assert_eq!(answers[1]["error"]["code"], -32602);
    }

    #[test]
    fn the_one_tool_is_listed_after_initialization_only() {
        let (answers, _) = session(
            Some(GIVEN_FLOW_ID),
            &[json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})],
        );
        assert_eq!(answers[0]["error"]["code"], -32002);
        let mut lines = initialize();
        lines.push(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}));
        let (answers, _) = session(Some(GIVEN_FLOW_ID), &lines);
        assert_eq!(answers[1]["result"]["tools"].as_array().unwrap().len(), 1);
        assert_eq!(answers[1]["result"]["tools"][0]["name"], "flow");
    }
}
