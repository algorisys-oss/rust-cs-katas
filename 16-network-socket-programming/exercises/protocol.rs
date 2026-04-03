/// # Key-Value Protocol Kata
///
/// Design a simple text-based protocol for a key-value store.
/// This is how real network services communicate -- by agreeing on a
/// message format (protocol) that both sides understand.
///
/// ## Protocol format:
///
/// Requests:
/// - `GET key\n`
/// - `SET key value\n`
/// - `DELETE key\n`
///
/// Responses:
/// - `+OK\n` or `+OK data\n` (success)
/// - `-ERR message\n` (error)
///
/// ## Types to define:
///
/// - `enum Request { Get(String), Set(String, String), Delete(String) }`
/// - `enum Response { Ok(Option<String>), Err(String) }`
///
/// ## Functions to implement:
///
/// - `encode_request(cmd: &str, key: &str, value: Option<&str>) -> String`
/// - `decode_request(raw: &str) -> Option<Request>`
/// - `encode_response(ok: bool, data: Option<&str>) -> String`
/// - `decode_response(raw: &str) -> Response`
///
/// ## Hints:
/// - Use `split_whitespace()` to break apart request lines
/// - For SET, everything after the key is the value
/// - Responses start with `+` for OK or `-` for error
/// - Remember to include the trailing `\n` in encoded messages
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Protocol types ---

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

/// Encode a request into the wire format.
/// cmd is "GET", "SET", or "DELETE". value is only used for SET.
fn encode_request(_cmd: &str, _key: &str, _value: Option<&str>) -> String {
    // TODO: format the request string
    // "GET key\n" or "SET key value\n" or "DELETE key\n"
    todo!()
}

/// Decode a raw request string into a Request enum.
/// Returns None if the request is malformed.
fn decode_request(_raw: &str) -> Option<Request> {
    // TODO: split on whitespace, match the first word to determine variant
    // GET needs 1 arg (key), SET needs 2+ (key, value), DELETE needs 1 (key)
    todo!()
}

/// Encode a response into the wire format.
/// ok=true -> "+OK\n" or "+OK data\n"
/// ok=false -> "-ERR data\n"
fn encode_response(_ok: bool, _data: Option<&str>) -> String {
    // TODO: format the response string with + or - prefix
    todo!()
}

/// Decode a raw response string into a Response enum.
fn decode_response(_raw: &str) -> Response {
    // TODO: check first character for + or -
    // Parse the rest as data
    todo!()
}

// --- Tests ---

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
