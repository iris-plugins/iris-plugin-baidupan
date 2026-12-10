use super::*;
use iris_plugin_sdk::api::SidebarPanel;

const NOW: u64 = 1_700_000_000_000;

fn panel_of(cmds: &[HostCommand]) -> &SidebarPanel {
    cmds.iter()
        .find_map(|c| match c {
            HostCommand::SetSidebar { panel: Some(p) } => Some(p.as_ref()),
            _ => None,
        })
        .expect("SetSidebar")
}

fn action_ids(panel: &SidebarPanel) -> Vec<String> {
    let mut ids = Vec::new();
    for w in panel.sections.iter().flat_map(|s| &s.widgets) {
        match w {
            Widget::ButtonGroup { buttons } => {
                ids.extend(buttons.iter().map(|b| b.action_id.clone()))
            }
            Widget::Button { action_id, .. } => ids.push(action_id.clone()),
            _ => {}
        }
    }
    ids
}

fn command_with_uri(id: &str, uri: &str) -> HostEvent<Value> {
    let raw = json!({
        "event": "window", "window": "1",
        "generation": {"media": "0", "seek": "0", "context": "0"},
        "body": {"event": "command", "id": id, "snapshot": {
            "media": "1", "uri": uri, "title": null, "kind": "video",
            "position": 0.0, "duration": 0.0, "paused": false, "volume": 100.0,
            "muted": false, "speed": 1.0, "favorite": false, "chapter": null,
            "is_live": false, "buffering": false
        }}
    });
    iris_plugin_sdk::json::decode(
        raw.to_string().as_bytes(),
        iris_plugin_sdk::api::v2::MESSAGE_LIMIT,
    )
    .unwrap()
}

fn opened() -> HostEvent<Value> {
    HostEvent::WindowOpened { snapshot: None }
}

#[test]
fn settings_panel_groups_account_playback_browse_advanced_without_manual_buttons() {
    let mut plugin = BaiduPanPlugin::default();
    let mut host = MockHost::default();
    let cmds = plugin.event(win(opened()), &mut host, NOW).unwrap();
    let panel = panel_of(&cmds);
    let headings: Vec<_> = panel.sections.iter().map(|s| s.heading.as_str()).collect();
    assert_eq!(headings, ["账号", "播放", "浏览", "高级"]);
    let ids = action_ids(panel);
    assert!(ids.contains(&"start_qr".into()) && ids.contains(&"login".into()));
    assert!(!ids.iter().any(|i| i == "poll_qr" || i == "refresh_account"));
    // The direct-link API lives under 高级 for every login mode.
    assert!(
        panel.sections[3]
            .widgets
            .iter()
            .any(|w| matches!(w, Widget::Select { id, .. } if id == "openapi_link_api"))
    );
    assert!(panel.timer.is_none());

    plugin.session = StoredSession::parse_cookie_input("BDUSS=abc").unwrap();
    plugin.session.uid = 1;
    plugin.session.username = Some("cat".into());
    plugin.quota = Some(auth::QuotaInfo {
        used: 1 << 30,
        total: 2 << 30,
    });
    let cmds = plugin.sync_ui(&plugin.windows[&Id(1)]);
    let panel = panel_of(&cmds);
    let ids = action_ids(panel);
    assert!(!ids.iter().any(|i| i == "refresh_account" || i == "poll_qr"));
    assert!(panel.sections[0].widgets.iter().any(
        |w| matches!(w, Widget::Stat { label, value, .. } if label == "cat" && value.contains("已用"))
    ));
    assert!(
        panel
            .timer
            .as_ref()
            .is_some_and(|t| t.action_id == "auto_refresh_quota")
    );
}

#[test]
fn panel_timer_refreshes_space_usage_at_most_once_a_minute() {
    let mut plugin = BaiduPanPlugin {
        session: StoredSession::parse_cookie_input("BDUSS=abc").unwrap(),
        ..Default::default()
    };
    plugin.session.uid = 1;
    plugin.session.username = Some("cat".into());
    plugin.quota = Some(auth::QuotaInfo { used: 1, total: 2 });
    let mut host = MockHost::default();
    plugin.event(win(opened()), &mut host, NOW).unwrap();
    assert!(host.tasks.is_empty());
    let tick = || {
        win(HostEvent::Action {
            id: "auto_refresh_quota".into(),
            value: None,
            snapshot: None,
        })
    };
    let is_quota =
        |t: &Task| matches!(t, Task::HttpStart { url, .. } if url.contains("/api/quota"));
    plugin.event(tick(), &mut host, NOW).unwrap();
    let (op, task) = host.pop();
    assert!(is_quota(&task));
    // In flight / within a minute: no new request.
    plugin.event(tick(), &mut host, NOW + 2_000).unwrap();
    assert!(host.tasks.is_empty());
    plugin
        .windows
        .get_mut(&Id(1))
        .unwrap()
        .http_jobs
        .remove(&op);
    plugin.event(tick(), &mut host, NOW + 30_000).unwrap();
    assert!(host.tasks.is_empty());
    plugin.event(tick(), &mut host, NOW + 61_000).unwrap();
    assert!(is_quota(&host.pop().1));
}

#[test]
fn line_switch_commands_ask_host_to_switch_variant_only_for_baidupan_videos() {
    let mut plugin = BaiduPanPlugin::default();
    let mut host = MockHost::default();
    let video = "iris-plugin://community.baidupan/videos/bd:7:/Docs/Planet.Earth.E02.mkv";
    for (cmd, want) in [
        ("switch_original", "orig.0"),
        ("switch_transcode_1080", "hls.M3U8_AUTO_1080"),
    ] {
        let out = plugin
            .event(command_with_uri(cmd, video), &mut host, NOW)
            .unwrap();
        assert!(
            out.iter().any(
                |c| matches!(c, HostCommand::SwitchVariant { variant_id } if variant_id == want)
            )
        );
    }
    for uri in [
        "iris-plugin://community.baidupan/audio/bd:8:/Music/a.flac",
        "iris-plugin://other.plugin/videos/bd:7:/a.mkv",
        "file:///Users/me/a.mkv",
    ] {
        let out = plugin
            .event(command_with_uri("switch_original", uri), &mut host, NOW)
            .unwrap();
        assert!(
            !out.iter()
                .any(|c| matches!(c, HostCommand::SwitchVariant { .. }))
        );
        assert!(
            out.iter()
                .any(|c| matches!(c, HostCommand::ShowToast { .. }))
        );
    }
    assert!(host.tasks.is_empty());
}

#[test]
fn manifest_sources_use_short_tab_labels_and_context_menu_commands() {
    let raw = include_str!("../../plugin.json");
    let typed: iris_plugin_sdk::api::v2::manifest::Manifest = serde_json::from_str(raw).unwrap();
    typed.validate().expect("manifest passes host validation");
    let manifest: Value = serde_json::from_str(raw).unwrap();
    let names: Vec<_> = manifest["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["id"].as_str().unwrap(), s["name"].as_str().unwrap()))
        .collect();
    assert_eq!(
        names,
        [
            ("files", "百度网盘 · 文件"),
            ("videos", "百度网盘 · 视频"),
            ("photos", "百度网盘 · 照片"),
            ("audio", "百度网盘 · 音频"),
        ]
    );
    let HostCommand::SetSources { sources } = ui::sync_sources(true) else {
        panic!("SetSources");
    };
    let runtime: Vec<_> = sources
        .iter()
        .map(|s| (s.id.as_str(), s.name.as_str()))
        .collect();
    assert_eq!(runtime, names);
    let ctx: Vec<_> = manifest["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["context_menu"] == true)
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ctx, ["switch_original", "switch_transcode_1080"]);
}
