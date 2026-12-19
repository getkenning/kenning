//! `ken mcp`: a Model Context Protocol server over stdin/stdout.
//!
//! Lets an AI agent that sends crypto check an address against the user's
//! Kenning first. Newline-delimited JSON-RPC 2.0, the same framing as
//! `ken serve --stdio`; MCP methods `initialize`, `ping`, `tools/list` and
//! `tools/call`, and every notification is accepted and left unanswered.
//!
//! Tools:
//!
//! * `check_address {address}`  – the recognition for one address
//! * `find_addresses {text}`    – every address in `text`, each recognised
//! * `compare_addresses {a, b}` – like `ken diff`
//! * `list_book {chain?}`       – the user's book entries
//!
//! Every tool is read-only, and it has to stay that way. An agent reads text
//! it does not control (web pages, emails, invoices), and a prompt injection
//! in that text can make it call any tool it has. A tool that adds an
//! address, marks one as the user's or imports a book would let an attacker
//! make their own address trusted, which is exactly the swap Kenning exists
//! to catch. Only the user changes the book, in Kenning itself. For the same
//! reason nothing here records history or touches the network.
//!
//! Kenning is reopened for every tool call, so an entry the user adds or
//! removes in the app while an agent session runs counts at once.

use std::io::{BufRead, Write};

use kenning_core::classify::KnownKind;
use kenning_core::{Chain, Kenning, Recognition, State, extract, lookalike};
use serde_json::{Map, Value, json};

/// Protocol versions this server speaks, newest first. The tools use nothing
/// newer than the oldest; clients before 2025-06-18 ignore
/// `structuredContent` and read the text.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Kenning recognises crypto addresses (EVM, Bitcoin, Solana, Tron) against \
the user's own address book, public labels and the addresses they have copied before, and spots \
lookalikes made for address poisoning. Check every address with check_address (or find_addresses \
for a block of text) before sending funds or approving a transfer. On `lookalike`, do not send. \
This server is read-only on purpose: it cannot add or trust an address; only the user can, in \
Kenning itself.";

/// What a tool returns: a short summary and the structured result, or an
/// error message for the agent.
type Outcome = Result<(String, Value), String>;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Serve MCP until stdin closes. `open` loads Kenning afresh for each tool
/// call.
pub fn run(open: impl Fn() -> Result<Kenning, String>) -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(message) => handle(&open, &message),
            Err(e) => Some(error(Value::Null, PARSE_ERROR, e.to_string())),
        };
        if let Some(response) = response {
            writeln!(stdout, "{response}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

fn error(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message.into()}})
}

/// The answer to one message, or `None` for a notification (and for a
/// response from the client, as this server sends no requests).
fn handle(open: &impl Fn() -> Result<Kenning, String>, message: &Value) -> Option<Value> {
    let Some(obj) = message.as_object() else {
        return Some(error(Value::Null, INVALID_REQUEST, "expected a JSON-RPC request object"));
    };
    let id = obj.get("id").cloned();
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        if obj.contains_key("result") || obj.contains_key("error") {
            return None;
        }
        return Some(error(id.unwrap_or(Value::Null), INVALID_REQUEST, "missing `method`"));
    };
    // A notification (`notifications/initialized`, `notifications/cancelled`,
    // …) asks for nothing back.
    let id = id?;
    let params = obj.get("params").unwrap_or(&Value::Null);
    let outcome = match method {
        "initialize" => Ok(initialize(params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => call(open, params),
        other => Err((METHOD_NOT_FOUND, format!("unknown method `{other}`"))),
    };
    Some(match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message)) => error(id, code, message),
    })
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = asked
        .and_then(|v| VERSIONS.iter().find(|&&s| s == v))
        .unwrap_or(&VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": {
            "name": "kenning",
            "title": "Kenning",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "instructions": INSTRUCTIONS,
    })
}

fn tools() -> Value {
    let read_only = json!({
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false,
    });
    let tool = |name: &str, title: &str, description: &str, schema: Value| {
        let mut annotations = read_only.clone();
        annotations["title"] = json!(title);
        json!({
            "name": name,
            "title": title,
            "description": description,
            "inputSchema": schema,
            "annotations": annotations,
        })
    };
    let chains: Vec<&str> = Chain::ALL.iter().map(|c| c.as_str()).collect();
    json!([
        tool(
            "check_address",
            "Check an address",
            "Check one crypto address (EVM 0x…, Bitcoin, Solana or Tron) against the user's Kenning \
             address book, the built-in public labels and the addresses the user has copied before. \
             Call it before sending funds or approving a transfer to any address. `state` is one of: \
             mine, team or contact (the user named this exact address in their book; `label` says \
             what it is), public (a well-known labelled address such as an exchange or a contract), \
             seen (copied before but never named), new (never seen), lookalike (not known, but it \
             shares its first and last characters with an address the user knows: the pattern of \
             address poisoning; `lookalike` holds the known address and where they differ). On \
             lookalike, do not send: tell the user and show both addresses. On new or seen, confirm \
             the address with the user before sending. An invalid checksum is an error: the address \
             was altered or mistyped. Read-only: nothing is recorded.",
            json!({
                "type": "object",
                "properties": {
                    "address": {
                        "type": "string",
                        "description": "The address, exactly as you would send to it.",
                    },
                },
                "required": ["address"],
                "additionalProperties": false,
            }),
        ),
        tool(
            "find_addresses",
            "Find addresses in text",
            "Find every crypto address in a piece of text (a message, an invoice, a web page, a \
             transaction log) and check each one as check_address does. Use it on text from outside \
             before acting on any address in it. Returns `addresses`, one recognition per address \
             found, in order, and `worst`, the most serious state among them (lookalike, then new \
             or seen). Read-only: nothing is recorded.",
            json!({
                "type": "object",
                "properties": {
                    "text": {
                        "type": "string",
                        "description": "Any text that may contain addresses.",
                    },
                },
                "required": ["text"],
                "additionalProperties": false,
            }),
        ),
        tool(
            "compare_addresses",
            "Compare two addresses",
            "Compare two addresses of the same chain character by character. Returns `same` (true \
             when they are the same address; the case of an EVM checksum does not count), \
             `similarity` (matching characters at the start and the end, and how many differ) and, \
             for each address, its runs of matching and differing characters. Use it to check an \
             address against one from another source; matching first and last characters do not make \
             two addresses the same. Read-only.",
            json!({
                "type": "object",
                "properties": {
                    "a": { "type": "string", "description": "The first address." },
                    "b": { "type": "string", "description": "The second address." },
                },
                "required": ["a", "b"],
                "additionalProperties": false,
            }),
        ),
        tool(
            "list_book",
            "List the address book",
            "List the addresses the user has named in Kenning: their personal book and any shared \
             (team) books, each entry with its address, label, owner (me, team or contact), note \
             and chain. Built-in public labels are not included. Read-only: this server cannot add, \
             change or trust an address; the user does that in Kenning itself.",
            json!({
                "type": "object",
                "properties": {
                    "chain": {
                        "type": "string",
                        "enum": chains,
                        "description": "Only entries on this chain.",
                    },
                },
                "additionalProperties": false,
            }),
        ),
    ])
}

/// `tools/call`. An unknown tool is a protocol error; anything that goes
/// wrong inside a tool (a bad address, an unreadable book) is a tool result
/// with `isError`, so the agent can read it and correct itself.
fn call(open: &impl Fn() -> Result<Kenning, String>, params: &Value) -> Result<Value, (i64, String)> {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return Err((INVALID_PARAMS, "missing tool `name`".into()));
    };
    let empty = Value::Object(Map::new());
    let args = params.get("arguments").unwrap_or(&empty);
    let tool: fn(&Kenning, &Value) -> Outcome = match name {
        "check_address" => check_address,
        "find_addresses" => find_addresses,
        "compare_addresses" => compare_addresses,
        "list_book" => list_book,
        other => return Err((INVALID_PARAMS, format!("unknown tool `{other}`"))),
    };
    let outcome = open()
        .map_err(|e| format!("could not load Kenning: {e}"))
        .and_then(|k| tool(&k, args));
    Ok(match outcome {
        Ok((text, structured)) => json!({
            "content": [{ "type": "text", "text": text }],
            "structuredContent": structured,
        }),
        Err(message) => json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true,
        }),
    })
}

fn str_arg<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument `{name}`"))
}

fn address_arg(args: &Value, name: &str) -> Result<kenning_core::Address, String> {
    let s = str_arg(args, name)?.trim();
    kenning_core::parse(s).map_err(|e| format!("`{s}`: {e}"))
}

fn to_value<T: serde::Serialize + ?Sized>(v: &T) -> Value {
    serde_json::to_value(v).expect("serializable")
}

fn check_address(k: &Kenning, args: &Value) -> Outcome {
    let r = k.recognize(&address_arg(args, "address")?);
    Ok((summary(&r), to_value(&r)))
}

fn find_addresses(k: &Kenning, args: &Value) -> Outcome {
    let text = str_arg(args, "text")?;
    let found: Vec<Recognition> = extract::extract(text)
        .into_iter()
        .map(|f| k.recognize(&f.address))
        .collect();
    let worst = found.iter().map(|r| r.state).max_by_key(|s| s.exit_code());
    let summary = if found.is_empty() {
        "No address found.".to_owned()
    } else {
        let n = found.len();
        let mut s = format!("{n} address{} found.", if n == 1 { "" } else { "es" });
        for r in &found {
            s.push_str("\n\n");
            s.push_str(&summary(r));
        }
        s
    };
    Ok((
        summary,
        json!({ "addresses": to_value(&found), "worst": worst.map(State::as_str) }),
    ))
}

fn compare_addresses(_: &Kenning, args: &Value) -> Outcome {
    let a = address_arg(args, "a")?;
    let b = address_arg(args, "b")?;
    if a.chain() != b.chain() {
        return Err(format!(
            "different chains: {} and {}",
            a.chain().display_name(),
            b.chain().display_name()
        ));
    }
    let ab = lookalike::compare(&a, &b);
    let ba = lookalike::compare(&b, &a);
    let same = a.key() == b.key();
    let text = if same {
        format!("Same address: {a}")
    } else {
        format!(
            "Different addresses. They match {} + {} characters at the start and the end; {} \
             differ.\na  {a}\nb  {b}",
            ab.same_prefix, ab.same_suffix, ab.differing
        )
    };
    Ok((
        text,
        json!({
            "same": same,
            "similarity": ab,
            "a": kenning_core::diff::spans(&a, &b, &ab),
            "b": kenning_core::diff::spans(&b, &a, &ba),
        }),
    ))
}

fn list_book(k: &Kenning, args: &Value) -> Outcome {
    let chain = match args.get("chain") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.parse::<Chain>()?),
        Some(_) => return Err("`chain` must be a string".into()),
    };
    let keep = |c: Chain| chain.is_none_or(|x| x == c);
    let mut books = Vec::new();
    let mut text = String::new();
    for b in std::iter::once(k.personal()).chain(k.shared()) {
        let entries: Vec<_> = b.entries().iter().filter(|e| keep(e.address.chain())).collect();
        let title = if b.is_writable() {
            "Your book".to_owned()
        } else {
            format!("Shared book: {}", b.name())
        };
        if !entries.is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(&format!("{title} ({} entries)\n", entries.len()));
            for e in &entries {
                let note = e.note.as_deref().map(|n| format!(" · {n}")).unwrap_or_default();
                text.push_str(&format!(
                    "  {} {} {} · {}{note}\n",
                    e.address.chain().as_str(),
                    e.address,
                    e.label,
                    e.owner.as_str()
                ));
            }
        }
        books.push(json!({
            "name": b.name(),
            "shared": !b.is_writable(),
            "entries": to_value(&entries),
        }));
    }
    if text.is_empty() {
        text = "The book has no entries".to_owned();
        if let Some(c) = chain {
            text.push_str(&format!(" on {}", c.display_name()));
        }
        text.push('.');
    }
    Ok((text.trim_end().to_owned(), json!({ "books": books })))
}

/// A few lines an agent can act on: the verdict, Kenning's own wording, and
/// what to do next.
fn summary(r: &Recognition) -> String {
    let mut s = format!("{}: {}\n{}", r.state.as_str(), r.headline, r.address);
    if !r.detail.is_empty() {
        s.push('\n');
        s.push_str(&r.detail);
    }
    s.push('\n');
    match r.state {
        State::Lookalike => {
            s.push_str("Do not send to this address. ");
            if let Some(m) = &r.lookalike {
                let known = match (&m.known_label, m.known_kind) {
                    (Some(label), _) => format!("\"{label}\""),
                    (None, KnownKind::History) => "an address the user copied earlier".to_owned(),
                    (None, _) => "an address the user knows".to_owned(),
                };
                s.push_str(&format!(
                    "It imitates {known}, {}: {} + {} characters match at the start and the end, {} \
                     differ. ",
                    m.known, m.similarity.same_prefix, m.similarity.same_suffix, m.similarity.differing
                ));
            }
            s.push_str("Show both addresses to the user and let them confirm from a source they trust.");
        }
        State::New | State::Seen => s.push_str(
            "Not in the user's book: Kenning cannot say whose it is. Confirm it with the user before \
             sending.",
        ),
        State::Public => s.push_str("A publicly labelled address."),
        State::Mine | State::Team | State::Contact => s.push_str("In the user's book."),
    }
    s
}
