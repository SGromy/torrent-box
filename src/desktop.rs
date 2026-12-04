//! Native window lifecycle. The engine keeps running even when no window is painted.
use crate::App;
use eframe::egui;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::Duration;

pub struct Desktop {
    app: Arc<Mutex<App>>,
    stop: mpsc::Sender<()>,
    worker: Option<std::thread::JoinHandle<()>>,
    visible: Arc<AtomicBool>,
    quitting: Arc<AtomicBool>,
    #[cfg(windows)]
    tray: Option<tray_icon::TrayIcon>,
}

impl Desktop {
    pub fn new(cc: &eframe::CreationContext<'_>, mut app: App) -> anyhow::Result<Self> {
        let visible = Arc::new(AtomicBool::new(true));
        let quitting = Arc::new(AtomicBool::new(false));
        #[cfg(windows)]
        let tray = if app.preview {
            None
        } else {
            match create_tray(cc, visible.clone(), quitting.clone()) {
                Ok(tray) => Some(tray),
                Err(error) => {
                    app.message = format!(
                        "Icône de notification indisponible : {error}. La croix quittera l’application."
                    );
                    app.error = true;
                    None
                }
            }
        };
        let app = Arc::new(Mutex::new(app));
        let core = app.clone();
        let context = cc.egui_ctx.clone();
        let shown = visible.clone();
        let (stop, stopped) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("torrentbox-background".into())
            .spawn(move || {
                while let Err(mpsc::RecvTimeoutError::Timeout) =
                    stopped.recv_timeout(Duration::from_millis(250))
                {
                    let Ok(mut app) = core.lock() else {
                        break;
                    };
                    app.tick();
                    drop(app);
                    if shown.load(Ordering::Relaxed) {
                        context.request_repaint();
                    }
                }
            })?;
        Ok(Self {
            app,
            stop,
            worker: Some(worker),
            visible,
            quitting,
            #[cfg(windows)]
            tray,
        })
    }

    fn stop_worker(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(windows)]
        if ctx.input(|input| input.viewport().close_requested())
            && !self.quitting.load(Ordering::SeqCst)
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.visible.store(false, Ordering::Relaxed);
        }
        let mut app = self.app.lock().expect("application state poisoned");
        app.update(ctx, frame);
        if app.quit_requested {
            self.quitting.store(true, Ordering::SeqCst);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.stop_worker();
        self.app
            .lock()
            .expect("application state poisoned")
            .on_exit(gl);
        #[cfg(windows)]
        {
            self.tray = None;
        }
    }
}

#[cfg(windows)]
fn create_tray(
    cc: &eframe::CreationContext<'_>,
    visible: Arc<AtomicBool>,
    quitting: Arc<AtomicBool>,
) -> anyhow::Result<tray_icon::TrayIcon> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let RawWindowHandle::Win32(window) = cc.window_handle()?.as_raw() else {
        anyhow::bail!("Fenêtre Windows introuvable");
    };
    let hwnd = window.hwnd.get();
    let ctx = cc.egui_ctx.clone();
    use tray_icon::{
        MouseButton, TrayIconBuilder, TrayIconEvent,
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    };
    let menu = Menu::new();
    let open = MenuItem::new("Ouvrir Torrent Box", true, None);
    let quit = MenuItem::new("Quitter Torrent Box", true, None);
    menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])?;
    let open_id = open.id().clone();
    let quit_id = quit.id().clone();
    let menu_ctx = ctx.clone();
    let menu_visible = visible.clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open_id {
            show(&menu_ctx, &menu_visible, hwnd);
        } else if event.id == quit_id {
            quitting.store(true, Ordering::SeqCst);
            // Reopen first so winit processes the close even if no hidden frame is rendered.
            show(&menu_ctx, &menu_visible, hwnd);
            menu_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }));
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if matches!(
            event,
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        ) {
            show(&ctx, &visible, hwnd);
        }
    }));
    let mut rgba = vec![0; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let screen = (5..27).contains(&x) && (6..23).contains(&y);
            let inner = (8..24).contains(&x) && (9..20).contains(&y);
            let stand = (12..20).contains(&x) && (24..27).contains(&y);
            let color = if (screen && !inner) || stand {
                [255, 255, 255, 255]
            } else {
                [20, 115, 105, 255]
            };
            rgba[(y * 32 + x) * 4..(y * 32 + x + 1) * 4].copy_from_slice(&color);
        }
    }
    Ok(TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Torrent Box · téléchargements et télécommande actifs")
        .with_icon(tray_icon::Icon::from_rgba(rgba, 32, 32)?)
        .build()?)
}

#[cfg(windows)]
fn show(ctx: &egui::Context, visible: &AtomicBool, hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    // A hidden winit window may not paint queued egui viewport commands. Restore
    // the actual window first, on the tray's native event-loop thread.
    // SAFETY: this HWND comes from CreationContext and the tray is dropped before
    // eframe destroys that window. No callback survives application shutdown.
    unsafe {
        ShowWindow(hwnd as _, SW_RESTORE);
        SetForegroundWindow(hwnd as _);
    }
    visible.store(true, Ordering::Relaxed);
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
}
