use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use base64::Engine;
use rusqlite::Connection;
use serde::Serialize;
use sha2::Digest;

// ---------------------------------------------------------------------------
// Public data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct LocalChat {
    pub chat_id: i64,
    pub chat_type: i32,
    pub chat_name: String,
    pub active_members_count: i32,
    pub last_log_id: i64,
    pub last_updated_at: i64,
    pub unread_count: i64,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalMessage {
    pub log_id: i64,
    pub chat_id: i64,
    pub author_id: i64,
    pub sender_name: String,
    pub message: String,
    pub message_type: i32,
    pub sent_at: i64,
}

// ---------------------------------------------------------------------------
// Device info extraction
// ---------------------------------------------------------------------------

pub fn get_platform_uuid() -> Result<String> {
    let output = Command::new("/usr/sbin/ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()
        .context("Failed to run ioreg")?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if line.contains("IOPlatformUUID") {
            // ioreg outputs: "IOPlatformUUID" = "XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX"
            // Split on '"' gives: ["", "IOPlatformUUID", " = ", "UUID-VALUE", ""]
            // parts[3] is always the UUID value regardless of whether parts[1] is the key name.
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 {
                let uuid = parts[3].trim();
                if uuid.len() >= 36 && uuid != "IOPlatformUUID" {
                    return Ok(uuid.to_string());
                }
            }
        }
    }
    anyhow::bail!("IOPlatformUUID not found in ioreg output")
}

fn local_db_debug() -> bool {
    std::env::var("OPENKAKAO_CLI_DEBUG").is_ok() || std::env::var("OPENKAKAO_RS_DEBUG").is_ok()
}

fn collect_kakao_plist_paths(home: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // Strategy 1: Container preferences (per-account hex-suffixed plists first,
    // then com.kakao.KakaoTalkMac.plist, in deterministic order).
    let container_prefs =
        home.join("Library/Containers/com.kakao.KakaoTalkMac/Data/Library/Preferences");
    if container_prefs.exists() {
        if let Ok(entries) = std::fs::read_dir(&container_prefs) {
            let mut container_matches: Vec<(bool, String, PathBuf)> = entries
                .flatten()
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("com.kakao.KakaoTalkMac.") && name.ends_with(".plist") {
                        let is_plain = name == "com.kakao.KakaoTalkMac.plist";
                        Some((is_plain, name, entry.path()))
                    } else {
                        None
                    }
                })
                .collect();
            container_matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            paths.extend(container_matches.into_iter().map(|(_, _, path)| path));
        }
    }

    // Strategy 2: Global preferences
    let global_plist = home.join("Library/Preferences/com.kakao.KakaoTalkMac.plist");
    if global_plist.exists() {
        paths.push(global_plist);
    }

    paths
}

fn load_plist_dict(path: &Path) -> Result<plist::Dictionary> {
    plist::Value::from_file(path)
        .context("Failed to parse plist")?
        .into_dictionary()
        .context("Plist root is not a dictionary")
}

fn get_user_id_from_plist() -> Result<i64> {
    let home = dirs::home_dir().context("No home directory")?;
    let paths = collect_kakao_plist_paths(&home);
    if paths.is_empty() {
        anyhow::bail!(
            "Could not extract KakaoTalk user ID from preferences \
             (no com.kakao.KakaoTalkMac*.plist files found). \
             Is KakaoTalk installed and logged in?"
        );
    }

    let mut dicts = Vec::new();
    for path in &paths {
        match load_plist_dict(path) {
            Ok(dict) => dicts.push((path.clone(), dict)),
            Err(err) => {
                if local_db_debug() {
                    eprintln!("[local-db] skipping {}: {err}", path.display());
                }
            }
        }
    }

    if dicts.is_empty() {
        anyhow::bail!(
            "Could not extract KakaoTalk user ID from preferences \
             (failed to parse KakaoTalk preference plists). \
             Is KakaoTalk installed and logged in?"
        );
    }

    let saved_user_id = crate::credentials::load_credentials()
        .ok()
        .flatten()
        .map(|c| c.user_id)
        .filter(|&id| id > 0);

    extract_user_id_from_dicts(&dicts, saved_user_id, SHA512_BRUTE_FORCE_BUDGET)
}

fn extract_user_id_from_dicts(
    dicts: &[(PathBuf, plist::Dictionary)],
    saved_user_id: Option<i64>,
    sha512_budget: Duration,
) -> Result<i64> {
    // Pass 1: Run all cheap, exact strategies across every plist before
    // attempting any SHA-512 pre-image search.
    for (path, dict) in dicts {
        if let Some(id) = extract_direct_user_id_from_dict(dict, saved_user_id) {
            if local_db_debug() {
                eprintln!(
                    "[local-db] resolved userId directly from {}",
                    path.display()
                );
            }
            return Ok(id);
        }
    }

    // Pass 2: Collect unique active-account SHA-512 hashes across all plists
    // so the same hash present in both com.kakao.KakaoTalkMac.<HEX>.plist and
    // com.kakao.KakaoTalkMac.plist is searched only once within a single budget.
    let mut candidate_hashes = Vec::new();
    let mut seen = HashSet::new();
    for (_, dict) in dicts {
        for hash in extract_active_account_hashes(dict) {
            if seen.insert(hash.clone()) {
                candidate_hashes.push(hash);
            }
        }
    }

    if candidate_hashes.is_empty() {
        anyhow::bail!(
            "Could not extract KakaoTalk user ID from preferences \
             (no recognized user ID or active-account revision hash keys found). \
             Is KakaoTalk installed and logged in?"
        );
    }

    if local_db_debug() {
        eprintln!(
            "[local-db] searching {} unique active-account SHA-512 hash(es) across {} plist(s)",
            candidate_hashes.len(),
            dicts.len()
        );
    }

    if let Some(id) =
        recover_user_id_from_sha512_hashes_with_budget(&candidate_hashes, sha512_budget)
    {
        return Ok(id);
    }

    anyhow::bail!(
        "Could not extract KakaoTalk user ID from preferences \
         (active-account SHA-512 hash found, but preimage search timed out). \
         Is KakaoTalk installed and logged in?"
    )
}

fn dict_has_active_user_id(dict: &plist::Dictionary, user_id: i64) -> bool {
    let expected = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
    extract_active_account_hashes(dict)
        .iter()
        .any(|h| h == &expected)
}

fn extract_direct_user_id_from_dict(
    dict: &plist::Dictionary,
    saved_user_id: Option<i64>,
) -> Option<i64> {
    // Strategy A: FSChatWindowTransparency keys → longest common suffix
    let prefix = "FSChatWindowTransparency";
    let suffixes: Vec<String> = dict
        .keys()
        .filter(|k| k.starts_with(prefix) && k.len() > prefix.len())
        .map(|k| k[prefix.len()..].to_string())
        .collect();

    if suffixes.len() >= 2 {
        // Each suffix is chatId + userId. Find the common tail.
        if let Some(common) = longest_common_suffix(&suffixes) {
            if let Ok(id) = common.parse::<i64>() {
                return Some(id);
            }
        }
    }

    // Strategy B: Direct key lookup
    for key in &["userId", "user_id", "KAKAO_USER_ID", "userID"] {
        if let Some(val) = dict.get(key) {
            if let Some(n) = val.as_signed_integer() {
                return Some(n);
            }
            if let Some(s) = val.as_string() {
                if let Ok(n) = s.parse::<i64>() {
                    return Some(n);
                }
            }
        }
    }

    // Strategy C: FSChatWindowFrame_ keys → shared userId (newer KT versions).
    // Cheap and exact, so it runs before the brute-force fallback below.
    let frame_prefix = "NSWindow Frame FSChatWindowFrame_";
    let frame_suffixes: Vec<String> = dict
        .keys()
        .filter(|k| k.starts_with(frame_prefix) && k.len() > frame_prefix.len())
        .map(|k| k[frame_prefix.len()..].to_string())
        .collect();
    // Every FSChatWindowFrame_ key for one account carries the SAME userId, so
    // require the suffixes to be identical rather than merely share a tail —
    // a shared tail (e.g. 199453377 vs 23377 -> 3377) would parse into a wrong,
    // smaller userId and silently derive the wrong DB key.
    if let Some(id) = unique_user_id(&frame_suffixes) {
        return Some(id);
    }

    // Strategy D: KakaoTalk 26.7+ uses opaque FSChatWindowFrame_* suffixes.
    // Reuse a previously saved user ID only when it hashes to this plist's
    // active-account marker. Run this before brute force so larger IDs do not
    // exhaust the bounded search first.
    if let Some(user_id) = saved_user_id {
        if user_id > 0 && dict_has_active_user_id(dict, user_id) {
            return Some(user_id);
        }
    }

    None
}

/// SHA-512 of "0" — the default/empty account hash.
const EMPTY_ACCOUNT_HASH: &str =
    "31bca02094eb78126a517b206a88c73cfa9ec6f704c7030d18212cace820f025f00bf0ea68dbf3f3a5436ca63b53bf7bf80ad8d5de7d8359d0b7fed9dbc3ab99";

fn is_sha512_hex(s: &str) -> bool {
    s.len() == 128 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_revision_key_prefix(prefix: &str) -> bool {
    prefix.len() >= 3
        && prefix
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// Extract active account SHA-512 hashes from `<PREFIX>:<sha512hex>` keys,
/// ordered from highest-confidence to lowest.
///
/// KakaoTalk stores per-account revision and config entries keyed by
/// `<PREFIX>:<sha512(userId)>` in both `com.kakao.KakaoTalkMac.<HEX>.plist`
/// (e.g. `DESIGNATEDFRIENDSREVISION:`, `SINCE:`, `PROFILELISTREVISION:`,
/// `INVALIDMEDIAREVISION:`, `MIGRATEDVERSION:`) and
/// `com.kakao.KakaoTalkMac.plist` (e.g. `GETCONFREVISON:`,
/// `GETCONFREVISONBYMORESETTINGS:`, `DENYFILEEXTIONSIONREVISION:`).
///
/// `SHA-512("0")` is the default/empty account and is always skipped.
/// Integer `0`, floats (which could coerce NaN/Inf), and booleans are ignored
/// so inactive/default markers cannot falsely qualify an account.
fn extract_active_account_hashes(dict: &plist::Dictionary) -> Vec<String> {
    #[derive(Default)]
    struct HashEvidence {
        has_designated_friends: bool,
        non_zero_int_keys: usize,
        non_empty_payload_keys: usize,
    }

    let mut evidence: HashMap<String, HashEvidence> = HashMap::new();

    for (key, val) in dict {
        let Some((prefix, raw_hash)) = key.split_once(':') else {
            continue;
        };
        if !is_revision_key_prefix(prefix) || !is_sha512_hex(raw_hash) {
            continue;
        }
        let hash = raw_hash.to_ascii_lowercase();
        if hash == EMPTY_ACCOUNT_HASH {
            continue;
        }

        // Only trust a non-zero integer revision counter (never coerce floats,
        // where NaN -> 0 or 1e300 -> i64::MAX), or a non-empty string/data
        // payload (e.g. MIGRATEDVERSION / GETCONFETC) as a fallback tier.
        match val {
            plist::Value::Integer(n) if n.as_signed().unwrap_or(0) != 0 => {
                let entry = evidence.entry(hash).or_default();
                entry.non_zero_int_keys += 1;
                if prefix == "DESIGNATEDFRIENDSREVISION" {
                    entry.has_designated_friends = true;
                }
            }
            plist::Value::String(s) if !s.is_empty() => {
                evidence.entry(hash).or_default().non_empty_payload_keys += 1;
            }
            plist::Value::Data(d) if !d.is_empty() => {
                evidence.entry(hash).or_default().non_empty_payload_keys += 1;
            }
            _ => {}
        }
    }

    let any_int_evidence = evidence.values().any(|e| e.non_zero_int_keys > 0);
    let mut ranked: Vec<(String, HashEvidence)> = evidence
        .into_iter()
        .filter(|(_, e)| {
            if any_int_evidence {
                e.non_zero_int_keys > 0
            } else {
                e.non_empty_payload_keys > 0
            }
        })
        .collect();

    ranked.sort_by(|(hash_a, a), (hash_b, b)| {
        b.has_designated_friends
            .cmp(&a.has_designated_friends)
            .then_with(|| b.non_zero_int_keys.cmp(&a.non_zero_int_keys))
            .then_with(|| b.non_empty_payload_keys.cmp(&a.non_empty_payload_keys))
            .then_with(|| hash_a.cmp(hash_b))
    });

    ranked.into_iter().map(|(hash, _)| hash).collect()
}

/// Wall-clock budget for the SHA-512 pre-image search. The search is a last
/// resort, so it must not hang the CLI when the hash has no pre-image inside
/// the scanned range (logged-out account, foreign hash, or unusually large ID).
const SHA512_BRUTE_FORCE_BUDGET: Duration = Duration::from_secs(15);
const MAX_SHA512_USER_ID: i64 = 10_000_000_000;
const SHA512_FAST_PATH_END: i64 = 20_000;
const SHA512_CHUNK_SIZE: i64 = 250_000;
const SHA512_STOP_CHECK_MASK: i64 = 0x3FFF;

fn decode_sha512_hex(hex_hash: &str) -> Option<[u8; 64]> {
    if hex_hash.len() != 128 {
        return None;
    }

    let mut target = [0u8; 64];
    for (i, chunk) in hex_hash.as_bytes().chunks(2).enumerate() {
        let s = std::str::from_utf8(chunk).ok()?;
        target[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(target)
}

/// Format a positive `i64` right-aligned into `buf`, returning the start index.
#[inline]
fn format_positive_decimal(mut n: i64, buf: &mut [u8; 20]) -> usize {
    let mut pos = buf.len();
    while n > 0 {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    pos
}

/// Increment a positive right-aligned ASCII decimal integer in-place.
#[inline]
fn increment_decimal(buf: &mut [u8; 20], start: &mut usize) {
    let mut pos = buf.len() - 1;
    loop {
        if buf[pos] < b'9' {
            buf[pos] += 1;
            return;
        }
        buf[pos] = b'0';
        if pos == *start {
            *start -= 1;
            buf[*start] = b'1';
            return;
        }
        pos -= 1;
    }
}

fn search_sha512_range(
    range_start: i64,
    range_end: i64,
    targets: &[[u8; 64]],
    found_id: Option<&AtomicI64>,
    start_time: Instant,
    budget: Duration,
) -> Option<i64> {
    let mut buf = [0u8; 20];
    let mut digit_start = format_positive_decimal(range_start, &mut buf);

    for i in range_start..=range_end {
        if (i - range_start) & SHA512_STOP_CHECK_MASK == 0 {
            if let Some(flag) = found_id {
                if flag.load(Ordering::Relaxed) != 0 {
                    return None;
                }
            }
            if start_time.elapsed() >= budget {
                return None;
            }
        }

        let digest = sha2::Sha512::digest(&buf[digit_start..]);
        if targets.iter().any(|t| digest.as_slice() == t.as_slice()) {
            return Some(i);
        }

        if i < range_end {
            increment_decimal(&mut buf, &mut digit_start);
        }
    }

    None
}

fn record_min_positive(slot: &AtomicI64, candidate: i64) {
    let mut current = slot.load(Ordering::Relaxed);
    while current == 0 || candidate < current {
        match slot.compare_exchange_weak(current, candidate, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(observed) => current = observed,
        }
    }
}

/// Recover a userId by searching for a SHA-512 pre-image across all candidate
/// hashes in parallel using a zero-allocation ASCII decimal counter.
fn recover_user_id_from_sha512_hashes_with_budget(
    hex_hashes: &[String],
    budget: Duration,
) -> Option<i64> {
    let targets: Vec<[u8; 64]> = hex_hashes
        .iter()
        .filter_map(|h| decode_sha512_hex(h))
        .collect();
    if targets.is_empty() {
        return None;
    }

    let start = Instant::now();

    // Fast path for tiny IDs without spawning worker threads.
    if let Some(id) = search_sha512_range(1, SHA512_FAST_PATH_END, &targets, None, start, budget) {
        if local_db_debug() {
            eprintln!("[local-db] SHA-512 preimage found: userId={id}");
        }
        return Some(id);
    }

    if start.elapsed() >= budget {
        return None;
    }

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 16);
    let next_start = AtomicI64::new(SHA512_FAST_PATH_END + 1);
    let found_id = AtomicI64::new(0);

    std::thread::scope(|scope| {
        for _ in 0..threads {
            let targets = &targets;
            let next_start = &next_start;
            let found_id = &found_id;
            scope.spawn(move || loop {
                if found_id.load(Ordering::Relaxed) != 0 || start.elapsed() >= budget {
                    break;
                }
                let chunk_start = next_start.fetch_add(SHA512_CHUNK_SIZE, Ordering::Relaxed);
                if chunk_start > MAX_SHA512_USER_ID {
                    break;
                }
                let chunk_end = (chunk_start + SHA512_CHUNK_SIZE - 1).min(MAX_SHA512_USER_ID);
                if let Some(id) = search_sha512_range(
                    chunk_start,
                    chunk_end,
                    targets,
                    Some(found_id),
                    start,
                    budget,
                ) {
                    record_min_positive(found_id, id);
                    break;
                }
            });
        }
    });

    let id = found_id.load(Ordering::Relaxed);
    if id > 0 {
        if local_db_debug() {
            eprintln!("[local-db] SHA-512 preimage found: userId={id}");
        }
        return Some(id);
    }

    if local_db_debug() {
        let reached = next_start.load(Ordering::Relaxed).min(MAX_SHA512_USER_ID);
        eprintln!(
            "[local-db] SHA-512 userId search hit {}s budget near i={reached}, giving up",
            budget.as_secs()
        );
    }
    None
}

/// Recover a userId by brute-forcing a single SHA-512 pre-image.
#[cfg(test)]
fn recover_user_id_from_sha512(hex_hash: &str) -> Option<i64> {
    recover_user_id_from_sha512_hashes_with_budget(
        &[hex_hash.to_string()],
        SHA512_BRUTE_FORCE_BUDGET,
    )
}

/// Return the userId shared by every `FSChatWindowFrame_` suffix, but only when
/// all suffixes are identical and parse as an integer. Returns `None` if the
/// suffixes disagree (which would otherwise collapse to a wrong shared tail).
fn unique_user_id(suffixes: &[String]) -> Option<i64> {
    let first = suffixes.first()?;
    if suffixes.iter().all(|s| s == first) {
        first.parse::<i64>().ok()
    } else {
        None
    }
}

fn longest_common_suffix(strings: &[String]) -> Option<String> {
    if strings.is_empty() {
        return None;
    }
    let reversed: Vec<Vec<char>> = strings.iter().map(|s| s.chars().rev().collect()).collect();
    let min_len = reversed.iter().map(|r| r.len()).min().unwrap_or(0);
    let mut common_len = 0;
    for i in 0..min_len {
        let ch = reversed[0][i];
        if reversed.iter().all(|r| r[i] == ch) {
            common_len = i + 1;
        } else {
            break;
        }
    }
    if common_len == 0 {
        return None;
    }
    Some(reversed[0][..common_len].iter().rev().collect())
}

// ---------------------------------------------------------------------------
// Key derivation (matches kakaocli KeyDerivation.swift)
// ---------------------------------------------------------------------------

fn hashed_device_uuid(uuid: &str) -> String {
    let sha1_hash = sha1::Sha1::digest(uuid.as_bytes());
    let sha256_hash = sha2::Sha256::digest(uuid.as_bytes());
    let mut combined = Vec::with_capacity(52);
    combined.extend_from_slice(&sha1_hash);
    combined.extend_from_slice(&sha256_hash);
    base64::engine::general_purpose::STANDARD.encode(&combined)
}

/// Derive the database file name from userId and UUID.
fn derive_database_name(user_id: i64, uuid: &str) -> String {
    let reversed_uuid: String = uuid.chars().rev().collect();
    let hawawa = format!("..F.{}.A.F.{}..|", user_id, reversed_uuid);

    // Salt: reversed base64(SHA1 || SHA256) of UUID
    let hashed = hashed_device_uuid(uuid);
    let salt: String = hashed.chars().rev().collect();

    let derived = pbkdf2_sha256(hawawa.as_bytes(), salt.as_bytes(), 100_000, 128);
    let hex_str = hex::encode(&derived);

    // Extract substring [28..106] (78 chars)
    hex_str[28..106].to_string()
}

/// Derive the SQLCipher encryption key.
fn derive_secure_key(user_id: i64, uuid: &str) -> String {
    let hashed = hashed_device_uuid(uuid);

    let uuid_prefix5: String = uuid.chars().take(5).collect();
    let uuid_drop7: String = uuid.chars().skip(7).collect();

    let parts = [
        "A",
        &hashed,
        "|",
        "F",
        &uuid_prefix5,
        "H",
        &user_id.to_string(),
        "|",
        &uuid_drop7,
    ];
    let hawawa: String = parts.join("F");
    let reversed_hawawa: String = hawawa.chars().rev().collect();

    // Salt: UUID from 30% offset to end
    let offset = (uuid.len() as f64 * 0.3) as usize;
    let salt = &uuid[offset..];

    let derived = pbkdf2_sha256(reversed_hawawa.as_bytes(), salt.as_bytes(), 100_000, 128);
    hex::encode(&derived)
}

/// PBKDF2-HMAC-SHA256
fn pbkdf2_sha256(password: &[u8], salt: &[u8], iterations: u32, key_len: usize) -> Vec<u8> {
    use hmac::{Hmac, Mac};
    type HmacSha256 = Hmac<sha2::Sha256>;

    let hash_len = 32; // SHA-256 output
    let blocks_needed = key_len.div_ceil(hash_len);
    let mut output = Vec::with_capacity(blocks_needed * hash_len);

    for block_num in 1..=blocks_needed as u32 {
        // U1 = PRF(password, salt || INT_32_BE(block_num))
        let mut mac = HmacSha256::new_from_slice(password).expect("HMAC accepts any key length");
        mac.update(salt);
        mac.update(&block_num.to_be_bytes());
        let mut u = mac.finalize().into_bytes().to_vec();
        let mut result = u.clone();

        for _ in 1..iterations {
            let mut mac =
                HmacSha256::new_from_slice(password).expect("HMAC accepts any key length");
            mac.update(&u);
            u = mac.finalize().into_bytes().to_vec();
            for (r, ui) in result.iter_mut().zip(u.iter()) {
                *r ^= ui;
            }
        }
        output.extend_from_slice(&result);
    }

    output.truncate(key_len);
    output
}

// ---------------------------------------------------------------------------
// Database path resolution
// ---------------------------------------------------------------------------

fn find_database_path(db_name: &str) -> Result<PathBuf> {
    let home = dirs::home_dir().context("No home directory")?;
    let container_dir = home.join(
        "Library/Containers/com.kakao.KakaoTalkMac/Data/Library/Application Support/com.kakao.KakaoTalkMac",
    );

    if !container_dir.exists() {
        anyhow::bail!(
            "KakaoTalk container directory not found: {}",
            container_dir.display()
        );
    }

    // Look for a FILE (not directory) matching the derived database name.
    // Must check it's a regular file — KakaoTalk also creates hex-named directories.
    if let Ok(entries) = std::fs::read_dir(&container_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if (name == db_name || name.starts_with(db_name))
                && entry.metadata().map(|m| m.is_file()).unwrap_or(false)
            {
                return Ok(entry.path());
            }
        }
    }

    // Fallback: look for any 78-char hex-named FILE (the DB naming convention).
    // Exclude -shm and -wal sidecar files.
    if let Ok(entries) = std::fs::read_dir(&container_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.len() == 78
                && name.chars().all(|c| c.is_ascii_hexdigit())
                && entry.metadata().map(|m| m.is_file()).unwrap_or(false)
            {
                return Ok(entry.path());
            }
        }
    }

    anyhow::bail!(
        "KakaoTalk database not found in {}. Derived name: {}",
        container_dir.display(),
        db_name
    )
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

pub struct LocalDbReader {
    conn: Connection,
}

impl LocalDbReader {
    fn open_with_resolved(user_id: i64, uuid: &str, db_path: &Path) -> Result<Self> {
        let secure_key = derive_secure_key(user_id, uuid);

        let conn = Connection::open_with_flags(
            db_path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("Failed to open database: {}", db_path.display()))?;

        // Configure SQLCipher
        conn.pragma_update(None, "cipher_compatibility", 3)?;
        conn.pragma_update(None, "key", &secure_key)?;

        // Verify the key works
        conn.execute_batch("SELECT count(*) FROM sqlite_master")
            .context(
                "Failed to decrypt KakaoTalk database. Key derivation may have failed. \
                 Ensure KakaoTalk is installed and logged in.",
            )?;

        Ok(Self { conn })
    }

    pub fn open() -> Result<Self> {
        let uuid = get_platform_uuid().context("Failed to get IOPlatformUUID")?;
        let user_id = get_user_id_from_plist().context("Failed to get KakaoTalk user ID")?;

        let db_name = derive_database_name(user_id, &uuid);
        if local_db_debug() {
            eprintln!("[local-db] uuid={uuid} user_id={user_id} derived_db_name={db_name}");
        }
        let db_path =
            find_database_path(&db_name).context("Failed to locate KakaoTalk local database")?;

        Self::open_with_resolved(user_id, &uuid, &db_path)
    }

    /// Check if the local database is accessible (for doctor command).
    pub fn check_access() -> Result<LocalDbStatus> {
        let home = dirs::home_dir().context("No home directory")?;
        let container_dir = home.join(
            "Library/Containers/com.kakao.KakaoTalkMac/Data/Library/Application Support/com.kakao.KakaoTalkMac",
        );

        let uuid = get_platform_uuid().ok();
        let user_id = get_user_id_from_plist().ok();
        let container_exists = container_dir.exists();

        let db_file = match (uuid.as_deref(), user_id) {
            (Some(u), Some(id)) => {
                let name = derive_database_name(id, u);
                find_database_path(&name).ok()
            }
            _ => None,
        };

        let decryptable = match (uuid.as_deref(), user_id, db_file.as_deref()) {
            (Some(u), Some(id), Some(path)) => Self::open_with_resolved(id, u, path).is_ok(),
            _ => false,
        };

        Ok(LocalDbStatus {
            uuid_available: uuid.is_some(),
            user_id_available: user_id.is_some(),
            container_exists,
            db_file_found: db_file.is_some(),
            db_path: db_file.map(|p| p.to_string_lossy().to_string()),
            decryptable,
        })
    }

    pub fn list_chats(&self, limit: usize) -> Result<Vec<LocalChat>> {
        let mut stmt = self.conn.prepare(
            "SELECT r.chatId, r.type, r.chatName, r.activeMembersCount,
                    r.lastLogId, r.lastUpdatedAt, r.countOfNewMessage,
                    COALESCE(u.displayName, u.friendNickName, u.nickName, '') as displayName
             FROM NTChatRoom r
             LEFT JOIN NTUser u ON r.directChatMemberUserId = u.userId AND u.linkId = 0
             ORDER BY r.lastUpdatedAt DESC
             LIMIT ?",
        )?;

        let rows = stmt
            .query_map([limit as i64], |row| {
                let chat_name: String = row.get::<_, String>(2).unwrap_or_default();
                let display_name: String = row.get::<_, String>(7).unwrap_or_default();
                let title = if chat_name.is_empty() {
                    display_name.clone()
                } else {
                    chat_name
                };
                Ok(LocalChat {
                    chat_id: row.get(0)?,
                    chat_type: row.get(1)?,
                    chat_name: title,
                    active_members_count: row.get(3).unwrap_or(0),
                    last_log_id: row.get(4).unwrap_or(0),
                    last_updated_at: row.get(5).unwrap_or(0),
                    unread_count: row.get(6).unwrap_or(0),
                    display_name,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn read_messages(
        &self,
        chat_id: i64,
        limit: usize,
        since_ts: Option<i64>,
    ) -> Result<Vec<LocalMessage>> {
        let (sql, params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) =
            if let Some(ts) = since_ts {
                (
                    "SELECT m.logId, m.chatId, m.authorId,
                        COALESCE(u.displayName, u.friendNickName, u.nickName, '') as senderName,
                        COALESCE(m.message, '') as message, m.type, m.sentAt
                 FROM NTChatMessage m
                 LEFT JOIN NTUser u ON m.authorId = u.userId AND u.linkId = 0
                 WHERE m.chatId = ? AND m.sentAt >= ?
                 ORDER BY m.sentAt DESC
                 LIMIT ?"
                        .to_string(),
                    vec![Box::new(chat_id), Box::new(ts), Box::new(limit as i64)],
                )
            } else {
                (
                    "SELECT m.logId, m.chatId, m.authorId,
                        COALESCE(u.displayName, u.friendNickName, u.nickName, '') as senderName,
                        COALESCE(m.message, '') as message, m.type, m.sentAt
                 FROM NTChatMessage m
                 LEFT JOIN NTUser u ON m.authorId = u.userId AND u.linkId = 0
                 WHERE m.chatId = ?
                 ORDER BY m.sentAt DESC
                 LIMIT ?"
                        .to_string(),
                    vec![Box::new(chat_id), Box::new(limit as i64)],
                )
            };

        let mut stmt = self.conn.prepare(&sql)?;
        let params_refs: Vec<&dyn rusqlite::types::ToSql> =
            params.iter().map(|p| p.as_ref()).collect();
        let rows = stmt
            .query_map(params_refs.as_slice(), |row| {
                Ok(LocalMessage {
                    log_id: row.get(0)?,
                    chat_id: row.get(1)?,
                    author_id: row.get(2).unwrap_or(0),
                    sender_name: row.get(3).unwrap_or_default(),
                    message: row.get(4).unwrap_or_default(),
                    message_type: row.get(5).unwrap_or(0),
                    sent_at: row.get(6).unwrap_or(0),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn search_messages(&self, query: &str, limit: usize) -> Result<Vec<LocalMessage>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.logId, m.chatId, m.authorId,
                    COALESCE(u.displayName, u.friendNickName, u.nickName, '') as senderName,
                    COALESCE(m.message, '') as message, m.type, m.sentAt
             FROM NTChatMessage m
             LEFT JOIN NTUser u ON m.authorId = u.userId AND u.linkId = 0
             WHERE m.message LIKE ?
             ORDER BY m.sentAt DESC
             LIMIT ?",
        )?;

        let pattern = format!("%{}%", query);
        let rows = stmt
            .query_map(rusqlite::params![pattern, limit as i64], |row| {
                Ok(LocalMessage {
                    log_id: row.get(0)?,
                    chat_id: row.get(1)?,
                    author_id: row.get(2).unwrap_or(0),
                    sender_name: row.get(3).unwrap_or_default(),
                    message: row.get(4).unwrap_or_default(),
                    message_type: row.get(5).unwrap_or(0),
                    sent_at: row.get(6).unwrap_or(0),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn schema(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, sql FROM sqlite_master WHERE type='table' ORDER BY name")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1).unwrap_or_default(),
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Find the memo chat (나와의 채팅) ID. Type 0 with activeMembersCount = 1.
    pub fn find_memo_chat_id(&self) -> Result<Option<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT chatId FROM NTChatRoom WHERE type = 0 AND activeMembersCount = 1 LIMIT 1",
        )?;
        let result = stmt.query_row([], |row| row.get::<_, i64>(0)).ok();
        Ok(result)
    }
}

#[derive(Debug, Serialize)]
pub struct LocalDbStatus {
    pub uuid_available: bool,
    pub user_id_available: bool,
    pub container_exists: bool,
    pub db_file_found: bool,
    pub db_path: Option<String>,
    pub decryptable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pbkdf2_sha256_produces_expected_length() {
        let result = pbkdf2_sha256(b"password", b"salt", 1, 32);
        assert_eq!(result.len(), 32);
    }

    #[test]
    fn pbkdf2_sha256_128_bytes() {
        let result = pbkdf2_sha256(b"test", b"salt", 1, 128);
        assert_eq!(result.len(), 128);
    }

    #[test]
    fn hashed_device_uuid_produces_base64() {
        let result = hashed_device_uuid("TEST-UUID");
        assert!(!result.is_empty());
        // SHA1 (20) + SHA256 (32) = 52 bytes → base64 ≈ 72 chars
        assert!(result.len() > 50);
    }

    #[test]
    fn longest_common_suffix_works() {
        let strings = vec!["abc123".to_string(), "def123".to_string()];
        assert_eq!(longest_common_suffix(&strings), Some("123".to_string()));
    }

    #[test]
    fn longest_common_suffix_none_when_empty() {
        let strings: Vec<String> = vec![];
        assert_eq!(longest_common_suffix(&strings), None);
    }

    #[test]
    fn longest_common_suffix_no_match() {
        let strings = vec!["abc".to_string(), "def".to_string()];
        assert_eq!(longest_common_suffix(&strings), None);
    }

    #[test]
    fn unique_user_id_accepts_identical_suffixes() {
        let s = vec!["199453377".to_string(), "199453377".to_string()];
        assert_eq!(unique_user_id(&s), Some(199453377));
    }

    #[test]
    fn unique_user_id_rejects_shared_tail() {
        // Different userIds that share a trailing run must NOT collapse to "3377".
        let s = vec!["199453377".to_string(), "23377".to_string()];
        assert_eq!(unique_user_id(&s), None);
    }

    #[test]
    fn unique_user_id_none_when_empty() {
        let s: Vec<String> = vec![];
        assert_eq!(unique_user_id(&s), None);
    }

    #[test]
    fn sha512_recovery_finds_small_preimage() {
        use sha2::Digest;
        let hash = hex::encode(sha2::Sha512::digest(b"12345"));
        assert_eq!(recover_user_id_from_sha512(&hash), Some(12345));
    }

    #[test]
    fn sha512_recovery_rejects_malformed_hash() {
        assert_eq!(recover_user_id_from_sha512("not-a-hash"), None);
    }

    #[test]
    fn saved_user_id_must_match_active_account_hash() {
        let user_id = 199453377;
        let hash = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{hash}"),
            plist::Value::Integer(1.into()),
        );

        assert!(dict_has_active_user_id(&dict, user_id));
        assert!(!dict_has_active_user_id(&dict, user_id + 1));
    }

    #[test]
    fn saved_user_id_rejects_inactive_account_hash() {
        let user_id = 199453377;
        let hash = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{hash}"),
            plist::Value::Integer(0.into()),
        );

        assert!(!dict_has_active_user_id(&dict, user_id));
    }

    #[test]
    fn decimal_counter_matches_to_string_across_rollovers() {
        let mut buf = [0u8; 20];
        let mut start = format_positive_decimal(1, &mut buf);
        for n in 1..=10_005_i64 {
            assert_eq!(std::str::from_utf8(&buf[start..]).unwrap(), n.to_string());
            increment_decimal(&mut buf, &mut start);
        }

        for boundary in [999_999_i64, 99_999_999_i64, 9_999_999_999_i64] {
            let mut b = [0u8; 20];
            let mut s = format_positive_decimal(boundary, &mut b);
            assert_eq!(std::str::from_utf8(&b[s..]).unwrap(), boundary.to_string());
            increment_decimal(&mut b, &mut s);
            assert_eq!(
                std::str::from_utf8(&b[s..]).unwrap(),
                (boundary + 1).to_string()
            );
        }
    }

    #[test]
    fn sha512_recovery_finds_parallel_preimage() {
        let target_id = SHA512_FAST_PATH_END + 37_543;
        let hash = hex::encode(sha2::Sha512::digest(target_id.to_string().as_bytes()));
        assert_eq!(recover_user_id_from_sha512(&hash), Some(target_id));
    }

    #[test]
    fn extract_active_account_hashes_falls_back_to_other_revision_keys() {
        let user_id = 199453377;
        let hash = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
        let upper_hash = hash.to_ascii_uppercase();
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{EMPTY_ACCOUNT_HASH}"),
            plist::Value::Integer(1.into()),
        );
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{hash}"),
            plist::Value::Integer(0.into()),
        );
        dict.insert(
            format!("GETCONFREVISON:{upper_hash}"),
            plist::Value::Integer(42.into()),
        );
        dict.insert(
            format!("SINCE:{hash}"),
            plist::Value::Integer(1700000000.into()),
        );

        assert_eq!(extract_active_account_hashes(&dict), vec![hash.clone()]);
        assert!(dict_has_active_user_id(&dict, user_id));
    }

    #[test]
    fn extract_active_account_hashes_falls_back_to_string_and_data_keys() {
        let user_id = 199453377;
        let hash = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("GETCONFETC:{EMPTY_ACCOUNT_HASH}"),
            plist::Value::Data(vec![1, 2, 3]),
        );
        dict.insert(
            format!("MIGRATEDVERSION:{hash}"),
            plist::Value::String("26.10.0".into()),
        );

        assert_eq!(extract_active_account_hashes(&dict), vec![hash]);
        assert!(dict_has_active_user_id(&dict, user_id));
    }

    #[test]
    fn extract_active_account_hashes_ignores_floats_booleans_and_zeros() {
        let user_id = 199453377;
        let hash = hex::encode(sha2::Sha512::digest(user_id.to_string().as_bytes()));
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{hash}"),
            plist::Value::Real(f64::NAN),
        );
        dict.insert(format!("GETCONFREVISON:{hash}"), plist::Value::Real(1e300));
        dict.insert(format!("NOTICE:{hash}"), plist::Value::Boolean(true));
        dict.insert(format!("SINCE:{hash}"), plist::Value::Integer(0.into()));
        dict.insert(
            format!("MIGRATEDVERSION:{hash}"),
            plist::Value::String(String::new()),
        );

        assert!(extract_active_account_hashes(&dict).is_empty());
        assert!(!dict_has_active_user_id(&dict, user_id));
    }

    #[test]
    fn extract_active_account_hashes_ranks_designated_friends_first() {
        let h_active = hex::encode(sha2::Sha512::digest(b"111"));
        let h_other = hex::encode(sha2::Sha512::digest(b"222"));
        let mut dict = plist::Dictionary::new();
        dict.insert(
            format!("DESIGNATEDFRIENDSREVISION:{h_active}"),
            plist::Value::Integer(5.into()),
        );
        dict.insert(
            format!("GETCONFREVISON:{h_other}"),
            plist::Value::Integer(10.into()),
        );
        dict.insert(format!("SINCE:{h_other}"), plist::Value::Integer(20.into()));

        assert_eq!(
            extract_active_account_hashes(&dict),
            vec![h_active, h_other]
        );
    }

    #[test]
    fn extract_user_id_from_dicts_prefers_direct_strategy_across_all_plists() {
        let unreachable_hash = hex::encode(sha2::Sha512::digest(b"99999999999999"));
        let mut first = plist::Dictionary::new();
        first.insert(
            format!("GETCONFREVISON:{unreachable_hash}"),
            plist::Value::Integer(1.into()),
        );

        let mut second = plist::Dictionary::new();
        second.insert("KAKAO_USER_ID".into(), plist::Value::Integer(424242.into()));

        let dicts = vec![
            (PathBuf::from("first.plist"), first),
            (PathBuf::from("second.plist"), second),
        ];

        // Even with a 1ms SHA-512 budget, Pass 1 finds the direct key in `second`
        // without touching Pass 2.
        let id = extract_user_id_from_dicts(&dicts, None, Duration::from_millis(1)).unwrap();
        assert_eq!(id, 424242);
    }

    #[test]
    fn collect_kakao_plist_paths_orders_hex_before_plain_and_global() {
        let home = tempfile::tempdir().unwrap();
        let container = home
            .path()
            .join("Library/Containers/com.kakao.KakaoTalkMac/Data/Library/Preferences");
        let global = home.path().join("Library/Preferences");
        std::fs::create_dir_all(&container).unwrap();
        std::fs::create_dir_all(&global).unwrap();

        let plain = container.join("com.kakao.KakaoTalkMac.plist");
        let hex_a = container.join("com.kakao.KakaoTalkMac.0123456789ABCDEF.plist");
        let hex_b = container.join("com.kakao.KakaoTalkMac.FEDCBA9876543210.plist");
        let other = container.join("APMAnalyticsSuiteName.plist");
        let global_plist = global.join("com.kakao.KakaoTalkMac.plist");

        for p in [&plain, &hex_a, &hex_b, &other, &global_plist] {
            std::fs::write(p, b"").unwrap();
        }

        let paths = collect_kakao_plist_paths(home.path());
        assert_eq!(paths, vec![hex_a, hex_b, plain, global_plist]);
    }
}
