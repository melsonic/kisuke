#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod catalog_ui;
mod docker;
mod lab;
mod progress;
mod search_input;
mod session;
mod terminal;
mod theme;
mod updater;
mod zoom;

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

use gpui::{
    Application, AssetSource, Bounds, Context, CursorStyle, Entity, FocusHandle, MouseButton,
    ScrollHandle, SharedString, Window, WindowBounds, WindowOptions, canvas, div, point,
    prelude::*, px, rgb, size,
};
use tokio::sync::mpsc::{self, Receiver, Sender};

use crate::docker::CheckResult;
use crate::lab::{Catalog, Difficulty, Lab, Section};
use crate::progress::Progress;
use crate::search_input::SearchInput;
use crate::session::{Action, DockerStatus, Update};
use crate::terminal::{ROW_HEIGHT, Terminal};
use crate::theme::{GRAY_700, Palette, Theme};
use crate::zoom::{BASE_REM_PIXELS, DEFAULT_ZOOM, ZoomChange, ui_px};

const LOGO_ASSET: &str = "kisuke.svg";

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok((path == LOGO_ASSET)
            .then(|| Cow::Borrowed(include_bytes!("../assets/kisuke.svg").as_slice())))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(if path.is_empty() {
            vec![LOGO_ASSET.into()]
        } else {
            Vec::new()
        })
    }
}

#[derive(Default)]
struct SavedState {
    completed: HashSet<String>,
    theme: Theme,
    error: Option<&'static str>,
}

fn main() -> anyhow::Result<()> {
    let catalog = lab::catalog()?;
    let (progress, saved) = match Progress::open().and_then(|progress| {
        let saved = SavedState {
            completed: progress.completed()?,
            theme: progress.theme()?,
            error: None,
        };
        Ok((progress, saved))
    }) {
        Ok((progress, saved)) => (Some(progress), saved),
        Err(error) => {
            eprintln!("Could not load lab progress: {error:#}");
            let saved = SavedState {
                error: Some("Lab progress is unavailable"),
                ..SavedState::default()
            };
            (None, saved)
        }
    };
    let runtime = tokio::runtime::Runtime::new()?;
    let (actions, action_rx) = mpsc::channel(8);
    let (updates, update_rx) = mpsc::channel(128);
    let worker = runtime.spawn(session::run(action_rx, updates, progress));
    let update_runtime = runtime.handle().clone();
    let app_actions = actions.clone();
    Application::new().with_assets(AppAssets).run(move |cx| {
        if let Err(error) = cx.text_system().add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Medium.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Geist-SemiBold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Geist-Bold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/GeistMono-Regular.ttf")),
        ]) {
            eprintln!("Could not load Geist fonts: {error:#}");
        }
        let bounds = Bounds::centered(None, size(px(1200.), px(760.)), cx);
        match cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(850.), px(540.))),
                app_id: Some("devlab".into()),
                ..Default::default()
            },
            move |window, cx| {
                window.set_window_title("Kisuke");
                let desktop =
                    cx.new(|cx| Desktop::new(app_actions, update_rx, catalog, saved, window, cx));
                let view = desktop.downgrade();
                let update = update_runtime.spawn(updater::check_and_install());
                window
                    .spawn(cx, async move |async_cx| match update.await {
                        Ok(Ok(Some(version))) => {
                            let _ = async_cx.update(|_, cx| {
                                view.update(cx, |desktop, cx| {
                                    desktop.available_update = Some(version);
                                    cx.notify();
                                })
                            });
                        }
                        Ok(Ok(None)) => {}
                        Ok(Err(error)) => eprintln!("Kisuke update failed: {error:#}"),
                        Err(error) => eprintln!("Kisuke update task failed: {error:#}"),
                    })
                    .detach();
                desktop
            },
        ) {
            Ok(window) => {
                cx.bind_keys(ZoomChange::bindings());
                cx.on_action(move |change: &ZoomChange, cx| {
                    let change = *change;
                    cx.defer(move |cx| {
                        let _ = window.update(cx, |desktop, window, cx| {
                            desktop.change_zoom(change, window, cx);
                        });
                    });
                });
            }
            Err(error) => {
                eprintln!("Could not open Kisuke: {error:#}");
                cx.quit();
            }
        }
    });
    runtime.block_on(async {
        let _ = actions.send(Action::Quit).await;
        worker.await
    })?;
    Ok(())
}

#[derive(Clone, Copy)]
enum Tone {
    Neutral,
    Good,
    Error,
}

struct Desktop {
    terminal: Terminal,
    _updates: gpui::Task<()>,
    focus: FocusHandle,
    actions: Sender<Action>,
    active: bool,
    activity: Option<&'static str>,
    docker: DockerStatus,
    labs: Vec<Arc<Lab>>,
    sections: Vec<Section>,
    section: Option<usize>,
    difficulty: Option<Difficulty>,
    search: Entity<SearchInput>,
    catalog_scroll: ScrollHandle,
    browsing: bool,
    selected: usize,
    theme: Theme,
    zoom: u16,
    completed: HashSet<String>,
    results: Vec<CheckResult>,
    hints: usize,
    status: String,
    tone: Tone,
    available_update: Option<semver::Version>,
}

impl Desktop {
    fn new(
        actions: Sender<Action>,
        mut updates: Receiver<Update>,
        catalog: Catalog,
        saved: SavedState,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let search = cx.new(|cx| SearchInput::new(cx, saved.theme));
        cx.subscribe(&search, |this, _, _: &search_input::SearchEdited, cx| {
            this.reset_catalog_scroll();
            cx.notify();
        })
        .detach();
        let updates = window.spawn(cx, {
            let view = cx.weak_entity();
            async move |async_cx| {
                while let Some(first) = updates.recv().await {
                    if async_cx
                        .update(|window, cx| {
                            view.update(cx, |this, cx| {
                                this.update(first, window);
                                for _ in 0..63 {
                                    let Ok(update) = updates.try_recv() else {
                                        break;
                                    };
                                    this.update(update, window);
                                }
                                cx.notify();
                            })
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        });
        Self {
            terminal: Terminal::new(cx, saved.theme),
            _updates: updates,
            focus,
            actions,
            active: false,
            activity: None,
            docker: DockerStatus::Checking,
            labs: catalog.labs,
            sections: catalog.sections,
            section: None,
            difficulty: None,
            search,
            catalog_scroll: ScrollHandle::new(),
            browsing: true,
            selected: 0,
            theme: saved.theme,
            zoom: DEFAULT_ZOOM,
            completed: saved.completed,
            results: Vec::new(),
            hints: 0,
            status: saved.error.unwrap_or("Ready to start").into(),
            tone: if saved.error.is_some() {
                Tone::Error
            } else {
                Tone::Neutral
            },
            available_update: None,
        }
    }

    fn lab(&self) -> &Lab {
        &self.labs[self.selected]
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.selected != index {
            if self.active || self.activity.is_some() {
                return;
            }
            self.selected = index;
            self.results.clear();
            self.hints = 0;
            self.set_status("Ready to start", Tone::Neutral);
        }
        self.browsing = false;
        cx.notify();
    }

    fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        if self.theme != theme {
            self.theme = theme;
            self.terminal.set_theme(theme);
            self.search.update(cx, |field, cx| {
                field.theme = theme;
                cx.notify();
            });
            if self.actions.try_send(Action::SetTheme(theme)).is_err() {
                self.set_status("Could not save the theme preference", Tone::Error);
            }
            cx.notify();
        }
    }

    fn change_zoom(&mut self, change: ZoomChange, window: &mut Window, cx: &mut Context<Self>) {
        let percent = change.percent(self.zoom);
        if percent != self.zoom {
            self.zoom = percent;
            window.set_rem_size(px(BASE_REM_PIXELS * f32::from(percent) / 100.));
            cx.notify();
        }
    }

    fn update(&mut self, update: Update, window: &mut Window) {
        match update {
            Update::Active(active) => {
                self.active = active;
                self.activity = None;
            }
            Update::Docker(status) => self.docker = status,
            Update::Activity(activity) => {
                self.activity = Some(activity);
                self.set_status(activity, Tone::Neutral);
            }
            Update::Shell(input) => {
                self.terminal.attach(input);
                window.focus(&self.focus);
                self.set_status("Shell connected", Tone::Neutral);
            }
            Update::Output(bytes) => self.terminal.receive(&bytes),
            Update::ShellClosed(message) => {
                self.terminal.disconnect();
                if self.activity.is_none() {
                    self.set_status(message, Tone::Neutral);
                }
            }
            Update::Checked { results, saved } => {
                let passed = results.iter().filter(|result| result.passed()).count();
                let total = self.lab().objectives().count();
                self.results = results;
                if passed == total {
                    self.completed.insert(self.lab().id.clone());
                    match saved {
                        Ok(()) => self.set_status("Lab completed", Tone::Good),
                        Err(error) => self.set_status(
                            format!("Lab passed · Progress could not be saved: {error:#}"),
                            Tone::Error,
                        ),
                    }
                } else {
                    self.set_status(
                        format!("{passed} of {total} objectives passed"),
                        Tone::Error,
                    );
                }
            }
            Update::Idle(message) => {
                self.terminal.disconnect();
                self.results.clear();
                self.set_status(message, Tone::Neutral);
            }
            Update::Error(message) => {
                self.set_status(message, Tone::Error);
            }
        }
    }

    fn set_status(&mut self, status: impl Into<String>, tone: Tone) {
        self.status = status.into();
        self.tone = tone;
    }

    fn dispatch(&mut self, action: Action, status: &'static str, cx: &mut Context<Self>) {
        if self.activity.is_none() {
            if self.actions.try_send(action).is_ok() {
                self.activity = Some(status);
                self.set_status(status, Tone::Neutral);
            } else {
                self.set_status("The lab runner is unavailable", Tone::Error);
            }
            cx.notify();
        }
    }

    fn reset_catalog_scroll(&self) {
        self.catalog_scroll.set_offset(point(px(0.), px(0.)));
    }

    fn recheck_docker(&mut self, cx: &mut Context<Self>) {
        match self.actions.try_send(Action::CheckDocker) {
            Ok(()) => {
                self.docker = DockerStatus::Checking;
                self.set_status("Ready to start", Tone::Neutral);
            }
            Err(_) => {
                self.docker = DockerStatus::Unavailable("The lab runner is unavailable.".into());
            }
        }
        cx.notify();
    }

    fn actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette();
        let enabled = self.activity.is_none();
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .when(!self.active, |row| {
                row.child(
                    button(
                        palette,
                        "start",
                        self.activity.unwrap_or("Start Lab"),
                        enabled && matches!(self.docker, DockerStatus::Ready),
                        true,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !matches!(this.docker, DockerStatus::Ready) {
                            return;
                        }
                        this.dispatch(
                            Action::Start(this.labs[this.selected].clone(), this.terminal.size()),
                            "Starting lab…",
                            cx,
                        );
                    })),
                )
            })
            .when(self.active, |row| {
                row.child(
                    button(
                        palette,
                        "check",
                        self.activity.unwrap_or("Check Solution"),
                        enabled,
                        true,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dispatch(Action::Check, "Checking objectives…", cx);
                    })),
                )
                .child(
                    button(palette, "reset", "Reset", enabled, false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.dispatch(
                                Action::Reset(this.terminal.size()),
                                "Resetting lab…",
                                cx,
                            );
                        },
                    )),
                )
                .child(
                    button(palette, "stop", "Stop", enabled, false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.dispatch(Action::Stop, "Stopping lab…", cx);
                        },
                    )),
                )
            })
    }

    fn instructions(&self, compact: bool, cx: &Context<Self>) -> gpui::Stateful<gpui::Div> {
        let palette = self.theme.palette();
        let lab = self.lab();
        let failed_objective = self.results.iter().position(|result| !result.passed());
        div()
            .id(("instructions", self.selected))
            .w(if compact { ui_px(268.) } else { ui_px(320.) })
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .bg(rgb(palette.canvas))
            .border_r_1()
            .border_color(rgb(palette.border))
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(heading("Scenario"))
                    .child(
                        div()
                            .text_color(rgb(palette.muted))
                            .line_height(ui_px(20.))
                            .child(SharedString::from(lab.scenario.clone())),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .border_t_1()
                    .border_color(rgb(palette.border))
                    .pt_4()
                    .child(heading("Objectives"))
                    .children(lab.objectives().enumerate().map(|(index, objective)| {
                        let result = self.results.get(index);
                        let (label, color) = match result {
                            Some(CheckResult::Passed) => (Some("Passed"), palette.success),
                            Some(CheckResult::TimedOut) => (Some("Timed out"), palette.error),
                            Some(CheckResult::Unavailable) => {
                                (Some("Check unavailable"), palette.error)
                            }
                            Some(_) => (Some("Needs work"), palette.error),
                            None => (None, palette.muted),
                        };

                        div()
                            .flex()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(palette.canvas))
                            .border_1()
                            .border_color(rgb(palette.border))
                            .child(
                                div()
                                    .size(ui_px(9.))
                                    .border_1()
                                    .border_color(rgb(if result.is_some() {
                                        color
                                    } else {
                                        palette.border_active
                                    }))
                                    .flex_none()
                                    .mt(ui_px(6.))
                                    .rounded_full()
                                    .when(result.is_some(), |dot| dot.bg(rgb(color))),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .line_height(ui_px(19.))
                                    .child(SharedString::from(objective.to_owned()))
                                    .children(label.map(|label| {
                                        div()
                                            .mt_1()
                                            .text_size(ui_px(11.))
                                            .text_color(rgb(color))
                                            .child(label)
                                    }))
                                    .children(result.and_then(CheckResult::observation).map(
                                        |observation| {
                                            div()
                                                .mt_1()
                                                .text_size(ui_px(12.))
                                                .text_color(rgb(palette.muted))
                                                .child(observation)
                                        },
                                    ))
                                    .when(
                                        failed_objective == Some(index) && !lab.hints.is_empty(),
                                        |objective| objective.child(self.hint_controls(cx)),
                                    ),
                            )
                    })),
            )
            .when(
                failed_objective.is_none() && !lab.hints.is_empty(),
                |panel| panel.child(self.hint_controls(cx)),
            )
    }

    fn hint_controls(&self, cx: &Context<Self>) -> gpui::Div {
        let palette = self.theme.palette();
        let hints = &self.lab().hints;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .pt_2()
            .children(hints.iter().take(self.hints).map(|hint| {
                div()
                    .border_l_1()
                    .border_color(rgb(palette.border))
                    .pl_3()
                    .text_color(rgb(palette.muted))
                    .line_height(ui_px(19.))
                    .child(SharedString::from(hint.clone()))
            }))
            .child(
                button(
                    palette,
                    "hints",
                    if self.hints == 0 {
                        "Show Hint"
                    } else if self.hints < hints.len() {
                        "Next Hint"
                    } else {
                        "Hide Hints"
                    },
                    true,
                    false,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.hints < this.lab().hints.len() {
                        this.hints += 1;
                    } else {
                        this.hints = 0;
                    }
                    cx.notify();
                })),
            )
    }

    fn terminal_pane(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette();
        let terminal_colors = self.theme.terminal();
        let ready = self.terminal.connected();
        let focused = self.focus.is_focused(window);
        let status_color = rgb(if ready {
            palette.success
        } else {
            palette.muted
        });
        let view = cx.weak_entity();
        let reopen = self.active && !ready && self.activity.is_none();
        let terminal = canvas(
            move |bounds, window, cx| {
                let entity = view.upgrade()?;
                let terminal = &entity.read(cx).terminal;
                let (size, cell_size) = terminal.measure(window, bounds);
                if terminal.geometry_differs(size, cell_size) {
                    // Layout is complete. Paint from the resized grid in this frame.
                    entity.update(cx, |state, _| state.terminal.resize(size, cell_size));
                }
                ready.then(|| entity.read(cx).terminal.frame(focused))
            },
            move |bounds, frame, window, cx| {
                if let Some(frame) = frame {
                    frame.paint(bounds, window, cx);
                }
            },
        )
        .size_full();

        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(self.terminal.background())
            .overflow_hidden()
            .child(
                div()
                    .h(ui_px(40.))
                    .flex_none()
                    .bg(rgb(palette.surface))
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(if ready && focused {
                        palette.border_active
                    } else {
                        palette.border
                    }))
                    .text_color(rgb(palette.text))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .rounded_sm()
                                    .px_1()
                                    .bg(rgb(palette.hover))
                                    .font_family(self.terminal.font_family())
                                    .text_color(rgb(palette.muted))
                                    .child(">_"),
                            )
                            .child(heading("Terminal")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(ui_px(12.))
                            .text_color(status_color)
                            .child(div().size(ui_px(6.)).rounded_full().bg(status_color))
                            .child(if ready { "Connected" } else { "Disconnected" }),
                    ),
            )
            .child(
                div()
                    .id("terminal")
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .overflow_hidden()
                    .track_focus(&self.focus)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            window.focus(&this.focus);
                            cx.notify();
                        }),
                    )
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                        if !this.terminal.connected() {
                            return;
                        }
                        let key = &event.keystroke;
                        if key.key == "v"
                            && (key.modifiers.platform
                                || (key.modifiers.control && key.modifiers.shift))
                        {
                            if let Some(text) =
                                cx.read_from_clipboard().and_then(|item| item.text())
                            {
                                this.terminal.paste(&text);
                            }
                        } else {
                            this.terminal.key(key);
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .on_scroll_wheel(cx.listener(
                        |this, event: &gpui::ScrollWheelEvent, window, cx| {
                            let row_height = ROW_HEIGHT.to_pixels(window.rem_size());
                            let lines =
                                (event.delta.pixel_delta(row_height).y / row_height).round() as i32;
                            this.terminal.scroll(lines);
                            cx.notify();
                        },
                    ))
                    .child(
                        div()
                            .absolute()
                            .top_4()
                            .bottom_4()
                            .left_4()
                            .right_4()
                            .child(terminal),
                    )
                    .when(!ready, |pane| {
                        pane.child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_3()
                                .child(
                                    div()
                                        .text_size(ui_px(15.))
                                        .text_color(rgb(terminal_colors.muted))
                                        .child(if self.activity.is_some() {
                                            "Waiting for the shell"
                                        } else if reopen {
                                            "The shell is closed"
                                        } else {
                                            "Start the lab to open a shell"
                                        }),
                                )
                                .when(reopen, |placeholder| {
                                    placeholder.child(
                                        button(palette, "open-shell", "Open Shell", true, false)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.dispatch(
                                                    Action::OpenShell(this.terminal.size()),
                                                    "Opening shell",
                                                    cx,
                                                );
                                            })),
                                    )
                                }),
                        )
                    }),
            )
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette();
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("Geist")
            .text_size(ui_px(14.))
            .line_height(ui_px(20.))
            .text_color(rgb(palette.text))
            .bg(rgb(palette.canvas))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if this.browsing
                    && key.key == "f"
                    && (key.modifiers.platform || key.modifiers.control)
                {
                    let focus = this.search.read(cx).focus.clone();
                    window.focus(&focus);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(self.app_header(cx))
            .when(self.browsing, |app| app.child(self.browse(cx)))
            .when(!self.browsing, |app| app.child(self.workspace(window, cx)))
    }
}

impl Desktop {
    fn workspace(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette();
        let compact = window.viewport_size().width < ui_px(1050.).to_pixels(window.rem_size());
        let gutter = if compact { ui_px(20.) } else { ui_px(32.) };
        let lab = self.lab();
        let title = SharedString::from(lab.title.clone());
        let summary = SharedString::from(lab.summary.clone());
        let section = self
            .sections
            .iter()
            .find(|section| section.id == lab.section)
            .map(|section| SharedString::from(section.title.clone()));
        let difficulty = lab.difficulty;
        let completed = self.completed.contains(&lab.id);
        let status_color = match self.tone {
            Tone::Neutral => palette.muted,
            Tone::Good => palette.success,
            Tone::Error => palette.error,
        };

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(rgb(palette.surface))
            .gap_4()
            .px(gutter)
            .pt_5()
            .pb_3()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(ui_px(285.))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(ui_px(12.))
                                            .text_color(rgb(palette.muted))
                                            .children(section),
                                    )
                                    .child(difficulty_tag(palette, difficulty))
                                    .child(
                                        div()
                                            .text_size(ui_px(12.))
                                            .text_color(rgb(palette.muted))
                                            .child(format!(
                                                "Learning value {}/5",
                                                lab.learning_value
                                            )),
                                    )
                                    .when(completed, |row| {
                                        row.child(
                                            div()
                                                .text_size(ui_px(12.))
                                                .text_color(rgb(palette.success))
                                                .child("Completed"),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(if compact { ui_px(24.) } else { ui_px(32.) })
                                    .line_height(if compact { ui_px(32.) } else { ui_px(40.) })
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_color(rgb(palette.muted))
                                    .line_height(ui_px(19.))
                                    .child(summary),
                            ),
                    )
                    .child(self.actions(cx)),
            )
            .when(
                !self.active && !matches!(self.docker, DockerStatus::Ready),
                |workspace| workspace.child(self.docker_notice(cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .rounded_lg()
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(self.instructions(compact, cx))
                    .child(self.terminal_pane(window, cx)),
            )
            .when(
                self.activity.is_none()
                    && (self.active || matches!(self.docker, DockerStatus::Ready)),
                |workspace| {
                    workspace.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_start()
                            .gap_2()
                            .text_size(ui_px(12.))
                            .text_color(rgb(status_color))
                            .child(
                                div()
                                    .flex_none()
                                    .mt(ui_px(5.))
                                    .size(ui_px(6.))
                                    .rounded_full()
                                    .bg(rgb(status_color)),
                            )
                            .child(SharedString::from(self.status.clone())),
                    )
                },
            )
    }
}

fn difficulty_tag(palette: &Palette, difficulty: Difficulty) -> gpui::Div {
    let (color, background) = match difficulty {
        Difficulty::Beginner => (palette.success, palette.success_bg),
        Difficulty::Intermediate => (palette.warning, palette.warning_bg),
        Difficulty::Advanced => (palette.error, palette.error_bg),
    };
    div()
        .px_2()
        .py(ui_px(2.))
        .rounded_full()
        .bg(rgb(background))
        .text_size(ui_px(12.))
        .line_height(ui_px(16.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(rgb(color))
        .child(difficulty.label())
}

fn heading(text: &'static str) -> gpui::Div {
    div().font_weight(gpui::FontWeight::SEMIBOLD).child(text)
}

fn filter_tab(palette: &Palette, label: &'static str, selected: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(label)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .h(ui_px(50.))
        .px(ui_px(2.))
        .text_color(rgb(if selected {
            palette.text
        } else {
            palette.muted
        }))
        .when(!selected, |tab| {
            tab.cursor(CursorStyle::PointingHand)
                .hover(|style| style.text_color(rgb(palette.text)))
        })
        .child(label)
        .when(selected, |tab| {
            tab.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(ui_px(2.))
                    .bg(rgb(palette.text)),
            )
        })
}

fn button(
    palette: &Palette,
    id: &'static str,
    label: impl IntoElement,
    enabled: bool,
    primary: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .h(ui_px(36.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(ui_px(14.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .rounded_md()
        .border_1()
        .border_color(rgb(if enabled && primary {
            palette.text
        } else {
            palette.border
        }))
        .text_color(rgb(if !enabled {
            GRAY_700
        } else if primary {
            palette.canvas
        } else {
            palette.text
        }))
        .bg(rgb(match (enabled, primary) {
            (true, true) => palette.text,
            (true, false) => palette.canvas,
            (false, _) => palette.hover,
        }))
        .when(enabled, |button| {
            button
                .cursor(CursorStyle::PointingHand)
                .hover(|style| {
                    if primary {
                        style
                            .bg(rgb(palette.primary_hover))
                            .border_color(rgb(palette.primary_hover))
                    } else {
                        style
                            .bg(rgb(palette.hover))
                            .border_color(rgb(palette.border_hover))
                    }
                })
                .when(!primary, |button| {
                    button.active(|style| {
                        style
                            .bg(rgb(palette.selected))
                            .border_color(rgb(palette.border_active))
                    })
                })
        })
        .child(label)
}
