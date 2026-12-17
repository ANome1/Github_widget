use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use eframe::egui;

use crate::data::Calendar;
use crate::github::{Client, FetchError};

const REFRESH_EVERY: Duration = Duration::from_secs(30 * 60);
const RETRY_AFTER: Duration = Duration::from_secs(60);

pub enum Msg {
    Loaded(Calendar),
    Failed(FetchError),
}

pub struct Worker {
    pub rx: Receiver<Msg>,
    refresh: Sender<()>,
}

impl Worker {
    pub fn spawn(token: String, weeks: usize, ctx: egui::Context) -> Self {
        let (tx, rx) = mpsc::channel();
        let (refresh, refresh_rx) = mpsc::channel::<()>();

        thread::spawn(move || {
            let client = Client::new();
            loop {
                let result = client.fetch_calendar(&token, weeks);
                let wait = if result.is_ok() { REFRESH_EVERY } else { RETRY_AFTER };
                let stop = matches!(result, Err(FetchError::Unauthorized));
                let msg = match result {
                    Ok(calendar) => Msg::Loaded(calendar),
                    Err(error) => Msg::Failed(error),
                };
                if tx.send(msg).is_err() {
                    break;
                }
                ctx.request_repaint();
                if stop {
                    break;
                }
                match refresh_rx.recv_timeout(wait) {
                    Ok(()) | Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Self { rx, refresh }
    }

    pub fn refresh(&self) {
        let _ = self.refresh.send(());
    }
}
