use std::os::fd::AsFd;
use std::{fs::File, num::NonZeroUsize};

use wayland_client::Proxy;
use wayland_client::protocol::{wl_buffer, wl_registry, wl_shm_pool};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::{wl_compositor, wl_shm, wl_surface},
};
use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

struct AppState {
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    wm_base: Option<xdg_wm_base::XdgWmBase>,
    running: bool,
}

const WIDTH: i32 = 800;
const HEIGHT: i32 = 600;

impl Dispatch<wl_registry::WlRegistry, ()> for AppState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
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
                    state.shm =
                        Some(registry.bind::<wl_shm::WlShm, _, _>(name, version.min(1), qh, ()));
                }
                "xdg_wm_base" => {
                    state.wm_base = Some(registry.bind::<xdg_wm_base::XdgWmBase, _, _>(
                        name,
                        version.min(1),
                        qh,
                        (),
                    ));
                }
                _ => {}
            }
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

fn main() {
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
    let (file, _pool, buffer) =
        create_buffer(&state.shm.as_ref().unwrap(), &queue_handle, WIDTH, HEIGHT);
    draw_buffer_with_text(&file, WIDTH, HEIGHT);
    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, WIDTH, HEIGHT);
    println!("Buffer criado com sucesso!");

    surface.commit();

    while state.running {
        event_queue.blocking_dispatch(&mut state).unwrap();
    }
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

fn draw_buffer_with_text(file: &File, width: i32, height: i32) {
    let stride = width * 4; // RGBA8888
    let size = stride * height;
    let map_len = NonZeroUsize::new(size as usize).unwrap();

    unsafe {
        let data = nix::sys::mman::mmap(
            None,
            map_len,
            nix::sys::mman::ProtFlags::PROT_READ | nix::sys::mman::ProtFlags::PROT_WRITE,
            nix::sys::mman::MapFlags::MAP_SHARED,
            Some(file),
            0,
        )
        .unwrap() as *mut u32;

        let pixels = std::slice::from_raw_parts_mut(data, (width * height) as usize);

        for px in pixels.iter_mut() {
            *px = 0xFFFFFFFF; // ARGB Branco opaco
        }
        //  let sz = 800;
        // for i in 0..height {
        //     for j in 0..width {
        //         if (i / sz + j / sz) % 2 == 0 {
        //             pixels[(i * width + j) as usize] = 0xFF000000; // ARGB Preto opaco
        //         } else {
        //             pixels[(i * width + j) as usize] = 0xFFFFFFFF; // ARGB Branco opaco
        //         }
        //     }
        // }

        // Desenhar texto "Olá" no canto superior direito
        // Usando uma fonte bitmap simples 5x7
        let text = "OOOOlá";
        let start_x = width - 100; // 100 pixels da borda direita
        let start_y = 10; // 10 pixels do topo

        draw_text(pixels, width, start_x, start_y, text);

        nix::sys::mman::munmap(data as *mut std::ffi::c_void, size as usize).unwrap();
    }
}

// Função auxiliar para desenhar texto pixel por pixel
fn draw_text(pixels: &mut [u32], width: i32, x: i32, y: i32, text: &str) {
    // Fonte bitmap simplificada 5x7 para alguns caracteres
    let font = get_simple_font();

    let mut cursor_x = x;
    for ch in text.chars() {
        if let Some(glyph) = font.get(&ch) {
            draw_glyph(pixels, width, cursor_x, y, glyph);
            cursor_x += 6; // 5 pixels de largura + 1 de espaçamento
        }
    }
}

fn draw_glyph(pixels: &mut [u32], width: i32, x: i32, y: i32, glyph: &[u8; 7]) {
    for (row, &bits) in glyph.iter().enumerate() {
        for col in 0..5 {
            if (bits >> (4 - col)) & 1 == 1 {
                let px = x + col;
                let py = y + row as i32;
                if px >= 0 && px < width && py >= 0 {
                    let idx = (py * width + px) as usize;
                    pixels[idx] = 0xFF000000; // Preto opaco
                }
            }
        }
    }
}

// Fonte bitmap simples (cada byte representa uma linha de 5 pixels)
fn get_simple_font() -> std::collections::HashMap<char, [u8; 7]> {
    let mut font = std::collections::HashMap::new();

    // 'O'
    font.insert(
        'O',
        [
            0b01110, 
            0b10001, 
            0b10001, 
            0b10001, 
            0b10001, 
            0b10001, 
            0b01110,
        ],
    );

    // 'l'
    font.insert(
        'l',
        [
            0b01100, 
            0b00100, 
            0b00100, 
            0b00100, 
            0b00100, 
            0b00100, 
            0b01110,
        ],
    );

    // 'á'
    font.insert(
        'á',
        [
            0b00010,
            0b00100,
            0b01110,
            0b00001,
            0b01111,
            0b10001,
            0b01111,
        ],
    );

    font
}
