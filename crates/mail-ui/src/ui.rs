//! 跨邮箱/阅读窗口的 M3E 控件与图标，统一尺寸、颜色和交互语义。
use gpui_kit::{ElementId, ParentElement, px};
use gpui_kit_material::{
    icons::{Icon, Symbol},
    prelude::*,
};

#[path = "ui_motion.rs"]
pub(super) mod motion;

pub(super) fn icon(name: &str) -> Icon {
    Icon::from(Symbol::named(name).expect("pinned Material Symbols catalog")).size(px(20.))
}
pub(super) fn filled_icon(name: &str) -> Icon {
    Icon::from(
        Symbol::named(name)
            .expect("pinned Material Symbols catalog")
            .icon()
            .style(gpui_kit_material::icons::Style::Rounded)
            .filled(true),
    )
    .size(px(20.))
}
pub(super) fn tool(id: impl Into<ElementId>, name: &str, label: &str) -> IconButton {
    IconButton::new(id, icon(name), label.to_owned())
        .variant(IconButtonVariant::Standard)
        .button_size(ButtonSize::Small)
}
pub(super) fn tipped(
    id: impl Into<ElementId>,
    label: &str,
    trigger: impl gpui_kit::IntoElement,
) -> MaterialTooltip {
    MaterialTooltip::plain(id, label.to_owned())
        .show_delay(std::time::Duration::from_millis(350))
        .trigger(trigger)
}
pub(super) fn quiet(id: impl Into<ElementId>, label: &str) -> MaterialButton {
    MaterialButton::new(id)
        .variant(ButtonVariant::Text)
        .tone(ButtonTone::Neutral)
        .button_size(ButtonSize::ExtraSmall)
        .child(label.to_owned())
}

/// IMAP 保留/常见英文文件夹名本地化；定位与协议同步仍使用原名。
pub(super) fn folder_label(name: &str) -> String {
    match name.trim().to_ascii_lowercase().as_str() {
        "inbox" => "收件箱".into(),
        "drafts" | "draft" => "草稿箱".into(),
        "sent" | "sent items" | "sent messages" | "sent mail" => "已发送".into(),
        "trash" | "deleted" | "deleted items" | "deleted messages" => "已删除".into(),
        "junk" | "junk e-mail" | "junk email" | "spam" => "垃圾邮件".into(),
        "archive" | "archives" => "归档".into(),
        "virus items" | "virus" => "病毒邮件".into(),
        "outbox" => "发件箱".into(),
        "snoozed" => "已推迟".into(),
        _ => mail_service::accounts::folder_label(name),
    }
}

/// 返回单个大写首字符，用于头像徽章（例如 `Buaa` → `B`、`QQ` → `Q`）。
pub(super) fn single_initial(text: &str) -> String {
    text.trim()
        .trim_matches(['"', '\'', '<', '>'])
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned())
}

/// 列表行发件人优先显示人名，省略 `<email>` 尖括号；无显示名时回退邮箱地址。
pub(super) fn sender_name(sender: &str) -> String {
    let trimmed = sender.trim();
    if let Some((head, _)) = trimmed.split_once('<') {
        let name = head.trim().trim_matches('"').trim_matches('\'').trim();
        if !name.is_empty() {
            return name.to_owned();
        }
    }
    trimmed.trim_matches(['<', '>', '"']).to_owned()
}

/// 将 ISO 8601 时间字符串格式化为更易读的本地风格（去掉 T 与秒后偏移噪音）。
pub(super) fn friendly_date_text(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 16 && trimmed.as_bytes().get(10) == Some(&b'T') {
        return format!("{} {}", &trimmed[..10], &trimmed[11..16]);
    }
    trimmed.to_owned()
}

/// 列表行友好时间：今年省略年份（`M月D日`），跨年保留 `YYYY-MM-DD`。
pub(super) fn compact_list_time(timestamp: i64) -> String {
    let raw = mail_service::sync::display_time(timestamp);
    if raw.len() >= 10
        && raw.as_bytes().get(4) == Some(&b'-')
        && raw.as_bytes().get(7) == Some(&b'-')
    {
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let now_raw = mail_service::sync::display_time(now_secs);
        if now_raw.len() >= 4 && raw[..4] == now_raw[..4] {
            return format!(
                "{}月{}日",
                raw[5..7].trim_start_matches('0'),
                raw[8..10].trim_start_matches('0')
            );
        }
        return raw[..10].to_owned();
    }
    raw
}

/// Must match the desktop entry and hicolor icon basename for Wayland grouping.
pub(super) const APP_ID: &str = "org.qingmail.QingMail";
pub(super) fn window_options() -> gpui_kit::WindowOptions {
    gpui_kit::WindowOptions {
        app_id: Some(APP_ID.into()),
        ..Default::default()
    }
}

/// Shared full-width M3E section for embedded account and preference pages.
pub(super) fn page_card(title: &str) -> gpui_kit::Div {
    use gpui_kit::{Styled, div};
    use gpui_kit_material::theme;
    div()
        .w_full()
        .min_w_0()
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        .rounded(px(24.))
        .bg(theme::color(ColorRole::SURFACE_CONTAINER_LOW))
        .child(div().text_size(px(18.)).child(title.to_owned()))
}

/// Unified compact pill-track container for single-choice segmented toggles.
pub(super) fn segmented_track() -> gpui_kit::Div {
    use gpui_kit::{Styled, div};
    use gpui_kit_material::theme;
    div()
        .flex()
        .items_center()
        .gap_1()
        .p_1()
        .rounded_full()
        .bg(theme::color(ColorRole::SURFACE_CONTAINER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mailbox_toolbar_symbols_exist_in_pinned_catalog() {
        for name in [
            "star",
            "check_box",
            "check_box_outline_blank",
            "indeterminate_check_box",
            "mark_email_read",
            "mark_email_unread",
            "archive",
            "delete",
            "open_in_new",
            "close",
            "tune",
        ] {
            let _ = icon(name);
        }
        let _ = filled_icon("star");
    }

    #[test]
    fn folder_label_and_sender_name_format_cleanly() {
        assert_eq!(folder_label("INBOX"), "收件箱");
        assert_eq!(folder_label("Drafts"), "草稿箱");
        assert_eq!(folder_label("Junk E-mail"), "垃圾邮件");
        assert_eq!(folder_label("Sent Items"), "已发送");
        assert_eq!(folder_label("Trash"), "已删除");
        assert_eq!(folder_label("Virus Items"), "病毒邮件");
        assert_eq!(sender_name("吴发国 <faguo@buaa.edu.cn>"), "吴发国");
        assert_eq!(sender_name("\"nic\" <webmaster@buaa.edu.cn>"), "nic");
        assert_eq!(sender_name("<a@b.com>"), "a@b.com");
        assert_eq!(single_initial("Buaa"), "B");
        assert_eq!(single_initial("QQ"), "Q");
        assert_eq!(single_initial("Outlook"), "O");
        assert_eq!(single_initial("Discord"), "D");
        assert_eq!(
            friendly_date_text("2026-12-09T15:25:49+08:00"),
            "2026-12-09 15:25"
        );
    }
}
