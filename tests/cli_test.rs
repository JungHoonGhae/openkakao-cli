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
        .stdout(predicate::str::contains("through the official macOS app"));
}

#[test]
fn help_lists_expected_subcommands() {
    let output = cmd().arg("--help").output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);

    for subcmd in &[
        "ax-chats",
        "ax-read",
        "local-send",
        "notif-watch",
        "doctor",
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
fn json_flag_is_global() {
    // --json should be accepted before any subcommand
    cmd().args(["--json", "--help"]).assert().success();
}

#[test]
fn no_color_flag_is_global() {
    cmd().args(["--no-color", "--help"]).assert().success();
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
    // Nothing here reads KakaoTalk's database or a saved server login.
    for check in checks {
        let name = check["check"].as_str().unwrap();
        assert!(
            ["Cache.db", "REST", "LOCO", "SQLCipher", "credentials"]
                .iter()
                .all(|gone| !name.contains(gone)),
            "{name}"
        );
        assert_ne!(name, "Removed settings");
    }
}

#[test]
fn doctor_strict_exit_code_matches_its_single_json_document() {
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
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("doctor --json --strict must emit a single valid JSON object on stdout");
    // Whether a check fails here depends on KakaoTalk.app being installed.
    let ok = parsed["ok"].as_bool().unwrap();
    assert_eq!(output.status.code(), Some(if ok { 0 } else { 1 }));
    assert!(parsed["checks"].is_array());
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
fn an_empty_signature_turns_it_off_in_every_chat() {
    // The watermark has its own switch; listing a chat gives the same text.
    for (config, expected) in [
        ("signature = \"\"\n", format!("hello{WATERMARK}")),
        ("signature = \"\"\nwatermark = false\n", "hello".to_string()),
    ] {
        let home = home_with_config(&format!(
            "[send]\n{config}no_signature_chats = [\"Example Room\"]\n"
        ));
        let sent = json_run(&home, &["local-send", "Other Room", "hello", "--dry-run"]);
        assert_eq!(sent["message"], expected);
        assert_eq!(sent["signature"], false);
        assert_eq!(sent["signature_reason"], "global_signature_off");
        let listed = json_run(&home, &["local-send", "Example Room", "hello", "--dry-run"]);
        assert_eq!(listed["message"], expected);
        assert_eq!(listed["signature_reason"], "no_signature_chats");
    }
}

#[test]
fn removed_commands_name_their_replacement() {
    // The old arguments and flags never hide the hint.
    let output = cmd()
        .args(["--unattended", "--allow-non-interactive-send"])
        .args(["send", "123", "hello", "-y", "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let error: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["error"]["code"], "command_removed");
    assert_eq!(error["error"]["disposition"]["delivery"], "not_delivered");
    assert_eq!(
        error["error"]["message"],
        "`send` was removed. Use `openkakao-cli local-send \"<chat name>\" \"<message>\"`."
    );

    for (args, hint) in [
        (&["local-read", "123"][..], "ax-read"),
        (&["watch", "--help"], "notif-watch"),
        (&["doctor", "--loco"], "no replacement"),
        (&["members", "123"], "no replacement"),
    ] {
        cmd()
            .args(args)
            .assert()
            .code(1)
            .stdout("")
            .stderr(predicate::str::contains(hint));
    }
}

#[test]
fn a_config_with_removed_settings_still_works_and_doctor_lists_them() {
    let home = home_with_config(
        "[mode]\nunattended = true\n\
         [send]\nallow_non_interactive = true\nsignature = \"-- bot\"\nwatermark = false\n\
         [watch]\nallow_side_effects = true\ndefault_max_reconnect = 5\n\
         [auth]\nprefer_relogin = true\nauto_renew = true\npassword_cmd = \"x\"\nemail_cmd = \"x\"\n\
         [safety]\nallow_loco_write = true\nmin_unattended_send_interval_secs = 10\n\
         allow_ax_send = true\nallowed_send_chats = [\"Example Room\"]\n",
    );
    let sent = json_run(&home, &["local-send", "Example Room", "hello", "--dry-run"]);
    assert_eq!(sent["message"], "hello\n\n-- bot");

    let output = cmd()
        .env("HOME", home.path())
        .env("OPENKAKAO_SKIP_LIVE_AX", "1")
        .args(["--json", "doctor", "--ax-only"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ax_only"], true);
    let removed = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["check"] == "Removed settings")
        .expect("doctor should list the settings it ignores");
    assert_eq!(removed["status"], "warn");
    let detail = removed["detail"].as_str().unwrap();
    for key in [
        "[auth]",
        "allow_loco_write",
        "min_unattended_send_interval_secs",
        "allow_non_interactive",
        "default_max_reconnect",
    ] {
        assert!(detail.contains(key), "{key} missing: {detail}");
    }
}
