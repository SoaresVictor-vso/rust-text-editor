# TODO — Application

## Ciclo de vida da aplicação

- [ ] `Application::new()` — inicializar a conexão Wayland (`Connection`, `EventQueue`, `AppState`) internamente, em vez de expô-la em `main.rs`
- [ ] `Application::run()` — loop principal de eventos (`event_queue.blocking_dispatch`)
- [ ] `Application::quit()` — setar `running = false` para encerrar o loop

---

## Janela

- [ ] `Application::open_window(title, width, height)` — criar `WlSurface`, `XdgSurface`, `XdgToplevel`, setar título, fazer commit inicial
- [ ] `Application::close_window()` — destruir a superfície XDG e a `WlSurface`
- [ ] Reagir ao evento `XdgToplevel::Close` dentro de `Application` (hoje está em `AppState`)
- [ ] `Window::resize(width, height)` — recriar o buffer SHM quando a janela for redimensionada

---

## Renderização / Buffer

- [ ] Mover `draw_color_buffer` e `draw_buffer_with_text` para dentro de `Application` ou `Window`
- [ ] `Application::redraw()` — método unificado que monta o frame, faz `surface.attach`, `damage_buffer` e `commit`
- [ ] `Renderer` — struct interna para encapsular o mmap/pixels, eliminando os blocos `unsafe` espalhados em `main.rs`

---

## Widgets — estrutura base

- [ ] `Widget` trait com métodos: `draw(&self, pixels, width)`, `bounding_box() -> Rect`, `handle_event(&mut self, event) -> bool`
- [ ] `Rect` / `Point` — structs de geometria (x, y, width, height)
- [ ] Sistema de layout: calcular posição absoluta a partir de `x`, `y`, `margin`, `padding`

---

## Widgets concretos

- [ ] `Button { label, x, y, width, height, padding, on_click }` — desenhar retângulo + texto; disparar callback em clique
- [ ] `TextInput { text, cursor_pos, x, y, width, height, padding }` — renderizar texto digitado, movimentar cursor
- [ ] `Label { text, x, y, color }` — texto estático (hoje só existe como `draw_text_new` solta)

---

## Eventos de entrada

- [ ] Integrar `xkbcommon` para converter `keycode → char` no evento `wl_keyboard::Key` (hoje só imprime o código cru)
- [ ] Dispatcher de eventos: rotear `Key` e `Button` do `AppState` para o widget com foco
- [ ] `on_click: Box<dyn Fn()>` — callback registrável em `Button`
- [ ] `on_key: Box<dyn Fn(char)>` — callback registrável em `TextInput`
- [ ] Controle de foco: saber qual widget está ativo ao receber teclado

---

## Posicionamento e layout

- [ ] `margin: (top, right, bottom, left)` por widget
- [ ] `padding: (top, right, bottom, left)` por widget — afeta área interna de `Button` e `TextInput`
- [ ] Suporte a `x`/`y` absolutos (já trivial) **e** layout relativo/stack simples

---

## Integração entre módulos

- [ ] Mover `WIDTH`, `HEIGHT`, `FONT_PATH`, `Colors` e funções de desenho de `main.rs` para módulos próprios (`config.rs`, `renderer.rs`)
- [ ] `Application` absorver as responsabilidades hoje em `main()`, deixando `main.rs` com apenas `Application::new().run()`
- [ ] `mod application` adicionado em `main.rs` (hoje o arquivo existe mas não está declarado como módulo)
