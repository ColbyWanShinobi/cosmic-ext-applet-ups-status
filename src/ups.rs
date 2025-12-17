use std::collections::HashMap;
use std::time::Duration;

use cosmic::iced::futures::{SinkExt, Stream};
use cosmic::iced::stream;
use tokio::process::Command;
use tokio::sync::watch::{self, Sender};

#[derive(Debug, Clone)]
pub struct UpsData {
    pub fields: HashMap<String, String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum EventToSub {
    Refresh,
}

#[derive(Debug, Clone)]
pub enum EventFromSub {
    Ready(Sender<EventToSub>),
    UpsDataUpdated(UpsData),
}

impl UpsData {
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
            error: None,
        }
    }

    pub fn with_error(error: String) -> Self {
        Self {
            fields: HashMap::new(),
            error: Some(error),
        }
    }
}

async fn get_ups_status() -> UpsData {
    match Command::new("sudo")
        .args(["pwrstat", "-status"])
        .output()
        .await
    {
        Ok(output) => {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_ups_output(&stdout)
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                error!("pwrstat command failed: {}", stderr);
                UpsData::with_error(format!("Command failed: {}", stderr))
            }
        }
        Err(e) => {
            error!("Failed to execute pwrstat: {}", e);
            UpsData::with_error(format!("Failed to execute: {}", e))
        }
    }
}

fn parse_ups_output(output: &str) -> UpsData {
    let mut data = UpsData::new();

    for line in output.lines() {
        let line = line.trim();

        // Parse lines in format: "Key. . . . . . . . . . . . Value"
        if line.contains('.') && !line.starts_with("\t\t") && line.contains(' ') {
            if let Some(dot_index) = line.find('.') {
                if dot_index > 0 {
                    let key = line[..dot_index].trim();
                    if let Some(last_dot) = line.rfind('.') {
                        let value = line[last_dot + 1..].trim();
                        if !key.is_empty() && !value.is_empty() {
                            data.fields.insert(key.to_string(), value.to_string());
                        }
                    }
                }
            }
        }
    }

    data
}

pub fn sub(refresh_interval: u64) -> impl Stream<Item = EventFromSub> {
    stream::channel(100, move |mut output| async move {
        let (tx, mut rx) = watch::channel(EventToSub::Refresh);

        // Send the sender to the app
        let _ = output.send(EventFromSub::Ready(tx)).await;

        let mut interval = tokio::time::interval(Duration::from_secs(refresh_interval));

        // Initial update
        let ups_data = get_ups_status().await;
        let _ = output.send(EventFromSub::UpsDataUpdated(ups_data)).await;

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    let ups_data = get_ups_status().await;
                    let _ = output.send(EventFromSub::UpsDataUpdated(ups_data)).await;
                }
                Ok(()) = rx.changed() => {
                    let event = rx.borrow().clone();
                    match event {
                        EventToSub::Refresh => {
                            let ups_data = get_ups_status().await;
                            let _ = output.send(EventFromSub::UpsDataUpdated(ups_data)).await;
                        }
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ups_output() {
        let sample_output = r#"
The UPS information shows as following:

        Properties:
                Model Name................... CP1500PFCLCD
                Firmware Number.............. CRDA103-402Lx.D
                Rating Voltage............... 120 V
                Rating Power................. 900 Watt

        Current UPS status:
                State........................ Normal
                Power Supply by.............. Utility Power
                Utility Voltage.............. 120 V
                Output Voltage............... 120 V
                Battery Capacity............. 100 %
                Remaining Runtime............ 65 min.
                Load......................... 126 Watt(14 %)
                Line Interaction............. None
                Test Result.................. Unknown
                Last Power Event............. None
"#;

        let data = parse_ups_output(sample_output);

        assert_eq!(data.fields.get("Model Name"), Some(&"CP1500PFCLCD".to_string()));
        assert_eq!(data.fields.get("State"), Some(&"Normal".to_string()));
        assert_eq!(data.fields.get("Battery Capacity"), Some(&"100 %".to_string()));
        assert_eq!(data.fields.get("Load"), Some(&"126 Watt(14 %)".to_string()));
    }
}
