use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sm_modules::SuperiorMacEngine;
use std::io::{BufRead, Write};
use std::path::Path;

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

pub fn mcp_tools_manifest() -> Value {
    json!({
        "tools": [
            {
                "name": "superiormac_status",
                "description": "Returns all 24 SuperiorMac modules (enabled/disabled) plus live macOS CPU, memory, disk, and uptime metrics.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "superiormac_battery",
                "description": "Returns real AppleSmartBattery telemetry (charge %, wattage, cycles, health, temp) and connected Bluetooth accessory batteries.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "superiormac_ai_usage",
                "description": "Returns local offline usage statistics for Claude Code, OpenAI Codex, Gemini, and Cursor on this Mac.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "superiormac_clipboard_search",
                "description": "Searches SuperiorMac's local SQLite clipboard history (password-manager items are never stored).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Optional substring query" },
                        "limit": { "type": "integer", "default": 20 }
                    }
                }
            },
            {
                "name": "superiormac_disk_scan",
                "description": "Scans safe macOS and developer cache folders (Xcode, Homebrew, npm, Cargo, pip, Caches) to estimate reclaimable space.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "superiormac_list_windows",
                "description": "Lists currently running macOS GUI applications and their window positions/sizes.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "superiormac_list_actions",
                "description": "Lists runnable SuperiorMac actions (timers, window snapping, keep-awake, shield, dark mode, media, notifications).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Optional filter keyword" }
                    }
                }
            },
            {
                "name": "superiormac_run_action",
                "description": "Executes a SuperiorMac action by ID. Destructive actions require mcp.allow_destructive_actions=true in config.toml.",
                "inputSchema": {
                    "type": "object",
                    "required": ["action_id"],
                    "properties": {
                        "action_id": { "type": "string" }
                    }
                }
            },
            {
                "name": "superiormac_color_contrast",
                "description": "Parses a hex color into RGB/HSL/OKLCH and checks WCAG 2.1 AA/AAA contrast against a background hex color.",
                "inputSchema": {
                    "type": "object",
                    "required": ["fg"],
                    "properties": {
                        "fg": { "type": "string", "description": "Foreground hex color, e.g. #007AFF" },
                        "bg": { "type": "string", "default": "#FFFFFF", "description": "Background hex color" }
                    }
                }
            },
            {
                "name": "superiormac_convert_file",
                "description": "Converts an image, archive, video, or audio file locally (webp, png, jpg, zst, zip, mp4, gif, mp3, flac).",
                "inputSchema": {
                    "type": "object",
                    "required": ["input_path", "target_format"],
                    "properties": {
                        "input_path": { "type": "string" },
                        "target_format": { "type": "string" }
                    }
                }
            },
            {
                "name": "superiormac_ocr",
                "description": "Extracts text from a local image using 100% offline Apple Vision OCR.",
                "inputSchema": {
                    "type": "object",
                    "required": ["image_path"],
                    "properties": {
                        "image_path": { "type": "string" }
                    }
                }
            }
        ]
    })
}

pub fn handle_jsonrpc_line(engine: &SuperiorMacEngine, line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let req: JsonRpcRequest = match serde_json::from_str(trimmed) {
        Ok(r) => r,
        Err(e) => {
            let resp = JsonRpcResponse {
                jsonrpc: "2.0",
                id: Value::Null,
                result: None,
                error: Some(json!({ "code": -32700, "message": format!("Parse error: {}", e) })),
            };
            return serde_json::to_string(&resp).ok();
        }
    };

    // Notifications (no id) require no response
    let id = req.id?;

    let (result, error) = match req.method.as_str() {
        "initialize" => (
            Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "superiormac",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })),
            None,
        ),
        "ping" => (Some(json!({})), None),
        "tools/list" => (Some(mcp_tools_manifest()), None),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let args = req
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match dispatch_tool(engine, name, &args) {
                Ok(payload) => (
                    Some(json!({
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                        }]
                    })),
                    None,
                ),
                Err(e) => (
                    Some(json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": e.to_string() }]
                    })),
                    None,
                ),
            }
        }
        other => (
            None,
            Some(json!({ "code": -32601, "message": format!("Method not found: {}", other) })),
        ),
    };

    let resp = JsonRpcResponse {
        jsonrpc: "2.0",
        id,
        result,
        error,
    };
    serde_json::to_string(&resp).ok()
}

fn dispatch_tool(engine: &SuperiorMacEngine, name: &str, args: &Value) -> Result<Value> {
    match name {
        "superiormac_status" => Ok(json!({
            "system": engine.system_snapshot(),
            "modules": engine.list_modules(),
        })),
        "superiormac_battery" => Ok(json!({
            "battery": engine.battery_status()?,
            "accessories": engine.accessory_batteries(),
        })),
        "superiormac_ai_usage" => Ok(serde_json::to_value(engine.ai_usage_report())?),
        "superiormac_clipboard_search" => {
            let q = args.get("query").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            Ok(serde_json::to_value(engine.storage.list_clipboard(q, limit)?)?)
        }
        "superiormac_disk_scan" => Ok(serde_json::to_value(
            sm_modules::disk_cleanup::scan_cleanup_categories(),
        )?),
        "superiormac_list_windows" => Ok(serde_json::to_value(engine.list_windows())?),
        "superiormac_list_actions" => {
            let q = args.get("query").and_then(|v| v.as_str());
            Ok(serde_json::to_value(engine.list_actions(q))?)
        }
        "superiormac_run_action" => {
            let action_id = args
                .get("action_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing action_id"))?;
            let is_destructive = engine
                .list_actions(None)
                .iter()
                .find(|a| a.id == action_id)
                .map(|a| a.destructive)
                .unwrap_or(false);
            if is_destructive && !engine.get_config().mcp.allow_destructive_actions {
                anyhow::bail!(
                    "Action '{}' is destructive and blocked by mcp.allow_destructive_actions=false",
                    action_id
                );
            }
            let message = engine.run_action(action_id)?;
            Ok(json!({ "ok": true, "message": message }))
        }
        "superiormac_color_contrast" => {
            let fg = args
                .get("fg")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing fg hex"))?;
            let bg = args.get("bg").and_then(|v| v.as_str()).unwrap_or("#FFFFFF");
            let parsed = sm_modules::screen_tools::parse_hex_color(fg)?;
            let contrast = sm_modules::screen_tools::wcag_contrast(fg, bg)?;
            Ok(json!({ "color": parsed, "contrast": contrast }))
        }
        "superiormac_convert_file" => {
            let input = args
                .get("input_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing input_path"))?;
            let fmt = args
                .get("target_format")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing target_format"))?;
            let res = sm_modules::file_converter::convert_file(Path::new(input), fmt, None)?;
            Ok(serde_json::to_value(res)?)
        }
        "superiormac_ocr" => {
            let path = args
                .get("image_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Missing image_path"))?;
            let text = engine.ocr_file(Path::new(path), &[])?;
            Ok(json!({ "text": text }))
        }
        other => anyhow::bail!("Unknown MCP tool: {}", other),
    }
}

/// Runs the stdio JSON-RPC 2.0 MCP server loop until EOF.
pub fn serve_stdio(engine: &SuperiorMacEngine) -> Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if let Some(reply) = handle_jsonrpc_line(engine, &line) {
            writeln!(stdout, "{}", reply)?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Returns the JSON snippet to add SuperiorMac as an MCP server for Claude, Codex, or Cursor.
pub fn client_config_snippet(binary_path: &str) -> Value {
    json!({
        "mcpServers": {
            "superiormac": {
                "command": binary_path,
                "args": ["mcp", "serve"]
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_tools_list() {
        let engine = SuperiorMacEngine::init_ephemeral().unwrap();
        let init_reply = handle_jsonrpc_line(
            &engine,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        )
        .unwrap();
        let v: Value = serde_json::from_str(&init_reply).unwrap();
        assert_eq!(v["result"]["serverInfo"]["name"], "superiormac");

        let list_reply = handle_jsonrpc_line(
            &engine,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        )
        .unwrap();
        let v2: Value = serde_json::from_str(&list_reply).unwrap();
        assert!(v2["result"]["tools"].as_array().unwrap().len() >= 10);

        let contrast_reply = handle_jsonrpc_line(
            &engine,
            r##"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"superiormac_color_contrast","arguments":{"fg":"#000000","bg":"#FFFFFF"}}}"##,
        )
        .unwrap();
        assert!(contrast_reply.contains("21"));
    }
}
