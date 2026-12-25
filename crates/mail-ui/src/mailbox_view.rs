//! 三栏邮箱：侧栏保持直角，列表和正文各有固定工具栏；业务操作复用 Mailbox。
use super::*;
use crate::ui::{
    compact_list_time, filled_icon, folder_label, icon, motion, quiet, sender_name, single_initial,
    tipped, tool,
};
use gpui_kit::{
    ClickEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Render, div, uniform_list,
};
use gpui_kit_material::{prelude::*, theme};
use motion::MotionToken;

impl Mailbox {
    fn sent_confirmation_view(
        &self,
        confirmation: &super::SentConfirmation,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = confirmation.details.as_ref().map_or_else(
            || "邮件已发送".to_owned(),
            |task| match task.state {
                mail_core::SendState::CopyPending => "邮件已发送，发件箱副本待保存".into(),
                _ => "邮件已发送".into(),
            },
        );
        let recipient = confirmation
            .details
            .as_ref()
            .map(|task| task.recipients.to.join("、"))
            .unwrap_or_else(|| "正在读取…".into());
        let subject = confirmation
            .details
            .as_ref()
            .map(|task| {
                if task.recipients.subject.is_empty() {
                    "（无主题）".to_owned()
                } else {
                    task.recipients.subject.clone()
                }
            })
            .unwrap_or_else(|| "正在读取…".into());
        let state = confirmation
            .details
            .as_ref()
            .map(crate::send_labels::state_label)
            .unwrap_or_else(|| "正在读取发送记录…".into());
        let submitted_at = confirmation.details.as_ref().map_or_else(
            || "刚刚".into(),
            |task| mail_service::sync::display_time(task.created_at),
        );
        let body = confirmation.body_preview.clone().unwrap_or_else(|| {
            confirmation
                .error
                .clone()
                .unwrap_or_else(|| "正在读取邮件内容…".into())
        });
        let account = confirmation.account.clone();
        let task = confirmation.task.clone();
        let surface = theme::color(ColorRole::SURFACE);
        let outline = theme::color(ColorRole::OUTLINE_VARIANT);
        let success = theme::color(ColorRole::PRIMARY);
        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .p_4()
            .bg(theme::color(ColorRole::SURFACE_CONTAINER_LOW))
            .child(
                div()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(px(12.))
                    .border_1()
                    .border_color(outline)
                    .bg(surface)
                    .child(
                        div()
                            .h(px(52.))
                            .flex_none()
                            .px_6()
                            .flex()
                            .items_center()
                            .border_b_1()
                            .border_color(outline)
                            .bg(theme::color(ColorRole::SURFACE_CONTAINER_LOW))
                            .text_size(px(12.))
                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                            .child("发送结果"),
                    )
                    .child(
                        div()
                            .id("sent-confirmation-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px_6()
                            .py_6()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .size(px(48.))
                                            .flex_none()
                                            .rounded_full()
                                            .bg(success)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(24.))
                                            .text_color(theme::color(ColorRole::ON_PRIMARY))
                                            .child(icon("check")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(24.))
                                            .font_weight(gpui_kit::FontWeight::BOLD)
                                            .text_color(theme::color(ColorRole::ON_SURFACE))
                                            .child(title),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .mt_3()
                                    .flex()
                                    .flex_wrap()
                                    .gap_2()
                                    .items_center()
                                    .border_b_1()
                                    .border_color(outline)
                                    .pb_2()
                                    .child(
                                        quiet("sent-recall", "撤回邮件").on_click(
                                            cx.listener(|this, _, _, cx| {
                                                if let Some(confirmation) = &mut this.sent_confirmation {
                                                    confirmation.notice = Some("普通 SMTP 邮件提交后无法保证撤回；如需撤回，请联系收件人处理。".into());
                                                }
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        quiet("sent-show-status", "显示发送状态").on_click(
                                            cx.listener(|this, _, _, cx| {
                                                if let Some(confirmation) = &mut this.sent_confirmation {
                                                    confirmation.status_open = !confirmation.status_open;
                                                }
                                                this.refresh_sync_status(cx);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        quiet("sent-open-message", "查看已发送邮件").disabled(self.busy).on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.open_local_sent_record(account.clone(), task.clone(), cx);
                                            }),
                                        ),
                                    ),
                            )
                            .when_some(confirmation.notice.clone(), |panel, notice| {
                                panel.child(
                                    div()
                                        .flex_none()
                                        .mt_3()
                                        .rounded(px(8.))
                                        .bg(theme::color(ColorRole::ERROR_CONTAINER))
                                        .px_3()
                                        .py_2()
                                        .text_size(px(12.))
                                        .child(notice),
                                )
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .mt_5()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .child(sent_detail_row("收件人", recipient))
                                    .child(sent_detail_row("主题", subject))
                                    .child(sent_detail_row("提交时间", submitted_at))
                                    .when(confirmation.status_open, |details| {
                                        details.child(sent_detail_row("发送状态", state))
                                    }),
                            )
                            .child(div().flex_none().my_4().h(px(1.)).bg(outline))
                            .child(
                                div()
                                    .id("sent-confirmation-preview-scroll")
                                    .min_h(px(144.))
                                    .max_h(px(300.))
                                    .flex_none()
                                    .overflow_y_scroll()
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(outline)
                                    .px_4()
                                    .py_3()
                                    .bg(theme::color(ColorRole::SURFACE_CONTAINER_LOW))
                                    .child(
                                        div()
                                            .mb_3()
                                            .text_size(px(12.))
                                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                            .child("邮件内容"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.))
                                            .text_color(theme::color(ColorRole::ON_SURFACE))
                                            .child(if body.is_empty() { "（正文为空）".into() } else { body }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .mt_5()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        MaterialButton::new("sent-return-inbox")
                                            .child("返回邮箱")
                                            .disabled(self.busy)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.return_to_inbox_after_send(cx);
                                            })),
                                    )
                                    .child(
                                        MaterialButton::new("sent-continue-writing")
                                            .variant(ButtonVariant::Outlined)
                                            .child("继续写信")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.continue_writing_after_send(window, cx);
                                            })),
                                    )
                                    .child(div().flex_1())
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(confirmation.details.as_ref().map_or_else(
                                                || "发送记录已保存到本地".to_owned(),
                                                |task| {
                                                    if task.copy.is_some() {
                                                        "邮件已保存在“已发送”".to_owned()
                                                    } else if task.state == mail_core::SendState::CopyPending {
                                                        "发件箱副本等待保存；请勿重复发送".to_owned()
                                                    } else {
                                                        "本地发送记录已保存".to_owned()
                                                    }
                                                },
                                            )),
                                    ),
                            )
                    ),
            )
    }
    fn sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut folders = div()
            .id("folder-tree")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if self.accounts.len() > 1 {
            let unified_bg = motion::color(
                "unified-inbox-selection",
                if self.unified {
                    ColorRole::SECONDARY_CONTAINER
                } else {
                    ColorRole::SURFACE_CONTAINER
                },
                window,
                cx,
            );
            folders = folders
                .child(
                    div().px_3().py(px(2.)).child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(40.))
                            .w_full()
                            .pl_1()
                            .pr_1()
                            .rounded_full()
                            .bg(unified_bg)
                            .child(
                                MaterialButton::new("unified-inbox")
                                    .variant(ButtonVariant::Text)
                                    .tone(if self.unified {
                                        ButtonTone::Accent
                                    } else {
                                        ButtonTone::Neutral
                                    })
                                    .shape(ButtonShape::Round)
                                    .rounded_full()
                                    .flex_1()
                                    .min_w_0()
                                    .h(px(40.))
                                    .icon(icon("all_inbox"))
                                    .child(div().flex_1().truncate().child("统一收件箱"))
                                    .on_click(cx.listener(|this, _, _, cx| this.select_unified(cx))),
                            ),
                    ),
                )
                .child(
                    MaterialDivider::new("sidebar-unified-divider")
                        .inset_start(px(16.))
                        .inset_end(px(16.)),
                );
        }
        for (account_index, (account_id, settings)) in self.accounts.iter().enumerate() {
            let expanded = !self.closed_accounts.contains(&account_id.0);
            let account_key = account_id.0.clone();
            let account_folders = self
                .catalogs
                .get(&account_id.0)
                .map(|(folders, _)| folders.as_slice())
                .unwrap_or(&[]);
            let angle = motion::value(
                format!("account-chevron-{:?}", account_id),
                if expanded {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.
                },
                MotionToken::FastSpatial,
                window,
                cx,
            );
            let account_active = !self.unified
                && self.account.as_ref().map(|(id, _)| id) == Some(account_id);
            folders = folders.child(
                div().px_2().pt_2().child(
                    MaterialButton::new(("account-tree-root", account_index))
                        .variant(ButtonVariant::Text)
                        .tone(if account_active {
                            ButtonTone::Accent
                        } else {
                            ButtonTone::Neutral
                        })
                        .shape(ButtonShape::Square)
                        .rounded(px(12.))
                        .w_full()
                        .h(px(56.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Avatar::new(
                                        ("sidebar-account-avatar", account_index),
                                        settings.display_name.clone(),
                                    )
                                    .monogram(single_initial(&settings.display_name))
                                    .size(28.),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                                .truncate()
                                                .child(settings.display_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(theme::color(
                                                    ColorRole::ON_SURFACE_VARIANT,
                                                ))
                                                .truncate()
                                                .child(settings.address.clone()),
                                        ),
                                ),
                        )
                        .child(icon("chevron_right").rotate(angle))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.closed_accounts.remove(&account_key) {
                                this.closed_accounts.insert(account_key.clone());
                            }
                            cx.notify();
                        })),
                ),
            );
            {
                let prefix = format!("{}:", account_id.0);
                let collapsed = self
                    .collapsed
                    .iter()
                    .filter_map(|key| key.strip_prefix(&prefix).map(str::to_owned))
                    .collect();
                let visible_rows = tree_rows(account_folders, &collapsed);
                let total_height = visible_rows.len() as f32 * 36.;
                let group_height = motion::value(
                    format!("account-tree-{:?}-height", account_id),
                    if expanded { total_height } else { 0. },
                    MotionToken::DefaultSpatial,
                    window,
                    cx,
                )
                .max(0.);
                let group_opacity = motion::value(
                    format!("account-tree-{:?}-opacity", account_id),
                    if expanded { 1. } else { 0. },
                    MotionToken::FastEffects,
                    window,
                    cx,
                )
                .clamp(0., 1.);
                if group_height >= 0.5 || expanded {
                    let mut group = div()
                        .h(px(group_height))
                        .opacity(group_opacity)
                        .flex_none()
                        .overflow_hidden()
                        .flex()
                        .flex_col();
                    for row in visible_rows {
                        let key = format!("folder-{:?}-{:?}", account_id, row.name);
                        let angle = motion::value(
                            format!("{key}-chevron"),
                            if !collapsed.contains(&row.name) {
                                std::f32::consts::FRAC_PI_2
                            } else {
                                0.
                            },
                            MotionToken::FastSpatial,
                            window,
                            cx,
                        );
                        let target_account = account_id.clone();
                        let target = row.name.clone();
                        let toggle = format!("{}:{}", account_id.0, row.name);
                        let branch_key = toggle.clone();
                        let children = row.children;
                        let selectable = row.selectable;
                        let selected = !self.unified
                            && self.account.as_ref().map(|(id, _)| id) == Some(account_id)
                            && self.selected_folder.as_ref() == Some(&row.name);
                        let symbol = match row.name.to_ascii_lowercase().as_str() {
                            "inbox" => "inbox",
                            "drafts" | "draft" => "draft",
                            "sent" | "sent items" | "sent messages" | "sent mail" => "send",
                            "archive" | "archives" => "archive",
                            "trash" | "deleted" | "deleted items" => "delete",
                            "junk" | "junk e-mail" | "junk email" | "spam" | "virus items" => {
                                "report"
                            }
                            _ => "folder",
                        };
                        let background = motion::color(
                            format!("{key}-selection"),
                            if selected {
                                ColorRole::SECONDARY_CONTAINER
                            } else {
                                ColorRole::SURFACE_CONTAINER
                            },
                            window,
                            cx,
                        );
                        let ink = theme::color(if selected {
                            ColorRole::ON_SECONDARY_CONTAINER
                        } else {
                            ColorRole::ON_SURFACE_VARIANT
                        });
                        group = group.child(
                            div()
                                .h(px(36.))
                                .flex_none()
                                .px_2()
                                .py(px(1.))
                                .child(
                                    div()
                                        .id(format!("{key}-button"))
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .h(px(34.))
                                        .w_full()
                                        .pl(px(6. + row.depth as f32 * 10.))
                                        .pr_3()
                                        .rounded_full()
                                        .cursor_pointer()
                                        .bg(background)
                                        .hover(|s| {
                                            s.bg(theme::color(if selected {
                                                ColorRole::SECONDARY_CONTAINER
                                            } else {
                                                ColorRole::SURFACE_CONTAINER_HIGH
                                            }))
                                        })
                                        .text_color(ink)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !expanded {
                                                return;
                                            }
                                            if selectable {
                                                this.switch_account(
                                                    target_account.clone(),
                                                    target.clone(),
                                                    cx,
                                                );
                                            } else if !this.collapsed.remove(&branch_key) {
                                                this.collapsed.insert(branch_key.clone());
                                            }
                                            cx.notify();
                                        }))
                                        .child(if children {
                                            div()
                                                .id(format!("{key}-branch"))
                                                .w(px(18.))
                                                .h(px(18.))
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .hover(|s| {
                                                    s.bg(theme::color(
                                                        ColorRole::SURFACE_CONTAINER_HIGHEST,
                                                    ))
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    if !this.collapsed.remove(&toggle) {
                                                        this.collapsed.insert(toggle.clone());
                                                    }
                                                    cx.notify();
                                                }))
                                                .child(
                                                    icon("chevron_right")
                                                        .size(px(15.))
                                                        .rotate(angle),
                                                )
                                                .into_any_element()
                                        } else {
                                            div()
                                                .w(px(18.))
                                                .h(px(18.))
                                                .flex_none()
                                                .into_any_element()
                                        })
                                        .child(icon(symbol).size(px(17.)).color(ink))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(13.))
                                                .font_weight(if selected {
                                                    gpui_kit::FontWeight::SEMIBOLD
                                                } else {
                                                    gpui_kit::FontWeight::NORMAL
                                                })
                                                .truncate()
                                                .child(row.label),
                                        ),
                                ),
                        );
                    }
                    folders = folders.child(group);
                }
            }
        }
        if self.accounts.is_empty() {
            folders = folders.child(div().p_4().text_sm().child("添加邮箱，开始收发邮件"));
        }
        div()
            .w(px(224.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(theme::color(ColorRole::SURFACE_CONTAINER))
            .child(
                div()
                    .h(px(72.))
                    .px_5()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        icon("mail")
                            .size(px(28.))
                            .color(theme::color(ColorRole::PRIMARY)),
                    )
                    .child(
                        div()
                            .text_size(px(23.))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("QingMail"),
                    ),
            )
            .child(
                div().px_4().pb_4().flex().items_center().child(
                    ExtendedFab::new("mailbox-compose", icon("edit"), "写邮件")
                        .color(FabColor::PrimaryContainer)
                        .lowered(true)
                        .disabled(self.account.is_none())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some((account, settings)) = this.compose_account() {
                                cx.defer(move |cx| {
                                    crate::composer::open_account(account, settings.address, cx)
                                });
                            }
                        })),
                ),
            )
            .child(folders)
            .child(
                div()
                    .px_3()
                    .py_3()
                    .border_t_1()
                    .border_color(theme::color(ColorRole::OUTLINE_VARIANT)),
            )
            .when(crate::settings::prefs(cx).show_log, |sidebar| {
                sidebar.child(
                    div()
                        .px_4()
                        .pb_4()
                        .text_size(px(11.))
                        .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                        .child(crate::lifecycle::sync_status(cx)),
                )
            })
    }
    fn sync_menu(&self, cx: &mut Context<Self>) -> MaterialMenu {
        use mail_protocol::{Command, OperationResolution, OperationState as State};
        let entity = cx.entity();
        let summary = self.sync_state.summary();
        let mut items = Vec::new();
        if summary.pending() > 0 {
            items.push(
                MaterialMenuItem::new(format!(
                    "未完成 {} 项 · 需处理 {} 项",
                    summary.pending(),
                    summary.issues
                ))
                .disabled(true),
            );
        }
        for operation in self
            .sync_state
            .data
            .operations
            .iter()
            .filter(|item| item.state != State::Applied)
            .take(6)
        {
            let summary = match &operation.operation {
                mail_protocol::MailOperation::Flags { seen, flagged } => match (seen, flagged) {
                    (Some(true), None) => "标为已读",
                    (Some(false), None) => "标为未读",
                    (None, Some(true)) => "添加星标",
                    (None, Some(false)) => "取消星标",
                    _ => "更新邮件标记",
                },
                mail_protocol::MailOperation::Move { .. } => "移动邮件",
                mail_protocol::MailOperation::Trash { .. } => "移至垃圾箱",
                mail_protocol::MailOperation::Delete => "永久删除邮件",
            };
            let account_name = self
                .accounts
                .iter()
                .find(|(id, _)| *id == operation.location.account)
                .map(|(_, s)| s.display_name.as_str())
                .unwrap_or("未知账号");
            let account_status =
                crate::lifecycle::account_sync_status(&operation.location.account, cx);
            let account_paused = account_status.contains("暂停");
            let supporting = match operation.detail.as_ref() {
                Some(e) if !e.message.is_empty() => format!("{account_name} · {}", e.message),
                _ if account_paused => format!("{account_name} · 账号已暂停同步，恢复后自动上传"),
                _ => account_name.to_owned(),
            };
            items.push(
                MaterialMenuItem::new(format!(
                    "{} · {} · UID {}",
                    crate::operations::state_label(operation.state),
                    summary,
                    operation.location.uid
                ))
                .supporting_text(supporting),
            );
            if operation.state == State::Failed {
                let id = operation.id.clone();
                let retry_entity = entity.clone();
                items.push(
                    MaterialMenuItem::new("重试此操作").on_click(move |_, _, cx| {
                        let entity = retry_entity.clone();
                        let id = id.clone();
                        entity.update(cx, |this, cx| {
                            this.run_sync_operation(Command::RetryOperation { operation: id }, cx)
                        });
                    }),
                );
            }
            if matches!(
                operation.state,
                State::Failed | State::Conflict | State::Uncertain
            ) {
                let id = operation.id.clone();
                let reconcile_entity = entity.clone();
                items.push(
                    MaterialMenuItem::new("核对服务器状态").on_click(move |_, _, cx| {
                        let id = id.clone();
                        reconcile_entity.update(cx, |this, cx| {
                            this.run_sync_operation(
                                Command::ResolveOperation {
                                    operation: id,
                                    resolution: OperationResolution::Reconcile,
                                },
                                cx,
                            )
                        });
                    }),
                );
                let id = operation.id.clone();
                let keep_entity = entity.clone();
                let confirmed = self.keep_operation_confirm.as_ref() == Some(&id);
                items.push(
                    MaterialMenuItem::new(if confirmed {
                        "确认保留服务器状态"
                    } else {
                        "放弃此本地变更…"
                    })
                    .on_click(move |_, _, cx| {
                        keep_entity.update(cx, |this, cx| {
                            if this.keep_operation_confirm.as_ref() == Some(&id) {
                                this.keep_operation_confirm = None;
                                this.run_sync_operation(
                                    Command::ResolveOperation {
                                        operation: id.clone(),
                                        resolution: OperationResolution::KeepServer,
                                    },
                                    cx,
                                );
                            } else {
                                this.keep_operation_confirm = Some(id.clone());
                                cx.notify();
                            }
                        });
                    }),
                );
            }
        }
        for task in self
            .sync_state
            .data
            .tasks
            .iter()
            .filter(|task| {
                matches!(
                    task.state,
                    mail_core::SendState::Pending
                        | mail_core::SendState::Sending
                        | mail_core::SendState::Failed
                        | mail_core::SendState::Uncertain
                        | mail_core::SendState::CopyPending
                )
            })
            .take(6)
        {
            items.push(
                MaterialMenuItem::new(format!(
                    "{} · {}",
                    task.recipients.subject,
                    crate::send_labels::state_label(task)
                ))
                .supporting_text(format!("收件人：{}", task.recipients.to.join("、"))),
            );
            if matches!(
                task.state,
                mail_core::SendState::Failed | mail_core::SendState::Uncertain
            ) {
                let id = task.id.clone();
                let account = task.account.clone();
                let entity = entity.clone();
                items.push(
                    MaterialMenuItem::new(if task.state == mail_core::SendState::Uncertain {
                        "确认后可能重复发送…"
                    } else {
                        "重试发送…"
                    })
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.sync_open = false;
                            this.confirm_resend = Some((account.clone(), id.clone()));
                            cx.notify();
                        });
                    }),
                );
            }
        }
        for draft in self
            .sync_state
            .data
            .drafts
            .iter()
            .filter(|d| super::sync_status::draft_pending(&d.info))
            .take(6)
        {
            let label = match draft.info.state.as_str() {
                "deleting" => "正在清理云端草稿",
                "failed" => "草稿同步失败",
                "conflict" => "草稿同步冲突",
                "uncertain" => "草稿上传结果待确认",
                _ => "草稿尚未同步",
            };
            items.push(
                MaterialMenuItem::new(format!(
                    "{label} · {}",
                    if draft.info.subject.is_empty() {
                        "无主题"
                    } else {
                        &draft.info.subject
                    }
                ))
                .supporting_text(format!(
                    "{} · {}",
                    draft.address,
                    if draft.info.detail.is_empty() {
                        "等待后台同步"
                    } else {
                        &draft.info.detail
                    }
                )),
            );
        }
        if items.is_empty() {
            items.push(MaterialMenuItem::new("所有本地变更已同步").disabled(true));
        }
        items.push(
            MaterialMenuItem::new("立即同步当前文件夹")
                .disabled(self.busy || (!self.unified && self.selected_folder.is_none()))
                .on_click(move |_, _, cx| {
                    entity.update(cx, |this, cx| this.sync_folder(false, cx))
                }),
        );
        MaterialMenu::new("sync-status-items")
            .density(MenuDensity::Dense)
            .width(320.)
            .max_height(360.)
            .items(items)
    }
    fn sync_status_popup(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (icon_name, label) = self.sync_state.indicator();
        let pending = self.sync_state.summary().pending();
        let trigger = if pending > 0 {
            MaterialButton::new("sync-status-trigger")
                .variant(ButtonVariant::Text)
                .tone(if self.sync_state.summary().issues > 0 {
                    ButtonTone::Accent
                } else {
                    ButtonTone::Neutral
                })
                .button_size(ButtonSize::ExtraSmall)
                .h(px(24.))
                .icon(icon(icon_name).size(px(15.)))
                .child(format!("待同步 {pending}"))
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        this.open_sync_status(cx);
                    }
                }))
                .into_any_element()
        } else {
            IconButton::new("sync-status-trigger", icon(icon_name).size(px(16.)), label)
                .variant(IconButtonVariant::Standard)
                .button_size(ButtonSize::ExtraSmall)
                .h(px(24.))
                .w(px(24.))
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        this.open_sync_status(cx);
                    }
                }))
                .into_any_element()
        };
        MenuPopup::new("sync-status-popup", trigger, self.sync_menu(cx))
            .open(self.sync_open)
            .anchor(gpui_kit::Anchor::BottomRight)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.sync_open = *open;
                if *open {
                    this.refresh_sync_status(cx);
                }
                cx.notify();
            }))
    }
    fn resend_confirmation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some((account, id)) = self.confirm_resend.clone() else {
            return div();
        };
        let task = self
            .sync_state
            .data
            .tasks
            .iter()
            .find(|task| task.account == account && task.id == id);
        let uncertain = task.is_some_and(|task| task.state == mail_core::SendState::Uncertain);
        let description = if uncertain {
            "原邮件结果不确定，收件人可能已经收到。确认会新建发送任务并再次提交，可能重复发送。"
        } else {
            "将按原邮件内容创建新的发送任务。旧任务会保留；不会自动重发。"
        };
        div()
            .mx_4()
            .my_2()
            .p_3()
            .rounded(px(12.))
            .bg(theme::color(ColorRole::ERROR_CONTAINER))
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().text_sm().child(description))
            .child(
                MaterialButton::new("confirm-send-retry")
                    .child("确认重试")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.confirm_resend(account.clone(), id.clone(), cx)
                    })),
            )
            .child(
                quiet("cancel-send-retry", "取消").on_click(cx.listener(|this, _, _, cx| {
                    this.confirm_resend = None;
                    cx.notify();
                })),
            )
    }
    fn page_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(tipped(
                "tip-mailbox-accounts",
                "邮箱账号",
                tool("mailbox-accounts", "manage_accounts", "邮箱账号")
                    .selected(self.page == Page::Accounts)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_page(Page::Accounts, window, cx)
                    })),
            ))
            .child(tipped(
                "tip-mailbox-settings",
                "设置",
                tool("mailbox-settings", "settings", "设置")
                    .selected(self.page == Page::Settings)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_page(Page::Settings, window, cx)
                    })),
            ))
    }
    fn page_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(64.))
            .flex_none()
            .px_4()
            .flex()
            .items_center()
            .gap_3()
            .bg(theme::color(ColorRole::SURFACE_CONTAINER))
            .child(tool("page-back", "arrow_back", "返回邮件").on_click(
                cx.listener(|this, _, window, cx| this.show_page(Page::Mail, window, cx)),
            ))
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(match self.page {
                        Page::Accounts => "邮箱账号",
                        Page::Settings => "设置",
                        Page::Drafts => "草稿",
                        Page::Mail => "邮件",
                    }),
            )
            .child(div().flex_1())
            .child(self.page_tools(cx))
            .child(MenuPopup::new(
                "page-menu",
                tool("page-more", "more_vert", "更多选项"),
                MaterialMenu::new("page-menu-items").items([
                    MaterialMenuItem::new("返回邮件")
                        .on_click(|_, _, cx| crate::lifecycle::open_page(Page::Mail, cx)),
                    MaterialMenuItem::new("保存并退出")
                        .on_click(|_, _, cx| crate::lifecycle::quit(cx)),
                ]),
            ))
    }
    fn topbar(&self, _title: &str, _wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let draft_search = self
            .composer
            .as_ref()
            .filter(|_| self.page == Page::Drafts)
            .map(|editor| editor.read(cx).workspace_search());
        let menu = MaterialMenu::new("mailbox-menu").items([
            MaterialMenuItem::new("重载本地账号与目录")
                .disabled(self.busy)
                .on_click({
                    let entity = entity.clone();
                    move |_, _, cx| entity.update(cx, |this, cx| this.reload(cx))
                }),
            MaterialMenuItem::new("刷新服务器文件夹")
                .disabled(self.busy || self.account.is_none())
                .on_click({
                    let entity = entity.clone();
                    move |_, _, cx| entity.update(cx, |this, cx| this.refresh_catalog(cx))
                }),
            MaterialMenuItem::new(if crate::lifecycle::sync_paused(cx) {
                "恢复自动收信"
            } else {
                "暂停自动收信"
            })
            .on_click(|_, _, cx| crate::lifecycle::toggle_sync(cx)),
            MaterialMenuItem::new("查询较早邮件（90天内）")
                .disabled(self.busy || self.selected_folder.is_none())
                .on_click({
                    let entity = entity.clone();
                    move |_, _, cx| entity.update(cx, |this, cx| this.sync_folder(true, cx))
                }),
            MaterialMenuItem::new("加载更早历史（90天前）")
                .disabled(self.busy || self.selected_folder.is_none() || self.history_exhausted)
                .on_click(move |_, _, cx| {
                    entity.update(cx, |this, cx| this.load_older_history(cx))
                }),
        ]);
        div()
            .h(px(68.))
            .flex_none()
            .pr_4()
            .pl_2()
            .flex()
            .items_center()
            .gap_3()
            .bg(theme::color(ColorRole::SURFACE_CONTAINER))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(580.))
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "enter" && this.page != Page::Drafts {
                            this.filters_open = false;
                            this.run_search(cx);
                        }
                    }))
                    .child({
                        let has_filter = self.search_attachments
                            || !self.search_sender.read(cx).value().trim().is_empty();
                        let has_query = !self.search_text.read(cx).value().trim().is_empty()
                            || self.search_results.is_some();
                        let mut bar = SearchField::new(
                            draft_search.as_ref().unwrap_or(&self.search_text),
                        )
                        .id("mail-search-text")
                        .leading(icon("search"));
                        if has_query && self.page != Page::Drafts {
                            bar = bar.trailing(tipped(
                                "tip-clear-search-input",
                                "清除搜索",
                                tool("clear-search-input", "close", "清除搜索")
                                    .button_size(ButtonSize::ExtraSmall)
                                    .disabled(self.busy)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.search_text.update(cx, |input, cx| {
                                            input.set_value("", window, cx);
                                        });
                                        if this.search_results.is_some() {
                                            this.clear_search(cx);
                                        } else {
                                            cx.notify();
                                        }
                                    })),
                            ));
                        }
                        bar.trailing(
                            div()
                                .relative()
                                .child(tipped(
                                    "tip-search-filters",
                                    "搜索筛选",
                                    tool("search-filters", "filter_list", "搜索筛选")
                                        .toggle(true)
                                        .selected(self.filters_open)
                                        .disabled(self.page == Page::Drafts)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.filters_open = !this.filters_open;
                                            cx.notify();
                                        })),
                                ))
                                .when(has_filter && self.page != Page::Drafts, |slot| {
                                    slot.child(
                                        div()
                                            .absolute()
                                            .top(px(5.))
                                            .right(px(5.))
                                            .w(px(7.))
                                            .h(px(7.))
                                            .rounded_full()
                                            .bg(theme::color(ColorRole::PRIMARY)),
                                    )
                                }),
                        )
                        .w_full()
                    }),
            )
            .child(div().flex_1())
            .child(self.page_tools(cx))
            .child(tipped(
                "tip-sync-folder",
                if self.unified {
                    "同步所有账号"
                } else {
                    "同步当前文件夹"
                },
                tool(
                    "sync-folder",
                    "sync",
                    if self.unified {
                        "同步所有账号"
                    } else {
                        "同步当前文件夹"
                    },
                )
                .disabled(self.busy || (!self.unified && self.selected_folder.is_none()))
                .on_click(cx.listener(|this, _, _, cx| this.sync_folder(false, cx))),
            ))
            .child(
                MenuPopup::new(
                    "mailbox-popup",
                    tool("mailbox-more", "more_vert", "更多邮箱操作").on_click(cx.listener(
                        |this, event: &ClickEvent, _, cx| {
                            if matches!(event, ClickEvent::Keyboard(_)) {
                                this.more_open = !this.more_open;
                                cx.notify();
                            }
                        },
                    )),
                    menu,
                )
                .open(self.more_open)
                .close_on_activate(true)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.more_open = *open;
                    cx.notify();
                })),
            )
    }
    fn search_filters_popover(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let open = self.filters_open && self.page != Page::Drafts;
        let opacity = motion::value(
            "search-filters-popover-opacity",
            if open { 1. } else { 0. },
            MotionToken::FastEffects,
            window,
            cx,
        )
        .clamp(0., 1.);
        let top = motion::value(
            "search-filters-popover-top",
            if open { 64. } else { 52. },
            MotionToken::FastSpatial,
            window,
            cx,
        );
        if opacity < 0.02 && !open {
            return div().into_any_element();
        }
        let has_filter =
            self.search_attachments || !self.search_sender.read(cx).value().trim().is_empty();
        div()
            .id("search-filters-overlay")
            .occlude()
            .absolute()
            .top(px(top))
            .left(px(8.))
            .w(px(580.))
            .opacity(opacity)
            .child(
                div()
                    .w_full()
                    .px_4()
                    .py_3()
                    .rounded(px(16.))
                    .bg(theme::color(ColorRole::SURFACE_CONTAINER_HIGH))
                    .border_1()
                    .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "escape" {
                            this.filters_open = false;
                            cx.notify();
                        }
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                                if event.keystroke.key == "enter" && this.page != Page::Drafts {
                                    this.filters_open = false;
                                    this.run_search(cx);
                                }
                            }))
                            .child(
                                div()
                                    .w(px(48.))
                                    .flex_none()
                                    .text_xs()
                                    .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                    .child("发件人"),
                            )
                            .child(
                                TextField::new("mail-search-sender", &self.search_sender)
                                    .outlined()
                                    .density(TextFieldDensity::Compact)
                                    .placeholder("输入姓名或邮箱，回车即搜")
                                    .flex_1()
                                    .min_w_0(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .w(px(48.))
                                            .flex_none()
                                            .text_xs()
                                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                            .child("条件"),
                                    )
                                    .child(
                                        FilterChip::new("search-attachments", "有附件")
                                            .selected(self.search_attachments)
                                            .on_toggle(cx.listener(|this, on: &bool, _, cx| {
                                                this.search_attachments = *on;
                                                this.run_search(cx);
                                            })),
                                    ),
                            )
                            .when(has_filter, |row| {
                                row.child(
                                    quiet("reset-search-filters", "清空条件").on_click(
                                        cx.listener(|this, _, window, cx| {
                                            this.search_attachments = false;
                                            this.search_sender.update(cx, |input, cx| {
                                                input.set_value("", window, cx);
                                            });
                                            if this.search_results.is_some() {
                                                this.clear_search(cx);
                                            } else {
                                                cx.notify();
                                            }
                                        }),
                                    ),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }
    fn delete_confirmation(
        &self,
        scope: ActionScope,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let count = self.scope_locations(scope).len();
        let disabled = self.busy || self.search_results.is_some() || count == 0;
        let permanent = !self.unified
            && self.selected_folder.as_deref()
                == mail_service::folders::trash(&self.folders, None).as_deref();
        motion::enter(
            if scope == ActionScope::Checked {
                "mail-batch-delete-enter"
            } else {
                "mail-delete-enter"
            },
            div()
                .px_4()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .bg(theme::color(ColorRole::ERROR_CONTAINER))
                .text_color(theme::color(ColorRole::ON_ERROR_CONTAINER))
                .child(div().flex_1().text_sm().child(if permanent {
                    format!("从服务器永久删除 {count} 封邮件？此操作无法撤销。")
                } else {
                    format!("将 {count} 封邮件移到服务器垃圾箱？")
                }))
                .child(
                    quiet("confirm-delete", "确认删除")
                        .disabled(disabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.move_scope(scope, true, cx)
                        })),
                )
                .child(quiet("cancel-delete", "取消").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.confirm_delete = None;
                        cx.notify();
                    },
                ))),
            cx,
        )
    }
    fn list_header(&self, title: &str, count: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let searching = self.search_results.is_some();
        let selecting = !searching && !self.checked.is_empty();
        if selecting {
            let checked = self.checked_messages();
            let all_checked = self.all_messages_checked();
            let any_unread = checked.iter().any(|message| !message.seen);
            let any_unstarred = checked.iter().any(|message| !message.flagged);
            let batch_disabled = self.busy || checked.is_empty();
            return div()
                .h(px(64.))
                .flex_none()
                .px_3()
                .flex()
                .items_center()
                .gap_1()
                .border_b_1()
                .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
                .bg(theme::color(ColorRole::SECONDARY_CONTAINER))
                .text_color(theme::color(ColorRole::ON_SECONDARY_CONTAINER))
                .child(
                    MaterialCheckbox::new(
                        "toggle-select-all",
                        if all_checked {
                            "取消全选"
                        } else {
                            "全选本页"
                        },
                    )
                    .show_label(false)
                    .state(if all_checked {
                        CheckboxState::Checked
                    } else {
                        CheckboxState::Indeterminate
                    })
                    .disabled(self.busy)
                    .on_change(cx.listener(|this, _, _, cx| this.toggle_select_all(cx))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(14.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(format!("已选 {}", self.checked.len())),
                )
                .child(tipped(
                    "tip-batch-read",
                    if any_unread {
                        "标为已读"
                    } else {
                        "标为未读"
                    },
                    tool(
                        "batch-toggle-read",
                        if any_unread {
                            "mark_email_read"
                        } else {
                            "mark_email_unread"
                        },
                        if any_unread {
                            "标为已读"
                        } else {
                            "标为未读"
                        },
                    )
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(batch_disabled)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_flags_scope(
                            ActionScope::Checked,
                            Some(any_unread),
                            None,
                            cx,
                        );
                    })),
                ))
                .child(tipped(
                    "tip-batch-star",
                    if any_unstarred {
                        "添加星标"
                    } else {
                        "取消星标"
                    },
                    IconButton::new(
                        "batch-toggle-star",
                        if any_unstarred {
                            filled_icon("star").size(px(18.))
                        } else {
                            icon("star").size(px(18.))
                        },
                        if any_unstarred {
                            "添加星标"
                        } else {
                            "取消星标"
                        },
                    )
                    .variant(IconButtonVariant::Standard)
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(batch_disabled)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_flags_scope(
                            ActionScope::Checked,
                            None,
                            Some(any_unstarred),
                            cx,
                        );
                    })),
                ))
                .child(tipped(
                    "tip-batch-archive",
                    "归档",
                    tool("batch-archive", "archive", "归档")
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(batch_disabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.move_scope(ActionScope::Checked, false, cx)
                        })),
                ))
                .child(tipped(
                    "tip-batch-delete",
                    "删除所选邮件",
                    tool("batch-delete", "delete", "删除所选邮件（同步服务器）")
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(batch_disabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.confirm_delete =
                                if this.confirm_delete == Some(ActionScope::Checked) {
                                    None
                                } else {
                                    Some(ActionScope::Checked)
                                };
                            cx.notify();
                        })),
                ))
                .child(tipped(
                    "tip-clear-selection",
                    "取消选择",
                    tool("clear-selection", "close", "取消选择")
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, _, cx| this.clear_checked(cx))),
                ));
        }
        div()
            .h(px(64.))
            .flex_none()
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
            .when(!searching && count > 0, |row| {
                row.child(
                    MaterialCheckbox::new("select-all", "全选本页")
                        .show_label(false)
                        .checked(false)
                        .on_change(cx.listener(|this, _, _, cx| this.toggle_select_all(cx))),
                )
            })
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .truncate()
                    .child(if searching {
                        "搜索结果".to_owned()
                    } else {
                        title.to_owned()
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                    .child(format!("{count} 封")),
            )
            .when(searching, |row| {
                row.child(
                    tool("close-search", "close", "清除搜索")
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.clear_search(cx))),
                )
            })
    }
    fn message_row(
        &self,
        index: usize,
        message: &CachedMessage,
        search: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = if search {
            self.search_selected == Some(index)
        } else {
            self.selected == Some(index)
        };
        let hovered = self.hovered_row == Some(index);
        let motion_id = format!("mail-row-{:?}", message.location);
        let background = motion::color(
            format!("{motion_id}-background"),
            if selected {
                ColorRole::SECONDARY_CONTAINER
            } else if hovered {
                ColorRole::SURFACE_CONTAINER_HIGH
            } else {
                ColorRole::SURFACE
            },
            window,
            cx,
        );
        let unread = motion::value(
            format!("{motion_id}-unread"),
            if message.seen { 0. } else { 1. },
            MotionToken::FastEffects,
            window,
            cx,
        )
        .clamp(0., 1.);
        let uid = message.location.clone();
        let star_uid = message.location.clone();
        let flagged = message.flagged;
        let checked = self.checked.contains(&uid);
        let time = compact_list_time(message.envelope.received_at);
        let sender = sender_name(&message.envelope.sender);
        div()
            .id((if search { "search-hit" } else { "message-row" }, index))
            .w_full()
            .h(px(if crate::settings::prefs(cx).compact {
                64.
            } else {
                76.
            }))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .cursor_pointer()
            .bg(background)
            .border_b_1()
            .border_color(theme::color(ColorRole::SURFACE_CONTAINER))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                let next = if *hovered {
                    Some(index)
                } else if this.hovered_row == Some(index) {
                    None
                } else {
                    return;
                };
                if this.hovered_row != next {
                    this.hovered_row = next;
                    cx.notify();
                }
            }))
            .when(!search, |row| {
                row.child(
                    div()
                        .id(("check-message-wrap", index))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            MaterialCheckbox::new(("check-message", index), "选择邮件")
                                .show_label(false)
                                .checked(checked)
                                .on_change(cx.listener(move |this, _, _, cx| {
                                    this.toggle_checked(uid.clone(), cx);
                                })),
                        ),
                )
            })
            .child(
                div()
                    .w(px(6.))
                    .h(px(6.))
                    .flex_none()
                    .rounded_full()
                    .bg(theme::color(ColorRole::PRIMARY))
                    .opacity(unread),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .truncate()
                                    .font_weight(if message.seen {
                                        gpui_kit::FontWeight::MEDIUM
                                    } else {
                                        gpui_kit::FontWeight::BOLD
                                    })
                                    .child(format!(
                                        "{}{}{}",
                                        sender,
                                        crate::lifecycle::operation_label(&message.location, cx),
                                        if self.unified || self.search_scope == 2 {
                                            self.accounts
                                                .iter()
                                                .find(|(id, _)| *id == message.location.account)
                                                .map(|(_, s)| format!(" · {}", s.display_name))
                                                .unwrap_or_default()
                                        } else {
                                            String::new()
                                        }
                                    )),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(11.))
                                    .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(time),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(if message.seen {
                                theme::color(ColorRole::ON_SURFACE_VARIANT)
                            } else {
                                theme::color(ColorRole::ON_SURFACE)
                            })
                            .truncate()
                            .child(if message.envelope.subject.is_empty() {
                                "（无主题）".to_owned()
                            } else {
                                message.envelope.subject.clone()
                            }),
                    ),
            )
            .child(
                IconButton::new(
                    ("star-message", index),
                    icon("star").size(px(18.)),
                    if flagged { "取消星标" } else { "添加星标" },
                )
                .variant(IconButtonVariant::Standard)
                .button_size(ButtonSize::ExtraSmall)
                .toggle(true)
                .selected(flagged)
                .selected_icon(filled_icon("star").size(px(18.)))
                .disabled(search)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_message_star(star_uid.clone(), !flagged, cx);
                })),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                if search {
                    this.open_hit(index, cx);
                } else {
                    this.select_message(index, cx);
                }
                this.narrow_detail = window.bounds().size.width < px(1050.);
                window.focus(&this.focus, cx);
            }))
    }
}

impl Render for Mailbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::settings::advance_theme(window, cx);
        if matches!(self.page, Page::Accounts | Page::Settings) {
            let content = match self.page {
                Page::Accounts => self
                    .account_page
                    .as_ref()
                    .expect("account page initialized")
                    .clone()
                    .into_any_element(),
                Page::Settings => self
                    .settings_page
                    .as_ref()
                    .expect("settings page initialized")
                    .clone()
                    .into_any_element(),
                Page::Mail | Page::Drafts => unreachable!(),
            };
            return div()
                .size_full()
                .flex()
                .bg(theme::color(ColorRole::SURFACE_CONTAINER))
                .text_color(theme::color(ColorRole::ON_SURFACE))
                .child(self.sidebar(window, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(self.page_bar(cx))
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .rounded_tl(px(12.))
                                .overflow_hidden()
                                .bg(theme::color(ColorRole::SURFACE))
                                .child(motion::shared_axis(
                                    format!("mailbox-page-{:?}-{}", self.page, self.page_epoch),
                                    div()
                                        .size_full()
                                        .min_h_0()
                                        .overflow_hidden()
                                        .child(content),
                                    cx,
                                )),
                        ),
                )
                .into_any_element();
        }
        let title = self
            .selected_folder
            .as_deref()
            .map(folder_label)
            .unwrap_or_else(|| {
                if self.unified {
                    "统一收件箱".into()
                } else {
                    "邮件".into()
                }
            });
        let count = self
            .search_results
            .as_ref()
            .map_or(self.messages().len(), Vec::len);
        let mut list = div()
            .id("mail-index-focus")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::keys))
            .relative()
            .h_full()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .child(self.list_header(&title, count, cx))
            .when(self.busy, |column| {
                column.child(
                    div()
                        .absolute()
                        .top(px(64.))
                        .left_0()
                        .right_0()
                        .child(gpui_kit_material::components::indeterminate_progress_with_label(
                            "mail-list-loading",
                            "正在同步邮件",
                            cx,
                        )),
                )
            })
            .when(self.confirm_delete == Some(ActionScope::Checked), |column| {
                column.child(self.delete_confirmation(ActionScope::Checked, cx))
            });
        if count == 0 {
            list = list.child(
                div()
                    .flex_1()
                    .p_5()
                    .text_sm()
                    .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                    .child(if self.search_results.is_some() {
                        "没有匹配的本地邮件"
                    } else if self.selected_folder.is_some() {
                        "暂无邮件。同步完成后会自动更新"
                    } else {
                        "选择文件夹，查看邮件"
                    }),
            );
        } else {
            list = list.child(motion::page(
                format!("folder-list-{}", self.folder_epoch),
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        uniform_list(
                            "message-index",
                            count,
                            cx.processor(|this, range: std::ops::Range<usize>, window, cx| {
                                if range.end >= this.messages().len().saturating_sub(5)
                                    && this.can_load_more()
                                {
                                    let entity = cx.weak_entity();
                                    cx.defer(move |cx| {
                                        let _ = entity.update(cx, |this, cx| this.load_more(cx));
                                    });
                                }
                                range
                                    .map(|index| {
                                        if let Some(results) = &this.search_results {
                                            this.message_row(
                                                index,
                                                &results[index].message,
                                                true,
                                                window,
                                                cx,
                                            )
                                            .into_any_element()
                                        } else {
                                            this.message_row(
                                                index,
                                                &this.messages()[index],
                                                false,
                                                window,
                                                cx,
                                            )
                                            .into_any_element()
                                        }
                                    })
                                    .collect()
                            }),
                        )
                        .track_scroll(&self.scroll)
                        .flex_1()
                        .min_h_0(),
                    ),
                cx,
            ));
        }
        if self.list_load_failed || (!self.list_exhausted && self.search_results.is_none()) {
            list = list.child(
                div()
                    .h(px(40.))
                    .flex_none()
                    .px_4()
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.))
                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                            .child(if self.list_load_failed {
                                "加载失败，已保留列表"
                            } else {
                                "向下滚动加载更多"
                            }),
                    )
                    .when(
                        self.list_load_failed && self.search_results.is_none(),
                        |row| {
                            row.child(
                                quiet("retry-list-load", "重试加载")
                                    .disabled(self.busy)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.list_load_failed = false;
                                        this.load_more(cx);
                                    })),
                            )
                        },
                    ),
            );
        }
        let wide = window.bounds().size.width >= px(1050.);
        let inline = self.inline.as_ref().filter(|inline| {
            super::inline_matches_selection(inline.location.as_ref(), self.selected_location())
        });
        let selected_message = self.selected_message();
        let selected_flagged = selected_message.is_some_and(|message| message.flagged);
        let selected_location = selected_message.map(|message| message.location.clone());
        let detail_disabled = self.search_results.is_some() || selected_message.is_none();
        let mut detail = div()
            .h_full()
            .flex()
            .flex_col()
            .min_w_0()
            .min_h_0()
            .bg(theme::color(ColorRole::SURFACE));
        detail = detail.child(
            div()
                .h(px(64.))
                .flex_none()
                .px_4()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
                .when(!wide, |row| {
                    row.child(
                        tool("back-to-list", "arrow_back", "返回列表").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.narrow_detail = false;
                                cx.notify();
                            },
                        )),
                    )
                })
                .child({
                    let reader = inline.map(|inline| inline.view.clone());
                    MaterialButton::new("reply-inline")
                        .variant(ButtonVariant::Tonal)
                        .shape(ButtonShape::Round)
                        .button_size(ButtonSize::ExtraSmall)
                        .icon(icon("reply"))
                        .child("回复")
                        .disabled(reader.is_none())
                        .on_click(move |_, _, cx| {
                            if let Some(reader) = &reader {
                                reader.update(cx, |reader, cx| {
                                    reader.compose(crate::reply::ReplyMode::Reply, cx)
                                });
                            }
                        })
                })
                .children(
                    [
                        (
                            "reply-all-inline",
                            "回复全部",
                            "reply_all",
                            crate::reply::ReplyMode::ReplyAll,
                        ),
                        (
                            "forward-inline",
                            "转发",
                            "forward",
                            crate::reply::ReplyMode::Forward,
                        ),
                    ]
                    .into_iter()
                    .map(|(id, label, symbol, mode)| {
                        let reader = inline.map(|inline| inline.view.clone());
                        quiet(id, label)
                            .icon(icon(symbol))
                            .disabled(reader.is_none())
                            .on_click(move |_, _, cx| {
                                if let Some(reader) = &reader {
                                    reader.update(cx, |reader, cx| reader.compose(mode, cx));
                                }
                            })
                    }),
                )
                .child(div().flex_1())
                .when(!wide, |row| {
                    let location = selected_location.clone();
                    row.child(
                        IconButton::new(
                            "star-selected-narrow",
                            icon("star").size(px(20.)),
                            if selected_flagged {
                                "取消星标"
                            } else {
                                "添加星标"
                            },
                        )
                        .variant(IconButtonVariant::Standard)
                        .button_size(ButtonSize::Small)
                        .toggle(true)
                        .selected(selected_flagged)
                        .selected_icon(filled_icon("star").size(px(20.)))
                        .disabled(detail_disabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(location) = location.clone() {
                                this.toggle_message_star(location, !selected_flagged, cx);
                            }
                        })),
                    )
                })
                .child(tipped(
                    "tip-archive-selected",
                    "归档",
                    tool("archive-selected", "archive", "归档")
                        .disabled(detail_disabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.move_scope(ActionScope::Selected, false, cx)
                        })),
                ))
                .child(tipped(
                    "tip-delete-selected",
                    "删除邮件",
                    tool("delete-selected", "delete", "删除邮件（同步服务器）")
                        .disabled(detail_disabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.confirm_delete =
                                if this.confirm_delete == Some(ActionScope::Selected) {
                                    None
                                } else {
                                    Some(ActionScope::Selected)
                                };
                            cx.notify();
                        })),
                ))
                .child(tipped(
                    "tip-open-inline-window",
                    "在独立窗口阅读",
                    tool("open-inline-window", "open_in_new", "在独立窗口阅读")
                        .disabled(inline.is_none())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_inline_in_window(cx);
                        })),
                )),
        );
        if self.confirm_delete == Some(ActionScope::Selected) {
            detail = detail.child(self.delete_confirmation(ActionScope::Selected, cx));
        }
        detail = if let Some(inline) = inline {
            detail.child(motion::page(
                format!("reader-{:?}", inline.location),
                div().flex_1().min_h_0().child(inline.view.clone()),
                cx,
            ))
        } else if let Some(message) = selected_message {
            let sender_display = message.envelope.sender.clone();
            let subject_display = if message.envelope.subject.is_empty() {
                "（无主题）".to_owned()
            } else {
                message.envelope.subject.clone()
            };
            let date_display = sync::display_time(message.envelope.received_at);
            let loading_label = if self.reading_status.is_empty() {
                "正在加载邮件正文…".to_owned()
            } else {
                self.reading_status.clone()
            };
            detail.child(
                div()
                    .flex_1()
                    .px_6()
                    .py_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child(subject_display),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .pb_4()
                            .border_b_1()
                            .border_color(theme::color(ColorRole::OUTLINE_VARIANT))
                            .child(
                                Avatar::new("loading-sender-avatar", sender_display.clone())
                                    .monogram(single_initial(&sender_name(&sender_display)))
                                    .size(40.),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .truncate()
                                            .child(sender_display),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(crate::ui::friendly_date_text(&date_display)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_3()
                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                            .when(self.read_running, |col| {
                                col.child(
                                    LoadingIndicator::new("mail-body-loading", "正在加载邮件正文")
                                        .contained(true)
                                        .size(48.),
                                )
                            })
                            .child(div().text_sm().child(loading_label)),
                    ),
            )
        } else {
            detail.child(
                div()
                    .flex_1()
                    .p_8()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .items_center()
                    .gap_4()
                    .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                    .child(icon("drafts").size(px(40.)))
                    .child("选择一封邮件，开始阅读"),
            )
        };
        let mut detail = if let Some(confirmation) = &self.sent_confirmation {
            motion::page(
                format!("sent-confirmation-{}", confirmation.task.0),
                div()
                    .size_full()
                    .child(self.sent_confirmation_view(confirmation, cx)),
                cx,
            )
        } else {
            detail.into_any_element()
        };
        let mut list = list.into_any_element();
        if self.page == Page::Drafts
            && let Some(editor) = &self.composer
        {
            list = editor.update(cx, |editor, cx| editor.workspace_list(window, cx));
        }
        let available = window.bounds().size.width.as_f32() - 224.;
        self.list_width = self.list_width.clamp(300., (available - 420.).max(300.));
        if let Some(editor) = self.composer.as_ref() {
            let width = if wide {
                available - self.list_width - 12.
            } else {
                available
            };
            // Only update the child layout hint; the child renders after this host.
            editor.update(cx, |editor, _| editor.pane_width = width);
            detail = (if self.page == Page::Drafts {
                div().size_full().min_w_0().min_h_0().child(editor.clone())
            } else {
                div().size_full().min_w_0().min_h_0().child(motion::page(
                    "inline-composer-enter",
                    div().size_full().child(editor.clone()),
                    cx,
                ))
            })
            .into_any_element();
        }
        let handle_opacity = motion::value(
            "mail-pane-divider-hover",
            if self.divider_hovered || self.resize_start.is_some() {
                1.
            } else {
                0.
            },
            MotionToken::FastEffects,
            window,
            cx,
        )
        .clamp(0., 1.);
        let body_inner = if wide {
            div()
                .size_full()
                .flex()
                .child(
                    div()
                        .w(px(self.list_width))
                        .h_full()
                        .flex_none()
                        .child(list),
                )
                .child(
                    div()
                        .id("mail-pane-divider")
                        .w(px(7.))
                        .h_full()
                        .flex_none()
                        .cursor_col_resize()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                            if this.divider_hovered != *hovered {
                                this.divider_hovered = *hovered;
                                cx.notify();
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                this.resize_start =
                                    Some((event.position.x.as_f32(), this.list_width));
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .w(px(1.))
                                .h_full()
                                .bg(theme::color(ColorRole::OUTLINE_VARIANT)),
                        )
                        .child(
                            div()
                                .absolute()
                                .w(px(3.))
                                .h(px(36.))
                                .rounded_full()
                                .bg(theme::color(ColorRole::PRIMARY))
                                .opacity(handle_opacity),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_hidden()
                        .child(div().size_full().child(detail)),
                )
        } else if self.narrow_detail
            || self.composer.as_ref().is_some_and(|editor| {
                self.page != Page::Drafts || !editor.read(cx).workspace_list_visible()
            })
        {
            div().size_full().child(detail)
        } else {
            div().size_full().child(list)
        };
        let body = div()
            .flex_1()
            .min_h_0()
            .rounded_tl(px(12.))
            .overflow_hidden()
            .bg(theme::color(ColorRole::SURFACE))
            .child(motion::shared_axis(
                format!("mailbox-page-{:?}-{}", self.page, self.page_epoch),
                body_inner,
                cx,
            ));
        div()
            .size_full()
            .flex()
            .bg(theme::color(ColorRole::SURFACE_CONTAINER))
            .text_color(theme::color(ColorRole::ON_SURFACE))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    this.resize_start = None;
                }
                if let Some((start, width)) = this.resize_start {
                    this.list_width = (width + event.position.x.as_f32() - start).clamp(
                        300.,
                        (window.bounds().size.width.as_f32() - 224. - 420.).max(300.),
                    );
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.resize_start = None;
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.resize_start = None;
                    cx.notify();
                }),
            )
            .child(self.sidebar(window, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.topbar(&title, wide, cx))
                    .when(self.confirm_resend.is_some(), |column| {
                        column.child(motion::enter(
                            "resend-confirm-enter",
                            div().flex_none().child(self.resend_confirmation(cx)),
                            cx,
                        ))
                    })
                    .child(body)
                    .child(
                        div()
                            .h(px(28.))
                            .flex_none()
                            .pl_2()
                            .pr_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(11.))
                            .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                            .overflow_hidden()
                            .child(div().truncate().child(self.status.clone()))
                            .child(div().flex_1())
                            .child(self.sync_status_popup(cx)),
                    )
                    .when(self.filters_open && self.page != Page::Drafts, |column| {
                        column.child(
                            div()
                                .id("search-filters-backdrop")
                                .absolute()
                                .inset_0()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.filters_open = false;
                                        cx.notify();
                                    }),
                                ),
                        )
                    })
                    .child(self.search_filters_popover(window, cx)),
            )
            .into_any_element()
    }
}

fn sent_detail_row(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap_3()
        .text_size(px(13.))
        .child(
            div()
                .w(px(58.))
                .flex_none()
                .text_color(theme::color(ColorRole::ON_SURFACE_VARIANT))
                .child(label),
        )
        .child(
            div()
                .min_w_0()
                .text_color(theme::color(ColorRole::ON_SURFACE))
                .child(value),
        )
}
