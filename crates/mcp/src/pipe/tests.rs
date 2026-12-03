use std::os::unix::net::UnixListener;

use super::*;
use crate::listen;

fn ask(line: &str) -> Option<Value> {
    reply(line, &mut |call| json!({ "forwarded": call }))
}

#[test]
fn initialize_keeps_a_known_version_and_names_the_server() {
    let answer = ask(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    );
    let result = &answer.unwrap_or_default()["result"];

    assert_eq!(result["protocolVersion"], "2024-11-05");
    assert_eq!(result["serverInfo"]["name"], SERVER_NAME);
    assert!(result["capabilities"]["tools"].is_object());
}

#[test]
fn an_unknown_version_gets_the_newest() {
    let answer = ask(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
    );

    assert_eq!(
        answer.unwrap_or_default()["result"]["protocolVersion"],
        PROTOCOL_VERSIONS[0]
    );
}

#[test]
fn a_notification_and_a_clients_answer_get_no_answer() {
    let notification = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert_eq!(ask(notification), None);
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":9,"result":{}}"#), None);
}

#[test]
fn the_tool_list_names_the_overview() {
    let answer = ask(r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#).unwrap_or_default();

    assert_eq!(answer["id"], "a");
    assert_eq!(answer["result"]["tools"][0]["name"], "overview");
}

#[test]
fn a_tool_call_goes_to_the_window() {
    let answer =
        ask(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"script"}}"#);

    assert_eq!(
        answer.unwrap_or_default()["result"]["forwarded"]["name"],
        "script"
    );
}

#[test]
fn an_unknown_method_and_broken_json_are_errors() {
    let unknown = ask(r#"{"jsonrpc":"2.0","id":3,"method":"resources/list"}"#).unwrap_or_default();
    assert_eq!(unknown["error"]["code"], METHOD_NOT_FOUND);

    let tool =
        ask(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"teleport"}}"#);
    assert_eq!(tool.unwrap_or_default()["error"]["code"], INVALID_PARAMS);

    let broken = ask("{not json").unwrap_or_default();
    assert_eq!(broken["error"]["code"], PARSE_ERROR);
}

#[test]
fn without_a_window_the_call_says_so() {
    let gone = std::env::temp_dir().join(format!("klappe-no-window-{}", std::process::id()));
    let answer = ask_window(Some(&gone), &json!({ "name": "script" }));

    assert_eq!(answer["isError"], true);
    assert_eq!(answer["content"][0]["text"], NOT_OPEN);
}

/// A window without a project: the call crosses the socket and comes back failed.
#[test]
fn a_call_crosses_the_socket() {
    let dir = std::env::temp_dir().join(format!("klappe-pipe-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("mcp.sock");
    let listener: Result<UnixListener, _> = listen(&path);
    assert!(listener.is_ok(), "{listener:?}");
    let Ok(listener) = listener else {
        return;
    };
    std::thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let mut line = String::new();
        let _ = BufReader::new(&stream).read_line(&mut line);
        let _ = writeln!(&stream, "{}", crate::answer(None, &line).reply(None));
    });

    let answer = ask_window(Some(&path), &json!({ "name": "script" }));
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(answer["isError"], true);
    assert!(answer["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .contains("No project"));
}
