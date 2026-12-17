use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use eframe::egui;

use crate::data::Calendar;
use crate::github::{Client, FetchError};
use crate::journal;

const REFRESH_EVERY: Duration = Duration::from_secs(30 * 60);
const FIRST_RETRY: Duration = Duration::from_secs(60);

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
            let mut retry = FIRST_RETRY;
            loop {
                let (message, wait) = match client.fetch_calendar(&token, weeks) {
                    Ok(calendar) => {
                        retry = FIRST_RETRY;
                        (Msg::Loaded(calendar), REFRESH_EVERY)
                    }
                    Err(error) => {
                        journal::error("rafraîchissement", error.detail());
                        let wait = retry;
                        retry = (retry * 2).min(REFRESH_EVERY);
                        (Msg::Failed(error), wait)
                    }
                };
                let stop = matches!(message, Msg::Failed(FetchError::Unauthorized));
                if tx.send(message).is_err() {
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
