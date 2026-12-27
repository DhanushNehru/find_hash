use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_find_hash"))
        .args(args)
        .output()
        .expect("find_hash should start")
}

#[test]
fn no_match_exits_one_in_text_and_json_modes() {
    let output = run(&["not-a-hash!"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("No matches found."));

    let output = run(&["not-a-hash!", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["input"], "not-a-hash!");
    assert_eq!(json["hashes"], serde_json::json!([]));
}

#[test]
fn a_matching_hash_exits_successfully() {
    let output = run(&["e3b98a4da31a127d4bde6e43033f66ba274cab0eb7eb1c70ec41402bf6273cf8", "--json"]);
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(!json["hashes"].as_array().unwrap().is_empty());
}
