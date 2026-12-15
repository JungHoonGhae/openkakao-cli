//! `ax-capture`: read-only, version-pinned, fail-closed redacted Evidence
//! Bundle capture for offline KakaoTalk AX/schema change detection.

use std::path::Path;

use anyhow::Result;

use crate::ax_send;
use crate::evidence::{
    build_evidence_bundle, write_evidence_bundle, CaptureInput, EvidenceCheckSummary,
    NotifSchemaSummary,
};
use crate::util::output_json;

pub struct AxCaptureOptions<'a> {
    pub chat: Option<&'a str>,
    pub out: Option<&'a Path>,
    pub json: bool,
}

pub fn cmd_ax_capture(opts: AxCaptureOptions<'_>) -> Result<()> {
    let skip_live_ax = std::env::var_os("OPENKAKAO_SKIP_LIVE_AX").is_some();
    let app = if skip_live_ax {
        None
    } else {
        openkakao_cli::kakaotalk_app::installed_app()
    };

    let mut extra_limitations = Vec::new();
    let (main_window_tree, chat_window_tree, doctor_checks) = if skip_live_ax {
        extra_limitations.push("live_ax_skipped: OPENKAKAO_SKIP_LIVE_AX is set".to_string());
        (None, None, Vec::new())
    } else {
        let captured = ax_send::capture_ax_evidence(opts.chat);
        extra_limitations.extend(captured.limitations);
        let checks = ax_send::diagnose(opts.chat)
            .into_iter()
            .map(|c| EvidenceCheckSummary {
                check: c.name.to_string(),
                status: match c.status {
                    ax_send::AxCheckStatus::Ok => "ok",
                    ax_send::AxCheckStatus::Warn => "warn",
                    ax_send::AxCheckStatus::Fail => "fail",
                }
                .to_string(),
                detail: c.detail,
                code: c.code.map(|code| code.as_str().to_string()),
            })
            .collect();
        (captured.main_window, captured.chat_window, checks)
    };

    let notif = crate::commands::notif_watch::check_access();
    let notif_schema = Some(NotifSchemaSummary {
        db_readable: notif.db_readable,
        kakao_registered: notif.kakao_registered,
        schema_compatible: notif.schema_compatible,
        malformed_count: notif.malformed_count,
    });

    let bundle = build_evidence_bundle(CaptureInput {
        app,
        main_window_tree,
        chat_window_tree,
        doctor_checks,
        notif_schema,
        extra_limitations,
    });

    let written = write_evidence_bundle(&bundle, opts.out)?;

    if opts.json {
        output_json(&written)?;
    } else {
        println!("Evidence bundle captured (redacted, read-only):");
        println!("  evidence_id: {}", written.evidence_id);
        println!("  bundle_dir:  {}", written.bundle_dir.display());
        println!("  evidence:    {}", written.evidence_path.display());
        println!("  manifest:    {}", written.manifest_path.display());
        println!("  probes:      {}", written.selector_probes.len());
        println!("  limitations: {}", written.limitations.len());
    }

    Ok(())
}
