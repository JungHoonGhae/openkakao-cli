//! Version-pinned, fail-closed redacted Evidence Bundle generator and
//! SHA-256 Integrity Manifest verifier (`ax-capture`).
//!
//! Strictly separates:
//! - `observations`: redacted structural AX trees, diagnostic checks, notif schema summary
//! - `derived_results`: selector probes computed against the redacted structural tree
//! - `limitations`: explicit list of unobserved surfaces and platform/permission gaps

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use chrono::Utc;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ax_tree::{probe_selectors, AxWindowSnapshot, SelectorProbe};
use crate::kakaotalk_app::InstalledApp;
use crate::redaction::{
    escape_terminal_text, redact_pii_and_tokens, redact_window, REDACTION_POLICY_ID,
};

pub const EVIDENCE_SCHEMA_VERSION: &str = "1";
pub const CAPTURE_MODE_READONLY_REDACTED: &str = "ax_readonly_redacted";
pub const EVIDENCE_FILENAME: &str = "evidence.json";
pub const MANIFEST_FILENAME: &str = "manifest.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceAppMetadata {
    pub bundle_id: String,
    pub version: String,
    pub build: String,
    pub info_plist_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macos_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

impl From<&InstalledApp> for EvidenceAppMetadata {
    fn from(app: &InstalledApp) -> Self {
        Self {
            bundle_id: app.bundle_id.clone(),
            version: app.version.clone(),
            build: app.build.clone(),
            info_plist_sha256: app.info_plist_sha256.clone(),
            macos_version: app.macos_version.clone(),
            locale: app.locale.clone(),
        }
    }
}

/// Metadata-only Notification Center schema summary (zero message content).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotifSchemaSummary {
    pub db_readable: bool,
    pub kakao_registered: bool,
    pub schema_compatible: bool,
    pub malformed_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceCheckSummary {
    pub check: String,
    pub status: String,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EvidenceObservations {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_window_tree: Option<AxWindowSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_window_tree: Option<AxWindowSnapshot>,
    #[serde(default)]
    pub doctor_checks: Vec<EvidenceCheckSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notif_schema: Option<NotifSchemaSummary>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceDerivedResults {
    pub selector_probe: Vec<SelectorProbe>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub schema_version: String,
    pub evidence_id: String,
    pub captured_at: String,
    pub capture_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<EvidenceAppMetadata>,
    pub observations: EvidenceObservations,
    pub derived_results: EvidenceDerivedResults,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFileEntry {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceManifest {
    pub schema_version: String,
    pub evidence_id: String,
    pub captured_at: String,
    pub redaction_policy: String,
    pub exportable: bool,
    pub files: Vec<ManifestFileEntry>,
}

/// Raw capture inputs handed into [`build_evidence_bundle`], which enforces
/// fail-closed redaction before any bytes are serialized to disk.
#[derive(Debug, Default)]
pub struct CaptureInput {
    pub app: Option<InstalledApp>,
    pub main_window_tree: Option<AxWindowSnapshot>,
    pub chat_window_tree: Option<AxWindowSnapshot>,
    pub doctor_checks: Vec<EvidenceCheckSummary>,
    pub notif_schema: Option<NotifSchemaSummary>,
    pub extra_limitations: Vec<String>,
}

/// Summary returned after writing a verified bundle to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WrittenEvidenceBundle {
    pub evidence_id: String,
    pub bundle_dir: PathBuf,
    pub evidence_path: PathBuf,
    pub manifest_path: PathBuf,
    pub exportable: bool,
    pub selector_probes: Vec<SelectorProbe>,
    pub limitations: Vec<String>,
}

fn generate_evidence_id() -> String {
    let ts = Utc::now().format("%Y%m%dT%H%M%SZ");
    let mut suffix = [0u8; 3];
    rand::thread_rng().fill_bytes(&mut suffix);
    format!("ev_{ts}_{}", hex::encode(suffix))
}

/// Build a fail-closed redacted [`EvidenceBundle`] with separated observations,
/// derived selector probes, and explicit limitations.
pub fn build_evidence_bundle(input: CaptureInput) -> EvidenceBundle {
    let evidence_id = generate_evidence_id();
    let captured_at = Utc::now().to_rfc3339();

    let redacted_main = input.main_window_tree.as_ref().map(redact_window);
    let redacted_chat = input.chat_window_tree.as_ref().map(redact_window);

    let selector_probe = probe_selectors(
        redacted_main.as_ref().map(|w| &w.root),
        redacted_chat.as_ref().map(|w| &w.root),
    );

    let doctor_checks = input
        .doctor_checks
        .into_iter()
        .map(|check| EvidenceCheckSummary {
            check: check.check,
            status: check.status,
            detail: escape_terminal_text(&redact_pii_and_tokens(&check.detail)),
            code: check.code,
        })
        .collect();

    let mut limitations = vec![
        "readonly_capture: context_menus, open_panel, delete_sheets not triggered".to_string(),
        "other_space_windows_unseen_by_ax_not_enumerated".to_string(),
    ];
    if redacted_main.is_none() {
        limitations.push("main_window_tree_unavailable".to_string());
    }
    if redacted_chat.is_none() {
        limitations.push("chat_window_tree_not_captured".to_string());
    }
    for extra in input.extra_limitations {
        if !limitations.contains(&extra) {
            limitations.push(extra);
        }
    }

    EvidenceBundle {
        schema_version: EVIDENCE_SCHEMA_VERSION.to_string(),
        evidence_id,
        captured_at,
        capture_mode: CAPTURE_MODE_READONLY_REDACTED.to_string(),
        app: input.app.as_ref().map(EvidenceAppMetadata::from),
        observations: EvidenceObservations {
            main_window_tree: redacted_main,
            chat_window_tree: redacted_chat,
            doctor_checks,
            notif_schema: input.notif_schema,
        },
        derived_results: EvidenceDerivedResults { selector_probe },
        limitations,
    }
}

/// Default local-only directory outside any git repository:
/// `$XDG_STATE_HOME/openkakao/evidence` or `~/.local/state/openkakao/evidence`.
pub fn default_evidence_root() -> Result<PathBuf> {
    if let Some(state_home) = std::env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(state_home);
        if !path.as_os_str().is_empty() {
            return Ok(path.join("openkakao").join("evidence"));
        }
    }
    let home = dirs::home_dir().context("Could not resolve home directory")?;
    Ok(home.join(".local/state/openkakao/evidence"))
}

/// Fail-closed guard refusing `--out` paths inside a git repository unless the
/// target path is explicitly gitignored (e.g. `.openkakao-evidence/`).
pub fn validate_output_dir(target_dir: &Path) -> Result<()> {
    let absolute = if target_dir.is_absolute() {
        target_dir.to_path_buf()
    } else {
        std::env::current_dir()
            .context("Could not resolve current working directory")?
            .join(target_dir)
    };

    // Walk ancestors to find an enclosing git repository root.
    let mut git_root: Option<PathBuf> = None;
    for ancestor in absolute.ancestors() {
        let dot_git = ancestor.join(".git");
        if dot_git.exists() {
            git_root = Some(ancestor.to_path_buf());
            break;
        }
    }

    let Some(repo_root) = git_root else {
        return Ok(());
    };

    let rel = absolute.strip_prefix(&repo_root).unwrap_or(&absolute);
    // Allow explicit gitignored paths verified by `git check-ignore`, or the
    // canonical `.openkakao-evidence` ignored directory.
    let rel_str = rel.to_string_lossy();
    let probe_path = if rel_str.is_empty() {
        ".openkakao-evidence-probe".to_string()
    } else {
        rel.join(EVIDENCE_FILENAME).to_string_lossy().to_string()
    };

    let ignored = Command::new("git")
        .arg("-C")
        .arg(&repo_root)
        .args(["check-ignore", "-q", "--no-index", &probe_path])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if ignored {
        Ok(())
    } else {
        anyhow::bail!(
            "refusing to write evidence bundle inside git repository {} at non-gitignored path '{}'; \
             omit --out to use ~/.local/state/openkakao/evidence or choose a gitignored path such as .openkakao-evidence/",
            repo_root.display(),
            rel.display()
        );
    }
}

fn sha256_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn create_private_dir(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("failed to create evidence directory {}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("failed to secure evidence directory {}", dir.display()))?;
    }
    Ok(())
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .with_context(|| format!("failed to write {}", path.display()))?;
        file.write_all(bytes)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let mut file = std::fs::File::create(path)
            .with_context(|| format!("failed to write {}", path.display()))?;
        file.write_all(bytes)?;
        Ok(())
    }
}

/// Write `evidence.json` and `manifest.json` into `<output_root>/<evidence_id>/`
/// with fail-closed git repo validation and private permissions (`0700`/`0600`).
pub fn write_evidence_bundle(
    bundle: &EvidenceBundle,
    output_root: Option<&Path>,
) -> Result<WrittenEvidenceBundle> {
    let root = match output_root {
        Some(dir) => dir.to_path_buf(),
        None => default_evidence_root()?,
    };
    let bundle_dir = root.join(&bundle.evidence_id);
    validate_output_dir(&bundle_dir)?;
    create_private_dir(&bundle_dir)?;

    let evidence_bytes = serde_json::to_vec_pretty(bundle)?;
    let evidence_path = bundle_dir.join(EVIDENCE_FILENAME);
    write_private_file(&evidence_path, &evidence_bytes)?;

    let manifest = EvidenceManifest {
        schema_version: EVIDENCE_SCHEMA_VERSION.to_string(),
        evidence_id: bundle.evidence_id.clone(),
        captured_at: bundle.captured_at.clone(),
        redaction_policy: REDACTION_POLICY_ID.to_string(),
        exportable: true,
        files: vec![ManifestFileEntry {
            path: EVIDENCE_FILENAME.to_string(),
            sha256: sha256_bytes(&evidence_bytes),
            bytes: evidence_bytes.len() as u64,
        }],
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    let manifest_path = bundle_dir.join(MANIFEST_FILENAME);
    write_private_file(&manifest_path, &manifest_bytes)?;

    Ok(WrittenEvidenceBundle {
        evidence_id: bundle.evidence_id.clone(),
        bundle_dir,
        evidence_path,
        manifest_path,
        exportable: manifest.exportable,
        selector_probes: bundle.derived_results.selector_probe.clone(),
        limitations: bundle.limitations.clone(),
    })
}

/// Verify every file listed in `<bundle_dir>/manifest.json` against its
/// recorded byte length and SHA-256 digest.
pub fn verify_evidence_bundle(bundle_dir: &Path) -> Result<EvidenceManifest> {
    let manifest_path = bundle_dir.join(MANIFEST_FILENAME);
    let manifest_raw = std::fs::read_to_string(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    let manifest: EvidenceManifest = serde_json::from_str(&manifest_raw)
        .with_context(|| format!("failed to parse {}", manifest_path.display()))?;

    if manifest.files.is_empty() {
        anyhow::bail!("evidence manifest lists no files");
    }

    for entry in &manifest.files {
        if entry.path.contains("..") || Path::new(&entry.path).is_absolute() {
            anyhow::bail!("manifest contains unsafe relative path: {}", entry.path);
        }
        let file_path = bundle_dir.join(&entry.path);
        let bytes = std::fs::read(&file_path)
            .with_context(|| format!("manifest file missing: {}", file_path.display()))?;
        if bytes.len() as u64 != entry.bytes {
            anyhow::bail!(
                "integrity check failed for {}: expected {} bytes, got {}",
                entry.path,
                entry.bytes,
                bytes.len()
            );
        }
        let actual = sha256_bytes(&bytes);
        if actual != entry.sha256 {
            anyhow::bail!(
                "integrity check failed for {}: sha256 mismatch (expected {}, got {})",
                entry.path,
                entry.sha256,
                actual
            );
        }
    }

    Ok(manifest)
}
