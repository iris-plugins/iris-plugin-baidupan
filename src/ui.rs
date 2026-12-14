//! Declarative SidebarPanel, StatusBadge, Login Modal (QR / Cookie / OpenAPI OAuth),
//! and SourceDescriptor synchronization for Baidu Netdisk.

use crate::{
    auth::{AuthMode, PendingQr, Preferences, QuotaInfo, StoredSession},
    sign::format_bytes,
};
use iris_plugin_sdk::api::{
    ButtonSpec, PluginModal, SelectOption, SidebarPanel, SidebarSection, StatusBadge, ViewTimer,
    Widget,
    v2::{HostCommand, source::SourceDescriptor},
};

pub fn sync_window_ui(
    session: &StoredSession,
    quota: Option<&QuotaInfo>,
    prefs: &Preferences,
    qr: Option<&PendingQr>,
) -> Vec<HostCommand> {
    let badge_text = if session.is_authenticated() {
        match session.vip_type {
            Some(2) => "网盘 · SVIP".into(),
            Some(1) => "网盘 · VIP".into(),
            _ => "网盘 · 已登录".into(),
        }
    } else {
        "网盘 · 未登录".into()
    };
    let badge = StatusBadge {
        id: "baidupan-status".into(),
        text: badge_text,
        tooltip: Some(if session.is_authenticated() {
            format!(
                "百度网盘账号：{}（点击打开登录 / 切换账号）",
                session.username.as_deref().unwrap_or("已登录")
            )
        } else {
            "点击登录百度网盘".into()
        }),
        accent: session.is_authenticated(),
        action_id: Some("login".into()),
        color: None,
    };

    let mut account = Vec::new();
    if session.is_authenticated() {
        let mut usage = session.vip_label().to_owned();
        if let Some(q) = quota
            && q.total > 0
        {
            usage = format!(
                "{usage} · 已用 {} / {}",
                format_bytes(q.used),
                format_bytes(q.total)
            );
        }
        account.push(Widget::Stat {
            label: session
                .username
                .clone()
                .unwrap_or_else(|| "百度网盘用户".into()),
            value: usage,
            accent: session.vip_type == Some(2),
            color: None,
        });
        account.push(muted(match session.mode {
            AuthMode::Cookie => "通过 App 扫码或 Cookie 登录",
            AuthMode::OpenApi => "通过开放平台令牌登录",
        }));
        account.push(Widget::ButtonGroup {
            buttons: vec![
                button("切换账号", "login", false),
                button("退出", "logout", false),
            ],
        });
    }
    if let Some(qr) = qr {
        account.push(Widget::PixelGrid {
            label: "打开手机上的「百度网盘」App，扫一扫".into(),
            rows: qr.matrix.clone(),
            copy_text: None,
            caption: Some(qr.status_hint.clone()),
        });
        account.push(Widget::ButtonGroup {
            buttons: vec![
                button("刷新二维码", "start_qr", false),
                button("其他登录方式", "login", false),
            ],
        });
    } else if !session.is_authenticated() {
        account.push(muted("未登录。用手机上的「百度网盘」App 扫码登录。"));
        account.push(Widget::ButtonGroup {
            buttons: vec![
                button("扫码登录", "start_qr", true),
                button("其他登录方式", "login", false),
            ],
        });
    }
    if !session.is_authenticated() || qr.is_some() {
        account.push(muted("凭据只存进系统钥匙串，不写进文件或日志。"));
    }

    let playback = vec![
        Widget::Select {
            id: "playback_mode".into(),
            label: Some("默认线路".into()),
            selected: prefs.playback_mode.clone(),
            options: vec![
                opt("direct", "原画"),
                opt("transcode_1080", "转码 1080P"),
                opt("transcode_720", "转码 720P"),
                opt("transcode_480", "转码 480P"),
            ],
            action_id: Some("set_playback_mode".into()),
            visible_when: None,
        },
        muted("原画卡顿时，可在播放列表里临时换成转码。"),
        Widget::Toggle {
            id: "auto_subtitles".into(),
            label: "自动加载同名字幕".into(),
            checked: prefs.auto_subtitles,
            action_id: Some("set_auto_subtitles".into()),
            visible_when: None,
        },
        muted(".srt / .ass / .vtt"),
    ];

    let browse = vec![
        Widget::Toggle {
            id: "show_thumbnails".into(),
            label: "显示缩略图".into(),
            checked: prefs.show_thumbnails,
            action_id: Some("set_show_thumbnails".into()),
            visible_when: None,
        },
        Widget::Select {
            id: "default_order".into(),
            label: Some("默认排序".into()),
            selected: prefs.default_order.clone(),
            options: vec![
                opt("name", "按名称"),
                opt("time", "按修改时间"),
                opt("size", "按大小"),
            ],
            action_id: Some("set_default_order".into()),
            visible_when: None,
        },
    ];

    let advanced = vec![
        Widget::Select {
            id: "openapi_link_api".into(),
            label: Some("直链接口".into()),
            selected: prefs.openapi_link_api.clone(),
            options: vec![
                opt("official", "官方"),
                opt("crack", "备用（DLNA 文件信息）"),
                opt("crack_video", "备用（DLNA 视频信息）"),
            ],
            action_id: Some("set_openapi_link_api".into()),
            visible_when: None,
        },
        muted("只在使用开放平台令牌登录时生效。"),
    ];

    let section = |heading: &str, widgets: Vec<Widget>| SidebarSection {
        heading: heading.into(),
        widgets,
        collapsible: false,
        collapsed: false,
    };
    // The panel timer only ticks while the panel is visible: it polls the QR
    // login while one is pending, otherwise keeps the space usage fresh.
    let timer = if qr.is_some() {
        Some(ViewTimer {
            interval_ms: 2_000,
            action_id: "auto_poll_qr".into(),
        })
    } else {
        session.is_authenticated().then(|| ViewTimer {
            interval_ms: 2_000,
            action_id: "auto_refresh_quota".into(),
        })
    };
    let panel = SidebarPanel {
        title: "百度网盘".into(),
        sections: vec![
            section("账号", account),
            section("播放", playback),
            section("浏览", browse),
            section("高级", advanced),
        ],
        timer,
    };

    vec![
        HostCommand::SetSidebar {
            panel: Some(Box::new(panel)),
        },
        HostCommand::SetStatuses {
            badges: vec![badge],
        },
    ]
}

pub fn build_login_modal(qr: Option<&PendingQr>) -> PluginModal {
    let mut widgets = Vec::new();
    if let Some(qr) = qr {
        widgets.push(Widget::PixelGrid {
            label: "方式一：手机「百度网盘 App」扫码登录".into(),
            rows: qr.matrix.clone(),
            copy_text: None,
            caption: Some(qr.status_hint.clone()),
        });
        widgets.push(Widget::ButtonGroup {
            buttons: vec![button("重新生成二维码", "modal_start_qr", false)],
        });
    } else {
        widgets.push(Widget::Button {
            label: "生成手机「百度网盘 App」登录二维码".into(),
            action_id: "modal_start_qr".into(),
            icon: None,
            accent: true,
            color: None,
            disabled: false,
            tooltip: None,
        });
    }
    widgets.push(Widget::Divider);
    widgets.push(Widget::Input {
        id: "cookie".into(),
        label: Some(
            "方式二：粘贴浏览器 Cookie（含 BDUSS=...，建议同时含 STOKEN）或直接填 BDUSS".into(),
        ),
        value: String::new(),
        placeholder: "BDUSS=xxx; STOKEN=yyy".into(),
        secret: true,
        action_id: None,
        visible_when: None,
    });
    widgets.push(Widget::Divider);
    widgets.push(muted(
        "方式三（可选，开放平台用户）：若上方 Cookie 留空，则使用下方开放平台令牌登录。",
    ));
    widgets.push(Widget::Input {
        id: "access_token".into(),
        label: Some("开放平台 access_token".into()),
        value: String::new(),
        placeholder: "121.xxxx.2592000.xxxx".into(),
        secret: true,
        action_id: None,
        visible_when: None,
    });
    widgets.push(Widget::Input {
        id: "refresh_token".into(),
        label: Some("refresh_token（可选，用于过期自动续期）".into()),
        value: String::new(),
        placeholder: "122.xxxx".into(),
        secret: true,
        action_id: None,
        visible_when: None,
    });
    widgets.push(Widget::Input {
        id: "client_id".into(),
        label: Some("AppKey / client_id（配合 refresh_token）".into()),
        value: String::new(),
        placeholder: "百度网盘开放平台 AppKey".into(),
        secret: false,
        action_id: None,
        visible_when: None,
    });
    widgets.push(Widget::Input {
        id: "client_secret".into(),
        label: Some("SecretKey / client_secret（配合 refresh_token）".into()),
        value: String::new(),
        placeholder: "百度网盘开放平台 SecretKey".into(),
        secret: true,
        action_id: None,
        visible_when: None,
    });

    PluginModal {
        id: "baidupan.login".into(),
        title: "登录百度网盘".into(),
        subtitle: Some("凭据仅保存在系统钥匙串 / Windows 凭据管理器中，不写入明文文件".into()),
        widgets,
        submit_label: Some("保存凭据并校验".into()),
        cancel_label: Some("关闭".into()),
        timer: qr.map(|_| ViewTimer {
            interval_ms: 2_000,
            action_id: "auto_modal_poll_qr".into(),
        }),
        width: None,
        max_height: None,
        hide_footer: false,
        secondary_actions: Vec::new(),
        status: None,
    }
}

pub fn sync_sources(authenticated: bool) -> HostCommand {
    let src = |id: &str, name: &str, subtitle: &str| SourceDescriptor {
        id: id.into(),
        name: name.into(),
        subtitle: Some(subtitle.into()),
        icon: Some("folder".into()),
        badge: Some("网盘".into()),
        supports_search: true,
        requires_auth: !authenticated,
        auth_command_id: Some("login".into()),
        configurable: false,
        removable: false,
    };
    HostCommand::SetSources {
        sources: vec![
            src("files", "百度网盘 · 文件", "按文件夹浏览整个网盘，可搜索"),
            src(
                "videos",
                "百度网盘 · 视频",
                "网盘里的全部视频，原画或云端转码播放",
            ),
            src("photos", "百度网盘 · 照片", "网盘里的全部照片"),
            src("audio", "百度网盘 · 音频", "网盘里的全部音乐和音频"),
        ],
    }
}

pub fn refresh_all_sources() -> Vec<HostCommand> {
    ["files", "videos", "photos", "audio"]
        .into_iter()
        .map(|sid| HostCommand::RefreshSource {
            source_id: sid.into(),
        })
        .collect()
}

pub fn toast(msg: impl Into<String>) -> HostCommand {
    HostCommand::ShowToast {
        message: msg.into(),
    }
}

fn button(label: &str, action_id: &str, accent: bool) -> ButtonSpec {
    ButtonSpec {
        label: label.into(),
        action_id: action_id.into(),
        icon: None,
        accent,
        color: None,
        disabled: false,
        tooltip: None,
    }
}

fn muted(text: &str) -> Widget {
    Widget::Label {
        text: text.into(),
        muted: true,
        mono: false,
        color: None,
        size: None,
        bold: false,
        visible_when: None,
    }
}

fn opt(value: &str, label: &str) -> SelectOption {
    SelectOption {
        value: value.into(),
        label: label.into(),
    }
}
