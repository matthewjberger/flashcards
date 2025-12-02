use crate::components::deck_editor::CreateDeckModal;
use crate::components::deck_list::DeckList;
use crate::storage::{export_app_data, import_app_data};
use crate::AppDataContext;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::window;

#[component]
pub fn HomePage() -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();
    let (show_create_modal, set_show_create_modal) = signal(false);

    let has_decks = move || !app_data.data.get().decks.is_empty();

    let total_due = move || {
        app_data
            .data
            .get()
            .cards
            .iter()
            .filter(|card| card.is_due())
            .count()
    };

    let export_data = move |_| {
        if let Ok(json) = export_app_data(&app_data.data.get()) {
            if let Some(window) = window() {
                if let Some(document) = window.document() {
                    let element = document.create_element("a").unwrap();
                    let blob_options = web_sys::BlobPropertyBag::new();
                    blob_options.set_type("application/json");
                    let blob = web_sys::Blob::new_with_str_sequence_and_options(
                        &js_sys::Array::of1(&json.into()),
                        &blob_options,
                    )
                    .unwrap();
                    let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
                    element.set_attribute("href", &url).unwrap();
                    element.set_attribute("download", "flashcards_backup.json").unwrap();
                    let html_element: web_sys::HtmlElement = element.dyn_into().unwrap();
                    html_element.click();
                    web_sys::Url::revoke_object_url(&url).unwrap();
                }
            }
        }
    };

    let import_data = move |_| {
        if let Some(window) = window() {
            if let Some(document) = window.document() {
                let input = document.create_element("input").unwrap();
                input.set_attribute("type", "file").unwrap();
                input.set_attribute("accept", ".json").unwrap();

                let app_data = app_data;
                let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |event: web_sys::Event| {
                    let input: web_sys::HtmlInputElement = event.target().unwrap().dyn_into().unwrap();
                    if let Some(files) = input.files() {
                        let file: Option<web_sys::File> = files.get(0);
                        if let Some(file) = file {
                            let reader = web_sys::FileReader::new().unwrap();
                            let reader_clone = reader.clone();
                            let app_data = app_data;
                            let onload = wasm_bindgen::closure::Closure::wrap(Box::new(move |_: web_sys::Event| {
                                if let Ok(result) = reader_clone.result() {
                                    if let Some(text) = result.as_string() {
                                        if let Ok(imported_data) = import_app_data(&text) {
                                            app_data.update(|data| {
                                                *data = imported_data;
                                            });
                                        }
                                    }
                                }
                            }) as Box<dyn FnMut(_)>);
                            reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                            onload.forget();
                            reader.read_as_text(&file).unwrap();
                        }
                    }
                }) as Box<dyn FnMut(_)>);

                let html_input: web_sys::HtmlInputElement = input.dyn_into().unwrap();
                html_input.set_onchange(Some(closure.as_ref().unchecked_ref()));
                closure.forget();
                html_input.click();
            }
        }
    };

    view! {
        <div>
            <div class="flex flex-col md:flex-row md:items-center justify-between mb-8 gap-4">
                <div>
                    <h1 class="text-3xl font-bold text-gray-900 dark:text-white">"My Flashcards"</h1>
                    <p class="text-gray-600 dark:text-gray-400 mt-1">
                        {move || {
                            let due = total_due();
                            if due > 0 {
                                format!("{} cards due for review", due)
                            } else {
                                "All caught up!".to_string()
                            }
                        }}

                    </p>
                </div>

                <div class="flex gap-2">
                    <button
                        on:click=export_data
                        class="px-4 py-2 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium flex items-center gap-2"
                    >
                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12"
                            />
                        </svg>
                        "Export"
                    </button>
                    <button
                        on:click=import_data
                        class="px-4 py-2 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium flex items-center gap-2"
                    >
                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4"
                            />
                        </svg>
                        "Import"
                    </button>
                    <button
                        on:click=move |_| set_show_create_modal.set(true)
                        class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors font-medium flex items-center gap-2"
                    >
                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M12 4v16m8-8H4"
                            />
                        </svg>
                        "New Deck"
                    </button>
                </div>
            </div>

            <Show
                when=has_decks
                fallback=|| {
                    view! {
                        <div class="text-center py-16">
                            <div class="w-24 h-24 mx-auto mb-6 bg-gray-100 dark:bg-gray-800 rounded-full flex items-center justify-center">
                                <svg
                                    class="w-12 h-12 text-gray-400 dark:text-gray-600"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10"
                                    />
                                </svg>
                            </div>
                            <h2 class="text-xl font-bold text-gray-900 dark:text-white mb-2">
                                "No decks yet"
                            </h2>
                            <p class="text-gray-600 dark:text-gray-400 mb-6">
                                "Create your first deck to start learning!"
                            </p>
                        </div>
                    }
                }
            >
                <DeckList/>
            </Show>

            <CreateDeckModal
                show=show_create_modal
                on_close=move || set_show_create_modal.set(false)
            />
        </div>
    }
}
