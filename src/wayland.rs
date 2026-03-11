use std::fs::File;
use std::os::fd::AsFd;

use tempfile;
use wayland_client::protocol::{wl_buffer, wl_registry, wl_shm_pool, wl_seat, wl_keyboard, wl_pointer};
use wayland_client::{Connection, Dispatch, QueueHandle, protocol::{wl_compositor, wl_shm, wl_surface}};
use wayland_client::{EventQueue, WEnum};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

pub struct AppState {
    pub compositor: Option<wl_compositor::WlCompositor>,
    pub shm: Option<wl_shm::WlShm>,
    pub wm_base: Option<xdg_wm_base::XdgWmBase>,
    pub seat: Option<wl_seat::WlSeat>,
    pub keyboard: Option<wl_keyboard::WlKeyboard>,
    pub mouse: Option<wl_pointer::WlPointer>,
    pub running: bool,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name, interface, version } = event {
            match interface.as_str() {
                "wl_compositor" => {
                    state.compositor = Some(registry.bind::<wl_compositor::WlCompositor, _, _>(
                        name,
                        version.min(6),
                        qh,
                        (),
                    ));
                }
                "wl_shm" => {
                    state.shm = Some(registry.bind::<wl_shm::WlShm, _, _>(name, version.min(1), qh, ()));
                }
                "xdg_wm_base" => {
                    state.wm_base = Some(registry.bind::<xdg_wm_base::XdgWmBase, _, _>(name, version.min(1), qh, ()));
                }
                "wl_seat" => {
                    state.seat = Some(registry.bind::<wl_seat::WlSeat, _, _>(name, version.min(5), qh, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for AppState {
    fn event(
        state: &mut Self,
        seat: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        use wayland_client::protocol::wl_seat::Capability;

        if let wl_seat::Event::Capabilities { capabilities } = event {
                let caps_debug = format!("{:?}", capabilities);
                match capabilities {
                    WEnum::Value(cap) => {
                        if cap.contains(Capability::Pointer) {
                            if state.mouse.is_none() {
                                let pointer = seat.get_pointer(qh, ());
                                state.mouse = Some(pointer);
                                println!("Pointer created");
                            }
                        } else {
                            if state.mouse.is_some() {
                                state.mouse = None;
                                println!("Pointer removed");
                            }
                        };

                        if cap.contains(Capability::Keyboard) {
                            if state.keyboard.is_none() {
                                let kb = seat.get_keyboard(qh, ());
                                state.keyboard = Some(kb);
                                println!("Keyboard created");
                            }
                        } else {
                            if state.keyboard.is_some() {
                                state.keyboard = None;
                                println!("Keyboard removed");
                            }
                        };
                    },
                    WEnum::Unknown(val) => println!("Seat capabilities changed: Unknown({:#x})", val),
                }
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_keyboard::Event::Keymap { format, fd, size } => {
                println!("Keyboard keymap received: format={:?}, size={}", format, size);
                // In a real app you'd mmap `fd` and feed it to xkbcommon
                let _ = fd;
            }
            wl_keyboard::Event::Enter { serial, surface: _, keys } => {
                println!("Keyboard enter: serial={:?}, keys={:?}", serial, keys);
            }
            wl_keyboard::Event::Leave { serial, surface: _ } => {
                println!("Keyboard leave: serial={:?}", serial);
            }
            wl_keyboard::Event::Key { serial, time, key, state } => {
                println!("Key event: serial={:?}, time={}, key={}, state={:?}", serial, time, key, state);
            }
            wl_keyboard::Event::Modifiers { serial, mods_depressed, mods_latched, mods_locked, group } => {
                println!("Modifiers: serial={:?}, depressed={:#x}, latched={:#x}, locked={:#x}, group={}", serial, mods_depressed, mods_latched, mods_locked, group);
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter { serial, surface: _, surface_x, surface_y } => {
                println!("Pointer enter: serial={:?}, x={}, y={}", serial, surface_x, surface_y);
            }
            wl_pointer::Event::Leave { serial, surface: _ } => {
                println!("Pointer leave: serial={:?}", serial);
            }
            wl_pointer::Event::Motion { time, surface_x, surface_y } => {
                println!("Pointer motion: time={}, x={}, y={}", time, surface_x, surface_y);
            }
            wl_pointer::Event::Button { serial, time, button, state } => {
                println!("Pointer button: serial={:?}, time={}, button={}, state={:?}", serial, time, button, state);
            }
            wl_pointer::Event::Axis { time, axis, value } => {
                println!("Pointer axis: time={}, axis={:?}, value={}", time, axis, value);
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_compositor::WlCompositor, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_compositor::WlCompositor,
        _: wl_compositor::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_shm::WlShm,
        _: wl_shm::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_surface::WlSurface,
        _: wl_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_shm_pool::WlShmPool,
        _: wl_shm_pool::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for AppState {
    fn event(
        _: &mut Self,
        wm_base: &xdg_wm_base::XdgWmBase,
        event: xdg_wm_base::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            wm_base.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for AppState {
    fn event(
        _: &mut Self,
        xdg_surface: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            xdg_surface.ack_configure(serial);
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for AppState {
    fn event(
        state: &mut Self,
        _: &xdg_toplevel::XdgToplevel,
        event: xdg_toplevel::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_toplevel::Event::Close = event {
            state.running = false;
        }
    }
}

pub fn initialize_wayland() -> (
    EventQueue<AppState>,
    AppState,
    File,
    wl_buffer::WlBuffer,
    wl_surface::WlSurface,
) {
    println!("Inicializando!");

    println!("Conectando ao Wayland...");
    let conn = Connection::connect_to_env().expect("Não foi possível conectar ao Wayland");

    let display = conn.display();
    let mut event_queue = conn.new_event_queue();
    let queue_handle = event_queue.handle();

    println!("Wayland conectado com sucesso!");

    println!("Registrando interfaces...");

    let _registry = display.get_registry(&queue_handle, ());

    let mut state = AppState {
        compositor: None,
        shm: None,
        wm_base: None,
        seat: None,
        keyboard: None,
        mouse: None,
        running: true,
    };

    event_queue.roundtrip(&mut state).unwrap();

    println!("Interfaces registradas com sucesso!");

    println!("Criando superfície...");
    let surface = state
        .compositor
        .as_ref()
        .unwrap()
        .create_surface(&queue_handle, ());

    println!("Superfície criada com sucesso!");

    println!("Criando gerenciador de janelas...");
    let xdg_surface = state
        .wm_base
        .as_ref()
        .unwrap()
        .get_xdg_surface(&surface, &queue_handle, ());

    let xdg_toplevel = xdg_surface.get_toplevel(&queue_handle, ());
    xdg_toplevel.set_title("Rust Text Editor".to_string());

    surface.commit();
    println!("Gerenciador de janelas criado com sucesso!");

    println!("Criando buffer de compartilhamento de memória...");
    let (file, _pool, buffer) = create_buffer(&state.shm.as_ref().unwrap(), &queue_handle, crate::WIDTH, crate::HEIGHT);

    println!("Buffer criado com sucesso!");

    (event_queue, state, file, buffer, surface)
}

fn create_buffer(
    shm: &wl_shm::WlShm,
    qh: &QueueHandle<AppState>,
    width: i32,
    height: i32,
) -> (File, wl_shm_pool::WlShmPool, wl_buffer::WlBuffer) {
    let stride = width * 4; // RGBA8888
    let size = stride * height;

    let file = tempfile::tempfile().unwrap();
    file.set_len(size as u64).unwrap();

    let pool = shm.create_pool(file.as_fd(), size, qh, ());

    let buffer = pool.create_buffer(0, width, height, stride, wl_shm::Format::Argb8888, qh, ());

    (file, pool, buffer)
}
