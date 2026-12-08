//! The Microsoft account screen (`horizon_launcher::account`): a Microsoft account is optional;
//! authenticated online servers and Java instances use it, Morizen's own game does not, and
//! downloads need none either. Nothing opens it on its own: the player asks for it (Settings'
//! account row or an account row). The sign-in runs on it, code and all.
use super::*;

impl Launcher {
    /// Whether the screen covers the window: the player asked to sign in (Settings' account
    /// row or a download) and nothing more urgent is up. The data question comes first.
    pub(crate) fn asking_owner(&self) -> bool {
        self.owner_screen_open && !self.asking_consent() && self.opening.is_none()
    }

    /// `owner` as the window shows it: the keychain's last answer, none until it gives one.
    pub(crate) fn owner_shown(&self) -> Option<bool> {
        self.owner
    }

    /// Opens the screen and starts the sign-in on it.
    pub(crate) fn sign_in_to_play(&mut self) {
        self.owner_screen_open = true;
        self.start_sign_in();
    }

    /// Closes it; it opens again when the player asks to sign in.
    fn close_owner_screen(&mut self) {
        if let Some(s) = self.sign_in.take() {
            s.cancel();
        }
        self.sign_in_state = None;
        self.owner_screen_open = false;
    }

    pub(crate) fn owner_screen(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let configured = account::client_id().is_some();
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(28.))
            .child(caps(tr("Microsoft account")).text_color(t.muted))
            .child(
                text(theme::HEADING)
                    .text_color(t.ink)
                    .child(tr("Sign in with a Microsoft account")),
            )
            .child(text(theme::UI).text_color(t.muted).child(tr(
                "Only online servers and downloading Minecraft from Mojang need one. Playing alone, with friends on your network, or on your own worlds does not.",
            )))
            .child(text(theme::UI).text_color(t.muted).child(tr(
                "Your worlds, offline names and settings stay where they are.",
            )));
        let status = match &self.sign_in_state {
            _ if !configured => Some(div().child(tr(account::NOT_CONFIGURED))),
            Some(SignInState::Starting) => Some(div().child(tr("Asking Microsoft…"))),
            Some(SignInState::Code(code)) => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(trf(
                        "Open {link} in your browser and enter this code:",
                        &[("link", &code.verification_uri)],
                    ))
                    .child(
                        text(theme::HEADING)
                            .font_family(theme::MONO)
                            .text_color(t.ink)
                            .child(code.user_code.clone()),
                    ),
            ),
            Some(SignInState::Done(Err(e))) => Some(div().text_color(t.danger).child(e.clone())),
            Some(SignInState::Done(Ok(_))) | None => None,
        };
        body = body.children(status.map(|s| {
            plate(&t)
                .p(px(16.))
                .text_size(px(theme::UI.px))
                .text_color(t.ink_soft)
                .child(s)
        }));
        let mut answers = div()
            .flex()
            .justify_end()
            .gap(px(12.))
            .px(px(28.))
            .pb(px(28.))
            .child(
                button("owner-later", "Not now", Kind::Secondary, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.close_owner_screen();
                        cx.notify();
                    },
                )),
            );
        answers = match &self.sign_in_state {
            Some(SignInState::Code(code)) => {
                let (uri, user_code) = (code.verification_uri.clone(), code.user_code.clone());
                answers
                    .child(
                        button("owner-copy", "Copy code", Kind::Secondary, &t).on_click(
                            move |_, _, cx| {
                                copy_to_clipboard(
                                    cx,
                                    gpui::ClipboardItem::new_string(user_code.clone()),
                                )
                            },
                        ),
                    )
                    .child(
                        button("owner-open", "Open link", Kind::Primary, &t)
                            .on_click(move |_, _, cx| cx.open_url(&uri)),
                    )
            }
            Some(SignInState::Starting) => answers,
            _ if !configured => answers,
            _ => answers.child(
                button("owner-sign-in", "Sign in", Kind::Primary, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.sign_in_to_play();
                        cx.notify();
                    },
                )),
            ),
        };
        let card = plate(&t)
            .flex()
            .flex_col()
            // A set width: text measured at it wraps where it is drawn.
            .w(px(560.))
            .max_w_full()
            .bg(t.page)
            .border_1()
            .border_color(t.rule)
            .child(body)
            .child(answers);
        div()
            .id("owner-gate")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(px(32.))
            .py(px(24.))
            .bg(t.page.opacity(0.92))
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .occlude()
            .child(card)
    }
}
