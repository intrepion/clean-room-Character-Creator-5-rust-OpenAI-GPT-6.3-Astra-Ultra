use accesskit_winit::{Adapter, Event};
use graphics::Studio;
use sitterlight::{Action, Editor, Frame, Overlay};
use std::{
    env,
    path::{Path, PathBuf},
    sync::Arc,
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{Ime, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{CursorIcon, Window, WindowId},
};

fn main() -> Result<(), String> {
    let mut args = env::args_os().skip(1).peekable();
    let replay = args.peek().is_some_and(|a| a == "--render-only");
    if replay {
        args.next();
    }
    let file = args.next();
    if args.next().is_some() || (replay && file.is_none()) {
        return Err("Usage: sitterlight [--render-only] [project.sitterlight]".into());
    }
    let directory = env::var_os("SITTERLIGHT_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Sitterlight")
        });
    let editor = if let Some(path) = file {
        let p = Path::new(&path)
            .canonicalize()
            .map_err(|e| format!("{} cannot open: {e}", path.display()))?;
        Editor::open(&p)?
    } else {
        Editor::in_directory(directory)
    };
    let events = EventLoop::<Event>::with_user_event()
        .build()
        .map_err(|e| e.to_string())?;
    let mut app = App {
        proxy: events.create_proxy(),
        editor,
        replay,
        session: None,
        error: None,
    };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}

struct App {
    proxy: EventLoopProxy<Event>,
    editor: Editor,
    replay: bool,
    session: Option<Session>,
    error: Option<String>,
}

#[derive(Default, PartialEq)]
enum Gesture {
    #[default]
    None,
    Orbit,
    Pan,
    Shape,
}

struct Session {
    window: Arc<Window>,
    studio: Studio,
    overlay: Option<Overlay>,
    access: Adapter,
    scale: f32,
    zoom_ui: f32,
    frame: Frame,
    cursor: [f32; 2],
    gesture: Gesture,
    modifiers: ModifiersState,
}

impl App {
    fn start(&self, events: &ActiveEventLoop) -> Result<Session, String> {
        let attrs = Window::default_attributes()
            .with_title("Sitterlight")
            .with_visible(false)
            .with_inner_size(LogicalSize::new(1280, 800))
            .with_min_inner_size(LogicalSize::new(800, 500));
        let window = Arc::new(events.create_window(attrs).map_err(|e| e.to_string())?);
        let access = Adapter::with_event_loop_proxy(events, &window, self.proxy.clone());
        let size = window.inner_size();
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let studio = pollster::block_on(Studio::new(instance, surface, size.width, size.height))?;
        let overlay = (!self.replay).then(|| Overlay::new(&studio.device, studio.format));
        window.set_visible(true);
        window.request_redraw();
        Ok(Session {
            window,
            studio,
            overlay,
            access,
            scale: 1.,
            zoom_ui: 1.,
            frame: Frame::default(),
            cursor: [0.; 2],
            gesture: Gesture::None,
            modifiers: ModifiersState::empty(),
        })
    }
}

impl ApplicationHandler<Event> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.session.is_some() {
            return;
        }
        match self.start(events) {
            Ok(s) => self.session = Some(s),
            Err(e) => {
                self.error = Some(e);
                events.exit();
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: Event) {
        let Some(s) = &mut self.session else { return };
        if let accesskit_winit::WindowEvent::ActionRequested(r) = event.window_event {
            self.editor
                .access_action(&s.frame, r.target_node, r.action, r.data);
            checkpoint(&mut self.editor);
        }
        s.window.request_redraw();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(s) = &mut self.session else { return };
        s.access.process_event(&s.window, &event);
        let e = &mut self.editor;
        let mut persist = false;
        match event {
            WindowEvent::RedrawRequested => {
                if let Err(message) = s.draw(e) {
                    self.error = Some(message);
                    events.exit();
                } else if self.replay {
                    println!("{}", e.project().fingerprint());
                    events.exit();
                }
                return;
            }
            WindowEvent::CloseRequested => {
                if checkpoint(e) {
                    events.exit();
                }
            }
            WindowEvent::Resized(size) => s.studio.resize(size.width, size.height),
            WindowEvent::ScaleFactorChanged { .. } => {}
            WindowEvent::ModifiersChanged(mods) => {
                s.modifiers = mods.state();
                return;
            }
            WindowEvent::CursorMoved { position, .. } => {
                if !s.moved(e, position) {
                    return;
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                if state.is_pressed() {
                    s.press(e, button);
                } else {
                    s.release(e);
                    persist = true;
                }
            }
            WindowEvent::Touch(touch) => {
                s.moved(e, touch.location);
                match touch.phase {
                    TouchPhase::Started => s.press(e, MouseButton::Left),
                    TouchPhase::Moved => {}
                    TouchPhase::Ended => {
                        s.release(e);
                        persist = true;
                    }
                    TouchPhase::Cancelled => {
                        s.gesture = Gesture::None;
                        e.invoke(Action::Cancel);
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } if !e.editing() => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 70.,
                };
                if s.frame.viewport.contains(s.cursor) {
                    zoom(e, amount);
                } else {
                    e.invoke(Action::Scroll(-amount.signum() as i16));
                }
            }
            WindowEvent::DroppedFile(p) => {
                e.request_open(&p);
                persist = true;
            }
            WindowEvent::KeyboardInput { event: key, .. } if key.state.is_pressed() => {
                if s.key(e, key) && checkpoint(e) {
                    events.exit();
                }
                persist = true;
            }
            WindowEvent::Ime(Ime::Commit(text)) => e.input(&text),
            WindowEvent::Focused(false) => {
                s.release(e);
                persist = true;
            }
            _ => return,
        }
        if persist {
            checkpoint(e);
        }
        s.window.request_redraw();
    }
}

fn checkpoint(e: &mut Editor) -> bool {
    match e.checkpoint() {
        Ok(()) => true,
        Err(message) => {
            e.set_status(format!("Draft failed. Save a copy. {message}"));
            !e.dirty()
        }
    }
}

fn zoom(e: &mut Editor, ticks: f32) {
    e.view.zoom = (e.view.zoom * 1.12f32.powf(ticks)).clamp(0.12, 3.);
}

impl Session {
    fn draw(&mut self, e: &Editor) -> Result<(), String> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let Some(overlay) = &mut self.overlay else {
            return self.studio.render(e.shown(), &e.view);
        };
        let (w, h) = (size.width as f32, size.height as f32);
        self.scale = (self.window.scale_factor() as f32 * self.zoom_ui)
            .min(w / 960.)
            .min(h / 600.);
        let s = self.scale;
        self.frame = e.frame(w / s, h / s);
        self.window.set_ime_allowed(e.editing());
        self.access
            .update_if_active(|| e.accessibility(&self.frame, s));
        let r = self.frame.viewport;
        let vp = [r.x, r.y, r.w, r.h].map(|d| (d * s).round() as u32);
        let bytes = overlay.prepare(
            &self.studio.device,
            &self.studio.queue,
            &self.frame,
            [size.width, size.height],
            s,
        );
        if env::var_os("SITTERLIGHT_TRACE").is_some() {
            eprintln!(
                "UI passes=1 instances_bytes={} glyph_bytes={}",
                bytes[0], bytes[1]
            );
        }
        self.studio
            .render_with(e.shown(), &e.view, vp, |encoder, target| {
                overlay.paint(encoder, target)
            })
    }

    fn moved(&mut self, e: &mut Editor, position: PhysicalPosition<f64>) -> bool {
        let prev = self.cursor;
        let p = [
            position.x as f32 / self.scale,
            position.y as f32 / self.scale,
        ];
        self.cursor = p;
        let delta = if self.modifiers.shift_key() { 0.25 } else { 1. };
        let dx = (p[0] - prev[0]) * delta;
        let dy = (p[1] - prev[1]) * delta;
        let height = f32::from(e.shown().get("height")) / 100.;
        let v = &mut e.view;
        match self.gesture {
            Gesture::Orbit => {
                v.yaw -= dx * 0.01;
                v.pitch = (v.pitch + dy * 0.01).clamp(-1.5, 1.5);
            }
            Gesture::Pan => {
                let distance = 0.274 / (v.zoom * self.frame.viewport.h);
                v.center = (v.center + dy * distance).clamp(0., 1.);
                v.pan = (v.pan - dx * distance * height).clamp(-1., 1.);
            }
            Gesture::Shape => return e.motion(p),
            Gesture::None => {
                let hit = self.frame.hit(p);
                if !e.hover(hit) {
                    return false;
                }
                self.window.set_cursor(match hit {
                    Some(Action::Slider(_)) => CursorIcon::EwResize,
                    Some(_) => CursorIcon::Pointer,
                    None => CursorIcon::Default,
                });
            }
        }
        true
    }

    fn press(&mut self, e: &mut Editor, button: MouseButton) {
        let r = self.frame.viewport;
        let p = self.cursor;
        if e.editing() || self.frame.hit(p).is_some() {
            if button == MouseButton::Left {
                if matches!(self.frame.hit(p), Some(Action::Slider(_))) {
                    self.gesture = Gesture::Shape;
                }
                e.press(&self.frame, p);
            }
        } else if r.contains(p) {
            self.gesture = match button {
                MouseButton::Middle => Gesture::Pan,
                MouseButton::Left if e.begin_handle(r, p) => Gesture::Shape,
                _ => Gesture::Orbit,
            };
        }
    }
    fn release(&mut self, e: &mut Editor) {
        self.gesture = Gesture::None;
        e.release();
    }

    fn key(&mut self, e: &mut Editor, key: KeyEvent) -> bool {
        use Action::*;
        use NamedKey as N;
        let shift = self.modifiers.shift_key();
        let ctrl = self.modifiers.control_key() || self.modifiers.super_key();
        let k = key.logical_key.as_ref();
        if k == Key::Named(N::Escape) {
            self.gesture = Gesture::None;
            e.invoke(Cancel);
        } else if k == Key::Named(N::Tab) {
            e.tab(&self.frame, shift);
        } else if k == Key::Named(N::Enter) {
            if let Some(a) = e.focused() {
                e.invoke(if a == Field { Confirm } else { a });
            }
        } else if e.editing() {
            if k == Key::Named(N::Backspace) {
                e.input("\u{8}");
            } else if !ctrl && let Some(s) = key.text {
                e.input(&s);
            }
        } else if let Key::Character(ch) = k {
            let action = match (ctrl, &*ch.to_lowercase()) {
                (true, "q") => return true,
                (true, "s") if shift => SaveAs,
                (true, "s") => Save,
                (true, "o") => Open,
                (true, "n") => New,
                (true, "e") => Export,
                (true, "f") => Search,
                (true, "z") if shift => Redo,
                (true, "z") => Undo,
                (true, "y") => Redo,
                (true, "+" | "=") => {
                    self.zoom_ui = (self.zoom_ui + 0.1).min(2.);
                    return false;
                }
                (true, "-") => {
                    self.zoom_ui = (self.zoom_ui - 0.1).max(0.75);
                    return false;
                }
                (false, "f") => Portrait,
                (false, "b") => Body,
                (false, "c") => Compare,
                (false, "+" | "=") => {
                    zoom(e, 1.);
                    return false;
                }
                (false, "-") => {
                    zoom(e, -1.);
                    return false;
                }
                _ => return false,
            };
            e.invoke(action);
        } else if let Key::Named(n) = k {
            match n {
                N::ArrowLeft | N::ArrowDown => e.adjust(if shift { -10 } else { -1 }),
                N::ArrowRight | N::ArrowUp => e.adjust(if shift { 10 } else { 1 }),
                N::PageDown => e.invoke(Scroll(3)),
                N::PageUp => e.invoke(Scroll(-3)),
                N::Space => {
                    if let Some(a) = e.focused() {
                        e.invoke(a);
                    }
                }
                _ => {}
            }
        }
        false
    }
}
