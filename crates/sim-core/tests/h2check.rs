//! h2check.rs — the h2 full-state walk sanity tool from the h2 work: it
//! compared the JS and Rust canonical walks on hand-captured /tmp state
//! dumps (ephemeral — when absent this skips; the committed fixtures exercise the same walk continuously).
#![recursion_limit = "2048"]
// h2check only uses the walk; the rest of common stays dead in this crate
#[allow(dead_code)]
mod common;
#[test]
fn h2_real_protocol() {
    // A one-shot sanity tool from the h2 work: it compared the JS and Rust canonical walks on hand-captured /tmp state dumps.  Those files are ephemeral — when absent, skip: the committed replay + trace fixtures exercise the same walk continuously (the JS walkState and the Rust walk_state must agree bit for bit, and every trace tick asserts it).
    let mut any = false;
    for f in ["/tmp/js_state.json", "/tmp/rs_state2.json"] {
        let raw = match std::fs::read_to_string(f) {
            Ok(raw) => raw,
            Err(_) => continue,
        };
        any = true;
        let j: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let v = if j.get("before").is_some() {
            &j["before"]
        } else {
            &j
        };
        println!(
            "{} {}",
            f.rsplit('/').next().unwrap(),
            common::walk_state(0xcbf29ce484222325, v)
        );
    }
    if !any {
        eprintln!(
            "h2 sanity skipped: /tmp state dumps absent — continuous coverage lives in the replay/trace fixtures"
        );
    }
}
