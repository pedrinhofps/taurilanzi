use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use anyhow::Context;
use hidapi::HidDevice;
use log::{debug, warn};
use serde::Deserialize;
use serde_json::json;

use super::page_archive::{self, ArchiveError, Scope};
use super::protocol::{self, Command, inbound};
use super::{KEY_COUNT, WIDE_KEY};
use crate::driver::device::DeviceInfo;
use crate::driver::dock::{
    ControlInputKind, Event, Reporter, Request, ScreensaverUpload, UsbProblem,
};
use crate::driver::{D200X_MODEL, DeviceModel, FIRST_MODEL, catalog};

const READ_TIMEOUT_MS: i32 = 20;
const DEVICE_INFO_TIMEOUT: Duration = Duration::from_secs(8);
const BUSY_READ_TIMEOUT_MS: i32 = 2;
const BUSY_FOR: Duration = Duration::from_millis(500);
/// Firmware 5.0.9 shows its own screensaver after about 10 s without hearing from the host.
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(5);
/// Mode 2 makes the firmware show only our image on the wide key, without its clock or stats.
const WIDE_KEY_BACKGROUND: &[u8] = b"2|0|0|00:00:00|0";

#[derive(Default)]
struct DesiredState {
    brightness: Option<u8>,
    sleep_minutes: Option<u32>,
    images: BTreeMap<u8, Vec<u8>>,
    screensaver: Option<ScreensaverUpload>,
}

#[derive(Default)]
struct Pending {
    brightness: bool,
    sleep: bool,
    full_page: bool,
    keys: BTreeSet<u8>,
}

/// Talks to one connected Ulanzi dock until it goes or the engine drops its handle.
pub(in crate::driver) fn run(
    device: &HidDevice,
    requests: Receiver<Request>,
    reporter: &Reporter,
    model: &'static DeviceModel,
    hid_serial: Option<&str>,
) {
    Worker {
        requests,
        events: reporter,
        state: DesiredState::default(),
        pending: Pending::default(),
        upload_id: 0,
        announced: false,
        model,
        hid_serial,
    }
    .session(device);
}

struct Worker<'a> {
    requests: Receiver<Request>,
    events: &'a Reporter,
    state: DesiredState,
    pending: Pending,
    upload_id: u64,
    announced: bool,
    model: &'static DeviceModel,
    hid_serial: Option<&'a str>,
}

impl Worker<'_> {
    fn session(&mut self, device: &HidDevice) {
        let mut buf = [0u8; protocol::REPORT_SIZE];
        let started = Instant::now();
        let mut last_keep_alive = started;
        let mut last_request = Instant::now();

        let opening = write(device, Command::ScreenUnlocked, &[])
            .and_then(|_| write(device, Command::LabelStyle, &label_style()))
            .and_then(|_| write(device, Command::DeviceInfo, &[]));
        if let Err(err) = opening {
            warn!("d200 handshake failed: {err}");
            self.events
                .send(Event::UsbProblem(UsbProblem::Communication));
            return;
        }

        loop {
            if !self.announced && started.elapsed() >= DEVICE_INFO_TIMEOUT {
                warn!("Ulanzi dock did not reply to the device info request");
                self.events
                    .send(Event::UsbProblem(UsbProblem::Communication));
                return;
            }

            // While images keep coming (an animation), waiting to read would hold the next one.
            let timeout = if last_request.elapsed() < BUSY_FOR {
                BUSY_READ_TIMEOUT_MS
            } else {
                READ_TIMEOUT_MS
            };
            match device.read_timeout(&mut buf, timeout) {
                Ok(0) => {}
                Ok(n) => self.handle_inbound(&buf[..n]),
                Err(err) => {
                    warn!("d200 read failed: {err}");
                    return;
                }
            }

            loop {
                match self.requests.try_recv() {
                    Ok(request) => {
                        last_request = Instant::now();
                        self.apply(request);
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }

            if last_keep_alive.elapsed() >= KEEP_ALIVE_INTERVAL {
                if let Err(err) = self.keep_alive(device) {
                    warn!("d200 keep-alive failed: {err}");
                    self.events
                        .send(Event::UsbProblem(UsbProblem::Communication));
                    return;
                }
                last_keep_alive = Instant::now();
            }

            if let Err(err) = self.flush(|command, payload| write(device, command, payload)) {
                warn!("d200 write failed: {err:#}");
                self.events
                    .send(Event::UsbProblem(UsbProblem::Communication));
                return;
            }
        }
    }

    fn apply(&mut self, request: Request) {
        match request {
            Request::Brightness(percent) => {
                self.state.brightness = Some(percent);
                self.pending.brightness = true;
            }
            Request::SleepMinutes(minutes) => {
                self.state.sleep_minutes = Some(minutes);
                self.pending.sleep = true;
            }
            Request::SetKeys(images) => {
                // Live keys are drawn again on every change they might show; the dock only
                // gets the ones that look different.
                for (index, png) in images {
                    if self.state.images.get(&index) != Some(&png) {
                        self.pending.keys.insert(index);
                        self.state.images.insert(index, png);
                    }
                }
            }
            Request::ReplacePage(images) => {
                self.state.images = images;
                self.pending.full_page = true;
                self.pending.keys.clear();
            }
            Request::Screensaver(upload) => {
                self.state.screensaver = Some(upload);
            }
        }
    }

    fn flush(
        &mut self,
        mut send: impl FnMut(Command, &[u8]) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        if std::mem::take(&mut self.pending.brightness)
            && let Some(percent) = self.state.brightness
        {
            send(Command::Brightness, percent.to_string().as_bytes())?;
        }
        if std::mem::take(&mut self.pending.sleep)
            && let Some(minutes) = self.state.sleep_minutes
        {
            send(Command::SleepMinutes, minutes.to_string().as_bytes())?;
        }
        if let Some(ScreensaverUpload(zip)) = self.state.screensaver.take() {
            debug!("d200 screensaver, {} bytes", zip.len());
            send(Command::Screensaver, &zip)?;
        }
        if std::mem::take(&mut self.pending.full_page) {
            self.pending.keys.clear();
            let upload_id = self.next_upload_id();
            send_page(&mut send, &self.state.images, Scope::Full, upload_id)?;
            send(Command::WideKeyData, WIDE_KEY_BACKGROUND)?;
        } else if !self.pending.keys.is_empty() {
            let keys = std::mem::take(&mut self.pending.keys);
            let images: BTreeMap<u8, Vec<u8>> = keys
                .into_iter()
                .filter_map(|index| {
                    self.state
                        .images
                        .get(&index)
                        .map(|png| (index, png.clone()))
                })
                .collect();
            if !images.is_empty() {
                send_page(&mut send, &images, Scope::Partial, self.next_upload_id())?;
            }
        }
        Ok(())
    }

    fn keep_alive(&self, device: &HidDevice) -> anyhow::Result<()> {
        write(device, Command::ScreenUnlocked, &[])?;
        write(device, Command::WideKeyData, WIDE_KEY_BACKGROUND)
    }

    fn handle_inbound(&mut self, report: &[u8]) {
        let Some(message) = protocol::decode(report) else {
            return;
        };
        match message.command {
            inbound::KEY if message.payload.len() >= 4 => {
                if self.model.id == FIRST_MODEL && protocol::identifies_d200x(&message.payload) {
                    self.identify(catalog::model(D200X_MODEL).expect("D200X model"));
                }
                if let Some(input) = protocol::decode_input(&message.payload) {
                    let lcd_key = input.index < KEY_COUNT || input.index == WIDE_KEY;
                    if lcd_key {
                        if matches!(
                            input.kind,
                            protocol::InputKind::Press | protocol::InputKind::Release
                        ) {
                            self.events.send(Event::Key {
                                index: input.index,
                                pressed: input.kind == protocol::InputKind::Press,
                            });
                        }
                    } else if (15..=16).contains(&input.index) || (17..=19).contains(&input.index) {
                        let kind = match input.kind {
                            protocol::InputKind::Press => ControlInputKind::Press,
                            protocol::InputKind::Release => ControlInputKind::Release,
                            protocol::InputKind::TurnLeft => ControlInputKind::TurnLeft,
                            protocol::InputKind::TurnRight => ControlInputKind::TurnRight,
                        };
                        self.events.send(Event::ControlInput {
                            index: input.index,
                            kind,
                        });
                    } else {
                        debug!("ignored Ulanzi input {}", input.index);
                    }
                }
            }
            // The dock may answer the info request more than once per connection.
            inbound::DEVICE_INFO => match parse_device_info(&message.payload, self.hid_serial) {
                Some(device_info) => {
                    self.identify(catalog::reported_model(self.model, &device_info.model));
                    if !self.announced {
                        self.announced = true;
                        self.events.send(Event::Connected(device_info));
                    }
                }
                None if !self.announced => warn!("unreadable d200 device info"),
                None => {}
            },
            other => debug!("ignored d200 message {other:#06x}"),
        }
    }

    fn identify(&mut self, model: &'static DeviceModel) {
        if self.model.id != model.id {
            self.model = model;
            self.events.send(Event::ModelIdentified(model));
        }
    }

    fn next_upload_id(&mut self) -> u64 {
        self.upload_id += 1;
        self.upload_id
    }
}

fn send_page(
    send: &mut impl FnMut(Command, &[u8]) -> anyhow::Result<()>,
    images: &BTreeMap<u8, Vec<u8>>,
    scope: Scope,
    upload_id: u64,
) -> anyhow::Result<()> {
    let command = match scope {
        Scope::Full => Command::FullPage,
        Scope::Partial => Command::PartialPage,
    };
    let archive = page_archive::build(images, scope, upload_id);
    if matches!(&archive, Err(ArchiveError::Unsafe)) && images.len() > 1 {
        // The same LCD images may have safe alignments individually. Clearing first preserves
        // the full-page behavior for any keys that have no image.
        debug!("d200 {scope:?} page has no safe archive alignment, sending keys separately");
        if scope == Scope::Full {
            send_archive(
                send,
                Command::FullPage,
                page_archive::build(&BTreeMap::new(), Scope::Full, upload_id),
            )?;
        }
        for (&index, png) in images.range(..=WIDE_KEY) {
            let key = BTreeMap::from([(index, png.clone())]);
            send_archive(
                send,
                Command::PartialPage,
                page_archive::build(&key, Scope::Partial, upload_id),
            )?;
        }
        return Ok(());
    }
    send_archive(send, command, archive)
}

fn send_archive(
    send: &mut impl FnMut(Command, &[u8]) -> anyhow::Result<()>,
    command: Command,
    archive: Result<Vec<u8>, ArchiveError>,
) -> anyhow::Result<()> {
    match archive {
        Ok(zip) => {
            debug!("d200 {command:?}, {} bytes", zip.len());
            send(command, &zip)
        }
        Err(err) => {
            warn!("could not prepare d200 {command:?} archive: {err}");
            Ok(())
        }
    }
}

fn write(device: &HidDevice, command: Command, payload: &[u8]) -> anyhow::Result<()> {
    let reports = protocol::encode(command, payload);
    for (index, report) in reports.iter().enumerate() {
        device
            .write(report)
            .with_context(|| format!("{command:?} report {} of {}", index + 1, reports.len(),))?;
    }
    Ok(())
}

fn label_style() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "Align": "bottom",
        "Color": 0xffffff,
        "FontName": "Source Han Sans SC",
        "ShowTitle": false,
        "Size": 10,
        "Weight": 80,
    }))
    .expect("label style serializes")
}

fn parse_device_info(payload: &[u8], hid_serial: Option<&str>) -> Option<DeviceInfo> {
    #[derive(Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Raw {
        serial_number: Option<String>,
        device_type: String,
        #[serde(rename = "Dversion")]
        firmware: String,
        hardware_version: String,
    }
    let text = payload.split(|&b| b == 0).next()?;
    let raw: Raw = serde_json::from_slice(text).ok()?;
    Some(DeviceInfo {
        serial: raw
            .serial_number
            .as_deref()
            .map(str::trim)
            .filter(|serial| !serial.is_empty())
            .unwrap_or_else(|| hid_serial.unwrap_or_default().trim())
            .to_owned(),
        model: raw.device_type,
        firmware: raw.firmware,
        hardware: raw.hardware_version,
    })
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use hidapi::HidApi;
    use resvg::tiny_skia::Pixmap;

    use super::*;
    use crate::driver::ulanzi::{DATA_INTERFACE, PRODUCT_ID, VENDOR_ID};

    #[test]
    fn detailed_screensaver_sends_lcd_images_separately_when_full_archive_is_unsafe() {
        let model = catalog::model(D200X_MODEL).unwrap();
        let mut panel = Pixmap::new(model.panel.width, model.panel.height).unwrap();
        let mut seed = 42u32;
        for pixel in panel.data_mut().as_chunks_mut::<4>().0 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let [r, g, b, _] = seed.to_le_bytes();
            pixel.copy_from_slice(&[r, g, b, 255]);
        }
        assert!(matches!(
            page_archive::screensaver(&panel.encode_png().unwrap()),
            Err(ArchiveError::Unsafe)
        ));

        let images = crate::screensaver::keys(model, &panel);
        assert!(matches!(
            page_archive::build(&images, Scope::Full, 1),
            Err(ArchiveError::Unsafe)
        ));
        let mut sent = Vec::new();
        send_page(
            &mut |command, zip| {
                assert!(page_archive::is_stream_safe(zip));
                sent.push((command, zip.to_vec()));
                Ok(())
            },
            &images,
            Scope::Full,
            1,
        )
        .unwrap();

        assert_eq!(sent.first().unwrap().0, Command::FullPage);
        assert_eq!(sent.len(), 15);
        for (index, (command, zip)) in sent.into_iter().skip(1).enumerate() {
            assert_eq!(command, Command::PartialPage);
            let mut archive = zip::ZipArchive::new(Cursor::new(zip)).unwrap();
            let mut png = Vec::new();
            archive
                .by_name(&format!("Images/1_{index}.png"))
                .unwrap()
                .read_to_end(&mut png)
                .unwrap();
            assert_eq!(png, images[&(index as u8)]);
        }
    }

    #[test]
    fn archive_failures_do_not_become_usb_errors_but_failed_writes_do() {
        let mut send = |_, _: &[u8]| anyhow::bail!("test HID error");
        assert!(send_archive(&mut send, Command::FullPage, Err(ArchiveError::Unsafe)).is_ok());
        let zip = page_archive::build(&BTreeMap::new(), Scope::Full, 1);
        let err = send_archive(&mut send, Command::FullPage, zip).unwrap_err();
        assert_eq!(err.to_string(), "test HID error");
    }

    fn open(api: &mut HidApi) -> Option<HidDevice> {
        api.refresh_devices().ok()?;
        api.device_list()
            .find(|d| {
                d.vendor_id() == VENDOR_ID
                    && d.product_id() == PRODUCT_ID
                    && d.interface_number() == DATA_INTERFACE
            })?
            .open_device(api)
            .ok()
    }

    /// How fast the dock takes key images, to size animations. Needs the real dock, free of
    /// Ulanzi Studio and the app: `cargo test --release --lib frame_rate -- --ignored --nocapture`
    #[test]
    #[ignore = "needs the real dock"]
    fn frame_rate() {
        use crate::render::{Background, Color, KeyDesign, Layer, Renderer, VerticalPosition};

        let mut api = HidApi::new().unwrap();
        let device =
            open(&mut api).expect("no dock: connect it and close Ulanzi Studio and the app");
        write(&device, Command::ScreenUnlocked, &[]).unwrap();
        write(&device, Command::LabelStyle, &label_style()).unwrap();
        let mut renderer = Renderer::new();
        let frames: Vec<Vec<u8>> = (0..48)
            .map(|i| {
                let t = (i as f32 / 47.0 * std::f32::consts::PI).sin();
                let design = KeyDesign {
                    background: Background::LinearGradient {
                        from: Color::rgb(255, 0, 102),
                        to: Color::rgb(51, 0, 204),
                        angle: 90.0 + 180.0 * t,
                    },
                    layers: vec![Layer::Text {
                        content: format!("{i}"),
                        font_family: "Inter".into(),
                        font_weight: 700,
                        size: 60.0,
                        color: Color::WHITE,
                        position: VerticalPosition::Middle,
                        outline: None,
                    }],
                };
                let started = Instant::now();
                let png = renderer.render(&design, super::super::KEY_SIZE).unwrap();
                if i == 0 {
                    println!("render: {:?}, {} bytes", started.elapsed(), png.len());
                }
                png.as_ref().clone()
            })
            .collect();
        let mut buf = [0u8; protocol::REPORT_SIZE];
        for keys in [1usize, 3, 13] {
            let mut times = Vec::new();
            let started = Instant::now();
            for (n, frame) in frames.iter().enumerate() {
                let images: BTreeMap<u8, Vec<u8>> =
                    (0..keys as u8).map(|k| (k, frame.clone())).collect();
                let zip = page_archive::build(&images, Scope::Partial, n as u64 + 1).unwrap();
                if n == 0 {
                    println!(
                        "zip {} bytes, {} reports",
                        zip.len(),
                        protocol::encode(Command::PartialPage, &zip).len()
                    );
                }
                let at = Instant::now();
                write(&device, Command::PartialPage, &zip).unwrap();
                times.push(at.elapsed());
                while device.read_timeout(&mut buf, 0).unwrap_or(0) > 0 {}
            }
            let total = started.elapsed();
            times.sort();
            println!(
                "{keys} keys: {} frames in {total:?} ({:.1} fps), write median {:?}, max {:?}",
                frames.len(),
                frames.len() as f64 / total.as_secs_f64(),
                times[times.len() / 2],
                times[times.len() - 1],
            );
        }
        write(
            &device,
            Command::FullPage,
            &page_archive::build(&BTreeMap::new(), Scope::Full, 999).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn identifies_the_dial_base_before_forwarding_its_first_event() {
        let (_dock, requests) = crate::driver::Dock::channel();
        let (send, received) = std::sync::mpsc::channel();
        let reporter = Reporter::new(crate::driver::dock::next_connection(), send);
        let mut worker = Worker {
            requests,
            events: &reporter,
            state: DesiredState::default(),
            pending: Pending::default(),
            upload_id: 0,
            announced: true,
            model: catalog::model(FIRST_MODEL).unwrap(),
            hid_serial: None,
        };
        let report = [0x7c, 0x7c, 1, 1, 4, 0, 0, 0, 0, 17, 2, 2];
        worker.handle_inbound(&report);
        assert!(
            matches!(received.try_recv().unwrap().event, Event::ModelIdentified(model) if model.id == D200X_MODEL)
        );
        assert!(matches!(
            received.try_recv().unwrap().event,
            Event::ControlInput {
                index: 17,
                kind: ControlInputKind::TurnLeft
            }
        ));
        worker.handle_inbound(&report);
        assert!(matches!(
            received.try_recv().unwrap().event,
            Event::ControlInput { .. }
        ));
        assert!(received.try_recv().is_err());
    }

    #[test]
    fn uses_hid_serial_when_the_info_reply_has_no_serial() {
        let payload = br#"{"Dversion":"5.3.6","DeviceType":"D200","HardwareVersion":"SSD210V100"}"#;
        assert_eq!(
            parse_device_info(payload, Some("HID-SERIAL"))
                .unwrap()
                .serial,
            "HID-SERIAL"
        );
        assert!(parse_device_info(payload, None).unwrap().serial.is_empty());
    }

    #[test]
    fn parses_device_info_with_padding() {
        let mut payload = br#"{"SerialNumber":"TEST","Dversion":"5.3.6","error":"0","DeviceType":"D200","HardwareVersion":"SSD210V100"}"#.to_vec();
        payload.resize(1014, 0);
        let parsed = parse_device_info(&payload, Some("HID-FALLBACK")).unwrap();
        assert_eq!(parsed.model, "D200");
        assert_eq!(parsed.firmware, "5.3.6");
        assert_eq!(parsed.serial, "TEST");
    }
}
