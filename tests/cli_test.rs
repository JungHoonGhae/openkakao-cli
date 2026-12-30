use assert_cmd::Command;
use predicates::prelude::*;

fn cmd() -> Command {
    #[allow(deprecated)]
    Command::cargo_bin("openkakao-cli").unwrap()
}

#[test]
fn help_exits_zero() {
    cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("OpenKakao Rust CLI"));
}

#[test]
fn help_lists_expected_subcommands() {
    let output = cmd().arg("--help").output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);

    for subcmd in &[
        "auth",
        "chats",
        "read",
        "send",
        "watch",
        "doctor",
        "members",
        "delete",
        "mark-read",
        "safe-send",
        "ax-capture",
    ] {
        assert!(
            stdout.contains(subcmd),
            "--help output should list '{}' subcommand",
            subcmd
        );
    }
}

#[test]
fn version_prints_correct_version() {
    let version = env!("CARGO_PKG_VERSION");
    cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(version));
}

#[test]
fn invalid_subcommand_exits_nonzero() {
    cmd()
        .arg("nonexistent-command")
        .assert()
        .failure()
        .stderr(predicate::str::contains("unrecognized subcommand"));
}

#[test]
fn send_without_args_fails() {
    cmd().arg("send").assert().failure().stderr(
        predicate::str::contains("required arguments").or(predicate::str::contains("Usage")),
    );
}

#[test]
fn read_without_chat_id_fails() {
    cmd().arg("read").assert().failure().stderr(
        predicate::str::contains("required arguments").or(predicate::str::contains("Usage")),
    );
}

#[test]
fn json_flag_is_global() {
    // --json should be accepted before any subcommand
    // doctor doesn't require credentials for basic checks
    cmd().args(["--json", "--help"]).assert().success();
}

#[test]
fn no_color_flag_is_global() {
    cmd().args(["--no-color", "--help"]).assert().success();
}

#[test]
fn watch_accepts_capture_flag() {
    cmd()
        .args(["watch", "--capture", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("capture"));
}

#[test]
fn probe_accepts_capture_pushes_flag() {
    cmd()
        .args(["probe", "PING", "--capture-pushes", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("capture-pushes"));
}

#[test]
fn delete_help_works() {
    cmd()
        .args(["delete", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Delete a message"));
}

#[test]
fn delete_without_args_fails() {
    cmd().arg("delete").assert().failure().stderr(
        predicate::str::contains("required arguments").or(predicate::str::contains("Usage")),
    );
}

#[test]
fn mark_read_help_works() {
    cmd()
        .args(["mark-read", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Mark messages as read"));
}

#[test]
fn mark_read_without_args_fails() {
    cmd().arg("mark-read").assert().failure().stderr(
        predicate::str::contains("required arguments").or(predicate::str::contains("Usage")),
    );
}

#[test]
fn doctor_json_outputs_valid_json() {
    let home = tempfile::tempdir().unwrap();
    let xdg_config = home.path().join(".config");
    let xdg_state = home.path().join(".local/state");
    let xdg_data = home.path().join(".local/share");
    let output = cmd()
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", &xdg_config)
        .env("XDG_STATE_HOME", &xdg_state)
        .env("XDG_DATA_HOME", &xdg_data)
        .env("OPENKAKAO_SKIP_LIVE_AX", "1")
        .args(["--json", "doctor"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "default doctor --json should preserve exit 0 for backward compatibility"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("doctor --json output should be valid JSON");
    assert!(
        parsed.get("ok").and_then(|v| v.as_bool()).is_some(),
        "doctor --json output should have boolean 'ok' key"
    );
    assert!(
        parsed.get("checks").is_some(),
        "doctor --json output should have 'checks' key"
    );
    let checks = parsed["checks"]
        .as_array()
        .expect("doctor --json 'checks' should be an array");
    let rest_check = checks
        .iter()
        .find(|c| c["check"] == "REST API token")
        .expect("default doctor should include REST API token check");
    assert_eq!(rest_check["status"], "warn");
    assert!(
        rest_check["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("skipped (legacy)"),
        "doctor must skip legacy REST verify_token() when credentials.json is absent: {rest_check}"
    );
}

#[test]
fn doctor_strict_exits_one_with_single_json_document_when_check_fails() {
    let home = tempfile::tempdir().unwrap();
    let xdg_config = home.path().join(".config");
    let xdg_state = home.path().join(".local/state");
    let xdg_data = home.path().join(".local/share");
    let output = cmd()
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", &xdg_config)
        .env("XDG_STATE_HOME", &xdg_state)
        .env("XDG_DATA_HOME", &xdg_data)
        .env("OPENKAKAO_SKIP_LIVE_AX", "1")
        .args(["--json", "doctor", "--strict"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "doctor --strict should exit 1 when any check fails (e.g. missing Cache.db in temp HOME)"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("doctor --json --strict must emit a single valid JSON object on stdout");
    assert_eq!(parsed["ok"], serde_json::json!(false));
    assert!(parsed["checks"].is_array());
}

#[test]
fn doctor_ax_only_skips_legacy_server_and_db_checks() {
    let home = tempfile::tempdir().unwrap();
    let xdg_config = home.path().join(".config");
    let xdg_state = home.path().join(".local/state");
    let xdg_data = home.path().join(".local/share");
    let output = cmd()
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", &xdg_config)
        .env("XDG_STATE_HOME", &xdg_state)
        .env("XDG_DATA_HOME", &xdg_data)
        .env("OPENKAKAO_SKIP_LIVE_AX", "1")
        .args(["--json", "doctor", "--ax-only"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "doctor --ax-only without --strict should exit 0"
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("doctor --ax-only --json should be JSON");
    assert_eq!(parsed["ax_only"], serde_json::json!(true));
    let checks = parsed["checks"].as_array().unwrap();
    let names: Vec<&str> = checks.iter().filter_map(|c| c["check"].as_str()).collect();
    assert!(names.contains(&"Legacy server/DB checks"));
    assert!(names.contains(&"Notification access (notif-watch)"));
    assert!(!names.contains(&"Cache.db"));
    assert!(!names.contains(&"Saved credentials"));
    assert!(!names.contains(&"REST API token"));
    assert!(!names.contains(&"Local DB (SQLCipher)"));
}

#[test]
fn auth_status_json_outputs_valid_json() {
    let home = tempfile::tempdir().unwrap();
    let output = cmd()
        .env("HOME", home.path())
        .args(["--json", "auth-status"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("auth-status --json output should be valid JSON");
    assert!(
        parsed.get("consecutive_failures").is_some(),
        "auth-status --json output should have 'consecutive_failures' key"
    );
    assert!(
        parsed.get("path").is_some(),
        "auth-status --json output should have 'path' key"
    );
}

#[test]
fn cache_stats_json_outputs_valid_json() {
    let home = tempfile::tempdir().unwrap();
    let output = cmd()
        .env("HOME", home.path())
        .args(["--json", "cache-stats"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("cache-stats --json output should be valid JSON");
    assert!(
        parsed.get("total_messages").is_some(),
        "cache-stats --json output should have 'total_messages' key"
    );
    assert!(
        parsed.get("chats").is_some(),
        "cache-stats --json output should have 'chats' key"
    );
    assert!(
        parsed["chats"].is_array(),
        "cache-stats --json 'chats' should be an array"
    );
}

#[test]
fn safe_send_propose_and_list_are_local_only() {
    let home = tempfile::tempdir().unwrap();
    let output = cmd()
        .env("HOME", home.path())
        .args([
            "--json",
            "--no-prefix",
            "safe-send",
            "propose",
            "허용된 방",
            "검토할 답장",
            "--reply-chat-id",
            "42",
            "--reply-log-id",
            "99",
            "--idempotency-key",
            "reply:42:99:policy-v1",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "safe-send propose failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let proposed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(proposed["state"], "proposed");
    assert_eq!(proposed["chat_name"], "허용된 방");
    assert_eq!(proposed["message"], "검토할 답장");
    assert_eq!(proposed["reply_to"], serde_json::json!([42, 99]));
    assert_eq!(proposed["approval_code"].as_str().unwrap().len(), 12);

    let listed = cmd()
        .env("HOME", home.path())
        .args(["--json", "safe-send", "list"])
        .output()
        .unwrap();
    assert!(listed.status.success());
    let active: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(active.as_array().unwrap().len(), 1);
    assert_eq!(active[0]["intent_id"], proposed["intent_id"]);

    cmd()
        .env("HOME", home.path())
        .args([
            "--unattended",
            "safe-send",
            "approve",
            proposed["intent_id"].as_str().unwrap(),
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("no unattended bypass"));
}

fn write_png(path: &std::path::Path) {
    // 1x1 RGBA PNG; only the magic bytes matter for validation, but keep it a
    // real image so the fixture stays honest.
    let png = [
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89,
    ];
    std::fs::write(path, png).unwrap();
}

#[test]
fn local_send_photo_dry_run_emits_json_with_canonicalized_path() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("vacation.png");
    write_png(&photo);
    let link = dir.path().join("latest-link.png");
    std::os::unix::fs::symlink(&photo, &link).unwrap();

    let output = cmd()
        .env("HOME", dir.path())
        .args([
            "--json",
            "local-send-photo",
            "Kim Chiang",
            link.to_str().unwrap(),
            "--dry-run",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "dry-run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["dry_run"], serde_json::json!(true));
    assert_eq!(parsed["action"], "local_send_photo");
    assert_eq!(parsed["chat_name"], "Kim Chiang");
    // The symlink must be reported as its canonical target, not the link path.
    assert_eq!(
        parsed["file"].as_str().unwrap(),
        photo.canonicalize().unwrap().to_str().unwrap()
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Would AX-send photo"),
        "dry-run summary should go to stderr so stdout stays pure JSON"
    );
}

#[test]
fn local_send_photo_dry_run_rejects_spoofed_and_missing_files() {
    let dir = tempfile::tempdir().unwrap();
    let spoofed = dir.path().join("photo.jpg");
    std::fs::write(&spoofed, b"just text wearing a .jpg extension").unwrap();

    cmd()
        .env("HOME", dir.path())
        .args(["local-send-photo", "Kim Chiang"])
        .arg(&spoofed)
        .args(["--dry-run"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "unsupported or invalid photo data",
        ));

    let missing = dir.path().join("missing.png");
    cmd()
        .env("HOME", dir.path())
        .args(["local-send-photo", "Kim Chiang"])
        .arg(&missing)
        .args(["--dry-run"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("photo does not exist"));
}

#[test]
fn local_send_photo_flags_unlisted_chats_and_stops_at_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let config_dir = home.path().join(".config").join("openkakao");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(
        config_dir.join("config.toml"),
        "[safety]\nallow_ax_send = true\nallowed_send_chats = [\"Family\"]\n",
    )
    .unwrap();
    let photo = home.path().join("vacation.png");
    write_png(&photo);

    // Not allowlisted: flagged as needing device-owner authentication, and a
    // declined confirmation still never reaches AX automation.
    cmd()
        .env("HOME", home.path())
        .args(["local-send-photo", "Kim Chiang"])
        .arg(&photo)
        .write_stdin("n\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("Cancelled."))
        .stderr(predicate::str::contains(
            "NOT in [safety] allowed_send_chats",
        ));

    // Allowlisted but declined at the confirmation prompt: cancel cleanly
    // without ever reaching AX automation (safe on any runner OS).
    std::fs::write(
        config_dir.join("config.toml"),
        "[safety]\nallow_ax_send = true\nallowed_send_chats = [\"Kim Chiang\"]\n",
    )
    .unwrap();
    cmd()
        .env("HOME", home.path())
        .args(["local-send-photo", "Kim Chiang"])
        .arg(&photo)
        .write_stdin("n\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("Cancelled."))
        .stderr(predicate::str::contains("Direct AX photo send review"));
}

const SIGNATURE: &str = "⌞ₛₑₙₜ ᵥᵢₐ ₒₚₑₙₖₐₖₐₒ";
const WATERMARK: &str = "\u{200B}\u{2063}\u{200B}";

/// A temporary HOME whose openkakao config is `config`.
fn home_with_config(config: &str) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let config_dir = home.path().join(".config").join("openkakao");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("config.toml"), config).unwrap();
    home
}

/// Stdout of a successful `--json` run, parsed.
fn json_run(home: &tempfile::TempDir, args: &[&str]) -> serde_json::Value {
    let output = cmd()
        .env("HOME", home.path())
        .arg("--json")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn no_signature_chats_drops_only_the_signature_for_the_exact_name_only() {
    let home = home_with_config("[send]\nno_signature_chats = [\"Example Room\"]\n");
    let listed = json_run(&home, &["local-send", "Example Room", "hello", "--dry-run"]);
    assert_eq!(listed["message"], format!("hello{WATERMARK}"));
    assert_eq!(listed["signature"], false);
    assert_eq!(listed["watermark"], true);
    assert_eq!(listed["signature_reason"], "no_signature_chats");

    for other in [
        "Example Room 2",
        "Example",
        "example room",
        " Example Room",
        "Other Room",
    ] {
        let sent = json_run(&home, &["local-send", other, "hello", "--dry-run"]);
        assert_eq!(
            sent["message"],
            format!("hello\n\n{SIGNATURE}{WATERMARK}"),
            "{other:?}"
        );
        assert_eq!(sent["signature"], true);
        assert_eq!(sent["watermark"], true);
        assert_eq!(sent["signature_reason"], "default");
    }
}

#[test]
fn no_prefix_wins_with_and_without_no_signature_chats() {
    for config in ["", "[send]\nno_signature_chats = [\"Example Room\"]\n"] {
        let home = home_with_config(config);
        for chat in ["Example Room", "Other Room"] {
            let sent = json_run(
                &home,
                &["--no-prefix", "local-send", chat, "hello", "--dry-run"],
            );
            assert_eq!(sent["message"], "hello");
            assert_eq!(sent["signature_reason"], "no_prefix_flag");
        }
    }
}

#[test]
fn existing_send_settings_keep_working_without_no_signature_chats() {
    for (config, message, reason) in [
        ("", format!("hello\n\n{SIGNATURE}{WATERMARK}"), "default"),
        (
            "[send]\ndefault_prefix = false\n",
            format!("hello{WATERMARK}"),
            "global_signature_off",
        ),
        (
            "[send]\nsignature = \"\"\nwatermark = false\n",
            "hello".to_string(),
            "global_signature_off",
        ),
        (
            "[send]\nsignature = \"-- bot\"\nwatermark = false\n",
            "hello\n\n-- bot".to_string(),
            "default",
        ),
    ] {
        let home = home_with_config(config);
        let sent = json_run(&home, &["local-send", "Example Room", "hello", "--dry-run"]);
        assert_eq!(sent["message"], message, "{config:?}");
        assert_eq!(sent["signature_reason"], reason, "{config:?}");
    }
}

#[test]
fn no_signature_chats_covers_replies_and_proposals() {
    let home = home_with_config(
        "[safety]\nallow_ax_send = true\n[send]\nno_signature_chats = [\"Example Room\"]\n",
    );
    for (chat, signed) in [("Example Room", false), ("Other Room", true)] {
        let intent = json_run(&home, &["safe-send", "propose", chat, "hello"]);
        let expected = if signed {
            format!("hello\n\n{SIGNATURE}{WATERMARK}")
        } else {
            format!("hello{WATERMARK}")
        };
        assert_eq!(intent["message"], expected);

        // Declined at the review, so it never reaches AX automation.
        let review = cmd()
            .env("HOME", home.path())
            .args(["local-reply", chat, "hello", "--to-last"])
            .write_stdin("n\n")
            .assert()
            .success()
            .stdout(predicate::str::contains("Cancelled."));
        let stderr = String::from_utf8_lossy(&review.get_output().stderr).to_string();
        assert_eq!(
            stderr.contains(&format!("text:   \"hello{WATERMARK}\"\n")),
            !signed,
            "{stderr}"
        );
        assert_eq!(stderr.contains(SIGNATURE), signed, "{stderr}");
    }
}

#[test]
fn a_chat_id_send_says_no_signature_chats_cannot_apply() {
    let note = "matches chat names, not chat ids";
    let home = home_with_config("[send]\nno_signature_chats = [\"Example Room\"]\n");
    let send = |home: &tempfile::TempDir, args: &[&str]| {
        cmd()
            .env("HOME", home.path())
            .args(args)
            .args(["send", "123", "hello", "--dry-run", "--json"])
            .assert()
            .success()
    };
    send(&home, &[])
        .stdout(predicate::str::contains(SIGNATURE))
        .stderr(predicate::str::contains(note));
    send(&home, &["--no-prefix"]).stderr(predicate::str::contains(note).not());
    send(&home_with_config(""), &[]).stderr(predicate::str::contains(note).not());
    // Only the watermark is added, which the list would keep anyway.
    let off =
        home_with_config("[send]\nsignature = \"\"\nno_signature_chats = [\"Example Room\"]\n");
    send(&off, &[])
        .stderr(predicate::str::contains(note).not())
        .stderr(predicate::str::contains("signature: no, watermark: yes"));
}

#[test]
fn an_empty_signature_turns_it_off_in_every_chat() {
    // The watermark has its own switch; listing a chat gives the same text.
    for (config, expected) in [
        ("signature = \"\"\n", format!("hello{WATERMARK}")),
        ("signature = \"\"\nwatermark = false\n", "hello".to_string()),
    ] {
        let home = home_with_config(&format!(
            "[send]\n{config}no_signature_chats = [\"Example Room\"]\n"
        ));
        for args in [
            ["local-send", "Other Room", "hello", "--dry-run"],
            ["send", "123", "hello", "--dry-run"],
        ] {
            let sent = json_run(&home, &args);
            assert_eq!(sent["message"], expected);
            assert_eq!(sent["signature"], false);
            assert_eq!(sent["signature_reason"], "global_signature_off");
        }
        let listed = json_run(&home, &["local-send", "Example Room", "hello", "--dry-run"]);
        assert_eq!(listed["message"], expected);
        assert_eq!(listed["signature_reason"], "no_signature_chats");
    }
}
