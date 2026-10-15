//! lunacade in a window of its own, the way the page plays it: 60 frames a second, the screen
//! scaled up by a whole number and the same keys.
use std::{
    num::NonZeroU32,
    process::ExitCode,
    rc::Rc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::PhysicalKey,
    window::{Window, WindowId},
};

use crate::{Cart, FRAME, HEIGHT, Machine, Mouse, PALETTE, Player, WIDTH};

/// Plays a cart in a window titled `title` until the window closes. What the cart prints goes to
/// stdout, and the problems that stop it loading or the fault that halts it go to stderr.
pub fn play(title: &str, cart: &Cart) -> ExitCode {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos());
    let mut machine = match Machine::load(cart, seed as u64) {
        Ok(machine) => machine,
        Err(problems) => {
            for problem in problems {
                eprintln!("{problem}");
            }
            return ExitCode::FAILURE;
        }
    };
    for line in machine.take_output() {
        println!("{line}");
    }

    let mut app = App {
        title: title.to_owned(),
        player: Player::new(machine),
        surface: None,
        cursor: None,
        last: Instant::now(),
    };
    match EventLoop::new().and_then(|event_loop| event_loop.run_app(&mut app)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

struct App {
    title: String,
    player: Player,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    cursor: Option<PhysicalPosition<f64>>,
    last: Instant,
}

/// How many window pixels a screen pixel takes, and where the screen's corner is in the window.
/// A window smaller than the screen shows nothing.
fn fit(size: PhysicalSize<u32>) -> Option<(usize, usize, usize)> {
    let (width, height) = (size.width as usize, size.height as usize);
    let scale = (width / WIDTH).min(height / HEIGHT);
    (scale > 0).then(|| {
        (
            scale,
            (width - WIDTH * scale) / 2,
            (height - HEIGHT * scale) / 2,
        )
    })
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(WIDTH as u32 * 4, HEIGHT as u32 * 4))
            .with_min_inner_size(PhysicalSize::new(WIDTH as u32, HEIGHT as u32));
        let window = Rc::new(event_loop.create_window(attributes).unwrap());
        let context = Context::new(Rc::clone(&window)).unwrap();
        self.surface = Some(Surface::new(&context, window).unwrap());
        self.last = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    // winit names its key codes the way the browser does
                    let code = format!("{code:?}");
                    self.player.key(&code, event.state.is_pressed());
                }
            }
            WindowEvent::Focused(false) => self.player.release(),
            WindowEvent::CursorMoved { position, .. } => self.cursor = Some(position),
            WindowEvent::CursorLeft { .. } => self.cursor = None,
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Left => Mouse::Left,
                    MouseButton::Right => Mouse::Right,
                    _ => return,
                };
                self.player
                    .mouse_button(button, state == ElementState::Pressed);
            }
            WindowEvent::RedrawRequested => {
                let Some(surface) = &mut self.surface else {
                    return;
                };
                let size = surface.window().inner_size();
                let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                else {
                    return;
                };
                surface.resize(width, height).unwrap();
                let mut buffer = surface.buffer_mut().unwrap();
                buffer.fill(0);
                if let Some((scale, left, top)) = fit(size) {
                    let screen = self.player.machine.screen();
                    let mut line = vec![0; WIDTH * scale];
                    for (y, row) in screen.pixels.as_chunks::<WIDTH>().0.iter().enumerate() {
                        for (index, pixels) in row.iter().zip(line.chunks_exact_mut(scale)) {
                            let [r, g, b] = PALETTE[(index & 15) as usize];
                            pixels.fill(u32::from_be_bytes([0, r, g, b]));
                        }
                        for y in top + y * scale..top + (y + 1) * scale {
                            let start = y * size.width as usize + left;
                            buffer[start..start + line.len()].copy_from_slice(&line);
                        }
                    }
                }
                buffer.present().unwrap();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(surface) = &self.surface else {
            return;
        };
        let window = surface.window();
        let placed = fit(window.inner_size()).zip(self.cursor);
        self.player
            .mouse(placed.map(|((scale, left, top), cursor)| {
                let x = ((cursor.x - left as f64) / scale as f64).floor() as i32;
                let y = ((cursor.y - top as f64) / scale as f64).floor() as i32;
                (x, y)
            }));

        let now = Instant::now();
        let ran = self.player.advance(now - self.last);
        self.last = now;
        let machine = &mut self.player.machine;
        for line in machine.take_output() {
            println!("{line}");
        }
        if ran > 0 {
            if let Some(fault) = machine.fault() {
                eprintln!("{fault}");
            }
            window.request_redraw();
        }
        let next = now + FRAME - self.player.owed;
        event_loop.set_control_flow(ControlFlow::WaitUntil(next));
    }
}
