use fontdue::Font;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::{fs::File, num::NonZeroUsize};

use std::fs;

mod sayhi;
mod wayland;

const WIDTH: i32 = 800;
const HEIGHT: i32 = 600;

#[derive(Clone)]
enum Colors {
    White = 0xFFFFFFFF,
    Black = 0xFF000000,
    Red = 0xFFFF0000,
    Green = 0xFF00FF00,
    Blue = 0xFF0000FF,
    Cyan = 0xFF00FFFF,
    Magenta = 0xFFFF00FF,
    Yellow = 0xFFFFFF00,
}

const FONT_PATH: &str = "";
fn main() {
    if FONT_PATH.is_empty() {
        println!("\n*\n\x1b[31m* FONT_PATH is not set. Please set it to a valid TTF font file.\x1b[0m\n*\n");
        return;
    }
    // Chamada inicial para sayhi
    sayhi::exec();

    let (mut event_queue, mut state, mut file, buffer, surface) = wayland::initialize_wayland();

    // let cor = Arc::new(Mutex::new(Colors::White));

    // start_input_thread(Arc::clone(&cor));
    // while state.running {

    //     let color = { cor.lock().unwrap().clone() };
    //     draw_color_buffer(&file, WIDTH, HEIGHT, color);
    //     surface.attach(Some(&buffer), 0, 0);
    //     surface.damage_buffer(0, 0, WIDTH, HEIGHT);

    //     surface.commit();

    //     event_queue.blocking_dispatch(&mut state).unwrap();
    // }

    draw_buffer_with_text(&file, WIDTH, HEIGHT);
    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, WIDTH, HEIGHT);

    surface.commit();
    while state.running {
        event_queue.blocking_dispatch(&mut state).unwrap();
    }
}

fn load_glyph(ch: char, size: f32, font: &Font) -> Result<(Vec<u8>, usize, usize, i32), std::io::Error> {
    let (metrics, bitmap) = font.rasterize(ch, size);
    if metrics.width == 0 || metrics.height == 0 {
        return Ok((Vec::new(), metrics.width, metrics.height, metrics.ymin));
    }
    return Ok((bitmap, metrics.width, metrics.height, metrics.ymin));
}

fn start_input_thread(cor: Arc<Mutex<Colors>>) {
    std::thread::spawn(move || {
        loop {
            print!("(0: White, 1: Black, 2: Red, 3: Green, 4: Blue, 5: Cyan): ");
            io::stdout().flush().ok();
            let mut input_text = String::new();
            if io::stdin().read_line(&mut input_text).is_err() {
                continue;
            }
            let num = match input_text.trim().parse::<i32>() {
                Ok(n) => n,
                Err(_) => 5,
            };

            let new_color = match num % 6 {
                0 => Colors::White,
                1 => Colors::Black,
                2 => Colors::Red,
                3 => Colors::Green,
                4 => Colors::Blue,
                5 => Colors::Cyan,
                _ => Colors::Magenta,
            };

            if let Ok(mut guard) = cor.lock() {
                *guard = new_color;
            }
        }
    });
}

// input handled concurrently in a background thread now

// `create_buffer` moved into `wayland` module.

fn draw_color_buffer(file: &File, width: i32, height: i32, color: Colors) {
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

        let color_32 = color as u32;
        let pixels = std::slice::from_raw_parts_mut(data, (width * height) as usize);
        for px in pixels.iter_mut() {
            *px = color_32;
        }

        nix::sys::mman::munmap(data as *mut std::ffi::c_void, size as usize).unwrap();
    }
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

        // Desenhar texto "Olá" no canto superior direito
        // Usando uma fonte bitmap simples 5x7
        let text = "Pato de Agasalho!";
        let start_x = 100; // 100 pixels da borda direita
        let start_y = 10; // 10 pixels do topo

        // draw_text(pixels, width, start_x, start_y, text);
        draw_text_new(pixels, width, start_x, start_y, text);

        nix::sys::mman::munmap(data as *mut std::ffi::c_void, size as usize).unwrap();
    }
}

fn draw_text_new(pixels: &mut [u32], width: i32, x: i32, y: i32, text: &str) {
    // Para cada caractere, carregar o glifo e desenhá-lo

    let font_file = fs::read(FONT_PATH).unwrap();
    let font = Font::from_bytes(font_file, fontdue::FontSettings::default()).unwrap();
    let mut cursor_x = x;
    let mut heigth_max = 0;
    for ch in text.chars() {
        if ch == ' ' {
            cursor_x += 10; // Espaço maior para espaços
            continue;
        }
        if let Ok((bitmap, glyph_width, glyph_height, glyph_ymin)) = load_glyph(ch, 30.0, &font) {
            if heigth_max == 0 {
                heigth_max = glyph_height as i32;
            }
            let h_offset = (heigth_max - glyph_height as i32) - glyph_ymin;
            bitmap.iter().enumerate().for_each(|(i, &intensidade)| {
                let px = cursor_x + (i as i32 % glyph_width as i32);
                let py = y + (i as i32 / glyph_width as i32) + h_offset;
                if px >= 0 && px < width && py >= 0 {
                    let idx = (py * width + px) as usize;
                    // Combinar a cor do texto com a cor de fundo usando alpha
                    let text_color = 0x00FFFFFF - (intensidade as u32 * 0x00010101) + 0xFF000000;
                    pixels[idx] = text_color;
                }
            });
            cursor_x += glyph_width as i32 + 1; // Avança para o próximo caractere com espaçamento
        } else {
            println!("Falha ao carregar glifo para '{}'", ch);
        }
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
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    );

    // 'l'
    font.insert(
        'l',
        [
            0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
    );

    // 'á'
    font.insert(
        'á',
        [
            0b00010, 0b00100, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111,
        ],
    );

    font
}
