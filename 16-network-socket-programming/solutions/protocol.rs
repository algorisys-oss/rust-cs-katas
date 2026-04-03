/// # Key-Value Protocol Kata -- Solution
///
/// A simple text-based wire protocol for a key-value store.

use kata_harness::run_tests;

#[derive(Debug, PartialEq)]
enum Request {
    Get(String),
    Set(String, String),
    Delete(String),
}

#[derive(Debug, PartialEq)]
enum Response {
    Ok(Option<String>),
    Err(String),
}

fn encode_request(cmd: &str, key: &str, value: Option<&str>) -> String {
    match value {
        Some(v) => format!("{} {} {}\n", cmd, key, v),
        None => format!("{} {}\n", cmd, key),
    }
}

fn decode_request(raw: &str) -> Option<Request> {
    let trimmed = raw.trim();
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }
    match parts[0] {
        "GET" if parts.len() == 2 => Some(Request::Get(parts[1].to_string())),
        "SET" if parts.len() >= 3 => {
            let value = parts[2..].join(" ");
            Some(Request::Set(parts[1].to_string(), value))
        }
        "DELETE" if parts.len() == 2 => Some(Request::Delete(parts[1].to_string())),
        _ => None,
    }
}

fn encode_response(ok: bool, data: Option<&str>) -> String {
    if ok {
        match data {
            Some(d) => format!("+OK {}\n", d),
            None => "+OK\n".to_string(),
        }
    } else {
        match data {
            Some(d) => format!("-ERR {}\n", d),
            None => "-ERR\n".to_string(),
        }
    }
}

fn decode_response(raw: &str) -> Response {
    let trimmed = raw.trim();
    if trimmed.starts_with("+OK") {
        let rest = trimmed.strip_prefix("+OK").unwrap().trim();
        if rest.is_empty() {
            Response::Ok(None)
        } else {
            Response::Ok(Some(rest.to_string()))
        }
    } else if trimmed.starts_with("-ERR") {
        let rest = trimmed.strip_prefix("-ERR").unwrap().trim();
        Response::Err(rest.to_string())
    } else {
        Response::Err("unknown response format".to_string())
    }
}

run_tests! {
    "Key-Value Protocol",

    "encode GET request" => {
        assert_eq!(encode_request("GET", "mykey", None), "GET mykey\n");
    },

    "encode SET request" => {
        assert_eq!(
            encode_request("SET", "mykey", Some("myvalue")),
            "SET mykey myvalue\n"
        );
    },

    "encode DELETE request" => {
        assert_eq!(encode_request("DELETE", "mykey", None), "DELETE mykey\n");
    },

    "decode GET request" => {
        assert_eq!(decode_request("GET mykey\n"), Some(Request::Get("mykey".into())));
    },

    "decode SET request" => {
        assert_eq!(
            decode_request("SET mykey myvalue\n"),
            Some(Request::Set("mykey".into(), "myvalue".into()))
        );
    },

    "decode DELETE request" => {
        assert_eq!(
            decode_request("DELETE mykey\n"),
            Some(Request::Delete("mykey".into()))
        );
    },

    "decode malformed request returns None" => {
        assert_eq!(decode_request("BADCMD\n"), None);
        assert_eq!(decode_request(""), None);
    },

    "encode OK response with data" => {
        assert_eq!(encode_response(true, Some("hello")), "+OK hello\n");
    },

    "encode OK response without data" => {
        assert_eq!(encode_response(true, None), "+OK\n");
    },

    "decode response" => {
        assert_eq!(
            decode_response("+OK hello\n"),
            Response::Ok(Some("hello".into()))
        );
        assert_eq!(decode_response("+OK\n"), Response::Ok(None));
        assert_eq!(
            decode_response("-ERR not found\n"),
            Response::Err("not found".into())
        );
    },
}
