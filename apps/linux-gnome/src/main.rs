//! Pelta Comic Reader — Linux GNOME (GTK4 + libadwaita).
//!
//! Wayland-native only.
//! Aligned with GNOME Papers comic book backend:
//! - Reads archive entries (.cbr, .cbz) via libarchive
//! - Natural alphanumeric ordering for pages
//! - Decodes pages on demand
//! - Lets GTK scale textures to the widget

mod archive;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use adw::prelude::*;
use archive::ComicArchive;

const APP_ID: &str = "com.pelta.ComicReader";
const APP_TITLE: &str = "Pelta Comic Reader";

struct AppState {
    archive: Option<ComicArchive>,
    current_page: usize,
    last_scroll: Instant,
}

/// Set by `build_ui` so `Application::open` can load a path without racing
/// window actions (fixes "This application can not open files" / silent no-op).
type OpenFn = Rc<dyn Fn(PathBuf)>;

fn main() {
    ensure_wayland_only();

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    let opener: Rc<RefCell<Option<OpenFn>>> = Rc::new(RefCell::new(None));

    app.connect_startup(|_| {
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::Default);
    });

    app.connect_activate({
        let opener = opener.clone();
        move |app| {
            build_ui(app, &opener);
        }
    });

    app.connect_open({
        let opener = opener.clone();
        move |app, files, _| {
            build_ui(app, &opener);
            if let Some(file) = files.first() {
                if let Some(path) = file.path() {
                    if let Some(open) = opener.borrow().as_ref() {
                        open(path);
                    } else {
                        eprintln!(
                            "[pelta-linux-gnome] open requested but UI opener not ready: {}",
                            path.display()
                        );
                    }
                }
            }
        }
    });

    app.run();
}

fn build_ui(app: &adw::Application, opener: &Rc<RefCell<Option<OpenFn>>>) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(APP_TITLE)
        .default_width(1100)
        .default_height(800)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    let window_title = adw::WindowTitle::new(APP_TITLE, "");
    header.set_title_widget(Some(&window_title));

    let open_btn = gtk4::Button::from_icon_name("document-open-symbolic");
    open_btn.set_tooltip_text(Some("Open Comic (Ctrl+O)"));
    header.pack_start(&open_btn);

    let prev_btn = gtk4::Button::from_icon_name("go-previous-symbolic");
    prev_btn.set_tooltip_text(Some("Previous Page (Left Arrow, Page Up)"));
    prev_btn.set_sensitive(false);
    header.pack_start(&prev_btn);

    let next_btn = gtk4::Button::from_icon_name("go-next-symbolic");
    next_btn.set_tooltip_text(Some("Next Page (Right Arrow, Page Down, Space)"));
    next_btn.set_sensitive(false);
    header.pack_start(&next_btn);

    let fullscreen_btn = gtk4::Button::from_icon_name("view-fullscreen-symbolic");
    fullscreen_btn.set_tooltip_text(Some("Toggle Fullscreen (F11)"));
    header.pack_end(&fullscreen_btn);

    toolbar_view.add_top_bar(&header);

    let toast_overlay = adw::ToastOverlay::new();

    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let status_page = adw::StatusPage::builder()
        .icon_name("com.pelta.ComicReader")
        .title(APP_TITLE)
        .description("Open a CBR or CBZ comic archive to start reading")
        .build();

    let open_status_btn = gtk4::Button::builder()
        .label("Open Comic…")
        .halign(gtk4::Align::Center)
        .css_classes(["suggested-action", "pill"])
        .build();
    status_page.set_child(Some(&open_status_btn));
    stack.add_named(&status_page, Some("empty"));

    let picture = gtk4::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk4::ContentFit::Contain);
    picture.set_halign(gtk4::Align::Fill);
    picture.set_valign(gtk4::Align::Fill);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    stack.add_named(&picture, Some("reader"));

    toast_overlay.set_child(Some(&stack));
    toolbar_view.set_content(Some(&toast_overlay));
    window.set_content(Some(&toolbar_view));

    let state = Rc::new(RefCell::new(AppState {
        archive: None,
        current_page: 0,
        last_scroll: Instant::now(),
    }));

    // Helper closure to show a page
    let show_page = {
        let state = state.clone();
        let picture = picture.clone();
        let window_title = window_title.clone();
        let window = window.clone();
        let prev_btn = prev_btn.clone();
        let next_btn = next_btn.clone();
        let stack = stack.clone();
        let toast_overlay = toast_overlay.clone();

        Rc::new(move |page_idx: usize| {
            let (bytes_res, title, page_count) = {
                let st = state.borrow();
                let Some(archive) = st.archive.as_ref() else {
                    return;
                };

                if page_idx >= archive.page_count() {
                    return;
                }

                (
                    archive.read_page(page_idx),
                    archive.title.clone(),
                    archive.page_count(),
                )
            };

            match bytes_res {
                Ok(bytes) => {
                    let gbytes = glib::Bytes::from(&bytes);
                    match gtk4::gdk::Texture::from_bytes(&gbytes) {
                        Ok(texture) => {
                            picture.set_paintable(Some(&texture));
                            state.borrow_mut().current_page = page_idx;
                            window_title.set_title(&title);
                            window_title.set_subtitle(&format!(
                                "Page {} of {}",
                                page_idx + 1,
                                page_count
                            ));
                            window.set_title(Some(&format!("{} — {}", title, APP_TITLE)));
                            prev_btn.set_sensitive(page_idx > 0);
                            next_btn.set_sensitive(page_idx + 1 < page_count);
                            stack.set_visible_child_name("reader");
                        }
                        Err(e) => {
                            toast_overlay.add_toast(adw::Toast::new(&format!(
                                "Failed to decode page {}: {}",
                                page_idx + 1,
                                e
                            )));
                        }
                    }
                }
                Err(e) => {
                    toast_overlay.add_toast(adw::Toast::new(&format!(
                        "Failed to read page {}: {}",
                        page_idx + 1,
                        e
                    )));
                }
            }
        })
    };

    // Open comic helper
    let open_comic = {
        let state = state.clone();
        let show_page = show_page.clone();
        let toast_overlay = toast_overlay.clone();

        Rc::new(move |path: PathBuf| {
            {
                let st = state.borrow();
                if let Some(archive) = st.archive.as_ref() {
                    if archive.path == path {
                        return;
                    }
                }
            }
            match ComicArchive::open(&path) {
                Ok(archive) => {
                    eprintln!(
                        "[pelta-linux-gnome] Opened '{}' with {} pages",
                        archive.title,
                        archive.page_count()
                    );
                    state.borrow_mut().archive = Some(archive);
                    show_page(0);
                }
                Err(err) => {
                    eprintln!("[pelta-linux-gnome] Failed to open comic: {err}");
                    toast_overlay.add_toast(adw::Toast::new(&format!("Error: {err}")));
                }
            }
        }) as OpenFn
    };

    // Expose opener to Application::open (CLI / file association).
    *opener.borrow_mut() = Some(open_comic.clone());

    // Action to open path (D-Bus / activate_action)
    let open_path_action = gio::SimpleAction::new("open-path", Some(&glib::VariantTy::STRING));
    open_path_action.connect_activate({
        let open_comic = open_comic.clone();
        move |_, param| {
            if let Some(val) = param.and_then(|p| p.str()) {
                open_comic(PathBuf::from(val));
            }
        }
    });
    window.add_action(&open_path_action);

    // Trigger open dialog
    let prompt_open_dialog = {
        let window = window.clone();
        let open_comic = open_comic.clone();

        move || {
            let dialog = gtk4::FileDialog::builder()
                .title("Open Comic")
                .modal(true)
                .build();

            let filter = gtk4::FileFilter::new();
            filter.set_name(Some("Comic Archives (*.cbr, *.cbz)"));
            filter.add_pattern("*.cbr");
            filter.add_pattern("*.cbz");
            filter.add_pattern("*.cbt");
            filter.add_pattern("*.CBR");
            filter.add_pattern("*.CBZ");
            filter.add_pattern("*.CBT");

            let all_filter = gtk4::FileFilter::new();
            all_filter.set_name(Some("All Files"));
            all_filter.add_pattern("*");

            let filters = gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            filters.append(&all_filter);
            dialog.set_filters(Some(&filters));

            let open_comic = open_comic.clone();
            dialog.open(Some(&window), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        open_comic(path);
                    }
                }
            });
        }
    };

    open_btn.connect_clicked({
        let prompt = prompt_open_dialog.clone();
        move |_| prompt()
    });

    open_status_btn.connect_clicked({
        let prompt = prompt_open_dialog.clone();
        move |_| prompt()
    });

    prev_btn.connect_clicked({
        let state = state.clone();
        let show_page = show_page.clone();
        move |_| {
            let cur = state.borrow().current_page;
            if cur > 0 {
                show_page(cur - 1);
            }
        }
    });

    next_btn.connect_clicked({
        let state = state.clone();
        let show_page = show_page.clone();
        move |_| {
            let st = state.borrow();
            let cur = st.current_page;
            let count = st.archive.as_ref().map(|a| a.page_count()).unwrap_or(0);
            if cur + 1 < count {
                drop(st);
                show_page(cur + 1);
            }
        }
    });

    fullscreen_btn.connect_clicked({
        let window = window.clone();
        move |_| {
            if window.is_fullscreen() {
                window.unfullscreen();
            } else {
                window.fullscreen();
            }
        }
    });

    // Gesture click on picture: left 40% = prev, right 40% = next
    let click_gesture = gtk4::GestureClick::new();
    click_gesture.connect_pressed({
        let state = state.clone();
        let show_page = show_page.clone();
        let picture = picture.clone();
        move |_, _, x, _| {
            let width = picture.width() as f64;
            if width <= 0.0 {
                return;
            }
            let ratio = x / width;
            let st = state.borrow();
            let cur = st.current_page;
            let count = st.archive.as_ref().map(|a| a.page_count()).unwrap_or(0);
            if count == 0 {
                return;
            }
            if ratio < 0.4 {
                if cur > 0 {
                    drop(st);
                    show_page(cur - 1);
                }
            } else if ratio > 0.6 {
                if cur + 1 < count {
                    drop(st);
                    show_page(cur + 1);
                }
            }
        }
    });
    picture.add_controller(click_gesture);

    // Mouse scroll controller with debounce
    let scroll_controller = gtk4::EventControllerScroll::new(
        gtk4::EventControllerScrollFlags::VERTICAL | gtk4::EventControllerScrollFlags::DISCRETE,
    );
    scroll_controller.connect_scroll({
        let state = state.clone();
        let show_page = show_page.clone();
        move |_, _, dy| {
            let mut st = state.borrow_mut();
            let now = Instant::now();
            if now.duration_since(st.last_scroll).as_millis() < 200 {
                return glib::Propagation::Stop;
            }
            st.last_scroll = now;
            let cur = st.current_page;
            let count = st.archive.as_ref().map(|a| a.page_count()).unwrap_or(0);
            if count == 0 {
                return glib::Propagation::Proceed;
            }
            if dy > 0.0 && cur + 1 < count {
                drop(st);
                show_page(cur + 1);
            } else if dy < 0.0 && cur > 0 {
                drop(st);
                show_page(cur - 1);
            }
            glib::Propagation::Stop
        }
    });
    window.add_controller(scroll_controller);

    // Keyboard shortcuts
    let key_controller = gtk4::EventControllerKey::new();
    key_controller.connect_key_pressed({
        let state = state.clone();
        let show_page = show_page.clone();
        let window = window.clone();
        let prompt_open = prompt_open_dialog.clone();

        move |_, key, _, modifier| {
            let is_ctrl = modifier.contains(gtk4::gdk::ModifierType::CONTROL_MASK);

            if is_ctrl && (key == gtk4::gdk::Key::o || key == gtk4::gdk::Key::O) {
                prompt_open();
                return glib::Propagation::Stop;
            }

            match key {
                gtk4::gdk::Key::Left
                | gtk4::gdk::Key::Page_Up
                | gtk4::gdk::Key::BackSpace
                | gtk4::gdk::Key::h
                | gtk4::gdk::Key::k => {
                    let cur = state.borrow().current_page;
                    if cur > 0 {
                        show_page(cur - 1);
                    }
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Right
                | gtk4::gdk::Key::Page_Down
                | gtk4::gdk::Key::space
                | gtk4::gdk::Key::l
                | gtk4::gdk::Key::j => {
                    let st = state.borrow();
                    let cur = st.current_page;
                    let count = st.archive.as_ref().map(|a| a.page_count()).unwrap_or(0);
                    if cur + 1 < count {
                        drop(st);
                        show_page(cur + 1);
                    }
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Home => {
                    show_page(0);
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::End => {
                    let count = state
                        .borrow()
                        .archive
                        .as_ref()
                        .map(|a| a.page_count())
                        .unwrap_or(0);
                    if count > 0 {
                        show_page(count - 1);
                    }
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::F11 | gtk4::gdk::Key::f => {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                    } else {
                        window.fullscreen();
                    }
                    glib::Propagation::Stop
                }
                gtk4::gdk::Key::Escape => {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                        glib::Propagation::Stop
                    } else {
                        glib::Propagation::Proceed
                    }
                }
                _ => glib::Propagation::Proceed,
            }
        }
    });
    window.add_controller(key_controller);

    // Drag and Drop target
    let drop_target = gtk4::DropTarget::new(gio::File::static_type(), gtk4::gdk::DragAction::COPY);
    drop_target.connect_drop({
        let open_comic = open_comic.clone();
        move |_, value, _, _| {
            if let Ok(file) = value.get::<gio::File>() {
                if let Some(path) = file.path() {
                    open_comic(path);
                    return true;
                }
            }
            false
        }
    });
    window.add_controller(drop_target);

    window.present();
}

/// Pelta's Linux shell is Wayland only. Never fall back to X11/XWayland.
fn ensure_wayland_only() {
    const MSG: &str = "Pelta requires a Wayland session; X11/XWayland is not supported.";

    let backend = std::env::var("GDK_BACKEND").unwrap_or_default();
    let backend_ok = backend.is_empty()
        || backend
            .split(',')
            .all(|b| matches!(b.trim(), "wayland" | ""));
    let wayland_display = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());

    if !backend_ok || !wayland_display {
        eprintln!("[pelta-linux-gnome] {MSG}");
        if !backend_ok {
            eprintln!("[pelta-linux-gnome] GDK_BACKEND={backend} is not allowed.");
        }
        if !wayland_display {
            eprintln!("[pelta-linux-gnome] WAYLAND_DISPLAY is not set.");
        }
        std::process::exit(1);
    }

    gtk4::gdk::set_allowed_backends("wayland");
}
