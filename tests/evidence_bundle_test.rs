use std::path::Path;
use std::process::Command;

use assert_cmd::Command as CliCommand;
use openkakao_cli::ax_tree::{AxFrame, AxTreeNode, AxWindowSnapshot};
use openkakao_cli::evidence::{
    build_evidence_bundle, validate_output_dir, verify_evidence_bundle, write_evidence_bundle,
    CaptureInput, EvidenceBundle, EvidenceCheckSummary, NotifSchemaSummary,
};
use openkakao_cli::kakaotalk_app;

fn synthetic_installed_app(dir: &Path) -> kakaotalk_app::InstalledApp {
    let contents = dir.join("카카오톡.app/Contents");
    std::fs::create_dir_all(&contents).unwrap();
    let mut dict = plist::Dictionary::new();
    dict.insert("CFBundleIdentifier".into(), "com.kakao.KakaoTalkMac".into());
    dict.insert("CFBundleShortVersionString".into(), "26.10.0".into());
    dict.insert("CFBundleVersion".into(), "1205".into());
    plist::to_file_xml(contents.join("Info.plist"), &dict).unwrap();
    kakaotalk_app::find_in(&[dir]).expect("temp KakaoTalk bundle should resolve")
}

fn synthetic_main_and_chat_with_secrets() -> (AxWindowSnapshot, AxWindowSnapshot) {
    let main = AxWindowSnapshot {
        title: Some("카카오톡".into()),
        identifier: Some("Main Window".into()),
        subrole: Some("AXStandardWindow".into()),
        minimized: false,
        on_active_space: true,
        root: AxTreeNode {
            id: 1,
            role: "AXWindow".into(),
            identifier: Some("Main Window".into()),
            title: Some("카카오톡".into()),
            children: vec![
                AxTreeNode {
                    id: 2,
                    role: "AXButton".into(),
                    identifier: Some("chatrooms".into()),
                    description: Some("채팅".into()),
                    enabled: Some(true),
                    ..Default::default()
                },
                AxTreeNode {
                    id: 3,
                    role: "AXButton".into(),
                    description: Some("검색".into()),
                    enabled: Some(true),
                    ..Default::default()
                },
                AxTreeNode {
                    id: 4,
                    role: "AXTextField".into(),
                    value: Some("SECRET_SEARCH_QUERY_8821".into()),
                    ..Default::default()
                },
                AxTreeNode {
                    id: 5,
                    role: "AXTable".into(),
                    children: vec![AxTreeNode {
                        id: 6,
                        role: "AXRow".into(),
                        children: vec![
                            AxTreeNode {
                                id: 7,
                                role: "AXStaticText".into(),
                                value: Some("RealFriendName_Private".into()),
                                ..Default::default()
                            },
                            AxTreeNode {
                                id: 8,
                                role: "AXTextArea".into(),
                                value: Some("SECRET_CHAT_PREVIEW_7711".into()),
                                ..Default::default()
                            },
                        ],
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
    };

    let chat = AxWindowSnapshot {
        title: Some("RealFriendName_Private".into()),
        identifier: None,
        subrole: Some("AXStandardWindow".into()),
        minimized: false,
        on_active_space: true,
        root: AxTreeNode {
            id: 100,
            role: "AXWindow".into(),
            title: Some("RealFriendName_Private".into()),
            children: vec![
                AxTreeNode {
                    id: 101,
                    role: "AXTable".into(),
                    frame: Some(AxFrame {
                        x: 0.0,
                        y: 40.0,
                        width: 800.0,
                        height: 500.0,
                    }),
                    children: vec![AxTreeNode {
                        id: 102,
                        role: "AXRow".into(),
                        children: vec![AxTreeNode {
                            id: 103,
                            role: "AXGroup".into(),
                            description: Some("파일".into()),
                            children: vec![
                                AxTreeNode {
                                    id: 104,
                                    role: "AXStaticText".into(),
                                    value: Some("confidential_contract_2026.pdf".into()),
                                    ..Default::default()
                                },
                                AxTreeNode {
                                    id: 105,
                                    role: "AXButton".into(),
                                    description: Some("저장".into()),
                                    enabled: Some(true),
                                    ..Default::default()
                                },
                            ],
                            ..Default::default()
                        }],
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                AxTreeNode {
                    id: 110,
                    role: "AXStaticText".into(),
                    value: Some("RealFriendName_Private에게 답장".into()),
                    ..Default::default()
                },
                AxTreeNode {
                    id: 111,
                    role: "AXScrollArea".into(),
                    children: vec![AxTreeNode {
                        id: 112,
                        role: "AXTextArea".into(),
                        description: Some("메시지 입력".into()),
                        value: Some("my_secret_draft_xyz_9942".into()),
                        value_settable: Some(true),
                        actions: vec!["AXShowMenu".into()],
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                AxTreeNode {
                    id: 113,
                    role: "AXButton".into(),
                    title: Some("전송".into()),
                    enabled: Some(true),
                    ..Default::default()
                },
                AxTreeNode {
                    id: 114,
                    role: "AXButton".into(),
                    help: Some("파일전송 ⌘O".into()),
                    enabled: Some(true),
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
    };

    (main, chat)
}

#[test]
fn evidence_bundle_is_version_pinned_redacted_and_tamper_evident() {
    let app_dir = tempfile::tempdir().unwrap();
    let out_dir = tempfile::tempdir().unwrap();
    let app = synthetic_installed_app(app_dir.path());
    let (main, chat) = synthetic_main_and_chat_with_secrets();

    let bundle = build_evidence_bundle(CaptureInput {
        app: Some(app),
        main_window_tree: Some(main),
        chat_window_tree: Some(chat),
        doctor_checks: vec![EvidenceCheckSummary {
            check: "Composer".into(),
            status: "warn".into(),
            detail:
                "contact alice@example.com phone 010-5555-9999 token AbCdEfGh1234567890IjKlMnOp"
                    .into(),
            code: None,
        }],
        notif_schema: Some(NotifSchemaSummary {
            db_readable: true,
            kakao_registered: true,
            schema_compatible: true,
            malformed_count: 0,
        }),
        extra_limitations: vec!["synthetic_test_run".into()],
    });

    let written = write_evidence_bundle(&bundle, Some(out_dir.path())).unwrap();
    assert!(written.exportable);
    assert!(written.evidence_path.is_file());
    assert!(written.manifest_path.is_file());

    // Unix permissions: 0700 dir, 0600 files.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir_mode = std::fs::metadata(&written.bundle_dir)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        let ev_mode = std::fs::metadata(&written.evidence_path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        let mf_mode = std::fs::metadata(&written.manifest_path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(ev_mode, 0o600);
        assert_eq!(mf_mode, 0o600);
    }

    // Integrity verification passes on untampered bundle.
    let manifest = verify_evidence_bundle(&written.bundle_dir).unwrap();
    assert_eq!(manifest.evidence_id, bundle.evidence_id);
    assert!(manifest.exportable);
    assert_eq!(manifest.files.len(), 1);

    // Zero planted secrets/PII may exist anywhere in evidence.json or manifest.json.
    let raw_evidence = std::fs::read_to_string(&written.evidence_path).unwrap();
    let raw_manifest = std::fs::read_to_string(&written.manifest_path).unwrap();
    for secret in [
        "SECRET_SEARCH_QUERY_8821",
        "RealFriendName_Private",
        "SECRET_CHAT_PREVIEW_7711",
        "confidential_contract_2026.pdf",
        "my_secret_draft_xyz_9942",
        "alice@example.com",
        "010-5555-9999",
        "AbCdEfGh1234567890IjKlMnOp",
    ] {
        assert!(
            !raw_evidence.contains(secret),
            "evidence.json leaked secret '{secret}'"
        );
        assert!(
            !raw_manifest.contains(secret),
            "manifest.json leaked secret '{secret}'"
        );
    }

    // Structural UI chrome, version metadata, and separated sections stay intact.
    let parsed: EvidenceBundle = serde_json::from_str(&raw_evidence).unwrap();
    let app_meta = parsed.app.expect("app metadata must be pinned");
    assert_eq!(app_meta.version, "26.10.0");
    assert_eq!(app_meta.build, "1205");
    assert_eq!(app_meta.info_plist_sha256.len(), 64);
    assert!(raw_evidence.contains("<REDACTED_USER>에게 답장"));
    assert!(raw_evidence.contains("Main Window"));
    assert!(raw_evidence.contains("파일전송 ⌘O"));
    assert!(raw_evidence.contains("저장"));
    assert!(parsed
        .derived_results
        .selector_probe
        .iter()
        .any(|p| p.selector == "chat_window.composer" && p.matched));
    assert!(parsed
        .derived_results
        .selector_probe
        .iter()
        .any(|p| p.selector == "chat_window.send_button" && p.matched));
    assert!(parsed
        .derived_results
        .selector_probe
        .iter()
        .any(|p| p.selector == "chat_window.file_button_shortcut" && p.matched));
    assert!(parsed
        .limitations
        .iter()
        .any(|l| l.contains("readonly_capture")));

    // Negative control: 1-byte tamper MUST fail SHA-256 verification.
    let mut tampered = std::fs::read(&written.evidence_path).unwrap();
    let last = tampered.len() - 1;
    tampered[last] = if tampered[last] == b'\n' { b' ' } else { b'\n' };
    std::fs::write(&written.evidence_path, &tampered).unwrap();
    let tamper_err = verify_evidence_bundle(&written.bundle_dir)
        .expect_err("1-byte tamper must fail manifest verification");
    assert!(
        tamper_err.to_string().contains("sha256 mismatch"),
        "unexpected error: {tamper_err:#}"
    );
}

#[test]
fn output_dir_guard_refuses_non_gitignored_repo_paths_and_allows_gitignored_or_external() {
    let external = tempfile::tempdir().unwrap();
    validate_output_dir(&external.path().join("ev_test")).unwrap();

    let repo = tempfile::tempdir().unwrap();
    let init = Command::new("git")
        .arg("init")
        .arg("-q")
        .arg(repo.path())
        .status()
        .expect("git init");
    assert!(init.success());
    std::fs::write(repo.path().join(".gitignore"), ".openkakao-evidence/\n").unwrap();

    // Non-gitignored directory inside git repo MUST be refused fail-closed.
    let tracked_target = repo.path().join("docs/ev_test");
    let err = validate_output_dir(&tracked_target)
        .expect_err("non-gitignored git repo path must be refused");
    assert!(err
        .to_string()
        .contains("refusing to write evidence bundle"));

    // Explicitly gitignored directory inside git repo is allowed.
    let ignored_target = repo.path().join(".openkakao-evidence/ev_test");
    validate_output_dir(&ignored_target).unwrap();
}

#[test]
fn cli_ax_capture_offline_writes_valid_verified_bundle() {
    let home = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();

    #[allow(deprecated)]
    let output = CliCommand::cargo_bin("openkakao-cli")
        .unwrap()
        .env("HOME", home.path())
        .env("XDG_STATE_HOME", home.path().join(".local/state"))
        .env("OPENKAKAO_SKIP_LIVE_AX", "1")
        .args(["--json", "ax-capture", "--out"])
        .arg(out.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "ax-capture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let bundle_dir = Path::new(parsed["bundle_dir"].as_str().unwrap());
    assert_eq!(parsed["exportable"], serde_json::json!(true));
    verify_evidence_bundle(bundle_dir).unwrap();
}
