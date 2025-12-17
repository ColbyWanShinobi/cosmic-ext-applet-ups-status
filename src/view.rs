use crate::app::{AppMsg, AppState};
use cosmic::applet::padded_control;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{
    button, column, container, divider, horizontal_space, mouse_area, row, text,
};
use cosmic::Element;

impl AppState {
    pub fn applet_button_view(&self) -> Element<AppMsg> {
        let display_text = self.get_display_value();
        let icon_text = text(&self.config.panel_icon).size(16);
        let value_text = text(display_text).size(14);

        let data = if self.core.applet.is_horizontal() {
            let row = row()
                .align_y(Alignment::Center)
                .spacing(4)
                .push(icon_text)
                .push(value_text);
            Element::from(row)
        } else {
            let col = column()
                .align_x(Alignment::Center)
                .spacing(2)
                .push(icon_text)
                .push(value_text);
            Element::from(col)
        };

        let button = button::custom(data)
            .class(cosmic::theme::Button::AppletIcon)
            .on_press(AppMsg::TogglePopup);

        cosmic::widget::autosize::autosize(button, cosmic::widget::Id::unique()).into()
    }

    pub fn popup_view(&self) -> Element<AppMsg> {
        let mut col = column()
            .padding(10)
            .spacing(8)
            .width(Length::Fill);

        // Add header
        col = col.push(padded_control(
            row()
                .align_y(Alignment::Center)
                .push(text("UPS Status Information").size(16))
                .push(horizontal_space())
                .push(
                    button::icon(cosmic::widget::icon::from_name("view-refresh-symbolic"))
                        .on_press(AppMsg::Refresh)
                        .padding(4),
                ),
        ));

        col = col.push(divider::horizontal::default());

        // Show error if present
        if let Some(error) = &self.ups_data.error {
            col = col.push(padded_control(
                text(format!("Error: {}", error)).size(14),
            ));
        } else if self.ups_data.fields.is_empty() {
            col = col.push(padded_control(text("Loading...").size(14)));
        } else {
            // Sort and display all UPS data
            let mut sorted_keys: Vec<_> = self.ups_data.fields.keys().collect();
            sorted_keys.sort();

            for key in sorted_keys {
                if let Some(value) = self.ups_data.fields.get(key) {
                    col = col.push(self.field_view(key, value));
                }
            }
        }

        col = col.push(divider::horizontal::default());

        // Add settings section
        col = col.push(padded_control(
            text("Settings").size(14),
        ));

        // Panel icon selector
        col = col.push(self.icon_selector_view());

        // Display field selector
        col = col.push(self.display_field_selector_view());

        // Refresh interval selector
        col = col.push(self.refresh_interval_selector_view());

        col.into()
    }

    fn field_view<'a>(&self, key: &'a str, value: &'a str) -> Element<'a, AppMsg> {
        let is_selected = key == self.config.display_field;

        let mut field_row = row()
            .align_y(Alignment::Center)
            .spacing(8)
            .push(
                text(format!("{}:", key))
                    .size(13)
                    .width(Length::Fixed(180.0)),
            )
            .push(text(value).size(13));

        if is_selected {
            field_row = field_row.push(text("📌").size(12));
        }

        let element = container(field_row)
            .padding(4)
            .class(if is_selected {
                cosmic::style::Container::Dropdown
            } else {
                cosmic::style::Container::Transparent
            });

        mouse_area(element)
            .on_press(AppMsg::SetDisplayField(key.to_string()))
            .into()
    }

    fn icon_selector_view(&self) -> Element<AppMsg> {
        let icons = vec!["🔋", "⚡", "🔌", "🪫", "🔆"];

        padded_control(
            column()
                .spacing(4)
                .push(text("Panel Icon:").size(12))
                .push(
                    row()
                        .spacing(8)
                        .extend(icons.iter().map(|icon| {
                            let is_selected = *icon == self.config.panel_icon;
                            let btn = button::text(*icon)
                                .padding(8)
                                .on_press(AppMsg::SetPanelIcon(icon.to_string()));

                            if is_selected {
                                container(btn)
                                    .class(cosmic::style::Container::Dropdown)
                                    .into()
                            } else {
                                btn.into()
                            }
                        })),
                ),
        )
        .into()
    }

    fn display_field_selector_view(&self) -> Element<AppMsg> {
        padded_control(
            column()
                .spacing(4)
                .push(text("Display in Panel:").size(12))
                .push(text(format!("Current: {}", self.config.display_field)).size(11))
                .push(text("(Click a field above to change)").size(10)),
        )
        .into()
    }

    fn refresh_interval_selector_view(&self) -> Element<AppMsg> {
        let intervals = vec![5, 10, 30, 60, 120];

        padded_control(
            column()
                .spacing(4)
                .push(text("Refresh Interval:").size(12))
                .push(
                    row()
                        .spacing(8)
                        .extend(intervals.iter().map(|interval| {
                            let is_selected = *interval == self.config.refresh_interval;
                            let label = if *interval >= 60 {
                                format!("{}m", interval / 60)
                            } else {
                                format!("{}s", interval)
                            };

                            let btn = button::text(label)
                                .padding(8)
                                .on_press(AppMsg::SetRefreshInterval(*interval));

                            if is_selected {
                                container(btn)
                                    .class(cosmic::style::Container::Dropdown)
                                    .into()
                            } else {
                                btn.into()
                            }
                        })),
                ),
        )
        .into()
    }
}
