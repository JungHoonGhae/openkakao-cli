use std::path::Path;

use openkakao_cli::ax_tree::{
    button_with_shortcut, chat_row, check_composer_ready, check_menu_interference, composer_mode,
    find_main_window, inspect_chat_window, member_count, message_from_row, mode_banner,
    pick_chat_window, pick_delete_confirm, probe_selectors, read_chat_list, saveable_file_card,
    select_delete_menu_item, sheet_buttons, unknown_message, unparsed_unread_warning,
    validate_chat_window_sheets, verify_text_delivery, AxTreeNode, AxWindowSnapshot, ChatListNode,
    ChatListReadError, ChatListRowData, ChatListSource, ComposerMode, DeleteScope, DeliveryRow,
};
use openkakao_cli::error::{error_code, ErrorCode};
use serde::Deserialize;

fn load_fixture<T: for<'de> Deserialize<'de>>(name: &str) -> T {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/ax")
        .join(name);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read fixture {}: {err}", path.display()));
    serde_json::from_str(&raw)
        .unwrap_or_else(|err| panic!("failed to parse fixture {}: {err}", path.display()))
}

#[test]
fn positive_chat_window_26_9_matches_composer_buttons_and_rows() {
    let window: AxWindowSnapshot = load_fixture("chat_window_26_9.json");
    assert_eq!(window.title.as_deref(), Some("Room-Alpha"));
    assert_eq!(
        pick_chat_window(std::slice::from_ref(&window), "Room-Alpha").unwrap(),
        0
    );

    let inspected = inspect_chat_window(&window.root)
        .unwrap()
        .expect("chat window elements must resolve");
    assert_eq!(inspected.input_field_id, 41);
    assert_eq!(inspected.message_table_id, 4);
    assert_eq!(inspected.send_button_id, Some(42));
    assert_eq!(inspected.composer_mode, ComposerMode::Normal);
    assert_eq!(inspected.composer_value.as_deref(), Some(""));
    assert_eq!(inspected.send_button_enabled, Some(false));
    assert_eq!(check_composer_ready(&window.root, false).unwrap(), None);
    assert_eq!(button_with_shortcut(&window.root, "⌘O").unwrap(), Some(43));
    assert_eq!(validate_chat_window_sheets(&window.root).unwrap(), None);

    let mut buttons = Vec::new();
    window.root.find_all("AXButton", &mut buttons);
    let members = buttons
        .iter()
        .find_map(|b| b.title.as_deref().and_then(member_count));
    assert_eq!(members, Some(4));

    let table = window.root.find_first("AXTable").unwrap();
    let center = table.center_x();
    let mut rows = Vec::new();
    table.find_all("AXRow", &mut rows);
    let messages: Vec<_> = rows
        .iter()
        .filter_map(|row| message_from_row(row, center))
        .collect();
    assert_eq!(messages.len(), 3);
    assert!(!messages[0].outgoing);
    assert_eq!(messages[0].sender.as_deref(), Some("User-A"));
    assert_eq!(messages[0].text, "Hello synthetic message");
    assert!(messages[1].outgoing);
    assert_eq!(messages[1].text, "Synthetic reply text");
    assert!(messages[2].outgoing);
    assert_eq!(messages[2].text, "[파일]");

    // Verify threaded reply (댓글) and 1:1 reply (답장) modes on 26.9+.
    assert_eq!(composer_mode(Some("답장 메시지 입력")), ComposerMode::Reply);
    assert_eq!(composer_mode(Some("댓글 메시지 입력")), ComposerMode::Reply);
    assert_eq!(composer_mode(Some("수정 메시지 입력")), ComposerMode::Edit);
    assert_eq!(mode_banner("User-A에게 답장"), ComposerMode::Reply);
    assert_eq!(mode_banner("User-A에게 댓글"), ComposerMode::Reply);
    assert_eq!(mode_banner("메시지 수정"), ComposerMode::Edit);

    let probes = probe_selectors(None, Some(&window.root));
    assert!(probes.iter().all(|p| p.matched), "probes={probes:?}");
}

#[test]
fn positive_chat_window_26_10_reads_file_card_and_unknown_fallback() {
    let window: AxWindowSnapshot = load_fixture("chat_window_26_10_file_card.json");
    let table = window.root.find_first("AXTable").unwrap();
    let center = table.center_x();
    let mut rows = Vec::new();
    table.find_all("AXRow", &mut rows);
    assert_eq!(rows.len(), 3);

    // Row 0: 26.10 AXGroup("파일") card without 공유 button
    let file_msg = message_from_row(rows[0], center).expect("26.10 file card must parse");
    assert_eq!(file_msg.text, "[파일]");
    assert!(!file_msg.outgoing);
    assert_eq!(file_msg.sender.as_deref(), Some("User-A"));
    assert_eq!(file_msg.time.as_deref(), Some("오후 1:08"));
    assert!(saveable_file_card(rows[0]));

    // Row 1: unknown kind (poll card) falls back to [알 수 없음], never silently skipped
    assert!(message_from_row(rows[1], center).is_none());
    let unknown = unknown_message(rows[1], center).expect("unknown card must surface");
    assert_eq!(unknown.text, "[알 수 없음]");
    assert!(!unknown.outgoing);
    assert_eq!(unknown.sender.as_deref(), Some("User-B"));

    // Row 2: date separator has neither profile button nor clock -> skipped
    assert!(message_from_row(rows[2], center).is_none());
    assert!(unknown_message(rows[2], center).is_none());
}

#[test]
fn positive_chat_list_26_10_strips_kind_prefixes_and_reads_counts() {
    let main_window: AxWindowSnapshot = load_fixture("chat_list_26_10_prefixes.json");
    assert_eq!(
        find_main_window(std::slice::from_ref(&main_window)).unwrap(),
        0
    );

    let table = main_window.root.find_first("AXTable").unwrap();
    let mut rows = Vec::new();
    table.find_all("AXRow", &mut rows);
    let parsed: Vec<_> = rows.iter().filter_map(|row| chat_row(row)).collect();
    assert_eq!(parsed.len(), 3);

    assert_eq!(parsed[0].name, "User-Self");
    assert_eq!(parsed[0].unread, 0);
    assert_eq!(parsed[0].members, None);
    assert_eq!(parsed[0].preview, "Synthetic memo note");

    assert_eq!(parsed[1].name, "Room-Open");
    assert_eq!(parsed[1].members, Some(12));
    assert_eq!(parsed[1].unread, 5);

    assert_eq!(parsed[2].name, "Room-Team");
    assert_eq!(parsed[2].members, Some(4));
    assert_eq!(parsed[2].unread, 2);

    let probes = probe_selectors(Some(&main_window.root), None);
    assert!(probes.iter().all(|p| p.matched), "probes={probes:?}");
}

/// KakaoTalk 26.11 labels the counts ("안읽음 3", "5명") and appends the
/// row's state to its time. The comma and "999+" forms are assumed, not seen.
#[test]
fn positive_chat_list_26_11_reads_labelled_counts_and_plain_time() {
    let main_window: AxWindowSnapshot = load_fixture("chat_list_26_11_labels.json");
    let mut rows = Vec::new();
    main_window.root.find_all("AXRow", &mut rows);
    let parsed: Vec<_> = rows
        .iter()
        .filter_map(|row| chat_row(row))
        .inspect(|row| assert_eq!(row.unread_unparsed, row.name == "Room-Unknown"))
        .map(|row| (row.name, row.unread, row.members, row.timestamp))
        .collect();
    let row = |name: &str, unread, members, time: &str| {
        (name.to_string(), unread, members, time.to_string())
    };
    assert_eq!(
        parsed,
        [
            row("Room-Pinned", 3, None, "어제"),
            row("Room-Team", 0, Some(5), "9월 9일"),
            row("Room-Large", 1234, Some(1234), "2026. 9. 9."),
            row("Room-Capped", 999, None, "오후 3:14"),
            // A dot without a count, below an empty time.
            row("Room-News", 0, None, ""),
            row("Room-Unknown", 0, None, "어제"),
        ]
    );
}

/// KakaoTalk 26.11 appends other alerts to the badge ("안읽음 1, 멘션 알림",
/// #102). Only the mention form was reported; the other tails are made up.
#[test]
fn unread_badge_count_is_read_before_any_tail() {
    let parse = |badge: &str| {
        let row: AxTreeNode = serde_json::from_value(serde_json::json!({
            "id": 1,
            "role": "AXRow",
            "children": [
                {"id": 2, "role": "AXStaticText", "value": "Room-Mention",
                 "frame": {"x": 133.0, "y": 100.0, "width": 80.0, "height": 18.0}},
                {"id": 3, "role": "AXStaticText", "value": "어제",
                 "frame": {"x": 310.0, "y": 102.0, "width": 60.0, "height": 16.0}},
                {"id": 4, "role": "AXStaticText", "value": badge,
                 "frame": {"x": 346.0, "y": 123.0, "width": 24.0, "height": 18.0}},
            ],
        }))
        .unwrap();
        let row = chat_row(&row).unwrap();
        assert_eq!(row.timestamp, "어제", "{badge}");
        assert_eq!(row.members, None, "{badge}");
        (badge.to_string(), row.unread, row.unread_unparsed)
    };
    let expected = [
        ("안읽음 12", 12, false),
        ("안읽음 1,234", 1234, false),
        ("안읽음 1, 멘션 알림", 1, false),
        ("안읽음 1,234, 멘션 알림", 1234, false),
        ("안읽음 999+, 멘션 알림", 999, false),
        ("안읽음 7, 모르는 상태", 7, false),
        ("안읽음 7, 멘션 알림, 모르는 상태", 7, false),
        // A digit in the tail is not part of the count.
        ("안읽음 7, 2개 상태", 7, false),
        // No count: 0, with the warning.
        ("안읽음", 0, true),
        ("안읽음, 멘션 알림", 0, true),
        ("안읽음 멘션 알림", 0, true),
        ("안읽음 상태, 7", 0, true),
    ];
    assert_eq!(
        expected.map(|(badge, _, _)| parse(badge)),
        expected.map(|(badge, unread, unparsed)| (badge.to_string(), unread, unparsed))
    );
}

#[test]
fn unread_warning_only_when_a_badge_was_not_understood() {
    assert_eq!(unparsed_unread_warning(0), None);
    assert!(unparsed_unread_warning(2).unwrap().contains("2 chat-list"));
    // The bare counts of 26.8 are understood.
    let main_window: AxWindowSnapshot = load_fixture("chat_list_26_10_prefixes.json");
    let mut rows = Vec::new();
    main_window.root.find_all("AXRow", &mut rows);
    assert!(rows
        .iter()
        .filter_map(|row| chat_row(row))
        .all(|row| !row.unread_unparsed));
}

#[test]
fn negative_chat_dialog_open_rejects_interactive_sheet_and_accepts_ack_only() {
    #[derive(Deserialize)]
    struct Fixture {
        blocking_question_window: AxTreeNode,
        ack_only_alert_window: AxTreeNode,
    }
    let fixture: Fixture = load_fixture("negative_chat_dialog_open.json");

    let err = validate_chat_window_sheets(&fixture.blocking_question_window)
        .expect_err("interactive 2-button sheet must fail with ChatDialogOpen");
    assert_eq!(error_code(&err), Some(ErrorCode::ChatDialogOpen));

    let ack = validate_chat_window_sheets(&fixture.ack_only_alert_window)
        .expect("lone enabled 확인 alert is dismissable")
        .expect("must return ok button id");
    assert_eq!(ack.0, 13);
}

#[test]
fn negative_composer_busy_rejects_draft_and_pending_reply_mode() {
    #[derive(Deserialize)]
    struct Fixture {
        draft_present_window: AxTreeNode,
        pending_reply_mode_window: AxTreeNode,
    }
    let fixture: Fixture = load_fixture("negative_composer_busy.json");

    let draft_err = check_composer_ready(&fixture.draft_present_window, false)
        .expect_err("unsent draft must refuse without --discard-draft");
    assert_eq!(error_code(&draft_err), Some(ErrorCode::ComposerBusy));
    assert_eq!(
        check_composer_ready(&fixture.draft_present_window, true).unwrap(),
        Some("synthetic unsent draft text".to_string())
    );

    let reply_err = check_composer_ready(&fixture.pending_reply_mode_window, false)
        .expect_err("pending reply mode must fail with ComposerBusy");
    assert_eq!(error_code(&reply_err), Some(ErrorCode::ComposerBusy));
}

#[test]
fn negative_delivery_uncertain_rejects_unproven_commits() {
    #[derive(Deserialize)]
    struct Case {
        before: Vec<DeliveryRow>,
        after: Vec<DeliveryRow>,
        appended_start: Option<usize>,
        composer_value: Option<String>,
    }
    #[derive(Deserialize)]
    struct Fixture {
        target: String,
        duplicate_unchanged: Case,
        composer_not_cleared: Case,
        incoming_only_same_text: Case,
        positive_verified: Case,
    }
    let fixture: Fixture = load_fixture("negative_delivery_uncertain.json");

    for (label, case) in [
        ("duplicate_unchanged", &fixture.duplicate_unchanged),
        ("composer_not_cleared", &fixture.composer_not_cleared),
        ("incoming_only_same_text", &fixture.incoming_only_same_text),
    ] {
        let err = verify_text_delivery(
            &case.before,
            &case.after,
            case.appended_start,
            &fixture.target,
            case.composer_value.as_deref(),
        )
        .expect_err(&format!("{label} must fail with DeliveryUncertain"));
        assert_eq!(
            error_code(&err),
            Some(ErrorCode::DeliveryUncertain),
            "case={label}"
        );
    }

    verify_text_delivery(
        &fixture.positive_verified.before,
        &fixture.positive_verified.after,
        fixture.positive_verified.appended_start,
        &fixture.target,
        fixture.positive_verified.composer_value.as_deref(),
    )
    .expect("positive verified case must succeed");
}

#[test]
fn negative_chat_window_not_open_rejects_substring_title() {
    #[derive(Deserialize)]
    struct Fixture {
        target: String,
        windows: Vec<AxWindowSnapshot>,
    }
    let fixture: Fixture = load_fixture("negative_chat_window_not_open.json");

    let err = pick_chat_window(&fixture.windows, &fixture.target)
        .expect_err("substring match must fail with ChatWindowNotOpen");
    assert_eq!(error_code(&err), Some(ErrorCode::ChatWindowNotOpen));
}

#[test]
fn negative_chat_ambiguous_rejects_duplicate_exact_titles() {
    #[derive(Deserialize)]
    struct Fixture {
        target: String,
        windows: Vec<AxWindowSnapshot>,
    }
    let fixture: Fixture = load_fixture("negative_chat_ambiguous.json");

    let err = pick_chat_window(&fixture.windows, &fixture.target)
        .expect_err("two exact-title windows must fail with ChatAmbiguous");
    assert_eq!(error_code(&err), Some(ErrorCode::ChatAmbiguous));
}

#[test]
fn negative_delete_unavailable_rejects_missing_scope_and_mismatched_sheet() {
    #[derive(Deserialize)]
    struct Fixture {
        memo_or_expired_menu_items: Vec<String>,
        mismatched_scope_sheet: AxTreeNode,
    }
    let fixture: Fixture = load_fixture("negative_delete_unavailable.json");

    let err = select_delete_menu_item(&fixture.memo_or_expired_menu_items, DeleteScope::Everyone)
        .expect_err("absent Everyone item must fail with DeleteUnavailable");
    assert_eq!(error_code(&err), Some(ErrorCode::DeleteUnavailable));
    assert_eq!(
        select_delete_menu_item(&fixture.memo_or_expired_menu_items, DeleteScope::Me).unwrap(),
        3
    );

    let texts = fixture.mismatched_scope_sheet.static_texts();
    let buttons: Vec<_> = sheet_buttons(&fixture.mismatched_scope_sheet)
        .into_iter()
        .map(|(_, b)| b)
        .collect();
    assert_eq!(
        pick_delete_confirm(&texts, &buttons, DeleteScope::Everyone),
        None,
        "Me-headed confirmation must never confirm Everyone delete"
    );
    assert_eq!(
        pick_delete_confirm(&texts, &buttons, DeleteScope::Me),
        Some(1)
    );
}

#[test]
fn negative_user_active_menu_rejects_interference_and_allows_resting_cursor() {
    #[derive(Deserialize)]
    struct Case {
        name: String,
        preexisting_menu_windows: usize,
        cursor_over_menu: bool,
        idle_secs: Option<u64>,
        expect_user_active: bool,
    }
    #[derive(Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }
    let fixture: Fixture = load_fixture("negative_user_active_menu.json");
    assert_eq!(fixture.cases.len(), 4);

    for case in &fixture.cases {
        let res = check_menu_interference(
            case.preexisting_menu_windows,
            case.cursor_over_menu,
            case.idle_secs,
        );
        if case.expect_user_active {
            let err = res.expect_err(&format!("{} must fail with UserActive", case.name));
            assert_eq!(error_code(&err), Some(ErrorCode::UserActive));
        } else {
            res.unwrap_or_else(|e| panic!("{} must pass: {e:#}", case.name));
        }
    }
}

/// A chat list held in memory that counts what a reader asks of it.
#[derive(Default)]
struct CountingList {
    reads: usize,
    attributes: usize,
    /// Stop answering after this many reads: out of time, or a call timeout.
    out_of_time_after: Option<usize>,
    no_answer_at: Option<usize>,
}

impl<'a> CountingList {
    /// The reader `ax-chats` used through 1.20.0: every node of the window,
    /// eleven attributes each, then the rows picked out of that.
    fn read_whole_window(&mut self, node: &'a AxTreeNode) {
        self.read_window(node, true);
    }

    /// The window without its lists' rows, as `ax-chats` finds the table now.
    fn read_window_frame(&mut self, node: &'a AxTreeNode) {
        self.read_window(node, false);
    }

    fn read_window(&mut self, node: &'a AxTreeNode, rows: bool) {
        self.reads += 1;
        self.attributes += 11;
        if rows || node.role != "AXTable" {
            for child in &node.children {
                self.read_window(child, rows);
            }
        }
    }
}

struct Counted<'a, 'b>(&'b mut CountingList, std::marker::PhantomData<&'a ()>);

impl<'a> ChatListSource for Counted<'a, '_> {
    type Element = &'a AxTreeNode;

    fn read(
        &mut self,
        element: &&'a AxTreeNode,
        attributes: &[&str],
    ) -> Result<ChatListNode<&'a AxTreeNode>, ChatListReadError> {
        self.0.reads += 1;
        self.0.attributes += attributes.len();
        if self.0.no_answer_at == Some(self.0.reads) {
            return Err(ChatListReadError::NoAnswer);
        }
        let asked = |name: &str| attributes.contains(&name);
        let rows_only = asked("AXRows");
        Ok(ChatListNode {
            role: if asked("AXRole") {
                element.role.clone()
            } else {
                String::new()
            },
            value: element.value.clone().filter(|_| asked("AXValue")),
            y: element.frame.map(|f| f.y).filter(|_| asked("AXPosition")),
            children: element
                .children
                .iter()
                .filter(|child| asked("AXChildren") || (rows_only && child.role == "AXRow"))
                .collect(),
        })
    }

    fn out_of_time(&self) -> bool {
        self.0
            .out_of_time_after
            .is_some_and(|limit| self.0.reads >= limit)
    }
}

fn read_counted(
    window: &AxTreeNode,
    counts: &mut CountingList,
) -> anyhow::Result<Vec<ChatListRowData>> {
    let (rows, truncated) = read_limited(window, counts, None)?;
    assert!(!truncated);
    Ok(rows)
}

fn read_limited(
    window: &AxTreeNode,
    counts: &mut CountingList,
    limit: Option<usize>,
) -> anyhow::Result<(Vec<ChatListRowData>, bool)> {
    let table = window.find_first("AXTable").unwrap();
    read_chat_list(
        &mut Counted(counts, std::marker::PhantomData),
        &table,
        limit,
    )
}

/// What the whole-window reader returned.
fn rows_of_whole_window(window: &AxTreeNode) -> Vec<ChatListRowData> {
    let mut rows = Vec::new();
    window
        .find_first("AXTable")
        .unwrap()
        .find_all("AXRow", &mut rows);
    rows.into_iter().filter_map(chat_row).collect()
}

/// The 26.11 fixture's rows repeated to `rows` rows.
fn long_chat_list(rows: usize) -> AxTreeNode {
    let mut window = load_fixture::<AxWindowSnapshot>("chat_list_26_11_labels.json").root;
    let table = window
        .children
        .iter_mut()
        .find(|child| child.role == "AXTable")
        .unwrap();
    let pattern = std::mem::take(&mut table.children);
    table.children = pattern.into_iter().cycle().take(rows).collect();
    for (index, row) in table.children.iter_mut().enumerate() {
        row.children[0].children[0].value = Some(format!("Room-{index}"));
    }
    window
}

#[test]
fn the_chat_list_reader_returns_what_the_whole_window_reader_did() {
    for fixture in [
        "chat_list_26_10_prefixes.json",
        "chat_list_26_11_labels.json",
    ] {
        let window: AxWindowSnapshot = load_fixture(fixture);
        assert_eq!(
            read_counted(&window.root, &mut CountingList::default()).unwrap(),
            rows_of_whole_window(&window.root),
            "{fixture}"
        );
    }
    let window = long_chat_list(600);
    let read = read_counted(&window, &mut CountingList::default()).unwrap();
    assert_eq!(read.len(), 600);
    assert_eq!(read, rows_of_whole_window(&window));
}

/// Accessibility has no public read below an element's children, so a list of
/// texts still takes one read per node (plus one for the table's rows); what
/// falls is the work KakaoTalk does for each.
#[test]
fn a_long_chat_list_costs_a_third_of_the_attributes() {
    let window = long_chat_list(600);
    let mut before = CountingList::default();
    before.read_whole_window(&window);
    let mut after = CountingList::default();
    after.read_window_frame(&window);
    read_counted(&window, &mut after).unwrap();
    println!(
        "600 rows: {} reads / {} attributes before, {} / {} after",
        before.reads, before.attributes, after.reads, after.attributes
    );
    assert_eq!(after.reads, before.reads + 1);
    assert!(after.attributes * 3 < before.attributes);
}

/// The list's columns, the rest of the window and anything hanging below a
/// text add no reads to the row walk.
#[test]
fn only_the_rows_are_read() {
    let mut window = long_chat_list(60);
    let mut lean = CountingList::default();
    let expected = read_counted(&window, &mut lean).unwrap();

    let extra = |role: &str, children: Vec<AxTreeNode>| AxTreeNode {
        role: role.to_string(),
        children,
        ..Default::default()
    };
    window.children.push(extra(
        "AXGroup",
        vec![extra("AXButton", Vec::new()), extra("AXImage", Vec::new())],
    ));
    let table = window
        .children
        .iter_mut()
        .find(|child| child.role == "AXTable")
        .unwrap();
    for row in &mut table.children {
        row.children[0]
            .children
            .iter_mut()
            .filter(|node| node.role == "AXTextArea")
            .for_each(|text| text.children.push(extra("AXLink", Vec::new())));
    }
    table.children.push(extra("AXColumn", Vec::new()));

    let mut crowded = CountingList::default();
    assert_eq!(read_counted(&window, &mut crowded).unwrap(), expected);
    assert_eq!(crowded.reads, lean.reads);
}

#[test]
fn an_unfinished_chat_list_is_an_error_not_a_shorter_list() {
    let window = long_chat_list(600);
    let mut full = CountingList::default();
    read_counted(&window, &mut full).unwrap();
    for limit in [0, 1, 2, full.reads / 2, full.reads - 1] {
        for mut counts in [
            CountingList {
                out_of_time_after: Some(limit),
                ..Default::default()
            },
            CountingList {
                no_answer_at: Some(limit + 1),
                ..Default::default()
            },
        ] {
            let error = read_counted(&window, &mut counts).unwrap_err();
            assert_eq!(error_code(&error), Some(ErrorCode::ChatListTimeout));
        }
    }
    let json = openkakao_cli::error::error_json(
        &read_counted(
            &window,
            &mut CountingList {
                out_of_time_after: Some(9),
                ..Default::default()
            },
        )
        .unwrap_err(),
    );
    assert_eq!(json["error"]["code"], "chat_list_timeout");
    assert!(json["error"]["fix"].as_str().unwrap().contains("--limit"));
}

/// `--limit N` reads the first N rows and nothing of the ones below them.
#[test]
fn a_limited_chat_list_costs_its_limit_not_the_list() {
    let short = long_chat_list(60);
    let long = long_chat_list(600);
    let whole = read_counted(&long, &mut CountingList::default()).unwrap();
    let mut reads = Vec::new();
    for limit in [6, 12, 24] {
        let mut counts = CountingList::default();
        let (rows, truncated) = read_limited(&long, &mut counts, Some(limit)).unwrap();
        assert_eq!(rows, whole[..limit]);
        assert!(truncated);

        let mut same = CountingList::default();
        read_limited(&short, &mut same, Some(limit)).unwrap();
        assert_eq!(same.reads, counts.reads);
        // Time for exactly these reads is enough; the rest is never asked for.
        let mut exact = CountingList {
            out_of_time_after: Some(counts.reads),
            ..Default::default()
        };
        assert!(read_limited(&long, &mut exact, Some(limit)).is_ok());
        println!("600 rows, limit {limit}: {} reads", counts.reads);
        reads.push(counts.reads);
    }
    // One read lists the rows; the rest grows with the limit.
    assert_eq!(reads[1] - 1, 2 * (reads[0] - 1));
    assert_eq!(reads[2] - 1, 4 * (reads[0] - 1));
}

#[test]
fn a_limit_the_list_does_not_exceed_is_not_truncated() {
    let window = long_chat_list(12);
    let whole = read_counted(&window, &mut CountingList::default()).unwrap();
    for (limit, count, cut) in [(11, 11, true), (12, 12, false), (50, 12, false)] {
        let (rows, truncated) =
            read_limited(&window, &mut CountingList::default(), Some(limit)).unwrap();
        assert_eq!((rows.as_slice(), truncated), (&whole[..count], cut));
    }
}
