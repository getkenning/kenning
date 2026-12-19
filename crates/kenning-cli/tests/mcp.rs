//! `ken mcp`: a scripted MCP session over stdio.

use std::path::PathBuf;

use assert_cmd::Command;
use serde_json::{Value, json};

const BINANCE: &str = "0x28C6c06298d514Db089934071355E5743bf21d60";
/// Same first 6 and last 4 characters as `BINANCE`.
const LOOKALIKE: &str = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60";
const ROUTER: &str = "0x68b3465833fb72A70ecDF485E0e4C7bD8665Fc45";
const BITCOIN: &str = "bc1q85xw6lu0q98jxuql5deskkcy49jjafnp2sdtp8";

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ken-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Home(dir)
    }

    fn ken(&self, args: &[&str]) -> Command {
        let mut c = Command::cargo_bin("ken").unwrap();
        c.arg("--home").arg(&self.0).args(args).env("NO_COLOR", "1");
        c
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn tool(id: u64, name: &str, arguments: Value) -> Value {
    request(id, "tools/call", json!({"name": name, "arguments": arguments}))
}

/// Send the messages, one per line, and return the responses by id.
fn session(h: &Home, messages: &[Value]) -> Vec<Value> {
    let input: String = messages.iter().map(|m| format!("{m}\n")).collect();
    let out = h
        .ken(&["mcp"])
        .write_stdin(input)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn mcp_session_checks_addresses_read_only() {
    let h = Home::new("session");
    h.ken(&["add", BINANCE, "Binance"]).assert().success();

    let messages = [
        request(
            1,
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "0"},
            }),
        ),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        request(2, "tools/list", json!({})),
        tool(3, "check_address", json!({"address": LOOKALIKE})),
        tool(4, "check_address", json!({"address": BINANCE})),
        tool(5, "find_addresses", json!({"text": format!("router {ROUTER}\nsend to {LOOKALIKE}")})),
        tool(6, "compare_addresses", json!({"a": BINANCE, "b": LOOKALIKE})),
        tool(7, "list_book", json!({})),
        tool(8, "list_book", json!({"chain": "solana"})),
        tool(9, "check_address", json!({"address": BITCOIN})),
        tool(10, "check_address", json!({"address": BITCOIN})),
        tool(11, "check_address", json!({"address": "TR7NHqjeKQxGTCi8q8ZY4pL8otSzgjLj6u"})),
        tool(12, "add_address", json!({"address": LOOKALIKE, "label": "Binance"})),
        request(13, "ping", json!({})),
        request(14, "resources/list", json!({})),
    ];
    let r = session(&h, &messages);

    // Every request answered in order; the notification was not.
    let ids: Vec<u64> = r.iter().map(|v| v["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, (1..=14).collect::<Vec<_>>());
    assert!(r.iter().all(|v| v["jsonrpc"] == "2.0"));

    let init = &r[0]["result"];
    assert_eq!(init["protocolVersion"], "2025-06-18");
    assert_eq!(init["serverInfo"]["name"], "kenning");
    assert!(init["capabilities"]["tools"].is_object());

    // Exactly the four tools, all read-only, each with an object schema.
    let tools = r[1]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["check_address", "find_addresses", "compare_addresses", "list_book"]
    );
    for t in tools {
        assert_eq!(t["annotations"]["readOnlyHint"], true);
        assert_eq!(t["annotations"]["destructiveHint"], false);
        assert_eq!(t["inputSchema"]["type"], "object");
        assert!(!t["description"].as_str().unwrap().is_empty());
    }

    let lookalike = &r[2]["result"];
    assert_eq!(lookalike["isError"], Value::Null);
    assert_eq!(lookalike["structuredContent"]["state"], "lookalike");
    assert_eq!(lookalike["structuredContent"]["lookalike"]["similarity"]["same_prefix"], 6);
    assert_eq!(lookalike["structuredContent"]["lookalike"]["similarity"]["same_suffix"], 4);
    let text = lookalike["content"][0]["text"].as_str().unwrap();
    assert_eq!(lookalike["content"][0]["type"], "text");
    assert!(text.contains("Do not send"), "{text}");
    assert!(text.contains(BINANCE), "{text}");

    let mine = &r[3]["result"]["structuredContent"];
    assert_eq!(mine["state"], "mine");
    assert_eq!(mine["label"], "Binance");

    let found = &r[4]["result"]["structuredContent"];
    let addresses = found["addresses"].as_array().unwrap();
    assert_eq!(addresses.len(), 2);
    assert_eq!(addresses[0]["state"], "public");
    assert_eq!(addresses[1]["state"], "lookalike");
    assert_eq!(found["worst"], "lookalike");

    let diff = &r[5]["result"]["structuredContent"];
    assert_eq!(diff["same"], false);
    assert_eq!(diff["similarity"]["same_prefix"], 6);
    assert!(diff["a"].is_array() && diff["b"].is_array());
    assert!(r[5]["result"]["content"][0]["text"].as_str().unwrap().contains("Different addresses"));

    let books = r[6]["result"]["structuredContent"]["books"].as_array().unwrap();
    assert_eq!(books[0]["entries"][0]["label"], "Binance");
    let solana = &r[7]["result"]["structuredContent"]["books"][0]["entries"];
    assert_eq!(solana.as_array().unwrap().len(), 0);

    // Checking does not record history: a new address stays new.
    assert_eq!(r[8]["result"]["structuredContent"]["state"], "new");
    assert_eq!(r[9]["result"]["structuredContent"]["state"], "new");

    // A bad checksum is a tool error the agent can read.
    assert_eq!(r[10]["result"]["isError"], true);
    assert!(r[10]["result"]["content"][0]["text"].as_str().unwrap().contains("checksum"));

    // There is no tool that writes.
    assert_eq!(r[11]["error"]["code"], -32602);

    assert_eq!(r[12]["result"], json!({}));
    assert_eq!(r[13]["error"]["code"], -32601);

    // The book is unchanged.
    h.ken(&[LOOKALIKE]).assert().code(20);
}

#[test]
fn mcp_rejects_malformed_messages() {
    let h = Home::new("malformed");
    let input = "not json\n[1, 2]\n{\"jsonrpc\":\"2.0\",\"id\":1}\n\n";
    let out = h
        .ken(&["mcp"])
        .write_stdin(input)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let r: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(r.len(), 3);
    assert_eq!(r[0]["error"]["code"], -32700);
    assert_eq!(r[1]["error"]["code"], -32600);
    assert_eq!(r[2]["error"]["code"], -32600);
    assert_eq!(r[2]["id"], 1);
}

#[test]
fn mcp_sees_book_changes_during_a_session() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    let h = Home::new("live");
    let mut child = std::process::Command::new(assert_cmd::cargo::cargo_bin("ken"))
        .arg("--home")
        .arg(&h.0)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |message: Value| -> Value {
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };

    let before = ask(tool(1, "check_address", json!({"address": BINANCE})));
    assert_ne!(before["result"]["structuredContent"]["state"], "mine");
    let empty = ask(tool(2, "list_book", json!({})));
    assert_eq!(empty["result"]["content"][0]["text"], "The book has no entries.");

    // The user adds the address in Kenning while the agent session runs.
    h.ken(&["add", BINANCE, "My Binance"]).assert().success();
    let after = ask(tool(3, "check_address", json!({"address": BINANCE})));
    assert_eq!(after["result"]["structuredContent"]["state"], "mine");
    assert_eq!(after["result"]["structuredContent"]["label"], "My Binance");

    drop(stdin);
    assert!(child.wait().unwrap().success());
}
