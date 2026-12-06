//! Finds the docks plugged in, whatever their family, and starts a worker for each one.

use std::collections::HashSet;
use std::ffi::CString;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use hidapi::{HidApi, HidError};
use log::{debug, info, warn};

use super::catalog;
use super::dock::{Dock, DockEvent, Event, Reporter, UsbProblem, next_connection};
use super::model::Family;
use super::ulanzi;

const SCAN_INTERVAL: Duration = Duration::from_secs(1);

/// Watches for docks on a thread of its own until nobody listens to `events`.
pub fn watch(events: Sender<DockEvent>) -> std::io::Result<()> {
    thread::Builder::new()
        .name("docks".into())
        .spawn(move || scan(events))
        .map(|_| ())
}

fn scan(events: Sender<DockEvent>) {
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(err) => {
            warn!("hidapi unavailable: {err}");
            report_problem(&events, UsbProblem::Discovery);
            return;
        }
    };
    let open: Arc<Mutex<HashSet<CString>>> = Arc::default();
    let mut failed = HashSet::new();
    loop {
        if let Err(err) = api.refresh_devices() {
            warn!("hid enumeration failed: {err}");
            report_problem(&events, UsbProblem::Discovery);
            thread::sleep(SCAN_INTERVAL);
            continue;
        }
        let found: Vec<_> = api
            .device_list()
            .filter_map(|info| {
                catalog::matching(info.vendor_id(), info.product_id(), info.interface_number())
                    .map(|model| (model, info.path().to_owned(), info.clone()))
            })
            .collect();
        failed.retain(|path| found.iter().any(|(_, current, _)| current == path));
        for (model, path, info) in found {
            let model = catalog::reported_model(model, info.product_string().unwrap_or_default());
            if lock(&open).contains(&path) {
                continue;
            }
            let device = match info.open_device(&api) {
                Ok(device) => device,
                Err(err) => {
                    if failed.insert(path.clone()) {
                        warn!("{} found but could not be opened: {err}", model.name);
                        report_problem(&events, open_problem(&err));
                    } else {
                        debug!("{} still could not be opened: {err}", model.name);
                    }
                    continue;
                }
            };
            failed.remove(&path);
            let hid_serial = info.serial_number().map(str::to_owned);
            let reporter = Reporter::new(next_connection(), events.clone());
            let (dock, requests) = Dock::channel();
            let attached = Event::Attached {
                model,
                dock,
                simulated: false,
            };
            if !reporter.send(attached) {
                return;
            }
            info!("{} found", model.name);
            lock(&open).insert(path.clone());
            let worker_open = Arc::clone(&open);
            let worker_path = path.clone();
            let worker_reporter = reporter.clone();
            let spawned = thread::Builder::new()
                .name(format!("dock-{}", reporter.connection))
                .spawn(move || {
                    match model.family {
                        Family::Ulanzi => ulanzi::run(
                            &device,
                            requests,
                            &worker_reporter,
                            model,
                            hid_serial.as_deref(),
                        ),
                    }
                    drop(device);
                    worker_reporter.send(Event::Disconnected);
                    info!("{} disconnected", model.name);
                    lock(&worker_open).remove(&worker_path);
                });
            if let Err(err) = spawned {
                lock(&open).remove(&path);
                reporter.send(Event::UsbProblem(UsbProblem::Communication));
                reporter.send(Event::Disconnected);
                warn!("could not start the worker of {}: {err}", model.name);
            }
        }
        thread::sleep(SCAN_INTERVAL);
    }
}

fn report_problem(events: &Sender<DockEvent>, problem: UsbProblem) {
    Reporter::new(next_connection(), events.clone()).send(Event::UsbProblem(problem));
}

fn open_problem(error: &HidError) -> UsbProblem {
    match error {
        HidError::IoError { error } if error.kind() == std::io::ErrorKind::PermissionDenied => {
            UsbProblem::Permission
        }
        _ => UsbProblem::Open,
    }
}

fn lock(open: &Mutex<HashSet<CString>>) -> std::sync::MutexGuard<'_, HashSet<CString>> {
    open.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_failures_get_their_own_usb_notice() {
        let denied = HidError::IoError {
            error: std::io::ErrorKind::PermissionDenied.into(),
        };
        assert_eq!(open_problem(&denied), UsbProblem::Permission);
        assert_eq!(
            open_problem(&HidError::InitializationError),
            UsbProblem::Open
        );
    }
}
