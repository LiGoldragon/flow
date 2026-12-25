//! A flow's MCP server: one tool, which takes a flow datom, sends it to the
//! Nexus in Signal and gives back the answer's datom. JSON-RPC 2.0, one
//! message to a line.

use std::io::{self, BufRead, Write};

use flow_emission::Written;
use serde_json::{Value, json};
use shared_translator::decode;
use signal_flow::Input;
use translator_serving::{Budgeting, ValidTextBudget};

use crate::generated::Tool;
use crate::own::{Own, Reaching};

const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;

pub trait ToolReading: Sized {
    fn read(text: &str) -> Result<Self, String>;
}

impl ToolReading for Tool {
    fn read(text: &str) -> Result<Self, String> {
        decode(text, &mut ValidTextBudget::MAXIMUM.budget()).map_err(|error| format!("{error:?}"))
    }
}

pub struct ToolServer {
    pub tool: Tool,
    pub own: Own,
}

pub trait Serving {
    /// Answers each request on a line of its own, until the input ends.
    fn serve(&self, input: impl BufRead, output: impl Write) -> io::Result<()>;
}

impl Serving for ToolServer {
    fn serve(&self, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
        for line in input.lines() {
            if let Some(answer) = self.answered(&line?) {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
        Ok(())
    }
}

trait Answering {
    /// The answer to one line. A message without an id is not answered.
    fn answered(&self, line: &str) -> Option<Value>;

    fn listing(&self) -> Value;

    /// The Nexus's answer to a request, or why there is none.
    fn called(&self, request: &str) -> Result<String, String>;
}

impl Answering for ToolServer {
    fn answered(&self, line: &str) -> Option<Value> {
        let message: Value = match serde_json::from_str(line) {
            Ok(message) => message,
            Err(error) => {
                let fault = json!({ "code": PARSE_ERROR, "message": error.to_string() });
                return Some(json!({ "jsonrpc": "2.0", "id": null, "error": fault }));
            }
        };
        let id = message.get("id")?;
        let parameters = &message["params"];
        let result = match message["method"].as_str().unwrap_or_default() {
            "initialize" => json!({
                "protocolVersion": parameters["protocolVersion"],
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": self.tool.tool_name.0,
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": [self.listing()] }),
            "tools/call" => {
                let request = parameters["arguments"]["request"].as_str();
                let answer = self.called(request.unwrap_or_default());
                let failed = answer.is_err();
                let text = answer.unwrap_or_else(|reason| reason);
                json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
            }
            method => {
                let fault = json!({ "code": METHOD_NOT_FOUND, "message": method });
                return Some(json!({ "jsonrpc": "2.0", "id": id, "error": fault }));
            }
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn listing(&self) -> Value {
        json!({
            "name": self.tool.tool_name.0,
            "description": self.tool.tool_description.0,
            "inputSchema": {
                "type": "object",
                "properties": {
                    "request": {
                        "type": "string",
                        "description": self.tool.request_description.0
                    }
                },
                "required": ["request"],
                "additionalProperties": false
            }
        })
    }

    fn called(&self, request: &str) -> Result<String, String> {
        let input: Input = decode(request, &mut ValidTextBudget::MAXIMUM.budget())
            .map_err(|error| format!("{error:?}"))?;
        let output = self.own.ask(input).map_err(|error| error.to_string())?;
        Ok(output.written())
    }
}
