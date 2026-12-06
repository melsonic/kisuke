use gpui::{
    Context, CursorStyle, Div, FontWeight, ImageSource, PathBuilder, Resource, SharedString,
    Stateful, canvas, div, img, point, prelude::*, relative, rgb,
};

use super::{Desktop, LOGO_ASSET, button, difficulty_tag, filter_tab};
use crate::lab::{Difficulty, Lab};
use crate::session::DockerStatus;
use crate::theme::Theme;
use crate::zoom::{ZoomChange, ui_px};

// Each stroke is drawn on the same 16 px grid as the search icon.
fn section_icon(section: Option<&str>, color: u32) -> impl IntoElement {
    let strokes: &'static [&[(u8, u8)]] = match section {
        Some("linux") => &[&[(2, 4), (6, 8), (2, 12)], &[(8, 12), (14, 12)]],
        Some("devops") => &[
            &[(2, 5), (8, 2), (14, 5), (8, 8), (2, 5)],
            &[(2, 8), (8, 11), (14, 8)],
            &[(2, 11), (8, 14), (14, 11)],
        ],
        Some("networking") => &[
            &[(6, 2), (10, 2), (10, 6), (6, 6), (6, 2)],
            &[(8, 6), (8, 9)],
            &[(3, 13), (3, 9), (13, 9), (13, 13)],
        ],
        Some("kubernetes") => &[
            &[(8, 1), (14, 5), (14, 11), (8, 15), (2, 11), (2, 5), (8, 1)],
            &[(2, 5), (8, 8), (14, 5)],
            &[(8, 8), (8, 15)],
        ],
        Some("security") => &[&[
            (8, 1),
            (14, 4),
            (13, 10),
            (11, 13),
            (8, 15),
            (5, 13),
            (3, 10),
            (2, 4),
            (8, 1),
        ]],
        Some("ci-cd") => &[
            &[(2, 7), (6, 7), (6, 3), (12, 3)],
            &[(6, 7), (6, 12), (13, 12)],
            &[(10, 9), (13, 12), (10, 15)],
        ],
        _ => &[
            &[(2, 2), (14, 2), (14, 14), (2, 14), (2, 2)],
            &[(8, 2), (8, 14)],
            &[(2, 8), (14, 8)],
        ],
    };
    canvas(
        |bounds, _, _| bounds.origin,
        move |_, origin, window, _| {
            let rem = window.rem_size();
            let mut path = PathBuilder::stroke(ui_px(1.4).to_pixels(rem));
            for stroke in strokes {
                for (index, &(x, y)) in stroke.iter().enumerate() {
                    let vertex = origin
                        + point(
                            ui_px(x.into()).to_pixels(rem),
                            ui_px(y.into()).to_pixels(rem),
                        );
                    if index == 0 {
                        path.move_to(vertex);
                    } else {
                        path.line_to(vertex);
                    }
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(ui_px(16.))
    .flex_none()
}

const SIDEBAR_WIDTH: f32 = 204.;

impl Desktop {
    pub(super) fn app_header(&self, cx: &Context<Self>) -> Div {
        let colors = self.theme.palette();
        let update_notice = self.available_update.as_ref().map(|version| {
            let message = if cfg!(windows) {
                "installs when Kisuke closes"
            } else {
                "installed · Reopen Kisuke"
            };
            div()
                .min_w_0()
                .truncate()
                .text_size(ui_px(12.))
                .text_color(rgb(colors.success))
                .child(SharedString::from(format!("v{version} {message}")))
        });
        div()
            .flex_none()
            .h(ui_px(56.))
            .pr_6()
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(rgb(colors.border))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(
                        div()
                            .w(ui_px(SIDEBAR_WIDTH))
                            .pl_6()
                            .border_r_1()
                            .border_color(rgb(colors.border))
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                img(ImageSource::Resource(Resource::Embedded(LOGO_ASSET.into())))
                                    .size(ui_px(30.))
                                    .flex_none(),
                            )
                            .child(
                                div()
                                    .text_size(ui_px(16.))
                                    .font_weight(FontWeight::BOLD)
                                    .child("Kisuke"),
                            ),
                    )
                    .child(
                        div()
                            .id("go-to-catalog")
                            .ml_6()
                            .py_2()
                            .text_color(rgb(if self.browsing {
                                colors.text
                            } else {
                                colors.muted
                            }))
                            .when(!self.browsing, |link| {
                                link.cursor(CursorStyle::PointingHand)
                                    .hover(|style| style.text_color(rgb(colors.text)))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.browsing = true;
                                        let focus = this.search.read(cx).focus.clone();
                                        window.focus(&focus);
                                        cx.notify();
                                    }))
                            })
                            .child("Labs"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_3()
                    .children(update_notice)
                    .when(
                        (self.active || self.activity.is_some()) && self.browsing,
                        |row| {
                            row.child(
                                button(colors, "resume-lab", "Return to lab", true, false)
                                    .flex_none()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.browsing = false;
                                        cx.notify();
                                    })),
                            )
                        },
                    )
                    .child(self.zoom_controls(cx))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(colors.border))
                            .children(Theme::ALL.into_iter().enumerate().map(|(index, theme)| {
                                let selected = self.theme == theme;
                                div()
                                    .id(("theme", index))
                                    .h(ui_px(32.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(if selected {
                                        colors.text
                                    } else {
                                        colors.canvas
                                    }))
                                    .text_size(ui_px(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if selected {
                                        colors.canvas
                                    } else {
                                        colors.muted
                                    }))
                                    .when(selected, |button| button.bg(rgb(colors.text)))
                                    .when(!selected, |button| {
                                        button
                                            .cursor(CursorStyle::PointingHand)
                                            .hover(|style| style.text_color(rgb(colors.text)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_theme(theme, cx);
                                            }))
                                    })
                                    .child(theme.label())
                            })),
                    ),
            )
    }

    fn zoom_controls(&self, cx: &Context<Self>) -> Div {
        let colors = self.theme.palette();
        div().flex().flex_none().gap_1().children(
            [
                (ZoomChange::Out, "zoom-out", "−".into(), 32.),
                (
                    ZoomChange::Reset,
                    "zoom-reset",
                    format!("{}%", self.zoom),
                    58.,
                ),
                (ZoomChange::In, "zoom-in", "+".into(), 32.),
            ]
            .into_iter()
            .map(|(change, id, label, width)| {
                let enabled = change.percent(self.zoom) != self.zoom;
                button(colors, id, label, enabled, false)
                    .h(ui_px(32.))
                    .w(ui_px(width))
                    .px_0()
                    .when(enabled, |control| {
                        control.on_click(cx.listener(move |this, _, window, cx| {
                            this.change_zoom(change, window, cx);
                        }))
                    })
            }),
        )
    }

    pub(super) fn browse(&self, cx: &Context<Self>) -> Div {
        let colors = self.theme.palette();
        let section = self.section.map(|index| &self.sections[index]);
        let query = self.search.read(cx).text().to_lowercase();
        let terms: Vec<_> = query
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|term| !term.is_empty())
            .collect();
        let total = section.map_or(self.labs.len(), |section| self.count_labs(&section.id));
        let labs: Vec<_> = self
            .labs
            .iter()
            .enumerate()
            .filter(|(_, lab)| {
                section.is_none_or(|section| section.id == lab.section)
                    && self
                        .difficulty
                        .is_none_or(|difficulty| difficulty == lab.difficulty)
                    && lab.matches_search(&terms)
            })
            .collect();
        let filtered = self.section.is_some() || self.difficulty.is_some() || !query.is_empty();

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(self.section_sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_6()
                            .pt_5()
                            .pb_4()
                            .border_b_1()
                            .border_color(rgb(colors.border))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_size(ui_px(32.))
                                            .line_height(ui_px(40.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(section.map_or_else(
                                                || SharedString::from("All labs"),
                                                |section| SharedString::from(section.title.clone()),
                                            )),
                                    )
                                    .when(matches!(self.docker, DockerStatus::Ready), |header| {
                                        header.child(self.docker_notice(cx))
                                    }),
                            )
                            .children(section.map(|section| {
                                div()
                                    .text_color(rgb(colors.muted))
                                    .child(SharedString::from(section.description.clone()))
                            }))
                            .when(!matches!(self.docker, DockerStatus::Ready), |header| {
                                header.child(self.docker_notice(cx))
                            })
                            .child(div().flex().child(self.search.clone()))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .gap_6()
                                            .border_b_1()
                                            .border_color(rgb(colors.border))
                                            .children(
                                                std::iter::once(None)
                                                    .chain(Difficulty::ALL.into_iter().map(Some))
                                                    .map(|filter| {
                                                        let selected = self.difficulty == filter;
                                                        filter_tab(
                                                            colors,
                                                            filter.map_or(
                                                                "All levels",
                                                                Difficulty::label,
                                                            ),
                                                            selected,
                                                        )
                                                        .when(!selected, |tab| {
                                                            tab.on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    this.difficulty = filter;
                                                                    this.reset_catalog_scroll();
                                                                    cx.notify();
                                                                },
                                                            ))
                                                        })
                                                    }),
                                            ),
                                    )
                                    .when(filtered, |filters| {
                                        filters.child(
                                            button(
                                                colors,
                                                "reset-filters",
                                                "Reset Filters",
                                                true,
                                                false,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.section = None;
                                                    this.difficulty = None;
                                                    this.search
                                                        .update(cx, |field, cx| field.clear(cx));
                                                }),
                                            ),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("catalog-results")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.catalog_scroll)
                            .bg(rgb(colors.surface))
                            .px(ui_px(7.))
                            .py_4()
                            .child(
                                div()
                                    .px(ui_px(17.))
                                    .pb_3()
                                    .text_size(ui_px(13.))
                                    .text_color(rgb(colors.muted))
                                    .child(if labs.len() == total {
                                        format!("{total} labs")
                                    } else {
                                        format!("{} of {total} labs", labs.len())
                                    }),
                            )
                            .when(labs.is_empty(), |panel| {
                                panel.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_1()
                                        .px_5()
                                        .py_8()
                                        .rounded_lg()
                                        .border_1()
                                        .border_color(rgb(colors.border))
                                        .bg(rgb(colors.surface))
                                        .text_center()
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child("No matching labs"),
                                        )
                                        .child(
                                            div().text_color(rgb(colors.muted)).child(
                                                "Try a shorter search or reset the filters.",
                                            ),
                                        ),
                                )
                            })
                            .when(!labs.is_empty(), |panel| {
                                panel.child(
                                    div()
                                        .rounded_lg()
                                        .overflow_hidden()
                                        .border_1()
                                        .border_color(rgb(colors.border))
                                        .bg(rgb(colors.canvas))
                                        .children(labs.into_iter().enumerate().map(
                                            |(row, (index, lab))| {
                                                self.lab_row(index, lab, row > 0, cx)
                                            },
                                        )),
                                )
                            }),
                    ),
            )
    }

    pub(super) fn docker_notice(&self, cx: &Context<Self>) -> Div {
        let colors = self.theme.palette();
        match &self.docker {
            DockerStatus::Ready => div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .text_size(ui_px(12.))
                .text_color(rgb(colors.success))
                .child(div().size(ui_px(6.)).rounded_full().bg(rgb(colors.success)))
                .child("Docker ready"),
            DockerStatus::Checking => div()
                .text_size(ui_px(12.))
                .text_color(rgb(colors.muted))
                .child("Checking Docker…"),
            DockerStatus::Unavailable(error) => {
                let instructions = if cfg!(any(target_os = "macos", windows)) {
                    "Start Docker Desktop with Linux containers, then retry."
                } else {
                    "Start Docker and verify your user can run docker info, then retry."
                };
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(colors.border))
                    .bg(rgb(colors.surface))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Docker unavailable"),
                            )
                            .child(div().text_color(rgb(colors.muted)).child(instructions))
                            .child(
                                div()
                                    .text_size(ui_px(11.))
                                    .text_color(rgb(colors.muted))
                                    .child(error.clone()),
                            ),
                    )
                    .child(
                        button(
                            colors,
                            "retry-docker",
                            "Retry",
                            self.activity.is_none(),
                            !self.browsing,
                        )
                        .flex_none()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.activity.is_none() {
                                this.recheck_docker(cx);
                            }
                        })),
                    )
            }
        }
    }

    fn count_labs(&self, section: &str) -> usize {
        self.labs
            .iter()
            .filter(|lab| lab.section == section)
            .count()
    }

    fn section_sidebar(&self, cx: &Context<Self>) -> Div {
        let colors = self.theme.palette();
        let completed = self
            .labs
            .iter()
            .filter(|lab| self.completed.contains(&lab.id))
            .count();
        let total = self.labs.len();

        div()
            .w(ui_px(SIDEBAR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(rgb(colors.border))
            .child(
                div()
                    .id("sections")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .child(
                        div()
                            .px_2()
                            .pb_3()
                            .text_size(ui_px(12.))
                            .text_color(rgb(colors.muted))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Sections"),
                    )
                    .children(
                        std::iter::once((None, "All labs", total))
                            .chain(self.sections.iter().enumerate().map(|(index, section)| {
                                (
                                    Some(index),
                                    section.title.as_str(),
                                    self.count_labs(&section.id),
                                )
                            }))
                            .map(|(index, title, count)| {
                                let selected = index == self.section;
                                div()
                                    .id(("section", index.unwrap_or(self.sections.len())))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_2()
                                    .h(ui_px(40.))
                                    .rounded_md()
                                    .bg(rgb(if selected {
                                        colors.selected
                                    } else {
                                        colors.canvas
                                    }))
                                    .when(!selected, |link| {
                                        link.cursor(CursorStyle::PointingHand)
                                            .hover(|style| style.bg(rgb(colors.hover)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.section = index;
                                                this.reset_catalog_scroll();
                                                cx.notify();
                                            }))
                                    })
                                    .child(section_icon(
                                        index.map(|i| self.sections[i].id.as_str()),
                                        if selected { colors.text } else { colors.muted },
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_weight(if selected {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .child(SharedString::from(title.to_owned())),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .font_family("Geist Mono")
                                            .text_size(ui_px(11.))
                                            .text_color(rgb(colors.muted))
                                            .child(count.to_string()),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .px_6()
                    .py_4()
                    .border_t_1()
                    .border_color(rgb(colors.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Progress"))
                            .child(
                                div()
                                    .font_family("Geist Mono")
                                    .text_size(ui_px(12.))
                                    .text_color(rgb(colors.muted))
                                    .child(format!("{completed} / {total}")),
                            ),
                    )
                    .child(
                        div()
                            .mt_3()
                            .h(ui_px(4.))
                            .rounded_full()
                            .bg(rgb(colors.selected))
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(completed as f32 / total as f32))
                                    .rounded_full()
                                    .bg(rgb(colors.text)),
                            ),
                    )
                    .when(self.active, |sidebar| {
                        sidebar.child(
                            div()
                                .mt_3()
                                .text_size(ui_px(12.))
                                .text_color(rgb(colors.muted))
                                .child("Stop the active lab to start another."),
                        )
                    }),
            )
    }

    fn lab_row(
        &self,
        index: usize,
        lab: &Lab,
        show_separator: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let colors = self.theme.palette();
        let current = (self.active || self.activity.is_some()) && index == self.selected;
        let available = current || !(self.active || self.activity.is_some());
        let section = self
            .sections
            .iter()
            .find(|section| section.id == lab.section);

        div()
            .id(("open-lab", index))
            .group("lab-row")
            .min_h(ui_px(76.))
            .flex()
            .items_center()
            .gap_4()
            .px_4()
            .py_3()
            .when(show_separator, |row| {
                row.border_t_1().border_color(rgb(colors.border))
            })
            .when(current, |row| row.bg(rgb(colors.selected)))
            .when(available, |row| {
                row.cursor(CursorStyle::PointingHand)
                    .hover(|style| {
                        style.bg(rgb(if current {
                            colors.selected
                        } else {
                            colors.hover
                        }))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select(index, cx);
                        if this.terminal.connected() {
                            window.focus(&this.focus);
                        }
                    }))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(ui_px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(SharedString::from(lab.title.clone())),
                    )
                    .child(
                        div()
                            .line_height(ui_px(20.))
                            .text_color(rgb(colors.muted))
                            .child(SharedString::from(lab.summary.clone())),
                    ),
            )
            .child(
                div()
                    .w(ui_px(if self.section.is_none() { 208. } else { 136. }))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(difficulty_tag(colors, lab.difficulty))
                    .when(self.section.is_none(), |tags| {
                        tags.children(section.map(|section| {
                            div()
                                .text_size(ui_px(11.))
                                .text_color(rgb(colors.muted))
                                .child(SharedString::from(section.title.clone()))
                        }))
                    })
                    .when(self.completed.contains(&lab.id), |tag| {
                        tag.child(
                            div()
                                .text_size(ui_px(11.))
                                .text_color(rgb(colors.success))
                                .child("Completed"),
                        )
                    }),
            )
            .child(
                div()
                    .w(ui_px(64.))
                    .flex_none()
                    .text_right()
                    .text_size(ui_px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if current { colors.text } else { colors.muted }))
                    .group_hover("lab-row", |style| style.text_color(rgb(colors.text)))
                    .when(available, |action| {
                        action.child(if current { "Resume →" } else { "Open →" })
                    }),
            )
    }
}
