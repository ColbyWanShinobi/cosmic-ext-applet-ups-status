use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::Config;
use crate::ups::{EventFromSub, EventToSub, UpsData};
use cosmic::app::{Core, Task};
use cosmic::cosmic_config::{Config as CosmicConfig, CosmicConfigEntry};
use cosmic::iced::{Limits, Subscription};
use cosmic::iced::window::Id;
use cosmic::iced_runtime::core::window;
use cosmic::iced_winit::commands::popup::{destroy_popup, get_popup};
use cosmic::widget::Space;
use cosmic::Element;
use tokio::sync::watch::Sender;

pub const APPID: &str = "com.owljet.cosmic-ext-applet-ups-status";

#[derive(Debug, Clone)]
struct Popup {
    pub id: window::Id,
}

fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
}

impl AppState {
    fn toggle_popup(&mut self) -> Task<AppMsg> {
        match &self.popup {
            Some(_) => self.close_popup(),
            None => self.open_popup(),
        }
    }

    fn close_popup(&mut self) -> Task<AppMsg> {
        if let Some(popup) = self.popup.take() {
            self.last_quit = Some(now());
            destroy_popup(popup.id)
        } else {
            Task::none()
        }
    }

    fn open_popup(&mut self) -> Task<AppMsg> {
        // Handle the case where the popup was closed by clicking the icon
        if self
            .last_quit
            .map(|t| (now() - t) < 200)
            .unwrap_or(false)
        {
            return Task::none();
        }

        let new_id = Id::unique();

        let popup = Popup { id: new_id };
        self.popup.replace(popup);

        self.send(EventToSub::Refresh);

        let mut popup_settings = self.core.applet.get_popup_settings(
            self.core.main_window_id().unwrap(),
            new_id,
            None,
            None,
            None,
        );

        popup_settings.positioner.size_limits = Limits::NONE
            .min_width(350.0)
            .max_width(500.0)
            .min_height(200.0)
            .max_height(600.0);

        get_popup(popup_settings)
    }
}

pub struct AppState {
    pub core: Core,
    popup: Option<Popup>,
    pub ups_data: UpsData,
    sender: Option<Sender<EventToSub>>,
    pub config: Config,
    config_handler: Option<CosmicConfig>,
    last_quit: Option<u128>,
}

#[derive(Clone, Debug)]
pub enum AppMsg {
    TogglePopup,
    ClosePopup,

    ConfigChanged(Config),
    SetPanelIcon(String),
    SetDisplayField(String),
    SetRefreshInterval(u64),

    /// Sent from the subscription
    SubscriptionReady(Sender<EventToSub>),
    /// Sent from the subscription
    UpsDataUpdated(UpsData),
    Refresh,
}

impl AppState {
    pub fn send(&self, e: EventToSub) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(e);
        }
    }

    pub fn get_display_value(&self) -> String {
        if let Some(_error) = &self.ups_data.error {
            return "Err".to_string();
        }

        let display_field = &self.config.display_field;

        if let Some(value) = self.ups_data.fields.get(display_field) {
            // Handle special load display formats
            if display_field == "Load (Watts Only)" {
                if let Some(load) = self.ups_data.fields.get("Load") {
                    // Extract watts from "126 Watt(14 %)" format
                    if let Some(start) = load.find(char::is_numeric) {
                        if let Some(end) = load[start..].find(" Watt") {
                            return format!("{}W", &load[start..start + end]);
                        }
                    }
                }
            } else if display_field == "Load (Percentage Only)" {
                if let Some(load) = self.ups_data.fields.get("Load") {
                    // Extract percentage from "126 Watt(14 %)" format
                    if let Some(start) = load.find('(') {
                        if let Some(end) = load[start..].find(" %)") {
                            return format!("{}%", &load[start + 1..start + end]);
                        }
                    }
                }
            } else if display_field == "Load" {
                // Compact format: "126W (14%)"
                let compact = value.replace("Watt", "W").replace(" %", "%").replace("(", " (");
                return compact;
            } else if display_field == "Battery Capacity" {
                // Shorten "100 %" to "100%"
                return value.replace(" %", "%");
            } else if display_field == "Remaining Runtime" {
                // Shorten "65 min." to "65m"
                return value.replace(" min.", "m").replace(" sec.", "s");
            }

            // General cleanup for compactness
            value.replace(" %", "%").replace(" min.", "m").replace(" sec.", "s")
        } else {
            "N/A".to_string()
        }
    }
}

impl cosmic::Application for AppState {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = (Option<CosmicConfig>, Config);
    type Message = AppMsg;
    const APP_ID: &'static str = APPID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let app = AppState {
            core,
            config_handler: flags.0,
            config: flags.1,
            popup: None,
            ups_data: UpsData::new(),
            sender: None,
            last_quit: None,
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<AppMsg> {
        if let Some(popup) = &self.popup {
            if popup.id == id {
                return Some(AppMsg::ClosePopup);
            }
        }
        None
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        debug!("{:?}", message);

        match message {
            AppMsg::TogglePopup => {
                return self.toggle_popup();
            }
            AppMsg::ClosePopup => return self.close_popup(),
            AppMsg::SubscriptionReady(sender) => {
                self.sender.replace(sender);
            }
            AppMsg::UpsDataUpdated(data) => {
                self.ups_data = data;
            }
            AppMsg::ConfigChanged(config) => {
                self.config = config;
            }
            AppMsg::SetPanelIcon(icon) => {
                if let Some(handler) = &self.config_handler {
                    self.config.panel_icon = icon;
                    if let Err(e) = self.config.write_entry(handler) {
                        error!("Failed to write config: {}", e);
                    }
                }
            }
            AppMsg::SetDisplayField(field) => {
                if let Some(handler) = &self.config_handler {
                    self.config.display_field = field;
                    if let Err(e) = self.config.write_entry(handler) {
                        error!("Failed to write config: {}", e);
                    }
                }
            }
            AppMsg::SetRefreshInterval(interval) => {
                if let Some(handler) = &self.config_handler {
                    self.config.refresh_interval = interval;
                    if let Err(e) = self.config.write_entry(handler) {
                        error!("Failed to write config: {}", e);
                    }
                }
            }
            AppMsg::Refresh => {
                self.send(EventToSub::Refresh);
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<Self::Message> {
        self.applet_button_view()
    }

    fn view_window(&self, _id: Id) -> Element<Self::Message> {
        let Some(_popup) = &self.popup else {
            return Space::new(0, 0).into();
        };

        let view = self.popup_view();
        self.core.applet.popup_container(view).into()
    }

    fn style(&self) -> Option<cosmic::iced_runtime::Appearance> {
        Some(cosmic::applet::style())
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch(vec![
            Subscription::run_with_id(
                "ups-monitor",
                crate::ups::sub(self.config.refresh_interval),
            )
            .map(|event| match event {
                EventFromSub::Ready(sender) => AppMsg::SubscriptionReady(sender),
                EventFromSub::UpsDataUpdated(data) => AppMsg::UpsDataUpdated(data),
            }),
            crate::config::sub(),
        ])
    }
}
