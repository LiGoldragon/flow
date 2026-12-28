//! A flow's MCP server: one tool, which gives the translator the text of a
//! request and gives back the text it answers. JSON-RPC 2.0, one message to a
//! line.

use std::io::{self, BufRead, Write};

use flow_emission::tuning::Tool;
use serde_json::{Value, json};
use signal_flow::Output;
use translator::Worded;

use crate::own::{OwnSocket, Reaching};

const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;

pub struct ToolServer {
    pub tool: Tool,
    pub own: OwnSocket,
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
                let answer = self.own.answered(request.unwrap_or_default());
                let text = answer.unwrap_or_else(|error| error.to_string());
                // Else a model takes what could not be read for done.
                let failed = Output::read(&text).is_err();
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
}
