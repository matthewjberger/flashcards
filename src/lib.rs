pub mod components;
pub mod models;
pub mod pages;
pub mod spaced_repetition;
pub mod storage;

use components::navigation::Navigation;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use models::AppData;
use pages::{deck::DeckPage, home::HomePage, study::StudyPage};
use storage::{load_app_data, save_app_data};
use web_sys::window;

#[derive(Clone, Copy)]
pub struct ThemeContext {
    pub is_dark: ReadSignal<bool>,
    pub set_is_dark: WriteSignal<bool>,
}

impl ThemeContext {
    pub fn toggle(&self) {
        self.set_is_dark.update(|dark| *dark = !*dark);
    }
}

fn get_initial_theme() -> bool {
    window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item("theme").ok().flatten())
        .map(|theme| theme == "dark")
        .unwrap_or(true)
}

fn apply_theme(is_dark: bool) {
    if let Some(window) = window() {
        if let Some(document) = window.document() {
            if let Some(html) = document.document_element() {
                let class_list = html.class_list();
                if is_dark {
                    let _ = class_list.add_1("dark");
                } else {
                    let _ = class_list.remove_1("dark");
                }
            }
        }
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item("theme", if is_dark { "dark" } else { "light" });
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppDataContext {
    pub data: ReadSignal<AppData>,
    pub set_data: WriteSignal<AppData>,
}

impl AppDataContext {
    pub fn update<F>(&self, updater: F)
    where
        F: FnOnce(&mut AppData),
    {
        self.set_data.update(|data| {
            updater(data);
            let _ = save_app_data(data);
        });
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (is_dark, set_is_dark) = signal(get_initial_theme());
    let theme_context = ThemeContext {
        is_dark,
        set_is_dark,
    };
    provide_context(theme_context);

    Effect::new(move || {
        apply_theme(is_dark.get());
    });

    let initial_data = load_app_data();
    let (data, set_data) = signal(initial_data);
    let app_data_context = AppDataContext { data, set_data };
    provide_context(app_data_context);

    view! {
        <Title text="Flashcards"/>
        <Router>
            <div class="min-h-screen bg-gray-50 dark:bg-gray-900 text-gray-900 dark:text-gray-100">
                <Navigation/>
                <main class="container mx-auto px-4 py-8 max-w-6xl">
                    <Routes fallback=|| view! { <p class="text-center text-xl">"Page not found"</p> }>
                        <Route path=path!("/") view=HomePage/>
                        <Route path=path!("/deck/:id") view=DeckPage/>
                        <Route path=path!("/study/:id") view=StudyPage/>
                    </Routes>
                </main>
            </div>
        </Router>
    }
}
